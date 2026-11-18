//! Staging-file ownership and exposure during a modification commit
//! (review 0002, findings R0002-0005 and R0002-0006).
//!
//! A modification is a rewrite: the whole archive is rebuilt into a staging
//! file beside the original, which is then renamed over it. Two properties of
//! that staging file were wrong.
//!
//! **R0002-0006 — it was born world-readable.** Both writer constructors open
//! with `create_new(true)` and no mode, so on Unix the file lands at the
//! process umask, typically 0644. The original archive's permissions are
//! copied on only after every byte is written. Rewriting a 0600 archive in a
//! traversable directory therefore published its entire contents through a
//! 0644 sibling for as long as the rewrite took — which scales with the
//! archive. Setting the mode at creation is what closes it; a chmod after the
//! open would leave exactly the window that is the problem.
//!
//! **R0002-0005 — a failed commit deleted the path regardless of who owned
//! it.** Cleanup ran on any error, including the error that says the pathname
//! was already occupied. `create_new` refusing to create a file is precisely
//! the case where the file is *not* ours.
//!
//! **The backup copy** (`ModificationOptions::with_backup`) is created
//! owner-only, like the staging file, and given the original archive's mode
//! before any byte is copied into it, so it ends with exactly the original's
//! permissions.
#![cfg(all(feature = "modify", feature = "zip-write"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ArchiveFormat, CompressionOptions};

fn zip_options() -> CompressionOptions {
    CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable")
}

/// A private create must refuse an occupied pathname *without* disturbing what
/// is there — the precondition the ownership rule depends on.
///
/// If exclusive creation ever stopped being exclusive, the cleanup rule would
/// be reasoning about a file it had in fact truncated.
#[test]
fn private_create_refuses_an_occupied_path_and_leaves_it_untouched() {
    let temp = tempfile::tempdir().expect("tempdir");
    let occupied = temp.path().join("taken.zip");
    std::fs::write(&occupied, b"someone else's bytes").expect("plant a file");

    let refused = Archive::create(&occupied, zip_options());
    let err = match refused {
        Ok(_) => panic!("an occupied path must be refused, not truncated"),
        Err(e) => e,
    };
    assert!(
        format!("{err}").contains("exists") || format!("{err:?}").contains("AlreadyExists"),
        "expected an already-exists refusal, got: {err}"
    );

    assert_eq!(
        std::fs::read(&occupied).expect("the planted file must survive"),
        b"someone else's bytes",
        "exclusive creation must not have touched the existing file"
    );
}

/// R0002-0005: a modification that fails must not delete a file it did not
/// create — and a modification that succeeds must not leave its own staging
/// file behind.
///
/// The staging pathname carries pid, nanoseconds and a counter, so it cannot
/// be occupied deterministically from a test; what is asserted here is the
/// observable end state, that a commit leaves no `.tmp.` sibling and does not
/// disturb unrelated neighbours.
#[test]
fn a_commit_cleans_up_after_itself_and_touches_nothing_else() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive_path = temp.path().join("archive.zip");

    let mut archive = Archive::create(&archive_path, zip_options()).expect("create");
    archive
        .add_file_from_data("keep.txt", b"keep")
        .expect("add");
    archive.finish().expect("finish");

    // A neighbour that looks exactly like an abandoned staging file from
    // another process. Nothing in this commit may remove it.
    let bystander = temp.path().join("archive.zip.tmp.999999.1.0");
    std::fs::write(&bystander, b"not ours").expect("plant bystander");

    let mut archive = Archive::modify(&archive_path).expect("open for modify");
    archive
        .add_entry("added.txt", b"added")
        .expect("stage an addition");
    archive.commit_changes().expect("commit");

    assert_eq!(
        std::fs::read(&bystander).expect("the bystander must survive a successful commit"),
        b"not ours"
    );

    let leftovers: Vec<_> = std::fs::read_dir(temp.path())
        .expect("read dir")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".tmp.") && n != "archive.zip.tmp.999999.1.0")
        .collect();
    assert!(
        leftovers.is_empty(),
        "the commit left its own staging file behind: {leftovers:?}"
    );

    let listed: Vec<String> = Archive::open(&archive_path)
        .expect("reopen")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert!(listed.iter().any(|p| p == "added.txt"), "got {listed:?}");
    assert!(listed.iter().any(|p| p == "keep.txt"), "got {listed:?}");
}

