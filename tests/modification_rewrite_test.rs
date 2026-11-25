//! What a modification commit writes when it rebuilds an archive (review 0003).
//!
//! A commit is a full rewrite: every retained entry is replayed from the source
//! into a staging archive, then the queued additions follow. These tests pin
//! the entry list that rewrite produces.
//!
//! **Directories are emitted once (R0003-0010).** A directory the source
//! already holds and the caller also queues with `add_directory_entry` must
//! come out as one record, carrying the retained entry's metadata when
//! `preserve_metadata` is on — the first emission wins and the queued one is a
//! no-op. The same holds for both writer backends (the native ZIP writer, and
//! libarchive, which writes 7z) and for both the metadata-preserving and the
//! plain replay.
//!
//! **Every kept entry, in listing order (R0003-0028).** The retained payloads
//! are read in one ordered walk of the source rather than one stream per
//! entry; the rewrite must still reproduce every kept entry with its own
//! payload, in the source's order, with removed entries gone.
#![cfg(all(feature = "modify", feature = "create"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use unified_archive::{Archive, ArchiveFormat, CompressionOptions, EntryType, ModificationOptions};

/// An even second, so the ZIP writer's two-second DOS timestamp holds it
/// exactly: 2001-01-01T00:00:00Z.
const DIR_MTIME_SECS: u64 = 978_307_200;
/// A mode no writer would pick as its default.
const DIR_MODE: u32 = 0o750;

fn dir_mtime() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(DIR_MTIME_SECS)
}

fn options_for(format: ArchiveFormat) -> CompressionOptions {
    CompressionOptions::try_new(format).expect("format is creatable")
}

fn modification_options(preserve: bool) -> ModificationOptions {
    if preserve {
        ModificationOptions::new()
    } else {
        ModificationOptions::new().without_metadata_preservation()
    }
}

fn archive_name(format: ArchiveFormat, stem: &str) -> String {
    match format {
        ArchiveFormat::Zip => format!("{stem}.zip"),
        _ => format!("{stem}.7z"),
    }
}

/// `<root>/tree/kept/f.txt`, with `kept` given a distinctive mode and mtime
/// once its contents are in place (writing into it afterwards would move the
/// mtime again).
fn source_tree(root: &Path) -> PathBuf {
    let tree = root.join("tree");
    let kept = tree.join("kept");
    std::fs::create_dir_all(&kept).expect("create source tree");
    std::fs::write(kept.join("f.txt"), b"payload").expect("write source file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(DIR_MODE))
            .expect("set a distinctive directory mode");
    }
    std::fs::File::open(&kept)
        .expect("open the directory")
        .set_modified(dir_mtime())
        .expect("set a distinctive directory mtime");
    tree
}

/// An archive holding `tree/`, `tree/kept/` and `tree/kept/f.txt`, the
/// directories written with the metadata the source walk observed.
fn archive_with_retained_directory(root: &Path, format: ArchiveFormat) -> PathBuf {
    let tree = source_tree(root);
    let path = root.join(archive_name(format, "kept"));
    let mut archive = Archive::create(&path, options_for(format)).expect("create");
    archive
        .add_directory_recursive(&tree)
        .expect("build the source archive");
    archive.finish().expect("finish");
    path
}

/// Every entry as `(path without a trailing slash, kind)`, in archive order.
fn entry_list(path: &Path) -> Vec<(String, EntryType)> {
    Archive::open(path)
        .expect("reopen")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| (e.path().trim_end_matches('/').to_string(), e.entry_type()))
        .collect()
}

