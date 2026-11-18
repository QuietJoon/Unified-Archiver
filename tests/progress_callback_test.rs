//! Tests for Phase 1: Progress callback functionality
//!
//! Verifies progress reporting and cancellation support

#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
#[path = "common/mod.rs"]
mod common;

use std::ops::ControlFlow;
use std::sync::{Arc, Mutex};
// Used only by the RAR-gated cancellation test; gated so the
// `--no-default-features` release lane compiles warning-free (AD-0070).
#[cfg(feature = "rar-support")]
use unified_archive::ArchiveError;
use unified_archive::{Archive, ExtractionOptions};

/// Every `(processed, total)` pair a progress callback was handed, in order.
#[cfg(feature = "rar-support")]
type ProgressSamples = Arc<Mutex<Vec<(u64, Option<u64>)>>>;

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_progress_callback_called() {
    let archive = Archive::open("tests/fixtures/test.rar").expect("Failed to open RAR archive");

    let progress_calls = Arc::new(Mutex::new(Vec::new()));
    let progress_calls_clone = Arc::clone(&progress_calls);

    let dest = common::temp_test_dir();

    let options = ExtractionOptions::new(dest.clone()).with_progress(
        move |current: u64, total: Option<u64>| {
            progress_calls_clone.lock().unwrap().push((current, total));
            ControlFlow::Continue(())
        },
    );

    // Clean up before test
    let _ = std::fs::remove_dir_all(&dest);

    archive.extract_all(options).expect("Extraction failed");

    let calls = progress_calls.lock().unwrap();
    assert!(!calls.is_empty(), "Progress callback should be called");

    // Note: With small test archives (97 bytes), we may get fewer calls due to rate limiting
    // The important thing is that progress callback is invoked and reports completion
    assert!(!calls.is_empty(), "Should have at least 1 progress update");

    // Final call should be 100% (current == total)
    let (last_current, last_total) = calls.last().unwrap();
    assert_eq!(
        *last_current,
        last_total.unwrap(),
        "Final progress should be 100%"
    );

    // Clean up after test
    let _ = std::fs::remove_dir_all(&dest);
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_progress_callback_cancellation() {
    // Multi-entry fixture: `ControlFlow::Break` is a no-op on a single-entry
    // archive (nothing left to visit after the first callback).
    let archive =
        Archive::open("tests/fixtures/test_multi.rar").expect("Failed to open multi-entry RAR");
    let total_entries = archive.list_files().unwrap().len();
    assert!(
        total_entries >= 3,
        "cancellation test requires a multi-entry fixture (found {})",
        total_entries
    );

    // R0003-0069: the assertion used to be `result.is_err() || observed <
    // total_entries`, which a backend that never called the callback (zero
    // calls is below the entry count) or one that failed for an unrelated
    // reason both satisfied. It now holds the same line as
    // `contract_progress_cancellation`.
    //
    // The callback records every sample and votes `Break` on the first one.
    // RAR samples progress before it decodes an entry, so the vote arrives
    // with work still to do and the test can see whether that work stops.
    // A vote on a later sample cannot show that reliably: RAR rate-limits its
    // samples and always sends a final one after the last entry, so on a
    // fixture this small the second sample is often that final one.
    let samples: ProgressSamples = Arc::default();
    let seen = Arc::clone(&samples);

    // The destination is left in place, unlike the other tests here, so the
    // listing below reads a directory that exists whether or not the
    // extraction got as far as creating it.
    let dest = common::temp_test_dir();

    let options = ExtractionOptions::new(dest.clone()).with_progress(
        move |current: u64, total: Option<u64>| {
            seen.lock().unwrap().push((current, total));
            ControlFlow::Break(())
        },
    );

    let result = archive.extract_all(options);
    let samples = samples.lock().unwrap().clone();

    assert_eq!(
        samples.len(),
        1,
        "the callback must be reached, and must not be called again after its Break vote: \
         {samples:?}"
    );
    match &result {
        Err(ArchiveError::Cancelled { operation }) => assert_eq!(
            *operation, "extract_all",
            "a bulk-extraction Break is labelled extract_all"
        ),
        other => panic!("ControlFlow::Break must surface ArchiveError::Cancelled, got: {other:?}"),
    }

    // Work stops at the vote: it came before the last byte was processed,
    // and nothing beyond what had been processed by then reached the
    // destination.
    let (processed_at_vote, total) = samples[0];
    let total = total.expect("RAR reports a total for extract_all");
    assert!(
        processed_at_vote < total,
        "the Break vote must arrive while work remains ({processed_at_vote} of {total} bytes)"
    );
    let written = regular_files_under(&dest);
    let written_bytes: u64 = written.iter().map(|(_, len)| len).sum();
    assert!(
        written_bytes <= processed_at_vote,
        "no entry may be written after the Break vote: {processed_at_vote} bytes were \
         processed at the vote, the destination holds {written:?}"
    );

    let _ = std::fs::remove_dir_all(&dest);
}

/// Every regular file under `dir`, with its length, for checking what an
/// extraction left behind.
#[cfg(feature = "rar-support")]
fn regular_files_under(dir: &std::path::Path) -> Vec<(std::path::PathBuf, u64)> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in std::fs::read_dir(&current).expect("read extraction destination") {
            let entry = entry.expect("destination entry");
            let file_type = entry.file_type().expect("destination entry type");
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                let len = entry.metadata().expect("destination entry metadata").len();
                found.push((entry.path(), len));
            }
        }
    }
    found
}

