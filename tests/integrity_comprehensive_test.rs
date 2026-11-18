#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
mod common;

// Comprehensive integrity checking tests for critical core library validation
// These tests ensure archive integrity verification works correctly under all conditions

#[cfg_attr(not(feature = "integrity"), allow(unused_imports))]
use std::thread;
use unified_archive::{Archive, ArchiveError};

// ============================================================================
// CORRUPTED ARCHIVE DETECTION TESTS
// ============================================================================

#[cfg(feature = "integrity")]
#[test]
fn test_detect_crc_corruption_zip() {
    // R0002-0076: this used to accept EITHER outcome — a detected corruption or
    // any open error at all — with the second branch merely printing. So the
    // test passed if the fixture went missing, if the ZIP backend stopped
    // opening valid archives, or if `corrupted_crc.zip` were replaced by
    // anything unreadable. It asserted that *something* went wrong, not that
    // the right thing was noticed.
    //
    // The fixture's behaviour is known and pinned: it opens (its central
    // directory is intact — only a payload CRC is wrong), and validation
    // completes and reports exactly the one damaged member.
    let archive = Archive::open("tests/fixtures/corrupted_crc.zip")
        .expect("corrupted_crc.zip has an intact directory and must open");
    let report = arc_validate(&archive);

    assert_eq!(
        report.failed(),
        vec!["corrupt_test.txt".to_string()],
        "the CRC-corrupted member must be named in the failed list"
    );
    assert_eq!(
        report.validated(),
        0,
        "the archive holds one member and it is damaged, so nothing validates"
    );
    assert_eq!(report.total_files(), 1);
}

/// Validate and require the walk to complete.
///
/// R0002-0076: a validation *error* is a different event from a validation that
/// reports failures, and the tests below need the second. Collapsing them — by
/// accepting either — is what let unrelated breakage stand in as proof.
#[cfg(feature = "integrity")]
fn arc_validate(archive: &Archive) -> unified_archive::ValidationReport {
    archive
        .validate_integrity()
        .expect("validation must complete: a corrupt payload is a report, not an error")
}

#[cfg(feature = "integrity")]
#[test]
fn test_detect_truncated_archive_zip() {
    // Test that truncated archives are properly handled
    let result = Archive::open("tests/fixtures/truncated.zip");

    match result {
        Ok(arc) => {
            // If it opens, validation should fail
            let validation = arc.validate_integrity();
            assert!(
                validation.is_err() || !validation.unwrap().failed().is_empty(),
                "Truncated archive should fail validation"
            );
            println!("✓ Truncated archive detected during validation");
        }
        Err(e) => {
            // More likely: truncated archive fails to open
            println!("✓ Truncated archive rejected at open: {}", e);
            assert!(matches!(e, ArchiveError::Format { .. }));
        }
    }
}

#[cfg(feature = "integrity")]
#[test]
fn test_valid_archive_baseline_zip() {
    // Baseline: valid archive should pass all validation
    let archive =
        Archive::open("tests/fixtures/valid_test.zip").expect("Valid test ZIP should open");

    let report = archive
        .validate_integrity()
        .expect("Valid ZIP validation should succeed");

    assert_eq!(
        report.failed().len(),
        0,
        "Valid ZIP should have zero failed files"
    );
    assert!(
        report.validated() > 0,
        "Valid ZIP should have validated files"
    );
    println!("✓ Baseline validation: {} files passed", report.validated());
}

// ============================================================================
// MULTI-FORMAT CORRUPTION DETECTION
// ============================================================================

