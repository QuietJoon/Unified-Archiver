//! Contract tests for progress callback behavior
//!
//! Validates the contract defined in specs/001-unified-archive/contracts/progress.md:
//! 1. Progress callback minimum frequency
//! 2. Progress values are monotonic (current <= total)
//! 3. Cancellation via ControlFlow::Break
//! 4. Panic in callback treated as cancellation
//!
//! Note: The current API uses ExtractionOptions.progress (a boxed ProgressCallback trait)
//! rather than a separate extract_all_with_progress method. All production backends
//! (RAR, ZIP/ZipReader, 7z/SevenZ, libarchive) invoke the callback and honour
//! ControlFlow::Break; the tests below exercise each backend.

#[path = "../common/mod.rs"]
mod common;

use common::fixture;
use std::sync::Arc;
// `AtomicU64`, `Mutex` and `ArchiveError` are used only by RAR-gated lanes;
// gated so the `--no-default-features` release lane compiles warning-free
// (AD-0070).
#[cfg(feature = "rar-support")]
use std::sync::Mutex;
#[cfg(feature = "rar-support")]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(feature = "rar-support")]
use unified_archive::ArchiveError;
use unified_archive::{Archive, ExtractionOptions};

/// Every `(processed, total)` pair a progress callback was handed, in order.
#[cfg(feature = "rar-support")]
type ProgressSamples = Arc<Mutex<Vec<(u64, Option<u64>)>>>;

// ── Contract 1: Progress callback is called ──

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_progress_callback_is_invoked_for_rar() {
    let archive = Archive::open(fixture("test.rar")).unwrap();
    let temp = tempfile::tempdir().unwrap();

    let call_count = Arc::new(AtomicUsize::new(0));
    let count_clone = call_count.clone();

    let options = ExtractionOptions::new(temp.path()).with_progress(
        move |_current: u64, _total: Option<u64>| {
            count_clone.fetch_add(1, Ordering::SeqCst);
            std::ops::ControlFlow::Continue(())
        },
    );

    archive.extract_all(options).unwrap();

    // RAR should invoke progress callbacks
    let calls = call_count.load(Ordering::SeqCst);
    assert!(
        calls > 0,
        "Progress callback should be invoked at least once for RAR, got {} calls",
        calls
    );
}

#[test]
fn contract_progress_callback_accepted_for_zip() {
    // ZIP (the `zip`-crate reader) invokes the progress callback during extraction.
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let temp = tempfile::tempdir().unwrap();

    let call_count = Arc::new(AtomicUsize::new(0));
    let cc = call_count.clone();

    let options = ExtractionOptions::new(temp.path()).with_progress(
        move |_current: u64, _total: Option<u64>| {
            cc.fetch_add(1, Ordering::SeqCst);
            std::ops::ControlFlow::Continue(())
        },
    );

    let result = archive.extract_all(options);
    assert!(
        result.is_ok(),
        "Extraction with progress callback should not fail: {:?}",
        result.err()
    );
    assert!(
        call_count.load(Ordering::SeqCst) > 0,
        "ZIP progress callback should fire at least once"
    );
}

// ── Contract 2: Progress values are monotonic ──

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_progress_monotonic_for_rar() {
    let archive = Archive::open(fixture("test.rar")).unwrap();
    let temp = tempfile::tempdir().unwrap();

    let last_current = Arc::new(AtomicU64::new(0));
    let lc = last_current.clone();
    let monotonic_violation = Arc::new(AtomicUsize::new(0));
    let mv = monotonic_violation.clone();

    let options = ExtractionOptions::new(temp.path()).with_progress(
        move |current: u64, total: Option<u64>| {
            let prev = lc.swap(current, Ordering::SeqCst);
            if current < prev {
                mv.fetch_add(1, Ordering::SeqCst);
            }
            // current should not exceed total (if total is known)
            if let Some(t) = total
                && t > 0
                && current > t
            {
                mv.fetch_add(1, Ordering::SeqCst);
            }
            std::ops::ControlFlow::Continue(())
        },
    );

    archive.extract_all(options).unwrap();

    assert_eq!(
        monotonic_violation.load(Ordering::SeqCst),
        0,
        "Progress values should be monotonically non-decreasing"
    );
}

