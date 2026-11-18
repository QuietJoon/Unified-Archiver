//! Contract tests for inspection operations
//!
//! Validates the contract defined in specs/001-unified-archive/contracts/inspection.md:
//! 1. List files from each supported format
//! 2. Verify metadata consistency (size, crc32, modified time)
//! 3. Verify enhanced metadata (compression_ratio, is_encrypted, created/accessed times)
//! 4. Verify caching (repeated calls return stable metadata without re-populating)
//! 5. Validate integrity detects corrupted files
//! 6. Performance: <1s for listing

#[path = "../common/mod.rs"]
mod common;

use common::fixture;
use unified_archive::Archive;

// ── Contract 1: List files from each supported format ──

#[test]
fn contract_list_files_zip() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "ZIP should contain entries");
    for entry in entries {
        assert!(!entry.path().is_empty(), "Entry path should not be empty");
    }
}

#[cfg(feature = "sevenzip")]
#[test]
fn contract_list_files_7z() {
    let archive = Archive::open(fixture("test.7z")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "7z should contain entries");
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_list_files_rar() {
    let archive = Archive::open(fixture("test.rar")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "RAR should contain entries");
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn contract_list_files_rar5() {
    let archive = Archive::open(fixture("test_rar5.rar")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "RAR5 should contain entries");
}

#[cfg(feature = "libarchive")]
#[test]
fn contract_list_files_tar() {
    let archive = Archive::open(fixture("test.tar")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "TAR should contain entries");
}

#[cfg(feature = "libarchive")]
#[test]
fn contract_list_files_tar_gz() {
    let archive = Archive::open(fixture("test.tar.gz")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "TAR.GZ should contain entries");
}

#[cfg(feature = "libarchive")]
#[test]
fn contract_list_files_tar_bz2() {
    let archive = Archive::open(fixture("test.tar.bz2")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "TAR.BZ2 should contain entries");
}

#[cfg(feature = "libarchive")]
#[test]
fn contract_list_files_tar_xz() {
    let archive = Archive::open(fixture("test.tar.xz")).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(!entries.is_empty(), "TAR.XZ should contain entries");
}

// ── Contract 2: Verify metadata consistency ──

#[test]
fn contract_metadata_size_present_for_files() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    for entry in entries {
        if entry.entry_type() == unified_archive::EntryType::File {
            assert!(
                entry.size().is_some(),
                "File entry '{}' should have a size",
                entry.path()
            );
        }
    }
}

#[test]
fn contract_metadata_crc32_present_for_zip() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    // ZIP format generally provides CRC32 for all entries
    let has_crc = entries
        .iter()
        .filter(|e| e.entry_type() == unified_archive::EntryType::File)
        .any(|e| e.crc32().is_some());
    assert!(has_crc, "ZIP files should have CRC32 checksums");
}

#[test]
fn contract_metadata_modified_time_present() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    // Most formats provide modification time
    let has_mtime = entries.iter().any(|e| e.modified().is_some());
    assert!(has_mtime, "Entries should have modification timestamps");
}

#[test]
fn contract_metadata_entry_ids_sequential() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    // OI-0056-010 vacuity floor: an empty listing satisfies the loop below
    // without executing it once.
    assert!(
        !entries.is_empty(),
        "test.zip must list entries before their ids are asserted"
    );
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(
            entry.id(),
            i,
            "Entry IDs should be sequential 0-based, entry '{}' has id {} at index {}",
            entry.path(),
            entry.id(),
            i
        );
    }
}

