//! What a modification rewrite preserves, and what it can address
//! (review 0002, findings R0002-0028, R0002-0029 and R0002-0035).
//!
//! A modify commit is a full rewrite: every retained entry is read from the
//! source and written into a staging archive. Both halves of that had gaps —
//! what got *read* (by name, which cannot address one of two duplicates) and
//! what got *written* (directories, with their metadata dropped).
#![cfg(all(feature = "modify", feature = "create"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
#[cfg(any(feature = "sevenzip", feature = "zip-write"))]
use unified_archive::Archive;
#[cfg(all(unix, feature = "zip-write"))]
use unified_archive::EntryType;
#[cfg(feature = "zip-write")]
use unified_archive::{ArchiveFormat, CompressionOptions};

/// R0002-0029: `remove_entry_by_id` must be able to perform the repair it
/// advertises.
///
/// The API exists so a caller can delete ONE of two records sharing a path.
/// But the replay then re-read every survivor by name, and the by-name
/// single-entry gate refuses a duplicate path outright — so the commit failed
/// with "Multiple entries match", and the one archive shape the API exists for
/// was the one it could not rewrite.
///
/// A 7z source shows it plainly. ZIP reaches its own collapsed-duplicate
/// refusal earlier and never gets here.
#[cfg(feature = "sevenzip")]
#[test]
fn removing_one_of_two_duplicate_entries_commits() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("dup.7z");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        for payload in [&b"first"[..], &b"second"[..]] {
            writer
                .push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file("same.txt"),
                    Some(payload),
                )
                .expect("push");
        }
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("other.txt"),
                Some(&b"other"[..]),
            )
            .expect("push");
        writer.finish().expect("finish");
    }

    // The premise: two records really do share a path, with distinct ids.
    let listed: Vec<(String, usize)> = Archive::open(&path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| (e.path().to_string(), e.id()))
        .collect();
    assert_eq!(
        listed,
        vec![
            ("same.txt".to_string(), 0),
            ("same.txt".to_string(), 1),
            ("other.txt".to_string(), 2)
        ],
        "the fixture must carry two records at one path"
    );

    let mut archive = Archive::modify(&path).expect("open for modify");
    archive
        .remove_entry_by_id(1)
        .expect("target the second record");
    archive
        .commit_changes()
        .expect("a duplicate-path rewrite must commit — this is the repair the API is for");

    let after = Archive::open(&path).expect("reopen");
    let paths: Vec<String> = after
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(paths, vec!["same.txt", "other.txt"]);
    assert_eq!(
        after.extract_to_memory("same.txt").expect("extract"),
        b"first",
        "the surviving record must be the one that was NOT removed — replaying \
         by name could not tell them apart"
    );
}

/// R0002-0028: a retained directory keeps its mode and mtime when
/// `preserve_metadata` is on.
///
/// Retained directories were replayed through `add_directory`, which writes
/// neither, and the loop `continue`d before reaching the preserve branch the
/// file arm uses. So a rewrite that changed one file silently reset every
/// directory in the archive to the backend's defaults.
#[cfg(all(unix, feature = "zip-write"))]
#[test]
fn a_rewrite_preserves_retained_directory_metadata() {
    use std::os::unix::fs::PermissionsExt as _;

    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(source.join("kept")).expect("create source tree");
    std::fs::write(source.join("kept/f.txt"), b"payload").expect("write");
    std::fs::set_permissions(source.join("kept"), std::fs::Permissions::from_mode(0o750))
        .expect("set a distinctive directory mode");

    let path = temp.path().join("archive.zip");
    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable"),
        )
        .expect("create");
        archive
            .add_directory_recursive(&source)
            .expect("build the source archive");
        archive.finish().expect("finish");
    }

    let before = directory_mode(&path, "tree/kept");
    assert_eq!(
        before,
        Some(0o750),
        "the fixture must carry the distinctive mode before the rewrite"
    );

    // One unrelated addition — enough to force a full rewrite.
    let mut archive = Archive::modify(&path).expect("open for modify");
    archive
        .add_entry("added.txt", b"new")
        .expect("stage an add");
    archive.commit_changes().expect("commit");

    assert_eq!(
        directory_mode(&path, "tree/kept"),
        Some(0o750),
        "the rewrite reset a retained directory's mode; preserve_metadata is on \
         by default and governs directories as well as files"
    );
}

#[cfg(all(unix, feature = "zip-write"))]
fn directory_mode(archive: &std::path::Path, path: &str) -> Option<u32> {
    Archive::open(archive)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .find(|e| e.entry_type() == EntryType::Directory && e.path().trim_end_matches('/') == path)
        .and_then(|e| e.permissions())
}

/// The complementary half: with preservation turned off, the rewrite must
/// *not* carry the source mode across.
///
/// Without this, "preserve directory metadata" could be implemented as always
/// preserving, which would ignore the caller's explicit opt-out — the same
/// flag the file arm honours.
#[cfg(all(unix, feature = "zip-write"))]
#[test]
fn preservation_opt_out_still_applies_to_directories() {
    use std::os::unix::fs::PermissionsExt as _;
    use unified_archive::ModificationOptions;

    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(source.join("kept")).expect("create source tree");
    std::fs::write(source.join("kept/f.txt"), b"payload").expect("write");
    std::fs::set_permissions(source.join("kept"), std::fs::Permissions::from_mode(0o750))
        .expect("set a distinctive directory mode");

    let path = temp.path().join("archive.zip");
    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable"),
        )
        .expect("create");
        archive.add_directory_recursive(&source).expect("build");
        archive.finish().expect("finish");
    }

    let mut archive = Archive::modify_with_options(
        &path,
        ModificationOptions::new().without_metadata_preservation(),
    )
    .expect("open for modify");
    archive
        .add_entry("added.txt", b"new")
        .expect("stage an add");
    archive.commit_changes().expect("commit");

    assert_ne!(
        directory_mode(&path, "tree/kept"),
        Some(0o750),
        "with preservation off the source mode must not be carried across"
    );
}

