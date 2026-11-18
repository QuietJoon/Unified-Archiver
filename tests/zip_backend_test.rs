//! ZIP backend extraction behaviour, driven through the public `v2` API.
//!
//! Directory metadata (R0003-0009): `preserve_permissions` and
//! `preserve_times` restore an explicit directory entry's archived mode and
//! modification time, the same way the 7z backend does. The archives are
//! built so a directory entry precedes its children, which is the order that
//! shows whether the stamp survives the children being installed.
#![cfg(all(feature = "zip-read", feature = "v2-api"))]

#[cfg(unix)]
mod directory_metadata {
    use std::io::Write as _;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use unified_archive::ExtractionOptions;
    use unified_archive::v2::ReadArchive;

    /// `tree/` carries a 0x5455 extended timestamp, which wins over its DOS
    /// time — the resolution listing and file extraction already use.
    const TREE_MODE: u32 = 0o750;
    const TREE_MTIME_SECS: u64 = 1_000_000_000; // 2001-09-09T01:46:40Z
    /// `tree/locked/` has a DOS timestamp only, and a mode that forbids
    /// creating anything inside it.
    const LOCKED_MODE: u32 = 0o555;
    const LOCKED_MTIME_SECS: u64 = 1_262_401_446; // 2010-01-02T03:04:06Z