#[test]
fn contract_metadata_consistent_across_formats() {
    // The same content archived in different formats should have consistent metadata.
    //
    // R0003-0071: the TAR half used to assert only a non-empty listing, so a
    // TAR member with the wrong name, the wrong size, or no relation to the
    // ZIP's passed. `test.zip` and `test.tar` both carry the fixtures' shared
    // payload as `test_file.txt`, 18 bytes, so that member is compared field
    // by field. It is looked up by name rather than by comparing whole
    // listings: `test.tar` also holds a `._test_file.txt` AppleDouble record,
    // which libarchive folds into metadata on macOS and may list as its own
    // member elsewhere.
    const SHARED_MEMBER: &str = "test_file.txt";
    let zip = Archive::open(fixture("test.zip")).unwrap();
    let zip_entries = zip.list_files().unwrap();
    let zip_member = zip_entries
        .iter()
        .find(|e| e.path() == SHARED_MEMBER)
        .unwrap_or_else(|| panic!("test.zip must list '{SHARED_MEMBER}': {zip_entries:?}"));
    // Anchored to the fixture, so both listings being wrong the same way
    // cannot pass the comparison below.
    assert_eq!(
        (zip_member.size(), zip_member.entry_type()),
        (Some(18), unified_archive::EntryType::File),
        "test.zip's '{SHARED_MEMBER}' is an 18-byte regular file"
    );

    // Only the TAR half needs libarchive. Gating the whole test would take the
    // ZIP size assertions below out of the minimal profile and leave the lane
    // green while doing it (AD 0058).
    #[cfg(feature = "libarchive")]
    {
        let tar = Archive::open(fixture("test.tar")).unwrap();
        let tar_entries = tar.list_files().unwrap();
        let tar_member = tar_entries
            .iter()
            .find(|e| e.path() == SHARED_MEMBER)
            .unwrap_or_else(|| panic!("test.tar must list '{SHARED_MEMBER}': {tar_entries:?}"));

        assert_eq!(
            (
                tar_member.path(),
                tar_member.size(),
                tar_member.entry_type()
            ),
            (
                zip_member.path(),
                zip_member.size(),
                zip_member.entry_type()
            ),
            "TAR and ZIP must agree on path, size and entry type of the shared member"
        );
        // TAR stores no checksum, so a TAR CRC-32 is optional; one that is
        // reported must agree with the ZIP's stored value.
        if let Some(tar_crc) = tar_member.crc32() {
            assert_eq!(
                Some(tar_crc),
                zip_member.crc32(),
                "a CRC-32 reported for the TAR member must match the ZIP's"
            );
        }
        // Modification times agree within ZIP's documented two-second DOS
        // granularity; TAR keeps whole (or finer) seconds.
        let zip_mtime = zip_member.modified().expect("ZIP member records an mtime");
        let tar_mtime = tar_member.modified().expect("TAR member records an mtime");
        let skew = zip_mtime
            .duration_since(tar_mtime)
            .unwrap_or_else(|e| e.duration());
        assert!(
            skew <= std::time::Duration::from_secs(2),
            "TAR and ZIP modification times differ by {skew:?}, beyond the 2 s ZIP granularity"
        );
    }

    assert!(!zip_entries.is_empty());

    // File entries should have non-None sizes
    for entry in zip_entries
        .iter()
        .filter(|e| e.entry_type() == unified_archive::EntryType::File)
    {
        assert!(
            entry.size().is_some(),
            "ZIP entry '{}' missing size",
            entry.path()
        );
    }
}

// ── Contract 3: Verify enhanced metadata ──