#[cfg(feature = "integrity")]
#[cfg(feature = "sevenzip")]
#[test]
#[serial_test::file_serial(rar)]
fn test_corruption_detection_consistency_across_formats() {
    // Ensure all formats detect corruption consistently

    let test_cases = vec![
        ("tests/fixtures/test.zip", "ZIP"),
        ("tests/fixtures/test.rar", "RAR"),
        ("tests/fixtures/test_rar5.rar", "RAR5"),
        ("tests/fixtures/test.7z", "7z"),
    ];
    let test_cases: Vec<_> = test_cases
        .into_iter()
        .filter(|f| common::backend_available(f.0))
        .collect();

    // R0002-0053: every fixture whose backend is compiled in must validate.
    //
    // This loop used to log open and validation failures and count only the
    // successes, against a floor of `>= 2` out of four. Two whole backends
    // could break and the test still passed — and the "may be transient"
    // label made that look considered rather than accidental. Nothing here is
    // transient: these are four committed, valid fixtures read from disk.
    //
    // `backend_available` has already dropped the fixtures this build cannot
    // read, so the expected count is the length of what remains and every one
    // of them is required to succeed.
    let expected = test_cases.len();
    assert!(
        expected >= 1,
        "this test is gated on `sevenzip`, so at least the 7z fixture must be \
         available; an empty case list means the gate and `backend_available` \
         disagree"
    );

    let mut validated_formats = Vec::new();

    for (path, format) in test_cases {
        let archive = Archive::open(path)
            .unwrap_or_else(|e| panic!("{format}: committed fixture {path} must open: {e}"));
        let report = archive
            .validate_integrity()
            .unwrap_or_else(|e| panic!("{format}: valid fixture must validate cleanly: {e}"));

        assert_eq!(
            report.failed().len(),
            0,
            "{format}: valid archive should not fail validation"
        );
        assert!(
            report.validated() > 0,
            "{format}: should validate at least one file"
        );
        validated_formats.push(format);
    }

    assert_eq!(
        validated_formats.len(),
        expected,
        "every available format must validate; got {validated_formats:?}"
    );
}

// ============================================================================
// EDGE CASE TESTS
// ============================================================================

#[cfg(feature = "integrity")]
#[test]
fn test_validation_empty_file_in_archive() {
    // Test validation of archives containing empty files (0 bytes)
    use std::fs;

    // R0074-0074: use tempfile so the test is portable and cleans up
    // automatically. The previous hardcoded scratch path was
    // machine-specific.
    let temp_handle = tempfile::tempdir().expect("Failed to create temp dir");
    let temp_dir = temp_handle.path().to_path_buf();

    // Create an empty file
    fs::write(temp_dir.join("empty.txt"), b"").expect("Create empty file");

    // R0002-0074: built natively, and required to work.
    //
    // This used to shell out to the `zip` CLI with `.output().ok()`, then nest
    // every assertion inside `if zip_path.exists()` and `if let Ok(arc)`. On a
    // machine without `zip` — or if the CLI changed its arguments, or wrote
    // nothing — the assertions simply vanished and the test passed having
    // checked nothing. `common::build_zip` is the crate's own writer, always
    // present, and its failure is a real failure.
    let zip_path = temp_dir.join("empty_file.zip");
    common::build_zip(
        &zip_path,
        &[common::ZipMember::File("empty.txt", b"")],
        false,
    );

    let archive = Archive::open(&zip_path).expect("the built fixture must open");
    let report = arc_validate(&archive);

    // CRC32 of nothing is 0x00000000, which is a valid checksum (AD-0012), so
    // an empty member must VALIDATE rather than be treated as unverifiable.
    assert_eq!(report.validated(), 1, "the empty member must validate");
    assert!(report.failed().is_empty(), "failed: {:?}", report.failed());

    // Cleanup
    fs::remove_dir_all(&temp_dir).ok();
}

