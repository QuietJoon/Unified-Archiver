// Test batch extraction features: extract_files() and extract_by_ids()

#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
#[path = "common/mod.rs"]
mod common;

use std::fs;
use std::path::PathBuf;
use unified_archive::Archive;

fn setup_temp_dir(test_name: &str) -> PathBuf {
    let dir = common::temp_test_dir().join(test_name);
    if dir.exists() {
        fs::remove_dir_all(&dir).ok();
    }
    fs::create_dir_all(&dir).expect("Failed to create temp directory");
    dir
}

fn cleanup_temp_dir(dir: &PathBuf) {
    if dir.exists() {
        fs::remove_dir_all(dir).ok();
    }
}

#[test]
fn test_extract_files_by_path_array_zip() {
    let temp_dir = setup_temp_dir("extract_files_zip");

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    // Extract specific files by path
    archive
        .extract_files(
            &["file1.txt", "subdir/nested.txt"],
            common::default_extraction_options(temp_dir.clone()),
        )
        .expect("Failed to extract files");

    // Verify extracted files exist
    assert!(
        temp_dir.join("file1.txt").exists(),
        "file1.txt should be extracted"
    );
    assert!(
        temp_dir.join("subdir/nested.txt").exists(),
        "subdir/nested.txt should be extracted"
    );

    cleanup_temp_dir(&temp_dir);
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_extract_files_by_path_array_rar() {
    let temp_dir = setup_temp_dir("extract_files_rar");

    let archive = Archive::open("tests/fixtures/test.rar").expect("Failed to open test RAR");

    // List files to get actual file name. OI-0056-010: this used to
    // `return` on an empty listing, which is precisely the case where the
    // extraction assertions below prove nothing — an empty tracked fixture
    // is a defect, not a skip.
    let entries = archive.list_files().expect("Failed to list files");
    assert!(
        !entries.is_empty(),
        "tests/fixtures/test.rar must list at least one entry before anything below is asserted"
    );

    // Extract first file by its actual path
    let file_path = entries[0].path();
    archive
        .extract_files(
            &[file_path],
            common::default_extraction_options(temp_dir.clone()),
        )
        .expect("Failed to extract files");

    // Verify extracted file exists
    assert!(
        temp_dir.join(file_path).exists(),
        "{} should be extracted",
        file_path
    );

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_files_empty_array() {
    let temp_dir = setup_temp_dir("extract_files_empty");

    let archive = Archive::open("tests/fixtures/test.zip").expect("Failed to open test ZIP");

    // Extract with empty array should succeed without error
    archive
        .extract_files(&[], common::default_extraction_options(temp_dir.clone()))
        .expect("Empty array extraction should succeed");

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_files_nonexistent_path() {
    let temp_dir = setup_temp_dir("extract_files_nonexistent");

    let archive = Archive::open("tests/fixtures/test.zip").expect("Failed to open test ZIP");

    // Try to extract a nonexistent file
    let result = archive.extract_files(
        &["nonexistent.txt"],
        common::default_extraction_options(temp_dir.clone()),
    );

    // Should return an error
    assert!(result.is_err(), "Extracting nonexistent file should fail");

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_by_ids_zip() {
    let temp_dir = setup_temp_dir("extract_by_ids_zip");

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    // List files to see IDs
    let entries = archive.list_files().expect("Failed to list files");

    // Verify IDs are sequential
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(entry.id(), i, "Entry ID should match its position");
    }

    // Extract first 2 files by ID
    archive
        .extract_by_ids(
            &[0, 1],
            common::default_extraction_options(temp_dir.clone()),
        )
        .expect("Failed to extract by IDs");

    // Verify extracted files exist
    if entries.len() >= 2 {
        let path0 = temp_dir.join(entries[0].path());
        let path1 = temp_dir.join(entries[1].path());

        if entries[0].is_file() {
            assert!(path0.exists(), "File with ID 0 should be extracted");
        }
        if entries[1].is_file() {
            assert!(path1.exists(), "File with ID 1 should be extracted");
        }
    }

    cleanup_temp_dir(&temp_dir);
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_extract_by_ids_rar() {
    let temp_dir = setup_temp_dir("extract_by_ids_rar");

    let archive = Archive::open("tests/fixtures/test.rar").expect("Failed to open test RAR");

    // List files to see IDs
    let entries = archive.list_files().expect("Failed to list files");

    // Verify IDs are sequential
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(entry.id(), i, "Entry ID should match its position");
    }

    // Extract by ID 0
    if !entries.is_empty() {
        archive
            .extract_by_ids(&[0], common::default_extraction_options(temp_dir.clone()))
            .expect("Failed to extract by ID");

        // Verify extracted file exists
        if entries[0].is_file() {
            let path = temp_dir.join(entries[0].path());
            assert!(path.exists(), "File with ID 0 should be extracted");
        }
    }

    cleanup_temp_dir(&temp_dir);
}

#[cfg(feature = "sevenzip")]
#[test]
fn test_extract_by_ids_7z() {
    let temp_dir = setup_temp_dir("extract_by_ids_7z");

    let archive = Archive::open("tests/fixtures/test.7z").expect("Failed to open test 7z");

    // List files to see IDs
    let entries = archive.list_files().expect("Failed to list files");

    // Verify IDs are sequential
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(entry.id(), i, "Entry ID should match its position");
    }

    // Extract first file by ID
    if !entries.is_empty() {
        archive
            .extract_by_ids(&[0], common::default_extraction_options(temp_dir.clone()))
            .expect("Failed to extract by ID");

        // Verify extracted file exists
        if entries[0].is_file() {
            let path = temp_dir.join(entries[0].path());
            assert!(path.exists(), "File with ID 0 should be extracted");
        }
    }

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_by_ids_empty_array() {
    let temp_dir = setup_temp_dir("extract_by_ids_empty");

    let archive = Archive::open("tests/fixtures/test.zip").expect("Failed to open test ZIP");

    // Extract with empty ID array should succeed
    archive
        .extract_by_ids(&[], common::default_extraction_options(temp_dir.clone()))
        .expect("Empty ID array extraction should succeed");

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_by_ids_invalid_id() {
    let temp_dir = setup_temp_dir("extract_by_ids_invalid");

    let archive = Archive::open("tests/fixtures/test.zip").expect("Failed to open test ZIP");

    let entries = archive.list_files().expect("Failed to list files");
    let invalid_id = entries.len() + 10;

    // Try to extract with invalid ID
    let result = archive.extract_by_ids(
        &[invalid_id],
        common::default_extraction_options(temp_dir.clone()),
    );

    // Should return an error
    assert!(result.is_err(), "Extracting with invalid ID should fail");

    // Error message should mention the invalid ID
    if let Err(e) = result {
        let error_msg = format!("{}", e);
        assert!(
            error_msg.contains(&invalid_id.to_string()),
            "Error should mention invalid ID {}",
            invalid_id
        );
    }

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_by_ids_multiple_files() {
    let temp_dir = setup_temp_dir("extract_by_ids_multiple");

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    let entries = archive.list_files().expect("Failed to list files");

    // Extract multiple files by ID (if archive has enough entries)
    if entries.len() >= 3 {
        archive
            .extract_by_ids(
                &[0, 1, 2],
                common::default_extraction_options(temp_dir.clone()),
            )
            .expect("Failed to extract multiple files by ID");

        // Verify all extracted files exist
        for (i, entry) in entries.iter().enumerate().take(3) {
            if entry.is_file() {
                let path = temp_dir.join(entry.path());
                assert!(path.exists(), "File with ID {} should be extracted", i);
            }
        }
    }

    cleanup_temp_dir(&temp_dir);
}

#[test]
fn test_extract_files_batch() {
    // Sequential batch extraction; verifies the multi-file selection
    // round-trips correctly.
    let temp_dir = setup_temp_dir("extract_files_batch");

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    let entries = archive.list_files().expect("Failed to list files");

    if entries.len() >= 4 {
        let paths: Vec<&str> = entries
            .iter()
            .filter(|e| e.is_file())
            .take(4)
            .map(|e| e.path())
            .collect();

        if paths.len() >= 4 {
            archive
                .extract_files(&paths, common::default_extraction_options(temp_dir.clone()))
                .expect("Failed to extract batch of files");

            for path in &paths {
                let full_path = temp_dir.join(path);
                assert!(full_path.exists(), "File {} should be extracted", path);
            }
        }
    }

    cleanup_temp_dir(&temp_dir);
}

#[test]
#[serial_test::file_serial(rar)]
fn test_id_consistency_across_formats() {
    // Test that IDs are consistent (0-based sequential) across all formats

    let test_archives = vec![
        ("tests/fixtures/test.zip", "ZIP"),
        ("tests/fixtures/test.rar", "RAR"),
        ("tests/fixtures/test.7z", "7z"),
    ];
    let test_archives: Vec<_> = test_archives
        .into_iter()
        .filter(|f| common::backend_available(f.0))
        .collect();

    // R0002-0079: every available fixture must open, list, and yield entries.
    //
    // The `if let Ok(...) && let Ok(...)` chain discarded both errors and the
    // loop below had no non-empty floor, so a backend that always refused to
    // list — or returned an empty vector — satisfied this test completely.
    // `backend_available` has already dropped fixtures this build cannot read,
    // so what remains is required to work.
    let expected = test_archives.len();
    assert!(
        expected > 0,
        "no backend is available for any of the committed fixtures; this test \
         would otherwise pass by iterating nothing"
    );

    let mut checked = 0;
    for (path, format) in test_archives {
        let archive = Archive::open(path)
            .unwrap_or_else(|e| panic!("{format}: committed fixture {path} must open: {e}"));
        let entries = archive
            .list_files()
            .unwrap_or_else(|e| panic!("{format}: {path} must list: {e}"));
        assert!(
            !entries.is_empty(),
            "{format}: {path} must contain entries — an empty listing satisfied \
             the positional-ID loop without checking a single ID"
        );

        // Verify IDs are 0-based and sequential
        for (i, entry) in entries.iter().enumerate() {
            assert_eq!(
                entry.id(),
                i,
                "{} format: Entry {} should have ID {}, got {}",
                format,
                entry.path(),
                i,
                entry.id()
            );
        }
        checked += 1;
    }
    assert_eq!(
        checked, expected,
        "every available fixture must have been checked"
    );
}
