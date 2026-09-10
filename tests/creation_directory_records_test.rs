//! Directory records during archive creation (review 0002, findings
//! R0002-0017, R0002-0018 and R0002-0019).
//!
//! The namespace tracker reserves every ancestor of a file as a directory, so
//! that a later file at an ancestor path is rejected. That reservation set was
//! also being read as "a directory header was written here", and the two are
//! different facts: a directory can be reserved because a file lives under it
//! without any directory entry existing in the archive.
#![cfg(all(feature = "create", feature = "zip-write"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ArchiveFormat, CompressionOptions, EntryType};

fn zip_options() -> CompressionOptions {
    CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable")
}

/// Entry paths in listing order, directories marked with a trailing slash by
/// the backend already.
fn listing(path: &std::path::Path) -> Vec<String> {
    Archive::open(path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect()
}

fn directories(path: &std::path::Path) -> Vec<String> {
    Archive::open(path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .filter(|e| e.entry_type() == EntryType::Directory)
        .map(|e| e.path().to_string())
        .collect()
}

/// R0002-0017: asking for a directory after adding a file under it must
/// actually write the directory.
///
/// `add_file_from_data("a/b.txt")` reserves `a` as a directory so a later file
/// at `a` is refused. The emission guard read that same set, concluded `a/` had
/// been written, and returned `Ok(())` without writing anything — the caller
/// asked for a record and was told it got one. The reverse order produced both
/// entries, so the archive's contents depended on call order alone.
#[test]
fn a_directory_added_after_a_file_under_it_is_still_written() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("after.zip");

    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive
        .add_file_from_data("a/b.txt", b"x")
        .expect("add the file first");
    archive
        .add_directory("a")
        .expect("the directory add must be accepted");
    archive.finish().expect("finish");

    assert_eq!(
        directories(&path),
        vec!["a/"],
        "the requested directory record is missing: {:?}",
        listing(&path)
    );
}

/// The order that already worked must keep working, and must not now produce
/// two records.
#[test]
fn a_directory_added_before_a_file_under_it_is_written_once() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("before.zip");

    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive.add_directory("a").expect("add the directory first");
    archive.add_file_from_data("a/b.txt", b"x").expect("add");
    archive.finish().expect("finish");

    assert_eq!(directories(&path), vec!["a/"]);
}

/// The deduplication the emission guard exists for (R0081-0038) must survive:
/// two identical `add_directory` calls write one record.
///
/// This is the assertion that stops R0002-0017 from being "fixed" by deleting
/// the guard, which would trade a missing record for a duplicate one.
#[test]
fn the_same_directory_added_twice_is_written_once() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("twice.zip");

    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive.add_directory("d").expect("first");
    archive.add_directory("d").expect("second is coalesced");
    archive.finish().expect("finish");

    assert_eq!(directories(&path), vec!["d/"]);
}

/// R0002-0018: an explicit directory add followed by a recursive add of a tree
/// containing it must not write the directory twice.
///
/// The recursive planner emits directory headers itself and did not consult
/// the emission guard at all, so this sequence produced two records for the
/// same path — or hit the backend's own duplicate-name refusal, turning a
/// reasonable call sequence into an error.
#[test]
fn an_explicit_directory_then_a_recursive_add_writes_it_once() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(source.join("sub")).expect("create source tree");
    std::fs::write(source.join("sub/f.txt"), b"y").expect("write source file");

    let path = temp.path().join("mixed.zip");
    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive.add_directory("tree").expect("explicit add");
    archive
        .add_directory_recursive(&source)
        .expect("recursive add over the same directory");
    archive.finish().expect("finish");

    let dirs = directories(&path);
    assert_eq!(
        dirs,
        vec!["tree/", "tree/sub/"],
        "expected each directory once, got {dirs:?}"
    );
    assert!(listing(&path).iter().any(|p| p == "tree/sub/f.txt"));
}