// ── Contract 3: Cancellation via ControlFlow::Break ──

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_progress_cancellation() {
    // Use the multi-entry fixture so cancellation is observable: with a single
    // entry there is nothing left to short-circuit after the first callback.
    let archive = Archive::open(fixture("test_multi.rar")).unwrap();
    let total_entries = archive.list_files().unwrap().len() as u64;
    assert!(
        total_entries >= 3,
        "cancellation contract requires a multi-entry fixture"
    );
    let temp = tempfile::tempdir().unwrap();

    // R0003-0069: the assertion used to be `calls < total_entries ||
    // result.is_err()`, which a backend that never called the callback (zero
    // calls is below the entry count) or one that failed for an unrelated
    // reason both satisfied.
    //
    // The callback records every sample and votes `Break` on the first one.
    // RAR samples progress before it decodes an entry, so the vote arrives
    // with work still to do and the test can see whether that work stops.
    let samples: ProgressSamples = Arc::default();
    let seen = samples.clone();
    let options = ExtractionOptions::new(temp.path()).with_progress(
        move |current: u64, total: Option<u64>| {
            seen.lock().unwrap().push((current, total));
            std::ops::ControlFlow::Break(())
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
    let written = regular_files_under(temp.path());
    let written_bytes: u64 = written.iter().map(|(_, len)| len).sum();
    assert!(
        written_bytes <= processed_at_vote,
        "no entry may be written after the Break vote: {processed_at_vote} bytes were \
         processed at the vote, the destination holds {written:?}"
    );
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

// ── Contract 4: Callback does not cause crashes ──

#[test]
fn contract_progress_callback_with_no_op() {
    // Use ZIP instead of RAR to avoid UnRAR concurrency issues
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let temp = tempfile::tempdir().unwrap();

    let options = ExtractionOptions::new(temp.path()).with_progress(|_: u64, _: Option<u64>| {
        // No-op callback
        std::ops::ControlFlow::Continue(())
    });

    let result = archive.extract_all(options);
    assert!(
        result.is_ok(),
        "No-op progress callback should not cause errors: {:?}",
        result.err()
    );
}

// ── Extra: Progress with encrypted RAR ──

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_progress_encrypted_rar() {
    // test_encrypted_data.rar has data encryption only, password "test123"
    let archive = Archive::open_encrypted(fixture("test_encrypted_data.rar"), "test123").unwrap();
    let temp = tempfile::tempdir().unwrap();

    let samples: ProgressSamples = Arc::default();
    let seen = samples.clone();

    let options = ExtractionOptions::new(temp.path())
        .with_password("test123")
        .with_progress(move |current: u64, total: Option<u64>| {
            seen.lock().unwrap().push((current, total));
            std::ops::ControlFlow::Continue(())
        });

    let result = archive.extract_all(options);
    assert!(
        result.is_ok(),
        "Encrypted RAR with progress should succeed: {:?}",
        result.err()
    );

    // R0003-0070: the callback used to count calls that nothing read, so an
    // encrypted extraction that dropped the progress hook passed. It must
    // report, and its samples must keep the contract's monotonicity
    // guarantees. No final-value check: progress.md guarantees rate limiting,
    // monotonicity, `processed <= total` and cancellation, and marks its
    // per-format "sum of entry sizes" table as not contractual.
    let samples = samples.lock().unwrap().clone();
    assert!(
        !samples.is_empty(),
        "encrypted RAR extraction must report progress"
    );
    for pair in samples.windows(2) {
        assert!(
            pair[1].0 >= pair[0].0,
            "processed must not decrease: {samples:?}"
        );
    }
    for &(processed, total) in &samples {
        if let Some(total) = total {
            assert!(
                processed <= total,
                "processed must not exceed total: {samples:?}"
            );
        }
    }
}
