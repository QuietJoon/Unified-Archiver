//! Archive creation operations
//!
//! This module provides methods for creating new archives and adding files to them.

mod manifest;

use crate::archive::{ArchiveBackend, ArchiveMode, ArchiveState, WriteArchiveBackend};
use crate::error::{ArchiveError, Result};
#[cfg(feature = "libarchive")]
use crate::ffi::libarchive_wrapper::LibarchiveArchive;
#[cfg(feature = "zip-write")]
use crate::ffi::zip_writer::ZipWriter;
use crate::format::ArchiveFormat;
use manifest::{ManifestKind, SourceManifest};
use once_cell::sync::OnceCell;
use std::path::Path;

/// Borrow the backend as a write-capable variant, or surface
/// `read_only_backend` if the handle is not in Write mode.
///
/// Centralizing the read-only error arm removes four copies of the same
/// `Unrar | SevenZ | ZipReader` boilerplate that used to appear on
/// every write operation.
pub(crate) enum WriteBackend<'a> {
    #[cfg(feature = "zip-write")]
    Zip(&'a mut ZipWriter),
    #[cfg(feature = "libarchive")]
    Libarchive(&'a mut LibarchiveArchive),
}

impl ArchiveState {
    /// Borrow the backend as a [`WriteBackend`] only when the archive is
    /// actually open in `ArchiveMode::Write`. Read- and modify-mode
    /// handles surface `ReadOnlyBackend` up-front instead of falling
    /// through to `Libarchive`'s `WriteBackend::Libarchive` arm and then
    /// erroring late at `archive_entry_set_*` (R0070-0002).
    pub(crate) fn as_write(&mut self, op: &'static str) -> Result<WriteBackend<'_>> {
        if self.mode != ArchiveMode::Write {
            return Err(ArchiveError::read_only_backend(op));
        }
        match &mut self.backend {
            #[cfg(feature = "zip-write")]
            ArchiveBackend::Write(WriteArchiveBackend::ZipWriter(w)) => Ok(WriteBackend::Zip(w)),
            #[cfg(feature = "libarchive")]
            ArchiveBackend::Write(WriteArchiveBackend::Libarchive(b)) => {
                Ok(WriteBackend::Libarchive(b))
            }
            // In a build whose only writer is libarchive the arm above is
            // total, so this one is unreachable — but it is not removable:
            // any profile carrying a read backend (or `zip-write`) needs it.
            #[cfg_attr(
                not(any(
                    feature = "zip-write",
                    feature = "zip-read",
                    feature = "sevenzip",
                    feature = "rar-support"
                )),
                allow(unreachable_patterns)
            )]
            _ => Err(ArchiveError::read_only_backend(op)),
        }
    }

    /// Non-borrowing variant of the [`Self::as_write`] mode gate.
    /// Lets write-side facade methods
    /// reject read- or modify-mode handles **before** they perform
    /// archive-internal-path validation or filesystem I/O on the
    /// caller's source path. The error variant matches what
    /// [`Self::as_write`] would surface so downstream callers cannot
    /// observe a difference.
    pub(crate) fn require_write_mode(&self, op: &'static str) -> Result<()> {
        if self.mode != ArchiveMode::Write {
            return Err(ArchiveError::read_only_backend(op));
        }
        // R0075-0005: an earlier failure on this handle (e.g. a
        // failed Drop finalize, or a backend-side write that the
        // facade marked poisoned) leaves the writer in undefined
        // state. Refuse further `add_*` calls so callers can't keep
        // appending entries to a broken stream.
        if self.write_poisoned {
            return Err(ArchiveError::operation_blocked(
                op,
                "Archive write handle is poisoned by an earlier failure; recreate the archive",
            ));
        }
        Ok(())
    }
}

/// Validate that `path` exists on the filesystem and is a regular file.
///
/// Rejects symlinks via `symlink_metadata` first so the
/// creation-side policy matches the rest of the archive create paths
/// (R0070-0022). The previous `metadata()` call followed symlinks
/// and silently archived the target's bytes under the link's name.
///
/// `op` labels the originating operation so error messages reference the
/// caller's intent (e.g. `"add_file"`, `"add_directory_recursive"`).
pub(crate) fn validate_file_path(path: &Path, op: &'static str) -> Result<()> {
    let symlink_meta =
        std::fs::symlink_metadata(path).map_err(|e| ArchiveError::io(op, path.to_path_buf(), e))?;
    if symlink_meta.file_type().is_symlink() {
        return Err(ArchiveError::operation_blocked(
            op,
            format!(
                "Refusing to archive symlink '{}': symlinks are not supported for archive creation",
                path.display()
            ),
        ));
    }
    if !symlink_meta.is_file() {
        return Err(ArchiveError::invalid_path(
            path.to_string_lossy().as_ref(),
            format!("{op}: path is not a regular file"),
        ));
    }
    Ok(())
}

/// Validate that `path` exists on the filesystem and is a directory.
///
/// Rejects symlinked roots via `symlink_metadata` (R0070-0022 /
/// R0070-0048): the *root* itself can't be a symlink. The subsequent
/// recursive walk is configured with `follow_links(false)`, so it does
/// **not** descend into symlinked subdirectories either — directory
/// symlinks encountered during traversal are not followed.
pub(crate) fn validate_directory_path(path: &Path, op: &'static str) -> Result<()> {
    let symlink_meta =
        std::fs::symlink_metadata(path).map_err(|e| ArchiveError::io(op, path.to_path_buf(), e))?;
    if symlink_meta.file_type().is_symlink() {
        return Err(ArchiveError::invalid_path(
            path.to_string_lossy().as_ref(),
            format!("{op}: root must be a real directory (not a symlink to a directory)"),
        ));
    }
    if !symlink_meta.is_dir() {
        return Err(ArchiveError::invalid_path(
            path.to_string_lossy().as_ref(),
            format!("{op}: path is not a directory"),
        ));
    }
    Ok(())
}

impl ArchiveState {
    pub(crate) fn create(
        path: impl AsRef<Path>,
        options: crate::options::CompressionOptions,
    ) -> Result<Self> {
        Self::create_with_privacy(path, options, false)
    }

    /// Create an archive readable only by its owner (R0002-0006).
    ///
    /// The modification staging file, and nothing else. It holds a full copy
    /// of the source archive's contents for the length of the rewrite, beside
    /// the original, so it must not be born more permissive than the archive
    /// it is replacing. The original's real mode is applied before the
    /// install; this is about the interval before that happens.
    #[cfg(feature = "modify")]
    pub(crate) fn create_private(
        path: impl AsRef<Path>,
        options: crate::options::CompressionOptions,
    ) -> Result<Self> {
        Self::create_with_privacy(path, options, true)
    }

