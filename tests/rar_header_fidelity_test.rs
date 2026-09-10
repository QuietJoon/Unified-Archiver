//! RAR header metadata that the wrapper was reporting wrongly
//! (review 0002, findings R0002-0024, R0002-0025 and R0002-0026).
//!
//! All three are the same kind of defect — a header field consumed under an
//! assumption the vendored SDK does not share — and all three needed a fixture
//! that did not exist, because every committed `.rar` was an ordinary
//! short-named CRC32 archive of a mode-644 file.
#![cfg(feature = "rar-support")]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::Archive;

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// R0002-0025: a long archive-internal path must be published in full.
///
/// `dll.cpp` copies names into the fixed 1024-wide-char `FileNameW` field with
/// `wcsncpyz`, which truncates at 1023 characters and NUL-terminates — with no
/// signal that anything was dropped. The entry was then listed under a
/// shortened path: addressable by a name the archive does not contain, and
/// able to collide with a genuine sibling.
///
/// The fixture's path is 1464 characters, built with `rar -ap` because no such
/// path can exist on disk here (macOS `PATH_MAX` is 1024) — which is also why
/// nothing in the tree had a name near the limit before.
#[test]
fn a_long_entry_name_is_not_truncated() {
    let archive = Archive::open(fixture("test_longname.rar")).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries.first().expect("the fixture holds one entry");

    assert!(
        entry.path().len() > 1023,
        "the fixture must exceed the fixed FileNameW field, or it tests nothing \
         (got {} characters)",
        entry.path().len()
    );
    assert!(
        entry.path().ends_with("/leaf.txt") || entry.path().ends_with("/test_file.txt"),
        "the tail of the path must survive — a truncated name loses it: {:?}",
        &entry.path()[entry.path().len().saturating_sub(30)..]
    );

    // The name must also be *usable*, not merely reported: a listing path that
    // cannot address its own entry is the other half of the finding, and a
    // truncated name resolves to nothing.
    //
    // Extraction of this particular entry cannot succeed on this host — macOS
    // caps a path at 1024 bytes, so staging a 1464-character one fails with
    // ENAMETOOLONG, which is the filesystem's answer and not the archive
    // layer's. What matters here is that the name resolved: the single-entry
    // gate found the entry and got as far as building a path for it, rather
    // than reporting that no such entry exists.
    match archive.extract_to_memory(entry.path()) {
        Ok(bytes) => assert!(!bytes.is_empty()),
        Err(e) => {
            let shown = format!("{e}");
            assert!(
                !shown.contains("not found"),
                "the listed path must address the entry it names; instead the \
                 lookup failed: {shown}"
            );
            assert!(
                shown.contains("too long") || shown.contains("File name"),
                "the only acceptable failure here is the host's path-length \
                 limit, got: {shown}"
            );
        }
    }
}

/// R0002-0026: an archived mode-000 file must still be readable into memory.
///
/// The memory path stages the entry into a private temp dir and reopens it.
/// It asked for permission preservation, so `finalize_staged_file` put the
/// archived mode back on that staging file — and mode 000 denies the owner, so
/// the reopen failed with `PermissionDenied` after the decompression had
/// already succeeded. Measured before the fix:
/// `I/O error during open_extracted: ... (Permission denied (os error 13))`.
#[test]
fn a_mode_000_entry_extracts_to_memory() {
    let archive = Archive::open(fixture("test_mode000.rar")).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries.first().expect("the fixture holds one entry");

    assert_eq!(
        entry.permissions(),
        Some(0),
        "the fixture must actually carry mode 000, or this tests nothing"
    );

    let bytes = archive
        .extract_to_memory(entry.path())
        .expect("a mode-000 entry's bytes must be readable");
    assert_eq!(bytes, b"nobody may read me\n");
}

/// The complementary half: disk extraction still applies the archived mode.
///
/// Without this, "stop preserving permissions" could be satisfied by dropping
/// preservation everywhere, silently discarding metadata on the path where the
/// user does see the file.
#[test]
fn disk_extraction_still_preserves_the_archived_mode() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(fixture("test_mode000.rar")).expect("open");
    let entries = archive.list_files().expect("list");
    let name = entries.first().expect("one entry").path().to_string();

    let dest = temp.path().join("out");
    archive
        .extract_file(&name, unified_archive::ExtractionOptions::new(&dest))
        .expect("disk extraction of a mode-000 entry must succeed");

    let extracted = dest.join(&name);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = std::fs::metadata(&extracted)
            .expect("stat")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            mode, 0,
            "the archived mode must reach the user-visible file (got {mode:o})"
        );
        // Leave the tempdir removable.
        std::fs::set_permissions(&extracted, std::fs::Permissions::from_mode(0o600)).ok();
    }
    #[cfg(not(unix))]
    assert!(extracted.exists());
}

/// R0002-0024, end to end: the RAR5 fixture's mode is read unshifted.
///
/// The unit tests in `ffi::wrapper::tests` cover the decode itself, including
/// that a mode parked in the high half now reports `None`. This pins the wiring
/// against a real archive so the two cannot drift apart.
#[test]
fn the_committed_fixture_reports_its_real_mode() {
    let archive = Archive::open(fixture("test.rar")).expect("open");
    let entries = archive.list_files().expect("list");
    let files: Vec<_> = entries
        .iter()
        .filter(|e| e.entry_type() == unified_archive::EntryType::File)
        .collect();
    assert!(!files.is_empty());
    for entry in files {
        let mode = entry
            .permissions()
            .unwrap_or_else(|| panic!("'{}' should carry a Unix mode", entry.path()));
        assert!(
            mode & 0o400 != 0,
            "'{}' reported mode {mode:o}; a mode read through the old RAR4 shift \
             collapsed to zero and then to None",
            entry.path()
        );
    }
}