/// The same tree added recursively twice: idempotent for directories, and the
/// duplicate *file* is still refused.
///
/// The two halves matter together. Suppressing repeated directory headers must
/// not become suppressing repeated entries in general — a duplicate file is a
/// real namespace conflict and has to stay an error.
#[test]
fn a_recursive_add_repeated_coalesces_directories_but_not_files() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(source.join("inner")).expect("create source tree");

    let path = temp.path().join("repeat.zip");
    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive.add_directory_recursive(&source).expect("first");
    archive
        .add_directory_recursive(&source)
        .expect("a directory-only tree is idempotent");
    archive.finish().expect("finish");
    assert_eq!(directories(&path), vec!["tree/", "tree/inner/"]);

    // Now with a file in it: the second add must be refused.
    std::fs::write(source.join("inner/f.txt"), b"z").expect("write source file");
    let path2 = temp.path().join("repeat-file.zip");
    let mut archive = Archive::create(&path2, zip_options()).expect("create");
    archive.add_directory_recursive(&source).expect("first");
    let err = archive
        .add_directory_recursive(&source)
        .expect_err("re-adding a tree that contains a file must be refused");
    assert!(
        format!("{err}").contains("duplicate"),
        "expected a duplicate-path refusal, got: {err}"
    );
}

/// R0002-0019: a recursive add that fails *after* emitting entries makes the
/// handle terminal.
///
/// The namespace transaction releases the reservations, which is right for a
/// planning failure — nothing was written, so a corrected retry must not be
/// blocked. But a `verify_unchanged` mismatch is raised by the manifest, not
/// the backend, so the writer did not self-poison, and the facade then forgot
/// paths that were already in the stream. A later add could then claim a name
/// the archive already contained — the duplicate the namespace gate exists to
/// prevent.
///
/// The progress callback is the deterministic hook, the same one
/// `creation::tests::test_recursive_add_reports_source_removed_mid_write` uses:
/// it fires per emitted entry, so deleting `z.txt` from it lands strictly
/// between the walk that recorded it and the write of that entry. A
/// timing-based version of this test was tried first and always lost the race,
/// passing without ever reaching the poison.
#[test]
fn a_recursive_add_that_fails_mid_write_poisons_the_handle() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(&source).expect("create source tree");
    std::fs::write(source.join("a.txt"), b"alpha").expect("write");
    std::fs::write(source.join("z.txt"), b"zulu").expect("write");

    let doomed = source.join("z.txt");
    let mut options = zip_options();
    options = options.with_boxed_progress(Some(Box::new(
        move |_processed: u64, _total: Option<u64>| -> std::ops::ControlFlow<()> {
            let _ = std::fs::remove_file(&doomed);
            std::ops::ControlFlow::Continue(())
        },
    )));

    let path = temp.path().join("partial.zip");
    let mut archive = Archive::create(&path, options).expect("create");
    let err = archive
        .add_directory_recursive(&source)
        .expect_err("a source removed mid-write must be reported");
    assert!(
        format!("{err}").contains("disappeared"),
        "expected the mid-write disappearance, got: {err}"
    );

    // `a.txt` was emitted before `z.txt` failed, so the handle is terminal.
    // Without the poison the facade had released `a.txt`'s reservation and
    // would accept it again, writing a second `a.txt` into the same archive.
    let err = archive
        .add_file_from_data("a.txt", b"conflict")
        .expect_err("a handle whose recursive add died mid-write must refuse further adds");
    assert!(
        format!("{err}").contains("poisoned"),
        "expected the poison refusal, got: {err}"
    );
}

/// The complementary half: a *planning* failure stays retryable.
///
/// Without this, "make recursive failures terminal" could be implemented as
/// poisoning on every failure, which would turn a correctable mistake — adding
/// a tree whose paths conflict with earlier entries — into a destroyed handle.
#[test]
fn a_planning_failure_leaves_the_handle_usable() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(&source).expect("create source tree");
    std::fs::write(source.join("f.txt"), b"y").expect("write source file");

    let path = temp.path().join("planfail.zip");
    let mut archive = Archive::create(&path, zip_options()).expect("create");

    // Claim `tree` as a FILE, so the recursive walk's directory reservation
    // conflicts during planning — before anything is written.
    archive
        .add_file_from_data("tree", b"i am a file")
        .expect("add the conflicting file");
    let err = archive
        .add_directory_recursive(&source)
        .expect_err("the namespace conflict must be rejected");
    assert!(
        !format!("{err}").contains("poisoned"),
        "a planning failure must not poison: {err}"
    );

    // The handle still works.
    archive
        .add_file_from_data("other.txt", b"z")
        .expect("a planning failure must leave the handle usable");
    archive.finish().expect("finish");
    assert!(listing(&path).iter().any(|p| p == "other.txt"));
}