    fn create_with_privacy(
        path: impl AsRef<Path>,
        mut options: crate::options::CompressionOptions,
        private: bool,
    ) -> Result<Self> {
        // Route through the same gate
        // [`CompressionOptions::validate_for_format`] exposes so
        // password / split_size / can-create rejections are reported
        // by both preflight and the create call itself.
        options.validate_for_format()?;

        let path_buf = path.as_ref().to_path_buf();
        let format = options.format;

        // Pre-existence is detected by the writer constructors via
        // `OpenOptions::create_new(true)` (O_CREAT|O_EXCL on Unix,
        // CREATE_NEW on Windows), which surfaces `AlreadyExists`
        // atomically — no facade-level `exists()` race window.
        let backend = match format {
            // R0002-0016: without this arm, ZIP fell through to the
            // libarchive catch-all below. libarchive can write a ZIP, so the
            // call SUCCEEDED — silently producing an archive through a
            // different writer, losing the native ZIP side-car (archive
            // comment, per-entry compression method) that the modify path
            // later cross-checks against. A quiet substitution of backends is
            // worse than a refusal, so refuse by name.
            #[cfg(not(feature = "zip-write"))]
            ArchiveFormat::Zip => {
                return Err(ArchiveError::unsupported(
                    "create",
                    format,
                    Some(
                        "creating ZIP needs the `zip-write` Cargo feature, \
                         which is disabled in this build"
                            .to_string(),
                    ),
                ));
            }
            #[cfg(feature = "zip-write")]
            ArchiveFormat::Zip => {
                // Use native Rust zip crate for ZIP creation
                let writer = if private {
                    ZipWriter::create_private(&path_buf, &mut options)?
                } else {
                    ZipWriter::create(&path_buf, &mut options)?
                };
                ArchiveBackend::Write(WriteArchiveBackend::ZipWriter(Box::new(writer)))
            }
            #[cfg(feature = "libarchive")]
            _ => {
                // Use libarchive for other formats
                let libarchive = if private {
                    LibarchiveArchive::create_private(&path_buf, format, &mut options)?
                } else {
                    LibarchiveArchive::create(&path_buf, format, &mut options)?
                };
                ArchiveBackend::Write(WriteArchiveBackend::Libarchive(Box::new(libarchive)))
            }
            #[cfg(not(feature = "libarchive"))]
            _ => {
                return Err(ArchiveError::unsupported(
                    "create",
                    format,
                    Some(
                        "creating this format needs the libarchive backend, which is disabled \
                         in this build (enable the `libarchive` Cargo feature)"
                            .to_string(),
                    ),
                ));
            }
        };

        Ok(Self {
            backend,
            path: path_buf,
            mode: ArchiveMode::Write,
            format,
            entry_cache: OnceCell::new(),
            #[cfg(feature = "modify")]
            modifications: None,
            #[cfg(feature = "modify")]
            mod_options: None,
            _backing_tempfile: None,
            _lock_file: None,
            write_namespace: Some(crate::write_namespace::NamespaceTracker::default()),
            write_poisoned: false,
            finalized: false,
        })
    }

    pub(crate) fn create_zip(
        path: impl AsRef<Path>,
        opts: crate::options::ZipCompressionOptions,
    ) -> Result<Self> {
        Self::create(path, opts.into())
    }

    pub(crate) fn create_seven_zip(
        path: impl AsRef<Path>,
        opts: crate::options::SevenZCompressionOptions,
    ) -> Result<Self> {
        Self::create(path, opts.into())
    }

    pub(crate) fn create_libarchive(
        path: impl AsRef<Path>,
        opts: crate::options::LibarchiveCompressionOptions,
    ) -> Result<Self> {
        if opts.format == ArchiveFormat::Zip {
            return Err(ArchiveError::operation_blocked(
                crate::error::ops::CREATE,
                "Archive::create_libarchive does not create ZIP archives; use Archive::create_zip or Archive::create",
            ));
        }
        Self::create(path, opts.into())
    }

    pub(crate) fn add_file_from_data(&mut self, path: &str, data: &[u8]) -> Result<()> {
        const OP: &str = crate::error::ops::ADD_FILE_FROM_DATA;
        self.require_write_mode(OP)?;
        crate::security::validate_archive_internal_path(path)?;
        self.staged_add(
            OP,
            |ns| ns.record_file(OP, path),
            |backend| match backend {
                #[cfg(feature = "zip-write")]
                WriteBackend::Zip(w) => w.add_file_from_data(path, data),
                #[cfg(feature = "libarchive")]
                WriteBackend::Libarchive(b) => b.add_file_from_data(path, data),
            },
        )
    }

    pub(crate) fn add_file_from_path(&mut self, path: impl AsRef<Path>) -> Result<()> {
        // R0001-0070: gate the handle's mode before deriving/validating the
        // source filename, so a read- or modify-mode handle reports the mode
        // failure regardless of how the caller spelled the path. The label
        // matches the one `add_file_from_path_as` reports for the same
        // handle, so the delegated arm is indistinguishable.
        self.require_write_mode(crate::error::ops::ADD_FILE_FROM_PATH_AS)?;
        let fs_path = path.as_ref();
        let file_name_os = fs_path.file_name().ok_or_else(|| {
            ArchiveError::invalid_path(fs_path.to_string_lossy().as_ref(), "No filename")
        })?;
        let archive_path = file_name_os.to_str().ok_or_else(|| {
            ArchiveError::invalid_path(
                fs_path.to_string_lossy().as_ref(),
                "Source filename is not valid UTF-8 — pass an explicit name to add_file_from_path_as instead (AD 0064)",
            )
        })?;
        let archive_path = archive_path.to_string();
        self.add_file_from_path_as(fs_path, &archive_path)
    }

    pub(crate) fn add_file_from_path_as(
        &mut self,
        fs_path: impl AsRef<Path>,
        archive_path: &str,
    ) -> Result<()> {
        const OP: &str = crate::error::ops::ADD_FILE_FROM_PATH_AS;
        self.require_write_mode(OP)?;
        crate::security::validate_archive_internal_path(archive_path)?;
        // Reject non-regular files (directories, sockets, FIFOs, …) at the
        // facade boundary so neither writer emits a regular-file header
        // before the type check fails.
        let fs_path_ref = fs_path.as_ref();
        validate_file_path(fs_path_ref, OP)?;
        // R0080-0035: refuse to ingest the writer's own output archive as
        // an input entry. Reading a file the writer is simultaneously
        // growing produces unbounded growth or a corrupt entry. Identity
        // is compared (dev+ino on Unix, canonical path elsewhere) so a
        // differently-spelled path to the same file is still caught.
        if same_file_as_output(&self.path, fs_path_ref) {
            return Err(ArchiveError::operation_blocked(
                OP,
                format!(
                    "Refusing to add the archive's own output file '{}' as an input entry (self-ingestion)",
                    fs_path_ref.display()
                ),
            ));
        }
        self.staged_add(
            OP,
            |ns| ns.record_file(OP, archive_path),
            |backend| match backend {
                #[cfg(feature = "zip-write")]
                WriteBackend::Zip(w) => w.add_file_from_path(fs_path_ref, archive_path),
                #[cfg(feature = "libarchive")]
                WriteBackend::Libarchive(b) => b.add_file_from_path(fs_path_ref, archive_path),
            },
        )
    }

    pub(crate) fn add_directory(&mut self, path: &str) -> Result<()> {
        self.add_directory_with_metadata(path, None, None)
    }

    /// [`Self::add_directory`] carrying an optional mtime and unix mode;
    /// `None` means the writer's defaults.
    pub(crate) fn add_directory_with_metadata(
        &mut self,
        path: &str,
        mtime: Option<std::time::SystemTime>,
        mode: Option<u32>,
    ) -> Result<()> {
        const OP: &str = crate::error::ops::ADD_DIRECTORY;
        self.require_write_mode(OP)?;
        crate::security::validate_archive_internal_path(path)?;
        // R0081-0038: skip re-emitting a directory whose header was already
        // written. The namespace tracker coalesces duplicate directory
        // reservations, but the backend emit is per-call, so without this
        // guard `add_directory("d")` twice would write two `d/` entries.
        //
        // R0002-0017: the guard asks whether a header was *emitted*, not
        // whether the path is reserved. `record_file` reserves every ancestor
        // of a file as a directory, so reading `contains_dir` here made
        // `add_directory("a")` after `add_file_from_data("a/b.txt")` a silent
        // no-op — it returned `Ok(())` and wrote nothing, while the same two
        // calls in the opposite order produced both entries.
        if self
            .write_namespace
            .as_ref()
            .is_some_and(|ns| ns.dir_already_emitted(path))
        {
            return Ok(());
        }
        self.staged_add(
            OP,
            |ns| {
                ns.record_dir(OP, path)?;
                ns.mark_dir_emitted(path);
                Ok(())
            },
            |backend| match backend {
                #[cfg(feature = "zip-write")]
                WriteBackend::Zip(w) => w.add_directory_entry_with_metadata(path, mtime, mode),
                #[cfg(feature = "libarchive")]
                WriteBackend::Libarchive(b) => {
                    b.add_directory_entry_with_metadata(path, mtime, mode)
                }
            },
        )
    }