/// A plain rewrite must not lose entries or corrupt payloads — the baseline
/// every assertion above stands on.
#[cfg(feature = "zip-write")]
#[test]
fn a_rewrite_keeps_every_retained_entry_intact() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("plain.zip");
    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable"),
        )
        .expect("create");
        for i in 0..4 {
            archive
                .add_file_from_data(&format!("f{i}.txt"), format!("body {i}").as_bytes())
                .expect("add");
        }
        archive.finish().expect("finish");
    }

    let mut archive = Archive::modify(&path).expect("open for modify");
    archive
        .add_entry("added.txt", b"new")
        .expect("stage an add");
    archive.commit_changes().expect("commit");

    let after = Archive::open(&path).expect("reopen");
    for i in 0..4 {
        assert_eq!(
            after
                .extract_to_memory(&format!("f{i}.txt"))
                .expect("retained entry must survive"),
            format!("body {i}").as_bytes()
        );
    }
    assert_eq!(after.extract_to_memory("added.txt").expect("added"), b"new");
}

// ── R0002-0035 ───────────────────────────────────────────────────────────────

/// A ZIP holding one stored entry named exactly `name` — backslashes and all.
///
/// The `zip` crate's writer will not emit a backslash-bearing name, and that
/// name is the point, so the archive is assembled by hand.
#[cfg(all(feature = "zip-read", feature = "zip-write"))]
fn zip_named(dir: &std::path::Path, name: &[u8]) -> std::path::PathBuf {
    let mut local = Vec::new();
    local.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    local.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // version/flags/method/time
    local.extend_from_slice(&0u32.to_le_bytes()); // crc (stored, unchecked here)
    local.extend_from_slice(&1u32.to_le_bytes()); // compressed size
    local.extend_from_slice(&1u32.to_le_bytes()); // uncompressed size
    local.extend_from_slice(&(name.len() as u16).to_le_bytes());
    local.extend_from_slice(&[0, 0]);
    local.extend_from_slice(name);
    local.push(b'x');

    let cd_offset = local.len() as u32;
    let mut cd = Vec::new();
    cd.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
    cd.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    cd.extend_from_slice(&0u32.to_le_bytes());
    cd.extend_from_slice(&1u32.to_le_bytes());
    cd.extend_from_slice(&1u32.to_le_bytes());
    cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
    cd.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0]);
    cd.extend_from_slice(&0u32.to_le_bytes());
    cd.extend_from_slice(&0u32.to_le_bytes());
    cd.extend_from_slice(name);

    let cd_size = cd.len() as u32;
    let mut out = local;
    out.extend_from_slice(&cd);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0, 1, 0, 1, 0]);
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&[0, 0]);

    let path = dir.join("backslash.zip");
    std::fs::write(&path, out).expect("write zip");
    path
}

/// R0002-0035: `remove_entry` must accept the name the archive actually
/// stores, not only the normalized spelling the listing publishes.
///
/// Backends disagree about separators. ZIP, RAR and 7z route names through
/// `normalize_path`, so `dir\file.txt` lists as `dir/file.txt`; the libarchive
/// parser publishes the archived bytes verbatim, which is visible on a TAR
/// member with the same name. `remove_entry` compared with `==`, so a caller
/// naming the entry the way the archive stores it got `Ok(0)` — "no such
/// entry" — for an entry plainly in the file, and a silent no-op rather than
/// an error.
///
/// Only the comparison is normalized: trailing slashes are untouched, so
/// `remove_entry("d")` still does not match a directory `d/`. That is a
/// different question from separator spelling, and widening it here would
/// remove more than the caller named.
#[cfg(all(feature = "zip-read", feature = "zip-write"))]
#[test]
fn remove_entry_accepts_the_archived_separator_spelling() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = zip_named(temp.path(), br"dir\file.txt");

    // The listing normalizes, which is the documented `ArchiveEntry::path`
    // contract and the reason the two spellings diverge at all.
    let listed: Vec<String> = Archive::open(&path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(listed, vec!["dir/file.txt"]);

    // Both spellings, each on its own handle — the advisory lock is per-file,
    // so the first must be dropped before the second opens.
    {
        let mut archive = Archive::modify(&path).expect("open for modify");
        assert_eq!(
            archive
                .remove_entry("dir/file.txt")
                .expect("the normalized spelling must match"),
            1
        );
    }
    {
        let mut archive = Archive::modify(&path).expect("open for modify");
        assert_eq!(
            archive
                .remove_entry(r"dir\file.txt")
                .expect("the archived spelling must match too"),
            1,
            "a caller naming the entry as the archive stores it was told there \
             was no such entry"
        );
    }
}

/// The complementary half: normalizing the comparison must not make unrelated
/// paths match, and must not start matching a directory by its bare name.
#[cfg(all(feature = "zip-read", feature = "zip-write"))]
#[test]
fn the_normalized_removal_key_does_not_widen_matching() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("dirs.zip");
    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable"),
        )
        .expect("create");
        archive.add_directory("d").expect("add a directory");
        archive.add_file_from_data("d/f.txt", b"x").expect("add");
        archive.finish().expect("finish");
    }

    let mut archive = Archive::modify(&path).expect("open for modify");
    assert_eq!(
        archive.remove_entry("d").expect("no error"),
        0,
        "a bare name must not match the directory entry 'd/' — separator \
         spelling and trailing slashes are different questions"
    );
    assert_eq!(
        archive.remove_entry("unrelated.txt").expect("no error"),
        0,
        "an absent path must still report zero removals"
    );
}
