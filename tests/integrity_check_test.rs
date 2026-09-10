#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
mod common;

// Test archive integrity checking with validate_integrity()

#[cfg_attr(not(feature = "integrity"), allow(unused_imports))]
use unified_archive::{Archive, ArchiveError};

#[cfg(feature = "integrity")]
#[test]
fn test_integrity_check_valid_zip() {
    let archive = Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open test ZIP");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate integrity");

    // All files should pass validation
    assert!(
        report.failed().is_empty(),
        "Expected no failed files, got: {:?}",
        report.failed()
    );
    assert!(report.validated() > 0, "Should have validated some files");
    println!("✓ ZIP: {} files validated successfully", report.validated());
}

#[cfg(feature = "integrity")]
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_integrity_check_valid_rar() {
    let archive = Archive::open("tests/fixtures/test.rar").expect("Failed to open test RAR");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate integrity");

    // All files should pass validation
    assert!(
        report.failed().is_empty(),
        "Expected no failed files, got: {:?}",
        report.failed()
    );
    assert!(report.validated() > 0, "Should have validated some files");
    println!("✓ RAR: {} files validated successfully", report.validated());
}

#[cfg(feature = "integrity")]
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_integrity_check_valid_rar5() {
    let archive = Archive::open("tests/fixtures/test_rar5.rar").expect("Failed to open test RAR5");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate integrity");

    // All files should pass validation
    assert!(
        report.failed().is_empty(),
        "Expected no failed files, got: {:?}",
        report.failed()
    );
    assert!(report.validated() > 0, "Should have validated some files");
    println!(
        "✓ RAR5: {} files validated successfully",
        report.validated()
    );
}

#[cfg(feature = "integrity")]
#[cfg(feature = "sevenzip")]
#[test]
fn test_integrity_check_valid_7z() {
    let archive = Archive::open("tests/fixtures/test.7z").expect("Failed to open test 7z");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate integrity");

    // All files should pass validation
    assert!(
        report.failed().is_empty(),
        "Expected no failed files, got: {:?}",
        report.failed()
    );
    assert!(report.validated() > 0, "Should have validated some files");
    println!("✓ 7z: {} files validated successfully", report.validated());
}

#[cfg(feature = "integrity")]
#[test]
fn test_integrity_check_validation_report_structure() {
    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate integrity");

    // Verify report structure
    assert!(report.total_entries() > 0, "Should have total entries");
    assert_eq!(
        report.validated() + report.failed().len(),
        report.total_entries() - count_directories(&archive),
        "Validated + failed should equal file count (excluding dirs)"
    );

    println!("Validation report:");
    println!("  Total entries: {}", report.total_entries());
    println!("  Files validated: {}", report.validated());
    println!("  Files failed: {}", report.failed().len());
}

#[cfg(feature = "integrity")]
fn count_directories(archive: &Archive) -> usize {
    archive
        .list_files()
        .expect("Failed to list files")
        .iter()
        .filter(|e| e.is_directory())
        .count()
}

#[cfg(feature = "integrity")]
#[test]
#[serial_test::file_serial(rar)]
fn test_integrity_check_across_formats() {
    // Test that integrity checking works consistently across all formats

    let test_archives = vec![
        ("tests/fixtures/batch_test.zip", "ZIP"),
        ("tests/fixtures/test.rar", "RAR"),
        ("tests/fixtures/test_rar5.rar", "RAR5"),
        ("tests/fixtures/test.7z", "7z"),
    ];
    let test_archives: Vec<_> = test_archives
        .into_iter()
        .filter(|f| common::backend_available(f.0))
        .collect();

    for (path, format) in test_archives {
        if let Ok(archive) = Archive::open(path) {
            let report = archive
                .validate_integrity()
                .unwrap_or_else(|_| panic!("Failed to validate {} archive", format));

            assert!(
                report.failed().is_empty(),
                "{} format: validation failed for files: {:?}",
                format,
                report.failed()
            );
            assert!(
                report.validated() > 0,
                "{} format: should have validated some files",
                format
            );

            println!(
                "✓ {} format: {} files validated",
                format,
                report.validated()
            );
        }
    }
}