    pub(crate) fn add_directory_recursive(&mut self, path: impl AsRef<Path>) -> Result<()> {
        const OP: &str = crate::error::ops::ADD_DIRECTORY_RECURSIVE;
        self.require_write_mode(OP)?;
        let dir_path = path.as_ref();
        validate_directory_path(dir_path, OP)?;

        let output_path = self.path.clone();
        // R0002-0019: how far the write phase got, so a mid-write failure can
        // be told from one that wrote nothing.
        let mut emitted = 0usize;
        let result = self.staged_add_planned(
            OP,
            |ns| {
                // R0002-0018: the recursive planner emits directory headers
                // itself, so it has to share the same emission ledger as
                // `add_directory` — otherwise adding a directory explicitly
                // and then recursively adding the tree containing it wrote two
                // headers for it, or hit the backend's own duplicate-name
                // refusal. `mark_dir_emitted` returning false means a header
                // already exists, and the manifest skips writing another.
                let mut manifest =
                    SourceManifest::build(dir_path, &output_path, OP, |entry| match entry.kind {
                        ManifestKind::Dir => ns.record_dir(OP, &entry.archive_path),
                        ManifestKind::File => ns.record_file(OP, &entry.archive_path),
                    })?;
                manifest.suppress_already_emitted_dirs(|path| ns.mark_dir_emitted(path));
                Ok(manifest)
            },
            |backend, manifest| manifest.write_into(backend, OP, &mut emitted),
        );

        // R0002-0019: a write-phase failure here is terminal for the handle.
        //
        // The namespace transaction releases the reservations, which is right
        // for a planning failure — nothing was written, so a corrected retry
        // must not be blocked. But this walk can fail *mid-write*: a
        // `verify_unchanged` mismatch (the source moved under us) is raised by
        // the manifest, not by the backend, so the writer does not
        // self-poison, and entries emitted before it are already in the
        // stream. Releasing their reservations then leaves the facade
        // believing those paths are free, so a later add can claim a name the
        // archive already contains — a duplicate the namespace gate exists to
        // prevent.
        //
        // The rustdoc already told callers to discard a partial recursive add;
        // this makes the handle enforce it instead of trusting them to. A
        // planning failure never reaches here, so it stays retryable.
        if result.is_err() && emitted > 0 {
            self.write_poisoned = true;
        }
        result
    }

    /// Run a create-side add as a namespace transaction: record the
    /// planned reservation(s) through `record` (so a duplicate /
    /// conflict is still rejected *before* any backend write), invoke
    /// the backend `write`, and undo the reservation(s) when either
    /// step fails (R0080-0031 / R0080-0032). A failed backend add
    /// self-poisons the writer; undoing the reservation means a
    /// same-path retry surfaces the backend poison error rather than a
    /// phantom duplicate for an entry that was never emitted. In
    /// read/modify mode `write_namespace` is `None` and the reservation
    /// step is skipped — the facade adds reject those modes with
    /// `require_write_mode` before reaching here, and `staged_file_add`,
    /// which has no such gate, is refused by `as_write`.
    ///
    /// R0001-0042: the reservations land in the live tracker behind an
    /// undo journal instead of on a full clone of both path sets, so an
    /// add costs O(path depth) rather than O(namespace) and creating an
    /// archive with many entries is no longer quadratic in metadata
    /// bookkeeping.
    fn staged_add(
        &mut self,
        op: &'static str,
        record: impl FnOnce(&mut NamespaceTxn) -> Result<()>,
        write: impl FnOnce(WriteBackend<'_>) -> Result<()>,
    ) -> Result<()> {
        self.staged_add_planned(op, record, |backend, ()| write(backend))
    }

    /// A file add whose backend write the caller supplies, run as the same
    /// namespace transaction as the facade adds: reserve `path` as a file,
    /// write, and undo the reservation if either step fails. It applies no
    /// mode gate beyond `as_write` and no path validation, so it is for the
    /// modification commit, whose paths are validated before it runs: the
    /// retained-file replay's by `validate_pending_commit`, and the queued
    /// reader adds' by `add_entry_from_reader` when they were queued.
    #[cfg(feature = "modify")]
    pub(crate) fn staged_file_add(
        &mut self,
        op: &'static str,
        path: &str,
        write: impl FnOnce(WriteBackend<'_>) -> Result<()>,
    ) -> Result<()> {
        self.staged_add(op, |ns| ns.record_file(op, path), write)
    }

    /// [`Self::staged_add`] for an add whose reservation step also
    /// *produces* the plan the write step executes — the recursive add,
    /// whose one source walk both reserves the archive paths and builds
    /// the [`SourceManifest`] that is then written (OI-0080-005).
    ///
    /// Keeping the two steps in one transaction is what makes the walk
    /// single: `plan` observes the tree while it reserves, and `write`
    /// receives that observation instead of re-deriving it. The
    /// reservation and undo semantics are exactly
    /// [`Self::staged_add`]'s; that method is this one with `T = ()`.
    fn staged_add_planned<T>(
        &mut self,
        op: &'static str,
        plan: impl FnOnce(&mut NamespaceTxn) -> Result<T>,
        write: impl FnOnce(WriteBackend<'_>, T) -> Result<()>,
    ) -> Result<()> {
        let (planned, undo) = match self.write_namespace.take() {
            Some(live) => {
                let mut txn = NamespaceTxn::new(live);
                let staged = plan(&mut txn);
                let (mut live, undo) = txn.finish();
                match staged {
                    Err(e) => {
                        // A rejected reservation must leave the live tracker
                        // exactly as the previous adds left it, so a corrected
                        // retry is not blocked by a phantom entry.
                        undo.apply(&mut live);
                        self.write_namespace = Some(live);
                        return Err(e);
                    }
                    Ok(planned) => {
                        self.write_namespace = Some(live);
                        (planned, Some(undo))
                    }
                }
            }
            None => {
                // Unreachable through the public surface: every facade add passes
                // `require_write_mode` first, `staged_file_add` is called only on the
                // modification commit's `create_private` staging archive, and a
                // Write-mode handle always carries a tracker. Plan against a
                // throwaway tracker so the step still runs — and still
                // rejects — rather than skipping validation.
                let mut txn =
                    NamespaceTxn::new(crate::write_namespace::NamespaceTracker::default());
                (plan(&mut txn)?, None)
            }
        };
        let result = write(self.as_write(op)?, planned);
        if result.is_err()
            && let Some(undo) = undo
            && let Some(live) = self.write_namespace.as_mut()
        {
            undo.apply(live);
        }
        result
    }
}

/// Namespace transaction over the live write-mode tracker (R0001-0042).
///
/// Reservations are recorded straight into the live tracker — taken by
/// value for the duration of one add and handed back by
/// [`NamespaceTxn::finish`] — and every key the transaction *newly*
/// inserts is journalled, so a rejected reservation or a failed backend
/// write can be undone key by key. The previous design copied both path
/// sets before every add to obtain the same all-or-nothing property
/// (R0080-0031 / R0080-0032), which made an N-entry create quadratic.
struct NamespaceTxn {
    live: crate::write_namespace::NamespaceTracker,
    undo: NamespaceUndo,
}

/// Keys a [`NamespaceTxn`] inserted into the live tracker, kept so they
/// can be removed again. Only keys that were *absent* when the
/// transaction recorded them are journalled, so an undo can never drop
/// a reservation an earlier add already committed.
#[derive(Default)]
struct NamespaceUndo {
    files: Vec<String>,
    dirs: Vec<String>,
    /// Emission-ledger keys this transaction added (R0002-0017). Undone with
    /// the reservations: a directory whose header the backend refused to write
    /// must not be remembered as written, or a corrected retry would skip it.
    emitted: Vec<String>,
}

impl NamespaceTxn {
    fn new(live: crate::write_namespace::NamespaceTracker) -> Self {
        Self {
            live,
            undo: NamespaceUndo::default(),
        }
    }

    /// Reserve `path` as a file. Delegates to the shared modify-side
    /// rule set so the create-side gate cannot drift from it.
    fn record_file(&mut self, op: &'static str, path: &str) -> Result<()> {
        let mut probe = crate::write_namespace::NamespaceTracker::default();
        probe.record_file(op, path)?;
        self.journal(probe);
        self.live.record_file(op, path)
    }

    /// Reserve `path` as a directory. See [`Self::record_file`].
    fn record_dir(&mut self, op: &'static str, path: &str) -> Result<()> {
        let mut probe = crate::write_namespace::NamespaceTracker::default();
        probe.record_dir(op, path)?;
        self.journal(probe);
        self.live.record_dir(op, path)
    }

    /// Note that a directory header is being emitted for `path`
    /// (R0002-0017). `false` means one already exists and the caller should
    /// skip the backend write.
    fn mark_dir_emitted(&mut self, path: &str) -> bool {
        let fresh = self.live.mark_dir_emitted(path);
        if fresh {
            self.undo
                .emitted
                .push(crate::write_namespace::normalize_dup_check_path(path));
        }
        fresh
    }

    /// Journal the keys `probe` — the same reservation recorded against
    /// an empty tracker, which is conflict-free by construction and so
    /// yields exactly the key set the reservation touches — would add to
    /// the live tracker. Keys already present belong to an earlier add
    /// and are skipped; journalling a key the live record then fails to
    /// insert is harmless, because the undo removes an absent key as a
    /// no-op.
    fn journal(&mut self, probe: crate::write_namespace::NamespaceTracker) {
        for key in probe.file_paths {
            if !self.live.file_paths.contains(&key) {
                self.undo.files.push(key);
            }
        }
        for key in probe.dir_paths {
            if !self.live.dir_paths.contains(&key) {
                self.undo.dirs.push(key);
            }
        }
    }

    /// Hand the live tracker back together with the undo journal.
    fn finish(self) -> (crate::write_namespace::NamespaceTracker, NamespaceUndo) {
        (self.live, self.undo)
    }
}

impl NamespaceUndo {
    /// Remove every key the transaction newly inserted, restoring the
    /// tracker to its pre-transaction state.
    fn apply(&self, live: &mut crate::write_namespace::NamespaceTracker) {
        for key in &self.files {
            live.file_paths.remove(key);
        }
        for key in &self.dirs {
            live.dir_paths.remove(key);
        }
        for key in &self.emitted {
            live.emitted_dirs.remove(key);
        }
    }
}

/// Build the preflight rejection for a symlink / socket / FIFO / device
/// entry found during a recursive add. Mirrors the emission-side
/// messages the backends produce so the preflight and defense-in-depth
/// backend checks read consistently (R0080-0033).
fn reject_special_entry(op: &'static str, fs_path: &Path, is_symlink: bool) -> ArchiveError {
    if is_symlink {
        ArchiveError::operation_blocked(
            op,
            format!(
                "Refusing to archive symlink '{}': symlinks are not supported for archive creation",
                fs_path.display()
            ),
        )
    } else {
        ArchiveError::operation_blocked(
            op,
            format!(
                "Refusing to archive '{}': unsupported file type (sockets, FIFOs, and device files cannot be archived)",
                fs_path.display()
            ),
        )
    }
}

/// Compare an input file's identity with the writer's own output
/// archive so self-ingestion can be rejected (R0080-0035, R0080-0036).
///
/// Identity is resolved from the strongest primitive each platform
/// offers, so path aliasing (relative vs absolute, `..` segments,
/// symlinked parent directories) cannot smuggle the output back in:
///
/// - **Unix:** the `(device, inode)` pair.
/// - **Windows:** the volume serial number plus the 64-bit file index
///   (`nFileIndexHigh`/`nFileIndexLow`) from `GetFileInformationByHandle`,
///   which — like `(dev, ino)` — also matches a *hard-link alias* to the
///   output archive that canonical-path equality would miss
///   (OI-0081-005/R0081-0032).
/// - **Other platforms:** canonicalized-path equality. This is weaker —
///   it resolves symlinks but *not* hard links, so a hard-link alias to
///   the output is not detected.
///
/// A stat / open / query / canonicalize failure on either side means
/// identity cannot be proven — return `false` (fail-open, R0081-0033 as
/// designed) and let the normal open/read path surface any genuine I/O
/// error.
#[cfg(unix)]
fn same_file_as_output(output: &Path, candidate: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(output), std::fs::metadata(candidate)) {
        (Ok(out), Ok(cand)) => out.dev() == cand.dev() && out.ino() == cand.ino(),
        _ => false,
    }
}

#[cfg(windows)]
fn same_file_as_output(output: &Path, candidate: &Path) -> bool {
    use std::os::windows::io::AsRawHandle;

    // On-disk file identity: volume serial number + 64-bit file index.
    // Unlike canonical-path equality this also matches a hard-link alias
    // to the output archive (shared file record, distinct path),
    // mirroring the Unix `(dev, ino)` robustness (OI-0081-005/R0081-0032).
    // Field order/type must match the Win32 struct exactly.
    #[repr(C)]
    #[derive(Default)]
    #[allow(non_snake_case, non_camel_case_types)]
    struct BY_HANDLE_FILE_INFORMATION {
        dwFileAttributes: u32,
        ftCreationTime: [u32; 2],
        ftLastAccessTime: [u32; 2],
        ftLastWriteTime: [u32; 2],
        dwVolumeSerialNumber: u32,
        nFileSizeHigh: u32,
        nFileSizeLow: u32,
        nNumberOfLinks: u32,
        nFileIndexHigh: u32,
        nFileIndexLow: u32,
    }

    // Link to kernel32.dll GetFileInformationByHandle — function-local
    // extern block, mirroring `ffi::common::rename_noclobber`. Nonzero
    // return = success.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(
            handle: *mut core::ffi::c_void,
            out: *mut BY_HANDLE_FILE_INFORMATION,
        ) -> i32;
    }