/// R0002-0006: the staging file must be private **while the rewrite runs**,
/// not merely by the time it lands.
///
/// The final archive's mode was already restored before this fix (R0079-0021),
/// so asserting on it proves nothing — a first version of this test did exactly
/// that and passed with the fix reverted. What matters is the interval: a
/// umask-born staging file exposes the whole archive through a 0644 sibling for
/// as long as the rewrite takes, which scales with the archive.
///
/// A progress callback fires during that interval, which is the only moment the
/// staging file is observable from outside. It stats every `.tmp.` sibling it
/// finds and records the widest mode seen.
#[cfg(unix)]
#[test]
fn the_staging_file_is_private_while_the_rewrite_runs() {
    use std::os::unix::fs::PermissionsExt as _;
    use std::sync::{Arc, Mutex};
    use unified_archive::ModificationOptions;

    struct StagingWatcher {
        dir: std::path::PathBuf,
        seen: Arc<Mutex<Vec<u32>>>,
    }
    impl unified_archive::ProgressCallback for StagingWatcher {
        fn on_progress(&mut self, _done: u64, _total: Option<u64>) -> std::ops::ControlFlow<()> {
            if let Ok(entries) = std::fs::read_dir(&self.dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.contains(".tmp.")
                        && let Ok(meta) = entry.metadata()
                    {
                        self.seen
                            .lock()
                            .unwrap()
                            .push(meta.permissions().mode() & 0o777);
                    }
                }
            }
            std::ops::ControlFlow::Continue(())
        }
    }

    let temp = tempfile::tempdir().expect("tempdir");
    let archive_path = temp.path().join("private.zip");

    let mut archive = Archive::create(&archive_path, zip_options()).expect("create");
    // Several sizeable entries so the rewrite reports progress more than once.
    for i in 0..8 {
        archive
            .add_file_from_data(&format!("secret{i}.txt"), &vec![b'S'; 64 * 1024])
            .expect("add");
    }
    archive.finish().expect("finish");
    std::fs::set_permissions(&archive_path, std::fs::Permissions::from_mode(0o600))
        .expect("make it private");

    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut compression = zip_options();
    compression = compression.with_boxed_progress(Some(Box::new(StagingWatcher {
        dir: temp.path().to_path_buf(),
        seen: Arc::clone(&seen),
    })));
    let mut options = ModificationOptions::new();
    options = options.with_compression(Some(compression));

    let mut archive =
        Archive::modify_with_options(&archive_path, options).expect("open for modify");
    archive
        .add_entry("another.txt", &vec![b'A'; 64 * 1024])
        .expect("stage an addition");
    archive.commit_changes().expect("commit");

    let modes = seen.lock().unwrap().clone();
    assert!(
        !modes.is_empty(),
        "the callback never saw a staging file, so this test proves nothing —          the rewrite must report progress while the staging file exists"
    );
    for mode in &modes {
        assert_eq!(
            *mode, 0o600,
            "the staging file was world-readable at {mode:o} during the rewrite,              exposing the contents of a 0600 archive through a sibling"
        );
    }

    // And it still lands with the original's mode.
    let final_mode = std::fs::metadata(&archive_path)
        .expect("stat")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(
        final_mode, 0o600,
        "final archive came back as {final_mode:o}"
    );
}

/// The complementary half: an ordinary archive the user asked for must still
/// be created at the process umask, not forced to 0600.
///
/// Without this, "make staging files private" could be satisfied by making
/// *every* created archive owner-only — a silent, surprising behaviour change
/// for every caller of `create`.
#[cfg(unix)]
#[test]
fn an_ordinary_create_still_honours_the_umask() {
    use std::os::unix::fs::PermissionsExt as _;

    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("ordinary.zip");
    let mut archive = Archive::create(&path, zip_options()).expect("create");
    archive.add_file_from_data("a.txt", b"a").expect("add");
    archive.finish().expect("finish");

    let mode = std::fs::metadata(&path).expect("stat").permissions().mode() & 0o777;
    assert_ne!(
        mode, 0o600,
        "an ordinary create was forced to owner-only; only the modification \
         staging file should be private"
    );
    assert!(
        mode & 0o400 != 0,
        "the owner must at least be able to read what they created (mode {mode:o})"
    );
}

/// The backup copy ends with the original archive's permissions: owner-only
/// for an owner-only archive, and the original's wider mode where it has one.
#[cfg(unix)]
#[test]
fn the_backup_copy_ends_with_the_original_archive_mode() {
    use std::os::unix::fs::PermissionsExt as _;
    use unified_archive::ModificationOptions;

    for original_mode in [0o600u32, 0o640, 0o644] {
        let temp = tempfile::tempdir().expect("tempdir");
        let archive_path = temp.path().join("archive.zip");
        let mut archive = Archive::create(&archive_path, zip_options()).expect("create");
        archive
            .add_file_from_data("keep.txt", b"keep")
            .expect("add");
        archive.finish().expect("finish");
        std::fs::set_permissions(
            &archive_path,
            std::fs::Permissions::from_mode(original_mode),
        )
        .expect("set the original's mode");
        let original_bytes = std::fs::read(&archive_path).expect("read the original");

        let mut archive = Archive::modify_with_options(
            &archive_path,
            ModificationOptions::new().with_backup(".bak"),
        )
        .expect("open for modify");
        archive
            .add_entry("added.txt", b"added")
            .expect("stage an addition");
        archive.commit_changes().expect("commit");

        let backup = temp.path().join("archive.zip.bak");
        let mode = std::fs::metadata(&backup)
            .expect("the backup must exist")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            format!("{mode:o}"),
            format!("{original_mode:o}"),
            "the backup must end with the original archive's mode"
        );
        assert_eq!(
            std::fs::read(&backup).expect("read the backup"),
            original_bytes,
            "the backup must hold the original archive's bytes"
        );
    }
}