#[cfg(feature = "integrity")]
#[test]
fn test_integrity_check_directories_are_not_validated_files() {
    // R0002-0077: renamed to what it actually checks.
    //
    // This was `test_integrity_check_empty_archive`, and its own comment
    // admitted the substitution: "Creating a truly valid empty ZIP is complex,
    // so we use a real archive". It then opened an archive with several members
    // and asserted that validated + failed equals the non-directory count —
    // which is the directory-exclusion rule, a different property, and one
    // that says nothing about the zero-entry path the name promised. The empty
    // case now has its own test below, built with the crate's own writer, which
    // makes a valid empty ZIP a two-line job rather than a complex one.

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    let report = archive
        .validate_integrity()
        .expect("Failed to validate archive");

    // Count only actual files (not directories)
    let entries = archive.list_files().expect("Failed to list files");
    let file_count = entries.iter().filter(|e| e.is_file()).count();

    // Validated files should match actual file count
    assert_eq!(
        report.validated() + report.failed().len(),
        file_count,
        "Validated + failed should equal file count (excluding directories)"
    );

    println!("Archive validation handles directories correctly:");
    println!(
        "  Total entries (including dirs): {}",
        report.total_entries()
    );
    println!("  Files validated: {}", report.validated());
    println!(
        "  Directories (not validated): {}",
        report.total_entries() - file_count
    );
    assert!(
        report.total_entries() > file_count,
        "this fixture must actually contain directories, or it is not exercising \
         the exclusion rule it is named for"
    );
}

/// R0002-0077: a genuinely empty archive validates to all zeros.
///
/// The test that used to carry this name never opened an empty archive. This
/// one builds one — a ZIP with no members is a bare end-of-central-directory
/// record, which the crate's own writer produces by finishing immediately —
/// and asserts the zero-entry path directly.
#[cfg(all(feature = "integrity", feature = "create", feature = "zip-write"))]
#[test]
fn test_integrity_check_genuinely_empty_archive() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("empty.zip");
    {
        let archive = Archive::create(
            &path,
            unified_archive::CompressionOptions::try_new(unified_archive::ArchiveFormat::Zip)
                .expect("ZIP is creatable"),
        )
        .expect("create");
        archive
            .finish()
            .expect("an archive with no members still finalizes");
    }

    let archive = Archive::open(&path).expect("an empty ZIP must open");
    assert_eq!(archive.list_files().expect("list").len(), 0);

    let report = archive
        .validate_integrity()
        .expect("validating an empty archive must succeed, not error");
    assert_eq!(report.total_entries(), 0, "no entries");
    assert_eq!(report.total_files(), 0, "no files");
    assert_eq!(report.validated(), 0, "nothing to validate");
    assert!(report.failed().is_empty(), "nothing can have failed");
}

#[cfg(feature = "integrity")]
#[test]
#[serial_test::file_serial(rar)]
fn test_integrity_check_encrypted_archive() {
    // Test that encrypted archives require password for integrity checking

    let archive = Archive::open("tests/fixtures/test_encrypted.rar");

    match archive {
        Ok(arc) => {
            // Validate without a password. test_encrypted.rar has data-only
            // encryption (headers readable), so the listing succeeds but the
            // first per-entry RAR_TEST needs the password.
            let result = arc.validate_integrity();

            // R0080-0021: a missing/wrong password on a per-entry RAR_TEST is
            // no longer collapsed into the damaged-file list — it surfaces as
            // ArchiveError::Password so callers can distinguish it from CRC
            // corruption and retry with a password.
            match result {
                Err(ArchiveError::Password { .. }) => {
                    println!(
                        "Encrypted archive without password yielded Password error (expected)"
                    );
                }
                Err(other) => panic!("expected ArchiveError::Password, got {:?}", other),
                Ok(report) => panic!(
                    "expected a password error validating an encrypted archive without a \
                     password, got a report ({} failed of {} entries)",
                    report.failed().len(),
                    report.total_entries()
                ),
            }
        }
        Err(_) => {
            // Encrypted-header archives (or a build without rar-support) may
            // fail to open without a password; nothing to validate then.
            println!("Skipping encrypted archive test - file not available");
        }
    }
}