    fn tree_mtime() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(TREE_MTIME_SECS)
    }

    fn locked_mtime() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(LOCKED_MTIME_SECS)
    }

    /// Every directory entry is written before the entries inside it, so
    /// installing a child happens after the directory itself was created.
    fn build_tree_zip(path: &Path) {
        use zip::write::{FullFileOptions, SimpleFileOptions};

        let file = std::fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);

        let mut extended = Vec::with_capacity(5);
        extended.push(0b0000_0001); // modification time only
        extended.extend_from_slice(&(TREE_MTIME_SECS as i32).to_le_bytes());
        let mut tree = FullFileOptions::default()
            .unix_permissions(TREE_MODE)
            .last_modified_time(zip::DateTime::from_date_and_time(2015, 6, 7, 8, 9, 10).unwrap());
        tree.add_extra_data(0x5455, extended.into_boxed_slice(), false)
            .unwrap();
        writer.add_directory("tree/", tree).unwrap();

        writer
            .add_directory(
                "tree/locked/",
                SimpleFileOptions::default()
                    .unix_permissions(LOCKED_MODE)
                    .last_modified_time(
                        zip::DateTime::from_date_and_time(2010, 1, 2, 3, 4, 6).unwrap(),
                    ),
            )
            .unwrap();

        let file_options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored)
            .unix_permissions(0o644);
        writer
            .start_file("tree/locked/child.txt", file_options)
            .unwrap();
        writer.write_all(b"child").unwrap();
        writer.start_file("tree/sibling.txt", file_options).unwrap();
        writer.write_all(b"sibling").unwrap();
        writer.finish().unwrap();
    }

    /// Restores owner write access below `root` when the test ends, pass or
    /// fail, so the temporary directory can be removed even though the
    /// extraction left a read-only directory in it.
    struct WritableOnDrop(PathBuf);

    impl Drop for WritableOnDrop {
        fn drop(&mut self) {
            fn walk(dir: &Path) {
                let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        if entry.file_type().is_ok_and(|t| t.is_dir()) {
                            walk(&entry.path());
                        }
                    }
                }
            }
            walk(&self.0);
        }
    }

    fn mode_of(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o7777
    }

    fn mtime_of(path: &Path) -> SystemTime {
        std::fs::metadata(path).unwrap().modified().unwrap()
    }

    /// Extract the tree with the two flags and return the destination.
    fn extract(root: &Path, label: &str, permissions: bool, times: bool) -> PathBuf {
        let archive_path = root.join("tree.zip");
        if !archive_path.exists() {
            build_tree_zip(&archive_path);
        }
        let dest = root.join(label);
        let archive = ReadArchive::open(&archive_path).unwrap();
        archive
            .extract_all(
                ExtractionOptions::new(&dest)
                    .with_preserve_permissions(permissions)
                    .with_preserve_times(times),
            )
            .unwrap();
        dest
    }

    /// The mode a directory this process creates gets from its umask —
    /// what an extracted directory keeps when permissions are not restored.
    fn default_dir_mode(root: &Path) -> u32 {
        let probe = root.join("default-mode-probe");
        std::fs::create_dir(&probe).unwrap();
        let mode = mode_of(&probe);
        std::fs::remove_dir(&probe).unwrap();
        assert_ne!(
            mode, TREE_MODE,
            "the fixture's mode must differ from the default"
        );
        assert_ne!(
            mode, LOCKED_MODE,
            "the fixture's mode must differ from the default"
        );
        mode
    }

    #[test]
    fn directory_entries_receive_their_archived_mode_and_time() {
        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let dest = extract(temp.path(), "both", true, true);

        let tree = dest.join("tree");
        let locked = tree.join("locked");
        assert_eq!(mode_of(&tree), TREE_MODE);
        assert_eq!(mode_of(&locked), LOCKED_MODE);
        assert_eq!(
            mtime_of(&tree),
            tree_mtime(),
            "the extended timestamp is restored on the directory"
        );
        assert_eq!(
            mtime_of(&locked),
            locked_mtime(),
            "the DOS timestamp is restored on the directory"
        );
    }

    #[test]
    fn a_read_only_archived_directory_still_receives_its_children() {
        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let dest = extract(temp.path(), "both", true, true);

        let locked = dest.join("tree").join("locked");
        assert_eq!(mode_of(&locked), LOCKED_MODE);
        assert_eq!(std::fs::read(locked.join("child.txt")).unwrap(), b"child");
    }

    #[test]
    fn a_parent_keeps_its_archived_time_after_its_children_are_installed() {
        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let dest = extract(temp.path(), "both", true, true);

        // `tree/` precedes `tree/locked/child.txt` and `tree/sibling.txt`
        // in the archive; both installs change `tree/` on disk.
        let tree = dest.join("tree");
        assert_eq!(std::fs::read(tree.join("sibling.txt")).unwrap(), b"sibling");
        assert_eq!(mtime_of(&tree), tree_mtime());
        assert_eq!(mtime_of(&tree.join("locked")), locked_mtime());
    }

    /// A directory record whose mode has no permission bits is not applied:
    /// the extracted directory keeps the mode it was created with, as on the
    /// 7z backend, instead of becoming an unusable 0o000 directory.
    #[test]
    fn a_directory_record_without_permission_bits_keeps_the_default_mode() {
        use zip::write::SimpleFileOptions;

        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let archive_path = temp.path().join("zero-mode.zip");
        {
            let file = std::fs::File::create(&archive_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .add_directory("plain/", SimpleFileOptions::default().unix_permissions(0))
                .unwrap();
            writer
                .start_file(
                    "plain/inside.txt",
                    SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored)
                        .unix_permissions(0o644),
                )
                .unwrap();
            writer.write_all(b"inside").unwrap();
            writer.finish().unwrap();
        }
        let default_mode = default_dir_mode(temp.path());

        let dest = temp.path().join("out");
        ReadArchive::open(&archive_path)
            .unwrap()
            .extract_all(
                ExtractionOptions::new(&dest)
                    .with_preserve_permissions(true)
                    .with_preserve_times(true),
            )
            .unwrap();

        let plain = dest.join("plain");
        assert_eq!(mode_of(&plain), default_mode);
        assert_eq!(std::fs::read(plain.join("inside.txt")).unwrap(), b"inside");
    }

    /// `outer/` is archived with a mode that grants no search permission, and
    /// it precedes `outer/inner/`, which has metadata of its own. Reaching
    /// `outer/inner/` to stamp it needs search permission on `outer/`, so
    /// the deeper directory has to be stamped before its parent's mode is
    /// applied.
    #[test]
    fn a_subdirectory_is_stamped_before_its_parent_mode_is_applied() {
        use zip::write::SimpleFileOptions;

        const OUTER_MODE: u32 = 0o600;
        const INNER_MODE: u32 = 0o700;
        const INNER_MTIME_SECS: u64 = 1_296_705_906; // 2011-02-03T04:05:06Z

        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let archive_path = temp.path().join("nested.zip");
        {
            let file = std::fs::File::create(&archive_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .add_directory(
                    "outer/",
                    SimpleFileOptions::default().unix_permissions(OUTER_MODE),
                )
                .unwrap();
            writer
                .add_directory(
                    "outer/inner/",
                    SimpleFileOptions::default()
                        .unix_permissions(INNER_MODE)
                        .last_modified_time(
                            zip::DateTime::from_date_and_time(2011, 2, 3, 4, 5, 6).unwrap(),
                        ),
                )
                .unwrap();
            writer
                .start_file(
                    "outer/inner/leaf.txt",
                    SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Stored)
                        .unix_permissions(0o644),
                )
                .unwrap();
            writer.write_all(b"leaf").unwrap();
            writer.finish().unwrap();
        }

        let dest = temp.path().join("out");
        ReadArchive::open(&archive_path)
            .unwrap()
            .extract_all(
                ExtractionOptions::new(&dest)
                    .with_preserve_permissions(true)
                    .with_preserve_times(true),
            )
            .unwrap();

        let outer = dest.join("outer");
        assert_eq!(mode_of(&outer), OUTER_MODE);
        // Search permission back, to look inside; this changes `outer/`
        // only, not what extraction left on `outer/inner/`.
        std::fs::set_permissions(&outer, std::fs::Permissions::from_mode(0o700)).unwrap();
        let inner = outer.join("inner");
        assert_eq!(mode_of(&inner), INNER_MODE);
        assert_eq!(
            mtime_of(&inner),
            UNIX_EPOCH + Duration::from_secs(INNER_MTIME_SECS)
        );
        assert_eq!(std::fs::read(inner.join("leaf.txt")).unwrap(), b"leaf");
    }

    #[test]
    fn directory_metadata_follows_each_preserve_flag() {
        let temp = tempfile::tempdir().unwrap();
        let _cleanup = WritableOnDrop(temp.path().to_path_buf());
        let default_mode = default_dir_mode(temp.path());

        // Permissions only: the mode is applied, the time is not.
        let dest = extract(temp.path(), "permissions-only", true, false);
        let (tree, locked) = (dest.join("tree"), dest.join("tree").join("locked"));
        assert_eq!(mode_of(&tree), TREE_MODE);
        assert_eq!(mode_of(&locked), LOCKED_MODE);
        assert_ne!(mtime_of(&tree), tree_mtime());
        assert_ne!(mtime_of(&locked), locked_mtime());

        // Times only: the time is applied, the mode is the process default.
        let dest = extract(temp.path(), "times-only", false, true);
        let (tree, locked) = (dest.join("tree"), dest.join("tree").join("locked"));
        assert_eq!(mode_of(&tree), default_mode);
        assert_eq!(mode_of(&locked), default_mode);
        assert_eq!(mtime_of(&tree), tree_mtime());
        assert_eq!(mtime_of(&locked), locked_mtime());

        // Neither flag: the directories are left as extraction created them.
        let dest = extract(temp.path(), "neither", false, false);
        let (tree, locked) = (dest.join("tree"), dest.join("tree").join("locked"));
        assert_eq!(mode_of(&tree), default_mode);
        assert_eq!(mode_of(&locked), default_mode);
        assert_ne!(mtime_of(&tree), tree_mtime());
        assert_ne!(mtime_of(&locked), locked_mtime());
    }
}