#[cfg(feature = "integrity")]
#[test]
fn test_validation_large_file() {
    // Test validation of archives with files > 1MB
    use std::fs;

    // R0074-0074: tempdir() makes the path portable + auto-cleans.
    let temp_handle = tempfile::tempdir().expect("Failed to create temp dir");
    let temp_dir = temp_handle.path();

    // Create a 2MB file with pattern
    let large_data: Vec<u8> = (0..2_000_000).map(|i| (i % 256) as u8).collect();
    fs::write(temp_dir.join("large.bin"), &large_data).expect("Create large file");

    // R0002-0074: see the empty-file test — built natively, required to work.
    let zip_path = temp_dir.join("large_file.zip");
    common::build_zip(
        &zip_path,
        &[common::ZipMember::File("large.bin", &large_data)],
        false,
    );

    let archive = Archive::open(&zip_path).expect("the built fixture must open");
    let report = arc_validate(&archive);
    assert_eq!(report.validated(), 1, "the 2 MB member must validate");
    assert!(report.failed().is_empty(), "failed: {:?}", report.failed());
}

#[cfg(feature = "integrity")]
#[test]
fn test_validation_special_characters_in_filename() {
    // Test validation with special characters in filenames
    use std::fs;

    // R0074-0074: tempdir() makes the path portable + auto-cleans.
    let temp_handle = tempfile::tempdir().expect("Failed to create temp dir");
    let temp_dir = temp_handle.path().to_path_buf();

    // Create file with special characters (safe subset)
    let special_names = vec![
        "file-with-dash.txt",
        "file_with_underscore.txt",
        "file.multiple.dots.txt",
    ];

    for name in &special_names {
        fs::write(temp_dir.join(name), b"test content").ok();
    }

    // R0002-0074: see the empty-file test — built natively, required to work.
    let zip_path = temp_dir.join("special_chars.zip");
    let members: Vec<common::ZipMember<'_>> = special_names
        .iter()
        .map(|name| common::ZipMember::File(name, b"test content"))
        .collect();
    common::build_zip(&zip_path, &members, false);

    let archive = Archive::open(&zip_path).expect("the built fixture must open");
    let report = arc_validate(&archive);
    assert_eq!(report.failed().len(), 0, "failed: {:?}", report.failed());
    assert_eq!(
        report.validated(),
        special_names.len(),
        "every specially-named member must validate"
    );

    // Cleanup
    fs::remove_dir_all(&temp_dir).ok();
}

// ============================================================================
// CONCURRENT VALIDATION TESTS
// ============================================================================

#[cfg(feature = "integrity")]
#[test]
fn test_concurrent_validation_same_archive() {
    // Test that multiple threads can validate the same archive simultaneously
    let archive_path = "tests/fixtures/batch_test.zip";

    let handles: Vec<_> = (0..4)
        .map(|i| {
            let path = archive_path.to_string();
            thread::spawn(move || {
                let archive = Archive::open(&path)
                    .unwrap_or_else(|_| panic!("Thread {} should open archive", i));
                let report = archive
                    .validate_integrity()
                    .unwrap_or_else(|_| panic!("Thread {} validation should succeed", i));
                (i, report.validated(), report.failed().len())
            })
        })
        .collect();

    let results: Vec<_> = handles
        .into_iter()
        .map(|h| h.join().expect("Thread should complete"))
        .collect();

    // All threads should get the same result
    let first_validated = results[0].1;
    let first_failed = results[0].2;

    for (i, validated, failed) in &results {
        assert_eq!(
            *validated, first_validated,
            "Thread {} should have same validated count",
            i
        );
        assert_eq!(
            *failed, first_failed,
            "Thread {} should have same failed count",
            i
        );
    }

    println!(
        "✓ Concurrent validation: 4 threads validated {} files consistently",
        first_validated
    );
}