fn sorted(mut entries: Vec<(String, EntryType)>) -> Vec<(String, EntryType)> {
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn dir(path: &str) -> (String, EntryType) {
    (path.to_string(), EntryType::Directory)
}

fn file(path: &str) -> (String, EntryType) {
    (path.to_string(), EntryType::File)
}

/// The mode and mtime of the one directory record at `path`.
fn directory_metadata(archive: &Path, path: &str) -> (Option<u32>, Option<SystemTime>) {
    let listing = Archive::open(archive).expect("reopen");
    let entries = listing.list_files().expect("list");
    let mut matches = entries.iter().filter(|e| {
        e.entry_type() == EntryType::Directory && e.path().trim_end_matches('/') == path
    });
    let found = matches.next().expect("the directory record must exist");
    assert!(matches.next().is_none(), "more than one record for {path}");
    (found.permissions().map(|m| m & 0o7777), found.modified())
}

/// Whether `found` lies within `tolerance` of `expected`.
fn assert_within(found: SystemTime, expected: SystemTime, tolerance: Duration, what: &str) {
    let delta = match found.duration_since(expected) {
        Ok(d) => d,
        Err(e) => e.duration(),
    };
    assert!(
        delta <= tolerance,
        "{what}: mtime {found:?} is not within {tolerance:?} of {expected:?}"
    );
}

/// Retain `tree/kept/`, queue `tree/kept` again (in both spellings), commit,
/// and check the result.
fn retained_and_queued_directory_is_written_once(format: ArchiveFormat, preserve: bool) {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = archive_with_retained_directory(temp.path(), format);
    let expected = vec![dir("tree"), dir("tree/kept"), file("tree/kept/f.txt")];
    assert_eq!(
        sorted(entry_list(&path)),
        expected,
        "the fixture must hold the directory before the rewrite"
    );
    let (source_mode, source_mtime) = directory_metadata(&path, "tree/kept");

    let mut archive =
        Archive::modify_with_options(&path, modification_options(preserve)).expect("modify");
    archive
        .add_directory_entry("tree/kept")
        .expect("queue the retained directory again");
    archive
        .add_directory_entry("tree/kept/")
        .expect("and once more in its trailing-slash spelling");
    archive
        .commit_changes()
        .expect("a rewrite that retains and re-adds one directory must commit");

    assert_eq!(
        sorted(entry_list(&path)),
        expected,
        "the rewrite must write the retained and re-added directory exactly once"
    );

    if preserve {
        let (mode, mtime) = directory_metadata(&path, "tree/kept");
        let mtime = mtime.expect("the single record must carry an mtime");
        // The retained record is the first emission, so its metadata is the
        // one that lands; the queued add would have written neither.
        #[cfg(unix)]
        assert_eq!(
            mode,
            Some(DIR_MODE),
            "the single record must carry the retained directory's mode"
        );
        assert_eq!(mode, source_mode, "mode must match the source record");
        // Two seconds: the DOS timestamp a ZIP directory carries has that grain.
        assert_within(
            mtime,
            source_mtime.expect("the retained directory carries an mtime"),
            Duration::from_secs(2),
            "the single record must carry the retained directory's mtime",
        );
        assert_within(
            mtime,
            dir_mtime(),
            Duration::from_secs(2),
            "the single record's mtime must be the source directory's",
        );
    }
}

#[cfg(feature = "zip-write")]
#[test]
fn zip_rewrite_writes_a_retained_and_re_added_directory_once_with_its_metadata() {
    retained_and_queued_directory_is_written_once(ArchiveFormat::Zip, true);
}

#[cfg(feature = "zip-write")]
#[test]
fn zip_rewrite_without_preservation_writes_a_retained_and_re_added_directory_once() {
    retained_and_queued_directory_is_written_once(ArchiveFormat::Zip, false);
}

#[cfg(all(unix, feature = "zip-read", feature = "zip-write"))]
#[test]
fn zip_rewrite_preserves_listed_mtimes_in_a_non_utc_timezone() {
    const TEST: &str = "zip_rewrite_preserves_listed_mtimes_in_a_non_utc_timezone";
    const CHILD: &str = "UNIFIED_ARCHIVE_TEST_ZIP_MTIME_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST, "--nocapture"])
            .env(CHILD, "1")
            .env("TZ", "PST8")
            .status()
            .expect("run the same test in a fresh timezone");
        assert!(status.success());
        return;
    }

    let temp = tempfile::tempdir().unwrap();
    let path = archive_with_retained_directory(temp.path(), ArchiveFormat::Zip);
    let listed_mtimes = || {
        Archive::open(&path)
            .unwrap()
            .list_files()
            .unwrap()
            .iter()
            .map(|entry| (entry.path().to_owned(), entry.modified()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = listed_mtimes();
    let mut archive = Archive::modify_with_options(&path, modification_options(true)).unwrap();
    archive.add_directory_entry("new-dir").unwrap();
    archive.commit_changes().unwrap();
    let after = listed_mtimes();
    for (entry, before) in before {
        let before = before.unwrap_or_else(|| panic!("source mtime missing for {entry}"));
        let after = after[&entry].unwrap_or_else(|| panic!("output mtime missing for {entry}"));
        assert_within(after, before, Duration::from_secs(2), &entry);
    }
}

#[cfg(feature = "sevenzip")]
#[test]
fn sevenz_rewrite_writes_a_retained_and_re_added_directory_once_with_its_metadata() {
    retained_and_queued_directory_is_written_once(ArchiveFormat::SevenZip, true);
}

#[cfg(feature = "sevenzip")]
#[test]
fn sevenz_rewrite_without_preservation_writes_a_retained_and_re_added_directory_once() {
    retained_and_queued_directory_is_written_once(ArchiveFormat::SevenZip, false);
}

/// A retained file implies its parent directory without writing a record for
/// it. Queuing that directory must still write one — the implied parent is
/// not an emitted header — and must not be refused as a conflict.
fn a_retained_file_leaves_room_for_its_queued_parent(format: ArchiveFormat, preserve: bool) {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join(archive_name(format, "implied"));
    {
        let mut archive = Archive::create(&path, options_for(format)).expect("create");
        archive
            .add_file_from_data("top/inner.txt", b"inner")
            .expect("add a file whose parent has no record");
        archive
            .add_file_from_data("other.txt", b"other")
            .expect("add");
        archive.finish().expect("finish");
    }
    assert_eq!(
        sorted(entry_list(&path)),
        vec![file("other.txt"), file("top/inner.txt")],
        "the fixture must not hold a record for the parent directory"
    );

    let mut archive =
        Archive::modify_with_options(&path, modification_options(preserve)).expect("modify");
    archive
        .add_directory_entry("top")
        .expect("queue the implied parent");
    archive
        .add_entry("top/added.txt", b"added")
        .expect("queue a sibling under it");
    archive.commit_changes().expect("commit");

    assert_eq!(
        sorted(entry_list(&path)),
        vec![
            file("other.txt"),
            dir("top"),
            file("top/added.txt"),
            file("top/inner.txt"),
        ],
        "the queued parent must be written once beside the retained file"
    );
    let after = Archive::open(&path).expect("reopen");
    assert_eq!(
        after.extract_to_memory("top/inner.txt").expect("retained"),
        b"inner"
    );
    assert_eq!(
        after.extract_to_memory("top/added.txt").expect("added"),
        b"added"
    );
}

#[cfg(feature = "zip-write")]
#[test]
fn zip_rewrite_writes_the_queued_parent_of_a_retained_file() {
    a_retained_file_leaves_room_for_its_queued_parent(ArchiveFormat::Zip, true);
    a_retained_file_leaves_room_for_its_queued_parent(ArchiveFormat::Zip, false);
}

#[cfg(feature = "sevenzip")]
#[test]
fn sevenz_rewrite_writes_the_queued_parent_of_a_retained_file() {
    a_retained_file_leaves_room_for_its_queued_parent(ArchiveFormat::SevenZip, true);
    a_retained_file_leaves_room_for_its_queued_parent(ArchiveFormat::SevenZip, false);
}

/// The payload a many-entry fixture stores for file `i`: distinct per entry,
/// of varying length, and empty for one of them so a zero-length payload sits
/// between non-empty ones.
fn payload(i: usize) -> Vec<u8> {
    if i == 5 {
        return Vec::new();
    }
    format!("payload {i}\n").repeat(1 + i % 7).into_bytes()
}

/// An archive of `files` files spread over directories (a directory record
/// before every tenth file), returning its path.
fn many_entry_archive(root: &Path, format: ArchiveFormat, files: usize) -> PathBuf {
    let path = root.join(archive_name(format, "many"));
    let mut archive = Archive::create(&path, options_for(format)).expect("create");
    for i in 0..files {
        if i % 10 == 0 {
            archive
                .add_directory(&format!("d{:03}", i / 10))
                .expect("add directory");
        }
        archive
            .add_file_from_data(&format!("d{:03}/f{i:04}.txt", i / 10), &payload(i))
            .expect("add file");
    }
    archive.finish().expect("finish");
    path
}

/// Remove every seventh file and one directory record from a many-entry
/// archive, commit, and check that every other entry came through with its
/// own payload. `ordered` additionally pins the output order to the source's,
/// which holds for a writer that keeps insertion order (ZIP); the 7z writer
/// groups entries by kind, so its order is the writer's, not the listing's.
fn a_rewrite_keeps_every_retained_entry(format: ArchiveFormat, preserve: bool, ordered: bool) {
    const FILES: usize = 120;
    let temp = tempfile::tempdir().expect("tempdir");
    let path = many_entry_archive(temp.path(), format, FILES);

    let source: Vec<(usize, String, EntryType)> = Archive::open(&path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| (e.id(), e.path().to_string(), e.entry_type()))
        .collect();
    assert_eq!(source.len(), FILES + FILES / 10, "fixture shape");

    let removed_file = |name: &str| {
        name.rsplit_once("/f")
            .and_then(|(_, n)| n.strip_suffix(".txt"))
            .and_then(|n| n.parse::<usize>().ok())
            .is_some_and(|i| i % 7 == 3)
    };
    let removed_dir = |name: &str| name.trim_end_matches('/') == "d004";

    let mut archive =
        Archive::modify_with_options(&path, modification_options(preserve)).expect("modify");
    let mut expected = Vec::new();
    for (id, name, kind) in &source {
        if removed_file(name) || removed_dir(name) {
            archive.remove_entry_by_id(*id).expect("queue removal");
        } else {
            expected.push((name.trim_end_matches('/').to_string(), *kind));
        }
    }
    archive.commit_changes().expect("commit");

    let after = entry_list(&path);
    if ordered {
        assert_eq!(after, expected, "kept entries must keep the source order");
    } else {
        assert_eq!(sorted(after), sorted(expected.clone()), "kept entries");
    }

    let reopened = Archive::open(&path).expect("reopen");
    for (name, kind) in &expected {
        if *kind != EntryType::File {
            continue;
        }
        let i: usize = name
            .rsplit_once("/f")
            .and_then(|(_, n)| n.strip_suffix(".txt"))
            .and_then(|n| n.parse().ok())
            .expect("fixture file name");
        assert_eq!(
            reopened
                .extract_to_memory(name)
                .expect("extract kept entry"),
            payload(i),
            "{name} must carry its own payload after the rewrite"
        );
    }
}

#[cfg(feature = "zip-write")]
#[test]
fn zip_rewrite_keeps_every_retained_entry_in_source_order() {
    a_rewrite_keeps_every_retained_entry(ArchiveFormat::Zip, true, true);
    a_rewrite_keeps_every_retained_entry(ArchiveFormat::Zip, false, true);
}

#[cfg(feature = "sevenzip")]
#[test]
fn sevenz_rewrite_keeps_every_retained_entry() {
    a_rewrite_keeps_every_retained_entry(ArchiveFormat::SevenZip, true, false);
    a_rewrite_keeps_every_retained_entry(ArchiveFormat::SevenZip, false, false);
}
