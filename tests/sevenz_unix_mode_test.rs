//! 7z Unix-mode reporting (review 0002, finding R0002-0058), and the volume
//! discovery both the extraction and inspection paths now share
//! (R0002-0022 / R0002-0023).
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::Archive;

/// Build a 7z whose single entry carries `mode` in the attribute word's
/// upper half — the p7zip convention.
fn seven_z_with_mode(dir: &std::path::Path, name: &str, mode: u32) -> std::path::PathBuf {
    let path = dir.join(format!("mode-{mode:o}.7z"));
    let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
    let mut entry = sevenz_rust2::ArchiveEntry::new_file(name);
    entry.has_windows_attributes = true;
    entry.windows_attributes = mode << 16;
    writer
        .push_archive_entry(entry, Some(&b"payload"[..]))
        .expect("push entry");
    writer.finish().expect("finish");
    path
}

/// R0002-0058: `chmod 000` is a real, deliberate mode and must survive.
///
/// `0o100000` is a regular file with no permission bits. Masking it to the
/// permission bits gives zero, and the old presence test was "any permission
/// bit set", so the entry reported no Unix mode at all. Metadata preservation
/// then had nothing to apply and extraction produced a file at the umask
/// default — an intentionally unreadable file came back readable, which is the
/// one direction a permissions bug must never go.
#[test]
fn a_mode_000_file_reports_its_permissions() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = seven_z_with_mode(temp.path(), "locked.txt", 0o100000);

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries
        .iter()
        .find(|e| e.path() == "locked.txt")
        .expect("entry");

    assert_eq!(
        entry.permissions(),
        Some(0),
        "a regular file recorded with no permission bits must report Some(0), \
         not None — None means 'this archive carries no Unix mode', which is a \
         different fact and makes extraction fall back to the umask"
    );
}

/// The complementary half: an archive that genuinely carries no Unix mode
/// must still report `None`.
///
/// Without this, "report Some(0) when the bits are zero" could be satisfied by
/// reporting `Some(0)` for every Windows-created archive, inventing a mode
/// that is not in the file and making every extracted entry unreadable.
#[test]
fn an_archive_without_a_unix_mode_still_reports_none() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("windows-ish.7z");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        let mut entry = sevenz_rust2::ArchiveEntry::new_file("plain.txt");
        // Lower-half Windows attributes only (FILE_ATTRIBUTE_ARCHIVE), which
        // is what a Windows-created 7z looks like.
        entry.has_windows_attributes = true;
        entry.windows_attributes = 0x20;
        writer
            .push_archive_entry(entry, Some(&b"payload"[..]))
            .expect("push entry");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries
        .iter()
        .find(|e| e.path() == "plain.txt")
        .expect("entry");
    assert_eq!(
        entry.permissions(),
        None,
        "a Windows-created archive carries no Unix mode and must not be given \
         a synthetic one (R0079-0019)"
    );
}

/// An ordinary mode keeps round-tripping — the case that already worked.
#[test]
fn an_ordinary_mode_is_unchanged() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = seven_z_with_mode(temp.path(), "normal.txt", 0o100644);

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries
        .iter()
        .find(|e| e.path() == "normal.txt")
        .expect("entry");
    assert_eq!(entry.permissions(), Some(0o644));
}

/// R0002-0023: a *directory* named like a volume is not a volume.
///
/// The extraction path mapped every directory entry to a path without checking
/// its type, so `set.7z.001/` joined the set and `VolumeChain` then opened it —
/// `File::open` on a directory succeeds, and only the first `read` fails, with
/// an error that has nothing to do with the real problem. The inspection path
/// already restricted candidates to regular files, so the same sibling meant
/// different things to `volume_set_report` and to extraction; both now share
/// one discovery helper.
///
/// The decoy is part **one** on purpose. A decoy appended after a
/// self-contained archive is harmless whether or not it joins the set — the 7z
/// reader finds its header at offset 0 either way — so a test built that way
/// passes with the fix reverted and proves nothing. Placed first, it displaces
/// the real archive's header and the difference is unmissable.
#[test]
fn a_directory_named_like_a_volume_is_not_a_volume() {
    let temp = tempfile::tempdir().expect("tempdir");

    std::fs::create_dir(temp.path().join("set.7z.001")).expect("create decoy directory");
    let real = temp.path().join("set.7z.002");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&real).expect("create 7z");
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("only.txt"),
                Some(&b"the whole archive"[..]),
            )
            .expect("push");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&real).expect("open");
    let entries = archive
        .list_files()
        .expect("a directory named like a volume must not be joined to the set");
    assert!(
        entries.iter().any(|e| e.path() == "only.txt"),
        "expected the archive's own entry, got {:?}",
        entries.iter().map(|e| e.path()).collect::<Vec<_>>()
    );

    // The inspection path must agree — one helper, one answer.
    let report = archive.volume_set_report().expect("volume set report");
    assert_eq!(
        report.set().map(|s| s.paths().len()),
        Some(1),
        "inspection must see the same single-file set extraction does"
    );
}

/// R0002-0022: a directory that cannot be enumerated is an I/O failure, not
/// evidence that the archive is single-file.
///
/// The extraction path collected siblings with `filter_map(|e| e.ok())`, which
/// turned every enumeration failure into an empty candidate list. A permission
/// error then read as "this `.001` belongs to no set" and the archive was
/// opened as a lone file — the exact misdiagnosis the public inspection path
/// had already been fixed to avoid (R0068-0082).
///
/// Mode 0o300 is the shape that isolates it: no read bit, so `read_dir` fails,
/// but the execute bit remains, so the archive itself still opens by name.
#[cfg(unix)]
#[test]
fn an_unreadable_directory_is_an_error_not_a_single_file_verdict() {
    use std::os::unix::fs::PermissionsExt as _;

    // root ignores the permission bits, so this can only be asserted as a
    // non-root user; skipping is honest, silently passing would not be.
    if unsafe { libc_geteuid() } == 0 {
        eprintln!("skipped: running as root, permission bits do not apply");
        return;
    }

    let temp = tempfile::tempdir().expect("tempdir");
    let dir = temp.path().join("vols");
    std::fs::create_dir(&dir).expect("create dir");

    let first = dir.join("set.7z.001");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&first).expect("create 7z");
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("only.txt"),
                Some(&b"payload"[..]),
            )
            .expect("push");
        writer.finish().expect("finish");
    }

    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o300))
        .expect("make the directory unlistable");

    let archive = Archive::open(&first).expect("the archive itself still opens");
    let result = archive.list_files();

    // Restore before asserting so a failure cannot leave an undeletable tempdir.
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
        .expect("restore permissions");

    let err = result.expect_err(
        "an unlistable directory must be reported, not silently read as \
         'this .001 belongs to no set'",
    );
    let shown = format!("{err}");
    assert!(
        shown.contains("read_dir") || shown.to_lowercase().contains("permission"),
        "expected an I/O failure naming the directory scan, got: {shown}"
    );
}

#[cfg(unix)]
unsafe extern "C" {
    #[link_name = "geteuid"]
    fn libc_geteuid() -> u32;
}