#[test]
fn contract_enhanced_metadata_entry_type() {
    use unified_archive::EntryType;

    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();

    // OI-0056-010: this lane used to be a `match` in which every arm —
    // including a `_ => {}` wildcard — did nothing, over a collection that
    // was never asserted non-empty. It could not fail for any input, so it
    // was a green light with no bulb behind it.
    //
    // The R0076-0079 intent it was defending (`EntryType` is
    // `#[non_exhaustive]`; adding a variant must not force a same-PR
    // contract edit) is preserved by scoping the claim to this fixture: a
    // plain ZIP of regular files and directories. A new `EntryType` variant
    // still compiles and still passes here; a ZIP backend that starts
    // reporting `test.zip`'s members as links, or as an unknown category,
    // does not.
    assert!(
        !entries.is_empty(),
        "test.zip must list entries before their types are asserted"
    );
    for entry in entries {
        assert!(
            matches!(entry.entry_type(), EntryType::File | EntryType::Directory),
            "test.zip carries only regular files and directories; '{}' came back as {:?}",
            entry.path(),
            entry.entry_type()
        );
    }
    assert!(
        entries.iter().any(|e| e.entry_type() == EntryType::File),
        "at least one member must classify as a regular file: {:?}",
        entries
            .iter()
            .map(|e| (e.path(), e.entry_type()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn contract_enhanced_metadata_is_encrypted_field() {
    // Non-encrypted archive should report is_encrypted = false
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    // OI-0056-010 vacuity floor.
    assert!(
        !entries.is_empty(),
        "test.zip must list entries before their encryption flag is asserted"
    );
    for entry in entries {
        assert!(
            !entry.is_encrypted(),
            "Non-encrypted archive entries should have is_encrypted=false"
        );
    }
}

// ── Contract 4: Verify caching (repeated calls return stable metadata) ──

#[test]
fn contract_list_files_caching_stable() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries1 = archive.list_files().unwrap();
    let first_snapshot: Vec<_> = entries1
        .iter()
        .map(|e| (e.path().to_string(), e.size(), e.crc32()))
        .collect();

    // OI-0056-010 vacuity floor: two empty listings are trivially "stable",
    // and the `zip()` below would iterate zero times.
    assert!(
        !first_snapshot.is_empty(),
        "test.zip must list entries before cache stability is asserted"
    );

    let entries2 = archive.list_files().unwrap();
    assert_eq!(
        entries2.len(),
        first_snapshot.len(),
        "Cached list_files() must not change length between calls",
    );
    for (entry, (path, size, crc)) in entries2.iter().zip(first_snapshot.iter()) {
        assert_eq!(entry.path(), path, "Cached entry path must be stable");
        assert_eq!(entry.size(), *size, "Cached entry size must be stable");
        assert_eq!(entry.crc32(), *crc, "Cached entry crc32 must be stable");
    }
}

#[cfg(feature = "sevenzip")]
#[test]
fn contract_list_files_caching_same_length() {
    let archive = Archive::open(fixture("test.7z")).unwrap();
    let entries1 = archive.list_files().unwrap();
    let entries2 = archive.list_files().unwrap();

    // OI-0056-010 vacuity floor: `0 == 0` would satisfy this too.
    assert!(
        !entries1.is_empty(),
        "test.7z must list entries for the length comparison to mean anything"
    );
    assert_eq!(entries1.len(), entries2.len());
}

#[test]
fn contract_entry_count_matches_list_files() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    let count = archive.entry_count().unwrap();
    assert_eq!(
        entries.len(),
        count,
        "entry_count() should match list_files().len()"
    );
}

// ── Contract 5: Validate integrity detects corrupted files ──

#[cfg(feature = "integrity")]
#[test]
fn contract_validate_integrity_valid_zip() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let report = archive.validate_integrity().unwrap();
    assert!(
        report.failed().is_empty(),
        "Valid ZIP should pass integrity check. Failed entries: {:?}",
        report.failed()
    );
}

#[cfg(feature = "integrity")]
#[test]
fn contract_validate_integrity_corrupted_zip() {
    // R0003-0051: this used to accept an open failure and a validation error
    // as readily as a report, so a missing fixture or a validation that broke
    // for an unrelated reason passed without an assertion running.
    //
    // `corrupted_crc.zip` has an intact central directory and one member,
    // `corrupt_test.txt`, whose stored CRC-32 does not match its data. It
    // must open, validation must complete (a damaged payload is a report
    // entry, not an error), and the report must name exactly that member.
    let archive = Archive::open(fixture("corrupted_crc.zip"))
        .expect("corrupted_crc.zip has an intact central directory and must open");
    let report = archive
        .validate_integrity()
        .expect("validation must complete: a damaged payload is reported, not raised");
    assert_eq!(
        report.failed(),
        vec!["corrupt_test.txt".to_string()],
        "the report must name exactly the CRC-damaged member"
    );
}

#[cfg(feature = "integrity")]
#[cfg(feature = "sevenzip")]
#[test]
fn contract_validate_integrity_valid_7z() {
    let archive = Archive::open(fixture("test.7z")).unwrap();
    let report = archive.validate_integrity().unwrap();
    assert!(
        report.failed().is_empty(),
        "Valid 7z should pass integrity check. Failed: {:?}",
        report.failed()
    );
}

// ── Contract 6: Performance ──

// R0074-0071: contract suites should encode behavioral compatibility
// only. The performance assertion (`elapsed.as_secs() < 1`) is
// timing-dependent and belongs in a benchmark profile, not a contract
// suite, so it stays opt-in.
//
// OI-0056-010: the opt-in used to be an `UA_RUN_PERF_CONTRACT_TEST` env
// check with an early `return`, which reported the lane as *passed* on
// every default run — a green result for a check nobody performed.
// `#[ignore]` says the same thing honestly: the harness prints it as
// ignored, and the reason carries the command.
#[test]
#[ignore = "timing-dependent spot-check, not a behavioural contract (R0074-0071); run with \
            `TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> cargo test \
            --test contract_tests --all-features -- --ignored --test-threads=1 \
            contract_list_files_performance`"]
fn contract_list_files_performance() {
    use std::time::Instant;

    let archive = Archive::open(fixture("test.zip")).unwrap();
    let start = Instant::now();
    let entries = archive.list_files().unwrap();
    let elapsed = start.elapsed();

    // Vacuity floor: timing an empty listing measures nothing.
    assert!(
        !entries.is_empty(),
        "test.zip must list entries for the timing below to mean anything"
    );
    assert!(
        elapsed.as_secs() < 1,
        "Listing files should complete in <1s, took: {:?}",
        elapsed
    );
}

#[test]
fn contract_find_entry_existing() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let entries = archive.list_files().unwrap();
    let first_path = &entries[0].path();

    let found = archive.find_entry(first_path).unwrap();
    assert!(
        found.is_some(),
        "Should find existing entry '{}'",
        first_path
    );
    assert_eq!(found.unwrap().path(), *first_path);
}

#[test]
fn contract_find_entry_nonexistent() {
    let archive = Archive::open(fixture("test.zip")).unwrap();
    let found = archive
        .find_entry("definitely_not_a_real_file.xyz")
        .unwrap();
    assert!(found.is_none(), "Should not find nonexistent entry");
}