#[cfg(feature = "integrity")]
#[cfg(feature = "sevenzip")]
#[test]
#[serial_test::file_serial(rar)]
fn test_concurrent_validation_different_archives() {
    // Test validating multiple different archives concurrently.
    //
    // R0003-0053: every enabled input must come back with a clean report.
    // Workers keep their open and validation errors instead of turning them
    // into "no result", and a worker panic is reported rather than dropped,
    // so one lost worker fails the test with its fixture name and its error.
    let archives: Vec<&'static str> = [
        "tests/fixtures/test.zip",
        "tests/fixtures/test.rar",
        "tests/fixtures/test_rar5.rar",
        "tests/fixtures/test.7z",
    ]
    .into_iter()
    .filter(|f| common::backend_available(f))
    .collect();

    let handles: Vec<_> = archives
        .iter()
        .map(|&path| {
            let worker = thread::spawn(move || {
                let archive = Archive::open(path).map_err(|e| ("open", e))?;
                archive
                    .validate_integrity()
                    .map_err(|e| ("validate_integrity", e))
            });
            (path, worker)
        })
        .collect();

    // Join every worker before asserting anything, so no thread is still
    // running (and holding the RAR backend) when the test fails.
    let outcomes: Vec<_> = handles
        .into_iter()
        .map(|(path, worker)| (path, worker.join()))
        .collect();

    let mut validated_archives = 0;
    for (path, outcome) in outcomes {
        let report = match outcome {
            Ok(Ok(report)) => report,
            Ok(Err((stage, err))) => panic!("{}: {} failed: {:?}", path, stage, err),
            Err(payload) => {
                let message = payload
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| payload.downcast_ref::<&str>().copied())
                    .unwrap_or("<non-string panic payload>");
                panic!("{}: validation worker panicked: {}", path, message)
            }
        };
        assert!(
            report.failed().is_empty(),
            "{} should have no failures, got {:?}",
            path,
            report.failed()
        );
        assert!(report.validated() > 0, "{} should validate files", path);
        validated_archives += 1;
    }

    assert_eq!(
        validated_archives,
        archives.len(),
        "every enabled input must produce exactly one clean report"
    );

    println!(
        "✓ Concurrent different archives: {} archives validated",
        validated_archives
    );
}

// ============================================================================
// ERROR HANDLING TESTS
// ============================================================================

#[test]
fn test_validation_nonexistent_file() {
    // Test validation fails gracefully for nonexistent files
    let result = Archive::open("tests/fixtures/does_not_exist.zip");

    assert!(result.is_err(), "Nonexistent archive should fail to open");

    match result {
        Err(ArchiveError::Io { .. }) => {
            println!("✓ Nonexistent file error handled correctly");
        }
        Err(e) => {
            println!("✓ Nonexistent file rejected with: {:?}", e);
        }
        Ok(_) => panic!("Should not open nonexistent file"),
    }
}

#[test]
fn test_validation_not_an_archive() {
    // Test that non-archive files are rejected
    use std::fs;

    // R0074-0074: tempdir() instead of a hardcoded host path.
    let temp_handle = tempfile::tempdir().expect("Failed to create temp dir");
    let temp_path = temp_handle.path().join("not_archive.zip");

    // Create a text file with .zip extension
    fs::write(&temp_path, b"This is not a ZIP file, just text").ok();

    let result = Archive::open(&temp_path);

    assert!(result.is_err(), "Text file should not open as archive");

    match result {
        Err(ArchiveError::Format { .. }) => {
            println!("✓ Non-archive file rejected with Format error");
        }
        Err(e) => {
            println!("✓ Non-archive file rejected: {:?}", e);
        }
        Ok(_) => panic!("Should not open non-archive as ZIP"),
    }
}

#[cfg(feature = "integrity")]
#[test]
#[serial_test::file_serial(rar)]
fn test_validation_encrypted_without_password() {
    // Test validation of encrypted archives without password
    // R0002-0076: every branch here used to pass. An open error was "skipped",
    // any validation error was "expected", and a report with `validated == 0`
    // satisfied the assertion — which an EMPTY archive also does. The test
    // could not distinguish "encryption was correctly refused" from "the RAR
    // backend is broken" or "the fixture is gone".
    //
    // The fixture has readable headers (`-p`, not `-hp`), so it opens; what it
    // cannot do is decode without a password. That surfaces as the typed
    // `Password` error, which is the contract worth pinning.
    let archive = Archive::open("tests/fixtures/test_encrypted.rar")
        .expect("test_encrypted.rar keeps its headers readable and must open");

    match archive.validate_integrity() {
        Err(ArchiveError::Password { .. }) => {
            // The intended outcome.
        }
        Err(other) => panic!(
            "validating an encrypted archive without a password must fail as \
             Password, not as {other:?} — an I/O or Unsupported error here means \
             something unrelated broke"
        ),
        Ok(report) => panic!(
            "validation must not succeed without the password (got {} validated, \
             {} failed)",
            report.validated(),
            report.failed().len()
        ),
    }
}