#[test]
fn test_progress_callback_zip() {
    let archive = Archive::open("tests/fixtures/test.zip").expect("Failed to open ZIP archive");

    let progress_calls = Arc::new(Mutex::new(Vec::new()));
    let progress_calls_clone = Arc::clone(&progress_calls);

    let dest = common::temp_test_dir();

    let options = ExtractionOptions::new(dest.clone()).with_progress(
        move |current: u64, total: Option<u64>| {
            progress_calls_clone.lock().unwrap().push((current, total));
            ControlFlow::Continue(())
        },
    );

    // Clean up before test
    let _ = std::fs::remove_dir_all(&dest);

    archive.extract_all(options).expect("ZIP extraction failed");

    let calls = progress_calls.lock().unwrap();
    assert!(
        !calls.is_empty(),
        "Progress callback should be called for ZIP"
    );

    // Final call should be 100%
    let (last_current, last_total) = calls.last().unwrap();
    assert_eq!(
        *last_current,
        last_total.unwrap(),
        "Final ZIP progress should be 100%"
    );

    // Clean up after test
    let _ = std::fs::remove_dir_all(&dest);
}

#[cfg(feature = "sevenzip")]
#[test]
fn test_progress_callback_7z() {
    let archive = Archive::open("tests/fixtures/test.7z").expect("Failed to open 7z archive");

    let progress_calls = Arc::new(Mutex::new(Vec::new()));
    let progress_calls_clone = Arc::clone(&progress_calls);

    let dest = common::temp_test_dir();

    let options = ExtractionOptions::new(dest.clone()).with_progress(
        move |current: u64, total: Option<u64>| {
            progress_calls_clone.lock().unwrap().push((current, total));
            ControlFlow::Continue(())
        },
    );

    // Clean up before test
    let _ = std::fs::remove_dir_all(&dest);

    archive.extract_all(options).expect("7z extraction failed");

    let calls = progress_calls.lock().unwrap();
    assert!(
        !calls.is_empty(),
        "Progress callback should be called for 7z"
    );

    // Final call should be 100%
    let (last_current, last_total) = calls.last().unwrap();
    assert_eq!(
        *last_current,
        last_total.unwrap(),
        "Final 7z progress should be 100%"
    );

    // Clean up after test
    let _ = std::fs::remove_dir_all(&dest);
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_progress_without_callback() {
    let archive = Archive::open("tests/fixtures/test.rar").expect("Failed to open RAR archive");

    let dest = common::temp_test_dir();

    // No callback: `progress` defaults to `None`.
    let options = ExtractionOptions::new(dest.clone());

    // Clean up before test
    let _ = std::fs::remove_dir_all(&dest);

    // Should work fine without progress callback
    archive
        .extract_all(options)
        .expect("Extraction without callback failed");

    // Clean up after test
    let _ = std::fs::remove_dir_all(&dest);
}