    fn identity(path: &Path) -> Option<(u32, u32, u32)> {
        let file = std::fs::File::open(path).ok()?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: `handle` is a live OS handle owned by `file` for the
        // whole call; `info` is a valid, fully-owned struct the callee
        // only writes into.
        let ok = unsafe {
            GetFileInformationByHandle(file.as_raw_handle() as *mut core::ffi::c_void, &mut info)
        };
        if ok == 0 {
            return None;
        }
        Some((
            info.dwVolumeSerialNumber,
            info.nFileIndexHigh,
            info.nFileIndexLow,
        ))
    }

    // Fail-open (R0081-0033, as designed): any open/query failure on
    // either side means identity cannot be proven → `false`.
    match (identity(output), identity(candidate)) {
        (Some(out), Some(cand)) => out == cand,
        _ => false,
    }
}

#[cfg(not(any(unix, windows)))]
fn same_file_as_output(output: &Path, candidate: &Path) -> bool {
    match (
        std::fs::canonicalize(output),
        std::fs::canonicalize(candidate),
    ) {
        (Ok(out), Ok(cand)) => out == cand,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entry::EntryType;
    use crate::format::ArchiveFormat;
    use crate::options::CompressionOptions;
    use crate::options::WritableFormat;

    /// Reopen `path` and assert it holds exactly `expected` as regular
    /// files — same set of archive paths, `EntryType::File` for each, and
    /// byte-for-byte identical payloads (R0001-0085). Asserting only that
    /// `add_*` and `finish` returned `Ok` let an empty or corrupt output
    /// pass, so the writer tests verify the produced archive instead.
    ///
    /// Directory entries are ignored: the writers may or may not emit an
    /// implicit parent directory record for a nested path, which is not
    /// what these tests pin down.
    fn assert_archive_files(path: &Path, expected: &[(&str, &[u8])]) {
        let reader = ArchiveState::open(path).unwrap();
        let entries = reader.list_files().unwrap();
        let mut got: Vec<(&str, EntryType)> = entries
            .iter()
            .filter(|e| e.entry_type != EntryType::Directory)
            .map(|e| (e.path.as_str(), e.entry_type))
            .collect();
        got.sort_by(|a, b| a.0.cmp(b.0));
        let mut want: Vec<(&str, EntryType)> = expected
            .iter()
            .map(|(p, _)| (*p, EntryType::File))
            .collect();
        want.sort_by(|a, b| a.0.cmp(b.0));
        assert_eq!(
            got,
            want,
            "archive '{}' holds unexpected entries",
            path.display()
        );

        for (name, content) in expected {
            let data = reader.extract_to_memory(name).unwrap();
            assert_eq!(
                data.as_slice(),
                *content,
                "content mismatch for '{name}' in '{}'",
                path.display()
            );
        }
    }

    // ── Archive::create tests ──

    #[cfg(not(feature = "zip-write"))]
    #[test]
    #[allow(deprecated)]
    fn disabled_zip_writer_refuses_legacy_creation_without_touching_output() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("disabled.zip");
        for existing in [false, true] {
            if existing {
                std::fs::write(&path, b"keep existing bytes").unwrap();
            }
            let err = crate::Archive::create(
                &path,
                CompressionOptions::for_writable(WritableFormat::ZIP),
            )
            .err()
            .expect("ZIP creation requires zip-write");
            assert!(matches!(
                err,
                ArchiveError::Unsupported {
                    ref operation,
                    format: ArchiveFormat::Zip,
                    ref details,
                } if operation == "create" && details.as_deref().is_some_and(|text| text.contains("zip-write"))
            ));
            if existing {
                assert_eq!(std::fs::read(&path).unwrap(), b"keep existing bytes");
            } else {
                assert!(!path.exists());
            }
        }
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_zip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_create.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let archive = ArchiveState::create(&path, options).unwrap();
        assert_eq!(archive.format(), ArchiveFormat::Zip);
        assert_eq!(archive.mode, ArchiveMode::Write);
        #[cfg(feature = "modify")]
        assert!(archive.modifications.is_none());
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_create_tar() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_create.tar");
        let options = CompressionOptions::for_writable(WritableFormat::TAR);
        let archive = ArchiveState::create(&path, options).unwrap();
        assert_eq!(archive.format(), ArchiveFormat::Tar);
        assert_eq!(archive.mode, ArchiveMode::Write);
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_create_tar_gz() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_create.tar.gz");
        let options = CompressionOptions::for_writable(WritableFormat::TAR_GZIP);
        let archive = ArchiveState::create(&path, options).unwrap();
        assert_eq!(archive.format(), ArchiveFormat::TarGzip);
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_create_tar_bz2() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_create.tar.bz2");
        let options = CompressionOptions::for_writable(WritableFormat::TAR_BZIP2);
        let archive = ArchiveState::create(&path, options).unwrap();
        assert_eq!(archive.format(), ArchiveFormat::TarBzip2);
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_create_tar_xz() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_create.tar.xz");
        let options = CompressionOptions::for_writable(WritableFormat::TAR_XZ);
        let archive = ArchiveState::create(&path, options).unwrap();
        assert_eq!(archive.format(), ArchiveFormat::TarXz);
    }

    // ── add_file_from_data tests ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_data_zip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_add.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive
            .add_file_from_data("hello.txt", b"Hello, World!")
            .unwrap();
        archive.finish().unwrap();
        assert_archive_files(&path, &[("hello.txt", b"Hello, World!".as_slice())]);
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_add_file_from_data_tar() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_add.tar");
        let options = CompressionOptions::for_writable(WritableFormat::TAR);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive
            .add_file_from_data("hello.txt", b"Hello, World!")
            .unwrap();
        archive.finish().unwrap();
        assert_archive_files(&path, &[("hello.txt", b"Hello, World!".as_slice())]);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_data_empty_content() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_empty.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("empty.txt", b"").unwrap();
        archive.finish().unwrap();
        assert_archive_files(&path, &[("empty.txt", b"".as_slice())]);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_multiple_files() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_multi.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive
            .add_file_from_data("file1.txt", b"Content 1")
            .unwrap();
        archive
            .add_file_from_data("file2.txt", b"Content 2")
            .unwrap();
        archive
            .add_file_from_data("subdir/file3.txt", b"Content 3")
            .unwrap();
        archive.finish().unwrap();

        // R0001-0085: the entry count alone accepted an archive whose
        // paths or payloads were wrong — compare both.
        assert_archive_files(
            &path,
            &[
                ("file1.txt", b"Content 1".as_slice()),
                ("file2.txt", b"Content 2".as_slice()),
                ("subdir/file3.txt", b"Content 3".as_slice()),
            ],
        );
    }

    // ── add_file_from_path tests ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_path() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source.txt");
        std::fs::write(&source, b"Source content").unwrap();

        let archive_path = temp.path().join("test_from_path.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive.add_file_from_path(&source).unwrap();
        archive.finish().unwrap();
        // The entry keeps the source file's own name and bytes.
        assert_archive_files(
            &archive_path,
            &[("source.txt", b"Source content".as_slice())],
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_add_file_from_path_reports_mode_before_filename_validation() {
        use std::os::unix::ffi::OsStrExt;

        // R0001-0070: on a read-mode handle the mode failure must win over
        // the AD 0064 non-UTF-8 filename rejection, so the same operation
        // does not report a different primary failure per input spelling.
        let temp = tempfile::tempdir().unwrap();
        let archive_path = crate::test_utils::fixture("test.zip");

        let mut reader = ArchiveState::open(&archive_path).unwrap();
        let bad_name = std::ffi::OsStr::from_bytes(b"bad\xFFname.txt");
        let err = reader
            .add_file_from_path(temp.path().join(bad_name))
            .unwrap_err();
        assert!(
            matches!(err, ArchiveError::ReadOnlyBackend { .. }),
            "expected the mode failure, got: {err}"
        );

        // A UTF-8 filename on the same handle reports the identical error.
        let err = reader
            .add_file_from_path(temp.path().join("plain.txt"))
            .unwrap_err();
        assert!(
            matches!(err, ArchiveError::ReadOnlyBackend { .. }),
            "expected the mode failure, got: {err}"
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_path_as() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source.txt");
        std::fs::write(&source, b"Custom path content").unwrap();

        let archive_path = temp.path().join("test_custom_path.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive
            .add_file_from_path_as(&source, "custom/path.txt")
            .unwrap();
        archive.finish().unwrap();

        // Verify the custom path *and* the payload behind it.
        assert_archive_files(
            &archive_path,
            &[("custom/path.txt", b"Custom path content".as_slice())],
        );
    }

    // ── add_directory tests ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_directory_zip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_dir.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_directory("mydir").unwrap();
        archive
            .add_file_from_data("mydir/file.txt", b"content")
            .unwrap();
        archive.finish().unwrap();

        // Verify by re-opening
        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        // Should have directory entry + file
        assert!(
            entries.len() >= 2,
            "Expected at least 2 entries (dir + file), got {}",
            entries.len()
        );
        assert!(entries.iter().any(|e| e.path.starts_with("mydir")));
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_add_directory_tar() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_dir.tar");
        let options = CompressionOptions::for_writable(WritableFormat::TAR);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_directory("mydir").unwrap();
        archive
            .add_file_from_data("mydir/file.txt", b"content")
            .unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        assert!(
            entries.len() >= 2,
            "Expected at least 2 entries (dir + file), got {}",
            entries.len()
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_directory_dedups_duplicate_path() {
        // Repeating add_directory for the same normalized path (plus a
        // trailing-slash spelling) must emit a single directory entry
        // (R0081-0038).
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("dedup_dir.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_directory("dup").unwrap();
        archive.add_directory("dup").unwrap();
        archive.add_directory("dup/").unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        let dup_count = entries
            .iter()
            .filter(|e| e.path.trim_end_matches('/') == "dup")
            .count();
        assert_eq!(
            dup_count, 1,
            "duplicate add_directory calls must emit a single entry, got {dup_count}"
        );
    }

    // ── add_directory_recursive tests ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_directory_recursive() {
        let temp = tempfile::tempdir().unwrap();

        // Create source directory structure
        let src_dir = temp.path().join("src_dir");
        std::fs::create_dir_all(src_dir.join("subdir")).unwrap();
        std::fs::write(src_dir.join("root.txt"), b"Root file").unwrap();
        std::fs::write(src_dir.join("subdir/nested.txt"), b"Nested file").unwrap();

        let archive_path = temp.path().join("test_recursive.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive.add_directory_recursive(&src_dir).unwrap();
        archive.finish().unwrap();

        // Verify contents — entries should be rooted at the source
        // directory's own name (`src_dir/...`), matching libarchive's
        // recursive-create convention.
        let reader = ArchiveState::open(&archive_path).unwrap();
        let entries = reader.list_files().unwrap();
        assert!(
            entries.len() >= 2,
            "Expected at least 2 entries, got {}",
            entries.len()
        );
        assert!(
            entries.iter().any(|e| e.path == "src_dir/root.txt"),
            "expected 'src_dir/root.txt' under root-preserving recursive add, \
             got: {:?}",
            entries.iter().map(|e| &e.path).collect::<Vec<_>>()
        );
        assert!(
            entries
                .iter()
                .any(|e| e.path == "src_dir/subdir/nested.txt"),
            "expected 'src_dir/subdir/nested.txt' under root-preserving recursive add, \
             got: {:?}",
            entries.iter().map(|e| &e.path).collect::<Vec<_>>()
        );
    }

    /// A recursive add must carry directory metadata for *every*
    /// directory in the tree, not only for empty leaves.
    ///
    /// This used to be unreachable from the facade: both backends walked
    /// the tree themselves and emitted a directory entry only where the
    /// walker reported `DirWalkEntry::is_leaf_dir`, so a *non-empty*
    /// directory contributed no entry at all and its mtime/mode were
    /// lost — extraction recreated it with whatever defaults the
    /// extractor picked. Under the single-walk manifest (OI-0080-005)
    /// the facade emits every recorded directory, carrying the mtime and
    /// mode the one walk observed, so the libarchive backends preserve
    /// them.
    ///
    /// ZIP now carries it too (OI-0001-010's remaining half):
    /// `ZipWriter::add_directory_entry_with_metadata` mirrors the
    /// libarchive method of the same name, and `Manifest::write_into`'s ZIP
    /// arm hands it the recorded mtime and mode instead of dropping both.
    /// `test_add_directory_recursive_emits_nonleaf_zip_directory` still
    /// pins that the *entry* exists; this covers what it carries.
    ///
    /// The tolerance differs by format and is not slack: tar stores
    /// whole-second mtimes, a ZIP local/central record stores the DOS
    /// timestamp with 2-second granularity. Demanding bit equality with the
    /// filesystem stamp would fail on a correct writer.
    fn assert_nonempty_directory_metadata_survives(
        format: ArchiveFormat,
        extension: &str,
        mtime_tolerance_secs: u64,
    ) {
        let temp = tempfile::tempdir().unwrap();

        let src_dir = temp.path().join("src_dir");
        let nonempty = src_dir.join("nonempty");
        std::fs::create_dir_all(&nonempty).unwrap();
        std::fs::write(nonempty.join("child.txt"), b"child payload").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&nonempty, std::fs::Permissions::from_mode(0o750)).unwrap();
        }
        let source_meta = std::fs::metadata(&nonempty).unwrap();

        let archive_path = temp.path().join(format!("dir_metadata.{extension}"));
        let options =
            CompressionOptions::try_new(format).expect("both callers pass a creatable format");
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive.add_directory_recursive(&src_dir).unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&archive_path).unwrap();
        let entries = reader.list_files().unwrap();
        let dir_entry = entries
            .iter()
            .find(|e| {
                e.entry_type == EntryType::Directory
                    && e.path.trim_end_matches('/') == "src_dir/nonempty"
            })
            .unwrap_or_else(|| {
                panic!(
                    "non-empty directory 'src_dir/nonempty' has no entry, so it carries no \
                     metadata; entries: {:?}",
                    entries.iter().map(|e| &e.path).collect::<Vec<_>>()
                )
            });

        let stored = dir_entry
            .modified
            .expect("directory entry carries no mtime");
        let source_mtime = source_meta.modified().unwrap();
        let drift = stored
            .duration_since(source_mtime)
            .or_else(|_| source_mtime.duration_since(stored))
            .unwrap();
        assert!(
            drift.as_secs() <= mtime_tolerance_secs,
            "{format:?} directory mtime drifted by {drift:?} (tolerance {mtime_tolerance_secs}s): \
             stored {stored:?} vs source {source_mtime:?}"
        );

        #[cfg(unix)]
        assert_eq!(
            dir_entry.permissions,
            Some(0o750),
            "{format:?} directory mode was not preserved"
        );
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_add_directory_recursive_preserves_nonempty_directory_metadata() {
        assert_nonempty_directory_metadata_survives(ArchiveFormat::Tar, "tar", 1);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_directory_recursive_preserves_nonempty_zip_directory_metadata() {
        assert_nonempty_directory_metadata_survives(ArchiveFormat::Zip, "zip", 2);
    }

    // ── finish tests ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_finish_write_mode() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_finish.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive
            .add_file_from_data("test.txt", b"test data")
            .unwrap();
        assert!(archive.finish().is_ok());
        assert!(path.exists());
    }

    // ── Roundtrip test ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_and_read_roundtrip_zip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("roundtrip.zip");
        let content = b"Hello, roundtrip!";

        // Create
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("greeting.txt", content).unwrap();
        archive.finish().unwrap();

        // Read back
        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "greeting.txt");

        // Extract to memory and verify content
        let data = reader.extract_to_memory("greeting.txt").unwrap();
        assert_eq!(data, content);
    }

    #[cfg(feature = "libarchive")]
    #[test]
    fn test_create_and_read_roundtrip_tar() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("roundtrip.tar");
        let content = b"TAR roundtrip content";

        let options = CompressionOptions::for_writable(WritableFormat::TAR);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("data.txt", content).unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        assert_eq!(entries.len(), 1);

        let data = reader.extract_to_memory("data.txt").unwrap();
        assert_eq!(data, content);
    }

    // ── R0069-0052 / AD 0062 A.4: create-side namespace gate ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_rejects_duplicate_file_path() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("dup_file.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("dup.txt", b"first").unwrap();
        let err = archive
            .add_file_from_data("dup.txt", b"second")
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("duplicate") || msg.contains("twice"),
            "expected duplicate-path diagnostic, got: {msg}"
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_rejects_directory_then_file_at_same_path() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("dup_dir_file.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_directory("collide").unwrap();
        let err = archive
            .add_file_from_data("collide", b"shouldn't merge")
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("file") && msg.contains("directory"),
            "expected file-vs-directory diagnostic, got: {msg}"
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_rejects_file_under_existing_file() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file_under_file.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("a.txt", b"leaf").unwrap();
        let err = archive
            .add_file_from_data("a.txt/sub.txt", b"under leaf")
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("file") && msg.contains("directory"),
            "expected dir/file conflict diagnostic, got: {msg}"
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_create_accepts_file_under_explicit_directory() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("ok_dir_with_file.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_directory("nested").unwrap();
        archive
            .add_file_from_data("nested/leaf.txt", b"under nested")
            .unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&path).unwrap();
        let entries = reader.list_files().unwrap();
        assert!(entries.iter().any(|e| e.path == "nested/leaf.txt"));
    }

    // ── R0001-0042: journalled namespace transaction ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_rejected_add_keeps_earlier_reservations() {
        // The undo journal must remove only the keys the *failed* add
        // inserted. The first add's file key and the directory key it
        // reserved for the ancestor both have to survive every later
        // rejection, otherwise a duplicate or a file-vs-directory
        // collision would slip through on a retry (R0001-0042).
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("undo_keeps_reservations.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("dir/dup.txt", b"first").unwrap();

        // Rejected duplicate — the reservation it collided with stays.
        archive
            .add_file_from_data("dir/dup.txt", b"second")
            .unwrap_err();
        let err = archive
            .add_file_from_data("dir/dup.txt", b"third")
            .unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("duplicate") || msg.contains("twice"),
            "expected the duplicate diagnostic to survive the rollback, got: {msg}"
        );

        // Rejected file-over-directory — the ancestor directory key the
        // first add reserved must still be a directory afterwards.
        archive.add_file_from_data("dir", b"clobber").unwrap_err();
        let err = archive.add_file_from_data("dir", b"clobber").unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("file") && msg.contains("directory"),
            "expected the file-vs-directory diagnostic to survive the rollback, got: {msg}"
        );

        // Namespace rejections are pre-emission, so the writer is intact.
        archive.add_file_from_data("dir/other.txt", b"ok").unwrap();
        archive.finish().unwrap();
        assert_archive_files(
            &path,
            &[
                ("dir/dup.txt", b"first".as_slice()),
                ("dir/other.txt", b"ok".as_slice()),
            ],
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_rejected_add_leaves_no_phantom_reservation() {
        // The mirror case: 'leaf' is already a file, so 'leaf/under.txt'
        // is rejected — but only *after* the leaf key was inserted, so
        // without the undo journal the path would be remembered as taken
        // and the retry would report a bogus duplicate instead of the
        // real file-vs-directory conflict (R0080-0031 / R0080-0032
        // preserved under the R0001-0042 journal).
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("undo_frees_own_keys.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&path, options).unwrap();
        archive.add_file_from_data("leaf", b"leaf").unwrap();

        let first = archive
            .add_file_from_data("leaf/under.txt", b"nope")
            .unwrap_err()
            .to_string();
        let retry = archive
            .add_file_from_data("leaf/under.txt", b"nope")
            .unwrap_err()
            .to_string();
        assert_eq!(
            first, retry,
            "a rejected add must not change how the same add is rejected next time"
        );
        assert!(
            !retry.contains("duplicate"),
            "expected the file-vs-directory diagnostic, not a phantom duplicate, got: {retry}"
        );

        archive.finish().unwrap();
        assert_archive_files(&path, &[("leaf", b"leaf".as_slice())]);
    }

    #[cfg(unix)]
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_rejected_recursive_add_releases_every_staged_key() {
        // The pre-walk records the root directory and every file it
        // visits before the symlink rejection fires (children are walked
        // in sorted name order, so 'a.txt' precedes 'link.txt'). Every
        // one of those keys must be released, otherwise a corrected retry
        // collides with reservations for entries that were never emitted
        // (R0080-0032 preserved under the R0001-0042 journal).
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("a.txt"), b"data").unwrap();
        std::os::unix::fs::symlink(src_dir.join("a.txt"), src_dir.join("link.txt")).unwrap();

        let archive_path = temp.path().join("recursive_undo.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive.add_directory_recursive(&src_dir).unwrap_err();

        // The staged directory key for 'tree' is gone: the path is free
        // to be claimed as a file.
        archive
            .add_file_from_data("tree", b"file-at-tree")
            .expect("the rejected walk must not keep 'tree' reserved as a directory");
        // ...and so is the file key the walk staged for 'tree/a.txt',
        // which now collides as a file-under-file rather than a duplicate.
        let msg = archive
            .add_file_from_data("tree/a.txt", b"nope")
            .unwrap_err()
            .to_string();
        assert!(
            msg.contains("file") && msg.contains("directory") && !msg.contains("duplicate"),
            "expected a file-vs-directory conflict, not a phantom duplicate, got: {msg}"
        );

        archive.finish().unwrap();
        assert_archive_files(&archive_path, &[("tree", b"file-at-tree".as_slice())]);
    }

    // ── R0080-0035 / R0080-0036: self-ingestion guard ──
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_path_rejects_output_self_ingestion() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("self.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();

        // The output archive is a real regular file (created via O_EXCL),
        // so it passes the file-type checks and would otherwise be read
        // while the writer is growing it.
        let err = archive.add_file_from_path(&archive_path).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("self-ingestion"),
            "expected self-ingestion rejection, got: {msg}"
        );

        // The rejection is pre-emission: the writer stays usable.
        archive.add_file_from_data("ok.txt", b"ok").unwrap();
        archive.finish().unwrap();
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_path_as_rejects_output_self_ingestion() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("self_as.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();

        let err = archive
            .add_file_from_path_as(&archive_path, "renamed.bin")
            .unwrap_err();
        assert!(
            err.to_string().contains("self-ingestion"),
            "expected self-ingestion rejection, got: {err}"
        );
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_create_rejects_output_inside_source_tree() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("keep.txt"), b"data").unwrap();

        // Destination archive lives inside the very tree being archived,
        // so the recursive walk would otherwise ingest the growing output.
        let archive_path = src_dir.join("out.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        let err = archive.add_directory_recursive(&src_dir).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("self-ingestion") || msg.contains("destination archive"),
            "expected output-in-tree rejection, got: {msg}"
        );
    }

    /// Create a ZIP writer at `output`, then give the output file a second
    /// name, `alias`, by hard link. Asserts the two preconditions the
    /// hard-link self-ingestion tests rest on: both names are one file
    /// (equal device/inode), and their canonical paths differ, so only an
    /// identity comparison can recognise the alias as the output.
    #[cfg(unix)]
    #[cfg(feature = "zip-write")]
    fn zip_writer_with_output_hard_link(output: &Path, alias: &Path) -> ArchiveState {
        use std::os::unix::fs::MetadataExt;

        let archive = ArchiveState::create(
            output,
            CompressionOptions::for_writable(WritableFormat::ZIP),
        )
        .unwrap();
        std::fs::hard_link(output, alias).unwrap();
        let out_meta = std::fs::metadata(output).unwrap();
        let alias_meta = std::fs::metadata(alias).unwrap();
        assert_eq!(
            (out_meta.dev(), out_meta.ino()),
            (alias_meta.dev(), alias_meta.ino())
        );
        assert_ne!(
            output.canonicalize().unwrap(),
            alias.canonicalize().unwrap()
        );
        archive
    }

    #[cfg(unix)]
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_file_from_path_rejects_output_hard_link_self_ingestion() {
        for explicit_name in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let output = temp.path().join("output.zip");
            let alias = temp.path().join("different-name.bin");
            let mut archive = zip_writer_with_output_hard_link(&output, &alias);

            let result = if explicit_name {
                archive.add_file_from_path_as(&alias, "renamed.bin")
            } else {
                archive.add_file_from_path(&alias)
            };
            let error = result.unwrap_err();
            assert!(error.to_string().contains("self-ingestion"), "{error}");
            archive.add_file_from_data("ok.txt", b"ok").unwrap();
            archive.finish().unwrap();
            assert_archive_files(&output, &[("ok.txt", b"ok".as_slice())]);
        }
    }

    #[cfg(unix)]
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_create_rejects_output_hard_link_in_source_tree() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("tree");
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("ordinary.txt"), b"ordinary").unwrap();
        // Only the second name is in the source tree. Canonicalizing paths
        // cannot identify it as the output, unlike comparing device/inode.
        let output = temp.path().join("outside.zip");
        let alias = source.join("alias.bin");
        let mut archive = zip_writer_with_output_hard_link(&output, &alias);
        let error = archive.add_directory_recursive(&source).unwrap_err();
        let message = error.to_string();
        assert!(
            message.contains("destination archive") && message.contains("self-ingestion"),
            "{message}"
        );
        archive.add_file_from_data("ok.txt", b"ok").unwrap();
        archive.finish().unwrap();
        assert_archive_files(&output, &[("ok.txt", b"ok".as_slice())]);
    }

    // ── R0080-0032 / R0080-0033: recursive special-file preflight ──

    #[cfg(unix)]
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_create_rejects_symlink_in_preflight() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("a.txt"), b"data").unwrap();
        std::os::unix::fs::symlink(src_dir.join("a.txt"), src_dir.join("link.txt")).unwrap();

        let archive_path = temp.path().join("out.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        let err = archive.add_directory_recursive(&src_dir).unwrap_err();
        assert!(
            err.to_string().contains("symlink"),
            "expected symlink rejection, got: {err}"
        );

        // The rejection is a preflight failure: no entry was emitted and
        // the live namespace was never mutated, so the writer is still
        // usable and finishes to an archive holding only the later add
        // (R0080-0032 / R0080-0033).
        archive
            .add_file_from_data("only.txt", b"ok")
            .expect("writer must remain usable after a preflight rejection");
        archive.finish().unwrap();

        let reader = ArchiveState::open(&archive_path).unwrap();
        let entries = reader.list_files().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "only.txt");
    }

    // ── AD 0064 write-side ruling: non-UTF-8 source names ──

    /// The single-file add has rejected a non-UTF-8 source name since
    /// AD 0064; the recursive add substituted `U+FFFD` and stored the
    /// entry under a name that was not the source's. The owner ruled
    /// **reject**, so the two agree now.
    ///
    /// This drives it through the *source root's own name* on a filesystem
    /// that accepts raw byte names. macOS APFS rejects the fixture with
    /// EILSEQ before archive code runs; HFS+ may rewrite invalid bytes.
    /// The filesystem dependency is explicit, as in the non-UTF-8 path
    /// integration tests. Root and child rejection remain covered on every
    /// Unix host by `ffi::common::non_utf8_relative_paths_are_refused`,
    /// which uses in-memory paths.
    ///
    /// The root is not a lesser case: its name becomes the top-level
    /// prefix on every entry in the archive.
    #[cfg(unix)]
    #[test]
    #[cfg_attr(
        target_os = "macos",
        ignore = "requires a filesystem accepting non-UTF-8 directory names; macOS APFS rejects the fixture with EILSEQ"
    )]
    fn test_recursive_create_rejects_non_utf8_root_name() {
        use std::os::unix::ffi::OsStrExt;

        let temp = tempfile::tempdir().unwrap();
        // 0xFF is never valid UTF-8 in any position.
        let src_dir = temp.path().join(std::ffi::OsStr::from_bytes(b"tree\xFF"));
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("fine.txt"), b"data").unwrap();

        let archive_path = temp.path().join("root.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        let err = archive.add_directory_recursive(&src_dir).unwrap_err();
        assert!(
            err.to_string().contains("not valid UTF-8"),
            "the refusal must name the encoding, got: {err}"
        );

        // Same preflight contract as the symlink rejection: nothing was
        // emitted, the namespace is released, and the writer is usable.
        archive
            .add_file_from_data("only.txt", b"ok")
            .expect("writer must remain usable after the rejection");
        archive.finish().unwrap();

        let reader = ArchiveState::open(&archive_path).unwrap();
        let entries = reader.list_files().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "only.txt");
    }

    /// The guard must not fire on names that merely are not ASCII. A
    /// `to_str()` check is the correct test and a "printable ASCII"
    /// check is not; this pins the difference end to end.
    ///
    /// Asserted on entry *count* and on a name with no decomposable
    /// characters: HFS+ normalises to NFD, so a round-tripped `café.txt`
    /// comes back as `cafe\u{301}.txt` and an equality assertion on the
    /// NFC spelling fails for reasons that have nothing to do with this
    /// guard.
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_create_accepts_non_ascii_utf8_names() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("日本語.txt"), b"data").unwrap();
        std::fs::write(src_dir.join("파일.txt"), b"data").unwrap();

        let archive_path = temp.path().join("utf8.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive
            .add_directory_recursive(&src_dir)
            .expect("valid UTF-8 names must still be accepted");
        archive.finish().unwrap();

        let reader = ArchiveState::open(&archive_path).unwrap();
        let names: Vec<String> = reader
            .list_files()
            .unwrap()
            .iter()
            .filter(|e| e.entry_type == EntryType::File)
            .map(|e| e.path.clone())
            .collect();
        assert_eq!(
            names.len(),
            2,
            "both non-ASCII names must survive: {names:?}"
        );
        assert!(names.iter().any(|n| n.ends_with("日本語.txt")), "{names:?}");
    }

    // ── OI-0080-005: single-walk manifest pinning ──

    /// ZIP emits an entry for a *non-empty* directory too, so the
    /// directory survives a round-trip even when every child is
    /// filtered out on extraction. The entry carries no mtime/mode yet —
    /// see the note on
    /// `test_add_directory_recursive_preserves_nonempty_directory_metadata`.
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_add_directory_recursive_emits_nonleaf_zip_directory() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("src_dir");
        std::fs::create_dir_all(src_dir.join("nonempty")).unwrap();
        std::fs::write(src_dir.join("nonempty/child.txt"), b"child").unwrap();

        let archive_path = temp.path().join("nonleaf.zip");
        let options = CompressionOptions::for_writable(WritableFormat::ZIP);
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive.add_directory_recursive(&src_dir).unwrap();
        archive.finish().unwrap();

        let reader = ArchiveState::open(&archive_path).unwrap();
        let entries = reader.list_files().unwrap();
        let dirs: Vec<&str> = entries
            .iter()
            .filter(|e| e.entry_type == EntryType::Directory)
            .map(|e| e.path.trim_end_matches('/'))
            .collect();
        assert!(
            dirs.contains(&"src_dir/nonempty"),
            "expected an entry for the non-empty directory, got dirs: {dirs:?}"
        );
        assert!(
            dirs.contains(&"src_dir"),
            "expected an entry for the source root, got dirs: {dirs:?}"
        );
    }

    /// Removing a recorded source *after* the walk and *before* its
    /// write is reported as a disappearance, not silently dropped.
    ///
    /// The progress callback is the hook: it fires per emitted entry, so
    /// deleting `z.txt` from it lands strictly between the manifest walk
    /// (which already recorded `z.txt`) and the write of that entry.
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_add_reports_source_removed_mid_write() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("a.txt"), b"alpha").unwrap();
        std::fs::write(src_dir.join("z.txt"), b"zulu").unwrap();

        let doomed = src_dir.join("z.txt");
        let mut options = CompressionOptions::for_writable(WritableFormat::ZIP);
        options.progress = Some(Box::new(move |_processed: u64, _total: Option<u64>| {
            let _ = std::fs::remove_file(&doomed);
            std::ops::ControlFlow::Continue(())
        }));

        let archive_path = temp.path().join("removed_mid_write.zip");
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        let err = archive.add_directory_recursive(&src_dir).unwrap_err();

        match &err {
            ArchiveError::Io { source, .. } => assert_eq!(
                source.kind(),
                std::io::ErrorKind::NotFound,
                "a vanished source must stay matchable as NotFound, got: {err}"
            ),
            other => panic!("expected Io/NotFound for a removed source, got: {other:?}"),
        }
        assert!(err.to_string().contains("disappeared"), "got: {err}");
    }

    /// A recorded source that *grows* before its write is reported as a
    /// size change — a different event from the disappearance above, so
    /// a caller restoring a backup can tell them apart.
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_add_reports_source_growth_mid_write() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("a.txt"), b"alpha").unwrap();
        std::fs::write(src_dir.join("z.txt"), b"zulu").unwrap();

        let growing = src_dir.join("z.txt");
        let mut options = CompressionOptions::for_writable(WritableFormat::ZIP);
        options.progress = Some(Box::new(move |_processed: u64, _total: Option<u64>| {
            use std::io::Write as _;
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&growing) {
                let _ = f.write_all(b"more");
            }
            std::ops::ControlFlow::Continue(())
        }));

        let archive_path = temp.path().join("grew_mid_write.zip");
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        let err = archive.add_directory_recursive(&src_dir).unwrap_err();

        match &err {
            ArchiveError::Corruption { details, .. } => assert!(
                details.contains("grew"),
                "expected the growth to be named, got: {details}"
            ),
            other => panic!("expected Corruption for a grown source, got: {other:?}"),
        }
    }

    /// The manifest pins the archived *set*: a file created after the
    /// walk is not archived, and its appearance is not an error. The
    /// parent directory's mtime moves when it is created, which is why
    /// directory mtime is deliberately not part of the drift check.
    #[cfg(feature = "zip-write")]
    #[test]
    fn test_recursive_add_ignores_sources_created_after_the_walk() {
        let temp = tempfile::tempdir().unwrap();
        let src_dir = temp.path().join("tree");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::write(src_dir.join("a.txt"), b"alpha").unwrap();

        let latecomer = src_dir.join("zz_late.txt");
        let mut options = CompressionOptions::for_writable(WritableFormat::ZIP);
        options.progress = Some(Box::new(move |_processed: u64, _total: Option<u64>| {
            let _ = std::fs::write(&latecomer, b"created mid-write");
            std::ops::ControlFlow::Continue(())
        }));

        let archive_path = temp.path().join("late_arrival.zip");
        let mut archive = ArchiveState::create(&archive_path, options).unwrap();
        archive
            .add_directory_recursive(&src_dir)
            .expect("a source appearing after the walk must not fail the add");
        archive.finish().unwrap();

        assert!(
            src_dir.join("zz_late.txt").exists(),
            "the test's own hook did not run — it proves nothing"
        );
        let reader = ArchiveState::open(&archive_path).unwrap();
        let paths: Vec<String> = reader
            .list_files()
            .unwrap()
            .iter()
            .map(|e| e.path.clone())
            .collect();
        assert!(
            paths.iter().any(|p| p == "tree/a.txt"),
            "expected the recorded file, got: {paths:?}"
        );
        assert!(
            !paths.iter().any(|p| p.contains("zz_late")),
            "a file created after the manifest walk must not enter the archive, got: {paths:?}"
        );
    }
}