// ============================================================================
// STRESS TESTS
// ============================================================================

#[cfg(feature = "integrity")]
#[test]
fn test_validation_many_files() {
    // Test validation of archive with many files (stress test)
    // Uses batch_test.zip which has multiple files

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Batch test ZIP should open");

    let entries = archive.list_files().expect("Should list files");

    println!("Testing validation of {} total entries", entries.len());

    let report = archive
        .validate_integrity()
        .expect("Batch validation should succeed");

    assert_eq!(
        report.failed().len(),
        0,
        "All files in batch archive should validate"
    );
    println!(
        "✓ Stress test: {} files validated successfully",
        report.validated()
    );
}

#[cfg(feature = "integrity")]
#[test]
fn test_validation_repeated_calls() {
    // Test that validation can be called multiple times on same archive
    let archive = Archive::open("tests/fixtures/test.zip").expect("Test ZIP should open");

    let mut results = Vec::new();

    for i in 0..5 {
        let report = archive
            .validate_integrity()
            .unwrap_or_else(|_| panic!("Validation {} should succeed", i));
        results.push((report.validated(), report.failed().len()));
    }

    // All calls should return identical results
    let first = results[0];
    for (i, result) in results.iter().enumerate() {
        assert_eq!(
            *result, first,
            "Validation call {} should return same results",
            i
        );
    }

    println!("✓ Repeated validation (5x): consistent results");
}

// ============================================================================
// VALIDATION REPORT STRUCTURE TESTS
// ============================================================================

#[cfg(feature = "integrity")]
#[test]
fn test_validation_report_counts_accuracy() {
    // Test that validation report counts are mathematically correct
    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Batch test ZIP should open");

    let entries = archive.list_files().expect("Should list files");

    let file_count = entries.iter().filter(|e| e.is_file()).count();
    let dir_count = entries.iter().filter(|e| e.is_directory()).count();

    let report = archive
        .validate_integrity()
        .expect("Validation should succeed");

    // Verified mathematical relationships
    assert_eq!(
        report.total_entries(),
        entries.len(),
        "Total entries should match list"
    );
    assert_eq!(
        report.total_entries(),
        file_count + dir_count,
        "Total should equal files + directories"
    );
    assert_eq!(
        report.validated() + report.failed().len(),
        file_count,
        "Validated + failed should equal file count (dirs excluded)"
    );

    println!("✓ Validation report accuracy:");
    println!(
        "  Total: {}, Files: {}, Dirs: {}",
        report.total_entries(),
        file_count,
        dir_count
    );
    println!(
        "  Validated: {}, Failed: {}",
        report.validated(),
        report.failed().len()
    );
}

#[cfg(feature = "integrity")]
#[test]
fn test_validation_failed_list_contains_paths() {
    // R0002-0075: every assertion here was nested behind a successful open, a
    // successful validation AND a non-empty failed list — so an empty failed
    // list passed, as did an open error and a validation error. The test used
    // the known-corrupt fixture and then accepted "no corruption found" as a
    // result. It could only ever fail if a reported path were the empty string.
    //
    // The fixture's damage is known, so the expected set is stated exactly
    // rather than checked for non-emptiness.
    let archive =
        Archive::open("tests/fixtures/corrupted_crc.zip").expect("corrupted_crc.zip must open");
    let report = arc_validate(&archive);

    assert_eq!(
        report.failed(),
        vec!["corrupt_test.txt".to_string()],
        "the failed list must name the damaged member exactly"
    );
}
