//! D2 typed-handle split (AD 0053) — read/write/modify surfaces as
//! distinct types behind the `v2-api` feature flag.
//!
//! v0.3 ships the new types alongside the existing
//! [`crate::Archive`] sum type. v0.4 will flip `v2-api` on by default
//! and (eventually) collapse the legacy facade. The new types
//! delegate to the underlying `Archive` rather than duplicating
//! logic — D2 is a structural change to the public surface, not a
//! behavioural one.
//!
//! ```ignore
//! // requires --features v2-api
//! use unified_archive::ZipCompressionOptions;
//! use unified_archive::v2::{ReadArchive, WriteArchive};
//!
//! let read = ReadArchive::open("backup.zip")?;
//! let entries = read.list_files()?;
//!
//! let write = WriteArchive::create_zip("out.zip", ZipCompressionOptions::new())?;
//! ```
//!
//! The split eliminates whole categories of facade-level
//! mis-routing: a `WriteArchive` cannot be passed to an extract
//! site, a `ReadArchive` cannot accept add-file calls, and
//! `WriteArchive::finish` is a consuming method — there is no
//! "commit happened then later a different commit happened" code
//! path because the type itself is gone after `finish`.

#![cfg(feature = "v2-api")]

use crate::archive::{ArchiveMode, ArchiveState};
use crate::entry::ArchiveEntry;
use crate::error::{ArchiveWarning, Result, ResultWithWarnings};
use crate::format::ArchiveFormat;
use crate::inspection::{MultipartLayout, SizedContentTotal, ValidationReport};
use crate::modification::ModificationOptions;
#[cfg_attr(not(feature = "sfx"), allow(unused_imports))]
use crate::options::{
    CompressionOptions, ExtractionOptions, LibarchiveCompressionOptions, SevenZCompressionOptions,
    SfxStagingProgress, ZipCompressionOptions,
};
#[cfg(feature = "sfx")]
use crate::sfx::SfxDetectionResult;
use crate::streaming::{StreamBound, StreamingExtractor};
use std::path::{Path, PathBuf};

// ───────────────────────────────────────────────────────────────────
// ReadArchive — typed read-mode handle.
// ───────────────────────────────────────────────────────────────────

/// Read-mode archive handle (D2 / R0068-0027 / AD 0053).
///
/// Constructed via [`ReadArchive::open`] (and friends). Cannot accept
/// write or modify operations — those require [`WriteArchive`] /
/// [`ModifyArchive`] respectively. Wraps a regular [`Archive`] handle
/// internally so every read path benefits from the same backend
/// implementations and option plumbing.
pub struct ReadArchive {
    state: ArchiveState,
}

impl ReadArchive {
    /// Open an existing archive for reading (mirrors
    /// [`Archive::open`]).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let state = ArchiveState::open(path)?;
        debug_assert_eq!(state.mode, ArchiveMode::Read);
        Ok(Self { state })
    }

    /// Open an encrypted archive with the supplied password
    /// (mirrors [`Archive::open_encrypted`]).
    pub fn open_encrypted(path: impl AsRef<Path>, password: impl AsRef<str>) -> Result<Self> {
        let state = ArchiveState::open_encrypted(path, password)?;
        // R0076-0084: assert read-mode in every typed constructor so a
        // future drift in the legacy facade can't slip through unnoticed.
        debug_assert_eq!(state.mode, ArchiveMode::Read);
        Ok(Self { state })
    }

    /// Open an archive that begins at a non-zero byte offset
    /// (mirrors [`Archive::open_at_offset`]).
    #[cfg(feature = "sfx")]
    pub fn open_at_offset(path: impl AsRef<Path>, offset: u64) -> Result<Self> {
        let state = ArchiveState::open_at_offset(path, offset)?;
        debug_assert_eq!(state.mode, ArchiveMode::Read);
        Ok(Self { state })
    }

    /// Open a self-extracting archive (mirrors
    /// [`Archive::open_sfx`]).
    #[cfg(feature = "sfx")]
    pub fn open_sfx(path: impl AsRef<Path>) -> Result<Self> {
        let state = ArchiveState::open_sfx(path)?;
        debug_assert_eq!(state.mode, ArchiveMode::Read);
        Ok(Self { state })
    }

    /// On-disk path the archive was opened from.
    pub fn path(&self) -> &Path {
        self.state.path()
    }

    /// Detected archive format.
    pub fn format(&self) -> ArchiveFormat {
        self.state.format()
    }

    /// List every entry's metadata.
    pub fn list_files(&self) -> Result<&[ArchiveEntry]> {
        self.state.list_files()
    }

    /// Names whose raw ZIP records make listing coverage ambiguous.
    ///
    /// Returns sorted, unique normalized paths. A nonempty result means that
    /// callers cannot rely on [`Self::list_files`] for complete member coverage
    /// and must reject that listing if they need it. Distinct raw names that merely
    /// normalize to the same path remain separate listing entries and are
    /// not reported here. Other backends preserve their records and return
    /// an empty vector.
    ///
    /// ZIP inspection reads directory/local-header metadata only, never
    /// payload bytes, and needs no password. It reuses the handle's cached
    /// directory index; the first call costs O(directory records), subsequent
    /// calls only copy and sort the affected names. This is not an integrity
    /// check or a general archive-validity check.
    ///
    /// # Errors
    ///
    /// ZIP metadata errors propagate. If omitted records cannot be attributed
    /// to listed names, returns [`ArchiveError::OperationBlocked`] rather than
    /// an incomplete answer; `list_files()` also refuses that archive.
    pub fn collapsed_names(&self) -> Result<Vec<String>> {
        self.state.collapsed_names()
    }

    /// Extract every file to `options.destination`.
    pub fn extract_all(&self, options: ExtractionOptions) -> Result<ResultWithWarnings<()>> {
        self.state.extract_all(options)
    }

    /// Take the advisories the backend produced while reading this archive.
    /// See [`Archive::take_backend_warnings`].
    pub fn take_backend_warnings(&self) -> Vec<crate::error::ArchiveWarning> {
        self.state.take_backend_warnings()
    }

    /// Extract `file_path` into memory.
    pub fn extract_to_memory(&self, file_path: &str) -> Result<Vec<u8>> {
        self.state.extract_to_memory(file_path)
    }

    /// Extract `file_path` as a streaming reader under an explicit
    /// [`StreamBound`] (mirrors [`Archive::extract_to_stream`]).
    pub fn extract_to_stream(
        &self,
        file_path: &str,
        bound: StreamBound,
    ) -> Result<StreamingExtractor> {
        self.state.extract_to_stream(file_path, bound)
    }

    /// Cheap probe: parse the archive's directory / TOC and report
    /// whether this handle points at a usable archive (mirrors
    /// [`Archive::validate`]).
    ///
    /// [`ReadArchive::open`] builds a handle without parsing, so `open`
    /// returning `Ok` does not mean the input is a valid archive —
    /// parsing happens on the first content-touching call (AD 0052,
    /// first-operation validation; libarchive-backed formats are the
    /// eager exception). This forces that parse now.
    ///
    /// **Not** [`ReadArchive::validate_integrity`]: that one decodes and
    /// checksums every entry's payload (`O(uncompressed bytes)`, returns
    /// a [`ValidationReport`]), whereas this reads metadata only
    /// (`O(entries)`, returns `Ok(())`). The names are distinct because
    /// the costs differ by orders of magnitude. Also cheap in the
    /// absolute sense: the parse is memoised (AD 0065), so a following
    /// [`ReadArchive::list_files`] is served from the cache instead of
    /// parsing a second time.
    pub fn validate(&self) -> Result<()> {
        self.state.validate()
    }

    /// Walk every file entry and report integrity failures.
    ///
    /// Decodes **every payload** — see [`ReadArchive::validate`] for the
    /// cheap metadata-only well-formedness probe.
    pub fn validate_integrity(&self) -> Result<ValidationReport> {
        self.state.validate_integrity()
    }

    /// Detect the archive's multipart layout (typed return per
    /// R0075-0083).
    pub fn multipart_layout(&self) -> Result<MultipartLayout> {
        self.state.multipart_layout()
    }

    /// The typed volume-set report, including what is *wrong* with the set
    /// (mirrors [`Archive::volume_set_report`]).
    ///
    /// [`Self::multipart_layout`] answers "which files", this answers "which
    /// files, and what is missing or duplicated among them". Reach for it when
    /// a shorter-than-expected part list needs explaining.
    pub fn volume_set_report(&self) -> Result<crate::format::multipart::VolumeSetReport> {
        self.state.volume_set_report()
    }

    /// The volume files this archive actually consumed, in the order they
    /// were read, open member first.
    ///
    /// Where [`Self::volume_set_report`] answers "which files are *named*
    /// like this archive's volumes", this answers "which files did the
    /// archive *read*" — the set a caller may move or delete as a unit
    /// without touching a byte nobody read. The two differ exactly when it
    /// matters: today's `backup.part1..3.rar` beside a `backup.part4.rar`
    /// left over from an older, longer run is a four-volume `Complete` set by
    /// name and three consumed volumes here; a healthy single `x.part1.rar`
    /// beside a stray `x.part3.rar` is `Incomplete` by name and one consumed
    /// volume here.
    ///
    /// # How each format knows
    ///
    /// - **RAR / RAR5** — the open member plus every volume UnRAR reported
    ///   opening (`UCM_CHANGEVOLUME[W]` with `RAR_VOL_NOTIFY`) during the
    ///   listing walk, in open order. UnRAR follows the archive's own headers
    ///   — it moves to the next volume only when the current one ends with
    ///   the next-volume flag — so a volume past the real last one is never
    ///   opened. A handle opened on a middle volume reads forward from it, so
    ///   that volume is first and the ones before it are not listed.
    /// - **7z** — the shortest prefix of the numbered chain (`.001`,
    ///   `.002`, …) whose cumulative length reaches the end the start header
    ///   declares (`32 + next_header_offset + next_header_size`). Volumes
    ///   past it are not opened or joined. The chain begins at `.001`,
    ///   which carries the start header and is the volume a handle is
    ///   opened on — a later part has no 7z signature to open by. A `.001`
    ///   with no other numbered sibling is an ordinary single-file archive.
    /// - **Every other format, and any single-file archive** — just
    ///   [`Self::path`].
    ///
    /// # When the answer is complete
    ///
    /// The volumes are recorded by the listing parse, so the list is
    /// complete once that parse has succeeded: after [`Self::list_files`]
    /// (or [`Self::validate`], which forces the same memoised parse) returns
    /// `Ok`. From then on it is never empty.
    ///
    /// Before that — and after a listing that failed — it is **empty**: not
    /// known yet, which must not be mistaken for "the set is just the open
    /// member". Call [`Self::list_files`] first and treat its error as the
    /// answer when it fails.
    ///
    /// # When the listing fails instead
    ///
    /// The listing fails, rather than this list coming back short, when the
    /// archive needs a volume it cannot have. That error is
    /// [`ArchiveError::MissingVolume`](crate::ArchiveError::MissingVolume)
    /// for both formats: UnRAR asked for a volume it could not open, or a 7z
    /// chain runs out before its declared end (a hole, or a set truncated at
    /// its tail). Its `volume` field names the volume when one path does —
    /// the name UnRAR asked for, or the path the next 7z volume would have —
    /// and is `None` when UnRAR's request carried no readable name, when
    /// UnRAR failed without asking (a directory stands at the next volume's
    /// name), and when the next 7z volume number is claimed by more than one
    /// file.
    ///
    /// Two related refusals are not `MissingVolume`, or not always. A
    /// numbered 7z set (more than one `.NNN` file) whose start header
    /// declares no usable end — zeroed, or failing its CRC — is refused
    /// rather than joined by name: as `MissingVolume` when the names show a
    /// gap, as `Format` when they do not. And a multi-volume RAR SFX whose
    /// payload had to be staged to a temporary copy (its outer name has no
    /// executable extension) reports `Unsupported`, not a missing volume: a
    /// set cannot be followed from a copy.
    ///
    /// # How the paths are spelled
    ///
    /// The open member is [`Self::path`] as given. Every other volume is in
    /// the same directory, written in the same form — absolute or relative —
    /// with its file name as the directory lists it, so a volume UnRAR
    /// opened under a case-folded name (an `X.PART1.EXE` asks for
    /// `X.PART2.rar` where `X.PART2.RAR` is listed) is reported under its
    /// listed name. Compare with [`Self::volume_set_report`] by file name:
    /// for a bare relative path such as `x.part1.rar`, the name report
    /// spells the siblings through `./`.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::v2::ReadArchive;
    ///
    /// let archive = ReadArchive::open("backup.part1.rar")?;
    /// archive.list_files()?; // the walk that opens the volumes
    /// for volume in archive.consumed_volumes() {
    ///     println!("read {}", volume.display());
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    pub fn consumed_volumes(&self) -> Vec<PathBuf> {
        self.state.consumed_volumes()
    }

    /// Compute the archive's content-multiset digest.
    pub fn calculate_manifest_digest(&self) -> Result<String> {
        self.state.calculate_manifest_digest()
    }

    /// Probe whether the archive uses encryption (best-effort).
    pub fn is_encrypted(&self) -> Result<bool> {
        self.state.is_encrypted()
    }

    /// Detect whether `path` is a self-extracting archive (mirrors
    /// the static [`Archive::detect_sfx`] helper, exposed here for
    /// API symmetry with the typed handle).
    #[cfg(feature = "sfx")]
    pub fn detect_sfx(path: impl AsRef<Path>) -> Result<SfxDetectionResult> {
        ArchiveState::detect_sfx(path)
    }

    // ── Parity additions (R0076-0085): full read surface ────────────

    /// Open a self-extracting archive while observing — and optionally
    /// cancelling — the payload-staging copy (mirrors
    /// [`Archive::open_with_sfx_progress`]).
    #[cfg(feature = "sfx")]
    pub fn open_with_sfx_progress(
        path: impl AsRef<Path>,
        progress: Option<SfxStagingProgress>,
    ) -> Result<Self> {
        let state = ArchiveState::open_with_sfx_progress(path, progress)?;
        debug_assert_eq!(state.mode, ArchiveMode::Read);
        Ok(Self { state })
    }

    /// Extract the executable stub from an SFX archive for analysis
    /// (mirrors the static [`Archive::extract_stub`]).
    #[cfg(feature = "sfx")]
    pub fn extract_stub(path: impl AsRef<Path>, detection: &SfxDetectionResult) -> Result<Vec<u8>> {
        ArchiveState::extract_stub(path, detection)
    }

    /// Pure extension-derived format guess (mirrors
    /// [`Archive::extension_format`]). Compare against
    /// [`ReadArchive::format`] to detect extension/content mismatches.
    pub fn extension_format(&self) -> Option<ArchiveFormat> {
        self.state.extension_format()
    }

    /// Whether the archive uses solid compression (mirrors
    /// [`Archive::is_solid`]).
    pub fn is_solid(&self) -> Result<bool> {
        self.state.is_solid()
    }

    /// Whether the archive carries a recovery record — RAR/RAR5 only
    /// (mirrors [`Archive::has_recovery_record`]).
    pub fn has_recovery_record(&self) -> Result<bool> {
        self.state.has_recovery_record()
    }

    /// Recovery-record percentage when present — RAR/RAR5 only
    /// (mirrors [`Archive::recovery_percentage`]).
    ///
    /// `u16` rather than `u8` since 0.5.0: RAR 6.10 raised the ceiling to
    /// 1000% and encodes it as a vint, so anything above 255 used to come
    /// back as `None` — the record present, its percentage "undeterminable"
    /// — for a number sitting in plain sight in the header. See
    /// [`Archive::recovery_percentage`] for the range and the RAR4 caveat.
    pub fn recovery_percentage(&self) -> Result<Option<u16>> {
        self.state.recovery_percentage()
    }

    /// Count of entries in the archive (mirrors
    /// [`Archive::entry_count`]).
    pub fn entry_count(&self) -> Result<usize> {
        self.state.entry_count()
    }

    /// Find the first entry matching `path` (mirrors
    /// [`Archive::find_entry`]).
    pub fn find_entry(&self, path: &str) -> Result<Option<ArchiveEntry>> {
        self.state.find_entry(path)
    }

    /// Find every entry matching `path` (mirrors
    /// [`Archive::find_entries`]).
    pub fn find_entries(&self, path: &str) -> Result<Vec<ArchiveEntry>> {
        self.state.find_entries(path)
    }

    /// Owned, uncached listing for safety-limit pre-checks (mirrors
    /// [`Archive::list_files_for_limits`]).
    pub fn list_files_for_limits(&self) -> Result<Vec<ArchiveEntry>> {
        self.state.list_files_for_limits()
    }

    /// Archive-level CRC32 summary (mirrors
    /// [`Archive::calculate_archive_crc`]).
    pub fn calculate_archive_crc(&self) -> Result<u32> {
        self.state.calculate_archive_crc()
    }

    /// Decode selected regular files once, returning measured sizes and CRC32s
    /// keyed by listing ID. By default selects every file lacking a header CRC32.
    ///
    /// The operation creates no temporary files and retains only a chunk buffer
    /// plus per-member results. Backend decoder dictionaries and metadata remain
    /// backend allocations. Solid archives may decode unselected preceding members;
    /// no requested member is restarted in a separate payload pass.
    ///
    /// Preflight failures (invalid IDs, non-files, listing or metadata policy
    /// failures) return `Err`. Once the traversal starts, inspect the report:
    /// member failures are ID-keyed; container failures, cancellation and runtime
    /// limits are pass errors. The first failure stops the walk and leaves explicit
    /// unvisited IDs. A successful selection does not validate unselected members.
    ///
    /// Limits cover the full listing count and selected payload sizes/ratios,
    /// both declared and measured. Known declared sizes must match the decode.
    /// `max_sfx_payload_size` is an opening/staging limit and is not applied
    /// retroactively to this already-open handle. Cancellation is
    /// checked before listing, between members and at decoded chunk boundaries;
    /// native header/skip calls and decoder setup may not be interruptible.
    ///
    /// ```no_run
    /// use unified_archive::{MemberFingerprintOptions, Result};
    /// use unified_archive::v2::ReadArchive;
    /// # fn example() -> Result<()> {
    /// let archive = ReadArchive::open("backup.tar.gz")?;
    /// let report = archive.resolve_member_fingerprints(MemberFingerprintOptions::default())?;
    /// assert!(report.is_success(), "incomplete fingerprint report: {report:?}");
    /// for (id, result) in report.entries() {
    ///     let fingerprint = result.as_ref().expect("success checked above");
    ///     println!("{id}: {:08x}, {} bytes", fingerprint.crc32(), fingerprint.size());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn resolve_member_fingerprints(
        &self,
        options: crate::MemberFingerprintOptions,
    ) -> Result<crate::MemberFingerprintReport> {
        crate::member_fingerprints::resolve(&self.state, options)
    }

    /// Content-multiset digest plus total uncompressed size (mirrors
    /// [`Archive::calculate_content_multiset_digest_and_size`]).
    ///
    /// The size term is a [`SizedContentTotal`], not a `u64`: it may not
    /// cover every entry, because raw `.gz`/`.bz2`/`.xz` members and
    /// libarchive entries with an unset size field declare no size
    /// (OI-0001-007). The typed handle mirrors the facade exactly rather
    /// than flattening it — a `u64` here would reintroduce the silent
    /// undercount on the very surface v2 callers are being pointed at.
    pub fn calculate_content_multiset_digest_and_size(
        &self,
    ) -> Result<(String, SizedContentTotal)> {
        self.state.calculate_content_multiset_digest_and_size()
    }

    /// Legacy manifest-summary shim (mirrors
    /// [`Archive::calculate_manifest_summary`], including its 0.5.0 move
    /// to [`SizedContentTotal`] — see that method for why the shim did
    /// not keep its `u64` for source-compat).
    pub fn calculate_manifest_summary(&self) -> Result<(String, SizedContentTotal)> {
        self.state.calculate_manifest_summary()
    }

    /// Untyped multipart detection (mirrors
    /// [`Archive::detect_multipart`]). Prefer
    /// [`ReadArchive::multipart_layout`] for new code.
    pub fn detect_multipart(&self) -> Result<(bool, Vec<PathBuf>)> {
        self.state.detect_multipart()
    }

    /// Surface symlink/hardlink warnings without extracting (mirrors
    /// [`Archive::check_symlinks`]).
    pub fn check_symlinks(&self) -> Result<Vec<ArchiveWarning>> {
        self.state.check_symlinks()
    }

    /// Extract a single file to `options.destination` (mirrors
    /// [`Archive::extract_file`]).
    pub fn extract_file(&self, file_path: &str, options: ExtractionOptions) -> Result<()> {
        self.state.extract_file(file_path, options)
    }

    /// Extract a name-selected subset to disk (mirrors
    /// [`Archive::extract_files`]).
    pub fn extract_files(
        &self,
        paths: &[&str],
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>> {
        self.state.extract_files(paths, options)
    }

    /// Extract an id-selected subset to disk, preserving entry
    /// identity across duplicate paths (mirrors
    /// [`Archive::extract_by_ids`]).
    ///
    /// This is also the typed handle's route to an entry whose archived
    /// name is not valid UTF-8; see [`Archive::extract_by_ids`] for why
    /// that is the supported answer and what it does not promise.
    pub fn extract_by_ids(
        &self,
        ids: &[usize],
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>> {
        self.state.extract_by_ids(ids, options)
    }

    /// Extract entries matching `predicate` in a single pass (mirrors
    /// [`Archive::extract_some`]).
    pub fn extract_some<F>(
        &self,
        predicate: F,
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>>
    where
        F: FnMut(&ArchiveEntry) -> bool,
    {
        self.state.extract_some(predicate, options)
    }

    /// Alias for [`ReadArchive::extract_some`] (mirrors
    /// [`Archive::extract_filtered`]).
    pub fn extract_filtered<F>(
        &self,
        predicate: F,
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>>
    where
        F: FnMut(&ArchiveEntry) -> bool,
    {
        self.state.extract_filtered(predicate, options)
    }

    /// Extract a single file into memory honoring `options` (mirrors
    /// [`Archive::extract_to_memory_with_options`]).
    pub fn extract_to_memory_with_options(
        &self,
        file_path: &str,
        options: &ExtractionOptions,
    ) -> Result<Vec<u8>> {
        self.state
            .extract_to_memory_with_options(file_path, options)
    }

    /// Streaming read honoring `options` under an explicit
    /// [`StreamBound`] (mirrors
    /// [`Archive::extract_to_stream_with_options`]).
    pub fn extract_to_stream_with_options(
        &self,
        file_path: &str,
        options: &ExtractionOptions,
        bound: StreamBound,
    ) -> Result<StreamingExtractor> {
        self.state
            .extract_to_stream_with_options(file_path, options, bound)
    }
}

// ───────────────────────────────────────────────────────────────────
// WriteArchive — typed write-mode handle with consuming finish.
// ───────────────────────────────────────────────────────────────────

/// Write-mode archive handle (D2 / R0068-0027 / AD 0053).
///
/// Constructed via [`WriteArchive::create`] and the per-format
/// helpers. The terminal operation is [`WriteArchive::finish`],
/// which **consumes** the handle — there is no "did I forget to
/// finalise?" race window because the type is gone afterwards.
///
/// `finish()` is the durable, **error-surfacing** commit path
/// (R0076-0088): it is the only way to learn whether the final flush
/// succeeded. Dropping a `WriteArchive` without `finish()` still runs
/// a best-effort finalize — the underlying writer is flushed and its
/// resources released rather than leaked — but any error is swallowed
/// behind a single stderr warning. The typed handle is the sole
/// finalization owner: the inner [`Archive`]'s legacy `Drop`-finalize
/// is suppressed so finalization, and its warning, happen exactly once.
pub struct WriteArchive {
    state: Option<ArchiveState>,
}

impl WriteArchive {
    /// Create a new archive with the supplied options.
    pub fn create(path: impl AsRef<Path>, options: CompressionOptions) -> Result<Self> {
        let state = ArchiveState::create(path, options)?;
        Ok(Self { state: Some(state) })
    }

    /// Create a ZIP archive (mirrors [`Archive::create_zip`]).
    pub fn create_zip(path: impl AsRef<Path>, opts: ZipCompressionOptions) -> Result<Self> {
        let state = ArchiveState::create_zip(path, opts)?;
        Ok(Self { state: Some(state) })
    }

    /// Create a 7-Zip archive (mirrors
    /// [`Archive::create_seven_zip`]).
    pub fn create_seven_zip(
        path: impl AsRef<Path>,
        opts: SevenZCompressionOptions,
    ) -> Result<Self> {
        let state = ArchiveState::create_seven_zip(path, opts)?;
        Ok(Self { state: Some(state) })
    }

    /// Create a libarchive-backed archive (mirrors
    /// [`Archive::create_libarchive`]).
    pub fn create_libarchive(
        path: impl AsRef<Path>,
        opts: LibarchiveCompressionOptions,
    ) -> Result<Self> {
        let state = ArchiveState::create_libarchive(path, opts)?;
        Ok(Self { state: Some(state) })
    }

    fn state_mut(&mut self) -> &mut ArchiveState {
        self.state
            .as_mut()
            .expect("WriteArchive has been finished; this is a logic bug")
    }

    fn state_ref(&self) -> &ArchiveState {
        self.state
            .as_ref()
            .expect("WriteArchive has been finished; this is a logic bug")
    }

    /// On-disk path of the output archive.
    pub fn path(&self) -> &Path {
        self.state_ref().path()
    }

    /// Output archive format.
    pub fn format(&self) -> ArchiveFormat {
        self.state_ref().format()
    }

    /// Add a file to the archive from in-memory bytes.
    pub fn add_file_from_data(&mut self, archive_path: &str, data: &[u8]) -> Result<()> {
        self.state_mut().add_file_from_data(archive_path, data)
    }

    /// Add a file to the archive from a filesystem path.
    pub fn add_file_from_path(&mut self, fs_path: impl AsRef<Path>) -> Result<()> {
        self.state_mut().add_file_from_path(fs_path)
    }

    /// Add a file to the archive from a filesystem path with a
    /// custom archive-internal name.
    pub fn add_file_from_path_as(
        &mut self,
        fs_path: impl AsRef<Path>,
        archive_path: &str,
    ) -> Result<()> {
        self.state_mut()
            .add_file_from_path_as(fs_path, archive_path)
    }

    /// Add a directory entry to the archive.
    pub fn add_directory(&mut self, archive_path: &str) -> Result<()> {
        self.state_mut().add_directory(archive_path)
    }

    /// Add a directory and all its contents recursively (mirrors
    /// [`Archive::add_directory_recursive`]). R0076-0086.
    pub fn add_directory_recursive(&mut self, fs_path: impl AsRef<Path>) -> Result<()> {
        self.state_mut().add_directory_recursive(fs_path)
    }

    /// Number of entries the writer has emitted so far (write-progress
    /// count; mirrors [`Archive::entry_count`] in Write mode).
    pub fn entry_count(&self) -> Result<usize> {
        self.state_ref().entry_count()
    }

    /// Finalise the archive and return its on-disk path. This
    /// consumes the handle — calling any method on it afterwards is
    /// a compile error.
    pub fn finish(mut self) -> Result<PathBuf> {
        let state = self
            .state
            .take()
            .expect("WriteArchive has already been finished");
        let path = state.path().to_path_buf();
        state.finish()?;
        Ok(path)
    }

    /// Alias for [`Self::finish`]; kept for source-compat with
    /// callers that prefer the "close" verb.
    pub fn close(self) -> Result<PathBuf> {
        self.finish()
    }
}

impl Drop for WriteArchive {
    fn drop(&mut self) {
        // R0076-0088: single finalization owner. `finish()` is the
        // durable, error-surfacing commit path; a `WriteArchive`
        // dropped without it runs a best-effort finalize HERE — so the
        // libarchive write handle is freed and the ZIP central
        // directory flushed rather than leaked — emits exactly one
        // warning, and (via `finalize_write_on_drop` marking the inner
        // handle finalized) suppresses the inner `Archive`'s own
        // `Drop`-finalize so finalization never happens twice.
        if let Some(state) = self.state.as_mut() {
            let path = state.path().to_path_buf();
            match state.finalize_write_on_drop() {
                Ok(()) => eprintln!(
                    "unified-archive: WriteArchive for `{}` dropped without finish() — a \
                     best-effort finalize ran, but commit errors are not surfaced this way. \
                     Call WriteArchive::finish() for a checked, durable commit.",
                    path.display()
                ),
                Err(e) => eprintln!(
                    "unified-archive: WriteArchive for `{}` dropped without finish() and the \
                     best-effort finalize failed: {e}. The archive may be incomplete; call \
                     WriteArchive::finish() to surface this error explicitly.",
                    path.display()
                ),
            }
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// ModifyArchive — typed modify-mode handle.
// ───────────────────────────────────────────────────────────────────

/// Modify-mode archive handle (D2 / R0068-0027 / AD 0053).
///
/// Holds an exclusive advisory lock on the archive path for the
/// lifetime of the handle (MADR-0009 / MADR-0016). The terminal operation
/// is [`ModifyArchive::commit_changes`], which **consumes** the
/// handle and writes a new archive atomically over the original.
/// Drops without `commit_changes` leave the original archive on disk
/// unchanged — there is no auto-commit boundary at Drop.
///
/// Callers that want to validate their queued operations without
/// throwing the handle away on rejection use
/// [`ModifyArchive::try_commit_changes`] (R0075-0039), which runs
/// the same dup-path namespace check + ZIP source-extras
/// cross-check that `commit_changes` performs at its pre-write gate.
pub struct ModifyArchive {
    state: Option<ArchiveState>,
}

impl ModifyArchive {
    /// Open `path` for modification with default options.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let state = ArchiveState::modify(path)?;
        Ok(Self { state: Some(state) })
    }

    /// Open `path` for modification with the supplied options
    /// (compression overrides, backup policy, metadata-preservation
    /// flags).
    pub fn open_with_options(path: impl AsRef<Path>, opts: ModificationOptions) -> Result<Self> {
        let state = ArchiveState::modify_with_options(path, opts)?;
        Ok(Self { state: Some(state) })
    }

    fn state_mut(&mut self) -> &mut ArchiveState {
        self.state
            .as_mut()
            .expect("ModifyArchive has been committed; this is a logic bug")
    }

    fn state_ref(&self) -> &ArchiveState {
        self.state
            .as_ref()
            .expect("ModifyArchive has been committed; this is a logic bug")
    }

    /// On-disk path of the archive being modified.
    pub fn path(&self) -> &Path {
        self.state_ref().path()
    }

    /// Format of the archive being modified.
    pub fn format(&self) -> ArchiveFormat {
        self.state_ref().format()
    }

    /// Queue an entry addition from in-memory bytes.
    pub fn add_entry(&mut self, archive_path: &str, data: &[u8]) -> Result<()> {
        self.state_mut().add_entry(archive_path, data)
    }

    /// Queue an entry addition by reading from a filesystem path.
    pub fn add_entry_from_path(&mut self, archive_path: &str, fs_path: &Path) -> Result<()> {
        self.state_mut().add_entry_from_path(archive_path, fs_path)
    }

    /// Queue an entry addition from an arbitrary reader (mirrors
    /// [`Archive::add_entry_from_reader`]). `size: Some(n)` is trusted
    /// as the declared size; `None` triggers bounded tempfile staging.
    /// R0076-0087.
    pub fn add_entry_from_reader<R>(
        &mut self,
        archive_path: &str,
        reader: R,
        size: Option<u64>,
    ) -> Result<()>
    where
        R: std::io::Read + Send + 'static,
    {
        self.state_mut()
            .add_entry_from_reader(archive_path, reader, size)
    }

    /// Queue a directory-entry addition.
    pub fn add_directory_entry(&mut self, archive_path: &str) -> Result<()> {
        self.state_mut().add_directory_entry(archive_path)
    }

    /// Queue an entry replacement from in-memory bytes (mirrors
    /// [`Archive::replace_entry`]). A path with no match silently adds.
    /// R0076-0087.
    pub fn replace_entry(&mut self, archive_path: &str, data: &[u8]) -> Result<()> {
        self.state_mut().replace_entry(archive_path, data)
    }

    /// Queue an entry replacement from a filesystem path (mirrors
    /// [`Archive::replace_entry_from_path`]). R0076-0087.
    pub fn replace_entry_from_path(&mut self, archive_path: &str, fs_path: &Path) -> Result<()> {
        self.state_mut()
            .replace_entry_from_path(archive_path, fs_path)
    }

    /// Queue an entry replacement from an arbitrary reader (mirrors
    /// [`Archive::replace_entry_from_reader`]); size contract matches
    /// [`ModifyArchive::add_entry_from_reader`]. R0076-0087.
    pub fn replace_entry_from_reader<R>(
        &mut self,
        archive_path: &str,
        reader: R,
        size: Option<u64>,
    ) -> Result<()>
    where
        R: std::io::Read + Send + 'static,
    {
        self.state_mut()
            .replace_entry_from_reader(archive_path, reader, size)
    }

    /// List the source archive's entries (mirrors
    /// [`Archive::list_files`]). Needed to discover the
    /// [`ArchiveEntry::id`]s that [`ModifyArchive::remove_entry_by_id`]
    /// consumes.
    pub fn list_files(&self) -> Result<&[ArchiveEntry]> {
        self.state_ref().list_files()
    }

    /// Count entries in the source archive (mirrors
    /// [`Archive::entry_count`]).
    pub fn entry_count(&self) -> Result<usize> {
        self.state_ref().entry_count()
    }

    /// Find the first source entry matching `path` (mirrors
    /// [`Archive::find_entry`]).
    pub fn find_entry(&self, path: &str) -> Result<Option<ArchiveEntry>> {
        self.state_ref().find_entry(path)
    }

    /// Find every source entry matching `path` (mirrors
    /// [`Archive::find_entries`]); pair the returned ids with
    /// [`ModifyArchive::remove_entry_by_id`] to target one occurrence.
    pub fn find_entries(&self, path: &str) -> Result<Vec<ArchiveEntry>> {
        self.state_ref().find_entries(path)
    }

    /// Queue an entry removal by archive-internal path. Returns the
    /// number of entries marked for removal (1 for unique paths,
    /// possibly more for archives with duplicate-named entries).
    pub fn remove_entry(&mut self, archive_path: &str) -> Result<usize> {
        self.state_mut().remove_entry(archive_path)
    }

    /// Queue an entry removal by stable per-listing entry id.
    pub fn remove_entry_by_id(&mut self, id: usize) -> Result<()> {
        self.state_mut().remove_entry_by_id(id)
    }

    /// Drop every queued operation without touching the archive.
    pub fn clear_operations(&mut self) -> Result<()> {
        self.state_mut().clear_operations()
    }

    /// Number of operations currently queued.
    pub fn pending_operations(&self) -> Result<usize> {
        self.state_ref().pending_operations()
    }

    /// **R0075-0039**: dry-run validation — confirm the queued
    /// operations would pass `commit_changes`'s pre-write gates
    /// without touching the filesystem.
    ///
    /// Runs the dup-path namespace check (R0069-0062) and, for ZIP
    /// archives, the source-extras cross-check (R0069-0064 /
    /// R0075-0034). I/O errors during the cross-check (corrupt
    /// source archive) surface as the underlying error.
    ///
    /// On success the handle is unchanged — the queued operations
    /// remain ready for a real `commit_changes`. On failure the
    /// caller can drop / reset operations / retry without the
    /// handle replacement that the legacy consuming `commit_changes`
    /// requires on rejection.
    pub fn try_commit_changes(&mut self) -> Result<()> {
        let state = self.state_ref();
        let modifications = state.modifications.as_ref().ok_or_else(|| {
            crate::ArchiveError::operation_blocked(
                crate::error::ops::COMMIT_CHANGES,
                "No modification tracker — handle is not in modify mode",
            )
        })?;
        state.validate_pending_commit(modifications).map(|_| ())
    }

    /// Apply every queued operation. **Consumes** the handle and the
    /// advisory lock; the original archive is replaced atomically
    /// with the new one. On failure the original is left intact and
    /// the handle is gone — call [`ModifyArchive::open`] again to
    /// retry.
    pub fn commit_changes(mut self) -> Result<()> {
        let state = self
            .state
            .take()
            .expect("ModifyArchive has already been committed");
        state.commit_changes()
    }
}

// `ModifyArchive` deliberately has NO Drop warning — the original
// archive is still on disk if the handle is dropped without commit.
// Compare `WriteArchive::Drop`, which leaves a partially-written
// new archive and warns the user.

// ───────────────────────────────────────────────────────────────────
// Tests
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(feature = "zip-write"))]
    use crate::ArchiveError;
    // Only the tests construct write options here, so this import
    // lives in the test module rather than at module scope, where it
    // would be dead in the lib build.
    use crate::options::WritableFormat;

    fn unique_dest(prefix: &str, ext: &str) -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("{prefix}_{nonce}.{ext}"))
    }

    #[test]
    fn read_archive_lists_zip_fixture() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/test.zip");
        let r = ReadArchive::open(&path).expect("open");
        let entries = r.list_files().expect("list");
        assert!(!entries.is_empty());
        assert_eq!(r.format(), ArchiveFormat::Zip);
    }

    #[cfg(all(feature = "sevenzip", feature = "integrity"))]
    #[test]
    fn sevenz_manifest_digest_preserves_payload_error_types() {
        use crate::ArchiveError;
        use sevenz_rust2::{ArchiveEntry, ArchiveWriter, EncoderMethod, Password};

        // Exercise the public digest's payload fallback even though these
        // fixtures already carry stored CRCs. Keep the backend and listing
        // IDs from the actual archive and only remove the cached checksums.
        fn payload_digest_error(mut archive: ReadArchive) -> ArchiveError {
            let mut listing = archive.list_files().unwrap().to_vec();
            for entry in &mut listing {
                entry.crc32 = None;
            }
            archive.state.entry_cache.take();
            archive
                .state
                .entry_cache
                .set(std::sync::Arc::new(listing))
                .expect("replace the test listing");
            archive
                .calculate_manifest_digest()
                .expect_err("the digest must report the payload error")
        }

        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let deflate = ReadArchive::open(fixtures.join("test_deflate_solid.7z")).unwrap();
        assert!(matches!(
            payload_digest_error(deflate),
            ArchiveError::CodecUnavailable { codec, .. } if codec == "DEFLATE"
        ));

        let temp = tempfile::tempdir().unwrap();
        let encrypted = temp.path().join("encrypted.7z");
        let mut writer = ArchiveWriter::create(&encrypted).unwrap();
        writer.set_encrypt_header(false);
        writer.set_content_methods(vec![
            sevenz_rust2::encoder_options::AesEncoderOptions::new(Password::from("correct")).into(),
            EncoderMethod::LZMA2.into(),
        ]);
        writer
            .push_archive_entry(ArchiveEntry::new_file("data.txt"), Some(&b"test data"[..]))
            .unwrap();
        writer.finish().unwrap();
        let wrong = ReadArchive::open_encrypted(&encrypted, "wrong").unwrap();
        assert!(matches!(
            payload_digest_error(wrong),
            ArchiveError::Password { .. }
        ));

        let source = fixtures.join("test_split_whole.7z");
        let parsed = sevenz_rust2::Archive::open(&source).unwrap();
        assert!(parsed.pack_sizes()[0] > 200);
        let mut bytes = std::fs::read(source).unwrap();
        const SIGNATURE_LEN: u64 = 32;
        bytes[(SIGNATURE_LEN + parsed.pack_pos() + 200) as usize] ^= 0x55;
        let damaged = temp.path().join("damaged.7z");
        std::fs::write(&damaged, bytes).unwrap();
        let corrupt = ReadArchive::open(&damaged).unwrap();
        assert!(matches!(
            payload_digest_error(corrupt),
            ArchiveError::Corruption { .. }
        ));
    }

    #[cfg(not(feature = "zip-write"))]
    #[test]
    fn disabled_zip_writer_refuses_creation_without_touching_output() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("disabled.zip");
        for existing in [false, true] {
            if existing {
                std::fs::write(&path, b"keep existing bytes").unwrap();
            }
            let err = WriteArchive::create_zip(&path, ZipCompressionOptions::new())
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

    #[cfg(not(feature = "zip-write"))]
    #[test]
    fn disabled_zip_writer_refuses_commit_and_preserves_original() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("original.zip");
        crate::test_utils::write_zip_fixture(&path, &[("seed.txt", b"original")]);
        let before = std::fs::read(&path).unwrap();
        let mut modify = ModifyArchive::open(&path).unwrap();
        modify.add_entry("added.txt", b"new").unwrap();
        modify.try_commit_changes().unwrap();
        let err = modify.commit_changes().unwrap_err();
        assert!(matches!(
            err,
            ArchiveError::Unsupported {
                ref operation,
                format: ArchiveFormat::Zip,
                ref details,
            } if operation == "create" && details.as_deref().is_some_and(|text| text.contains("zip-write"))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn write_archive_round_trips_zip() {
        let path = unique_dest("v2_write_zip", "zip");
        let _ = std::fs::remove_file(&path);

        let mut w =
            WriteArchive::create_zip(&path, ZipCompressionOptions::new()).expect("create_zip");
        w.add_file_from_data("hi.txt", b"hello").expect("add_file");
        let final_path = w.finish().expect("finish");
        assert_eq!(final_path, path);

        let r = ReadArchive::open(&path).expect("read back");
        let entries = r.list_files().expect("list");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "hi.txt");

        let _ = std::fs::remove_file(&path);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn write_archive_finish_consumes_handle() {
        // Compile-time test: this `let _ = w.add_file_from_data(...);`
        // after a `w.finish()` would not compile. We can't verify
        // compile failures inline, so just exercise the method
        // dispatch to confirm `finish()` returns the path and the
        // value is moved.
        let path = unique_dest("v2_finish_consume", "zip");
        let _ = std::fs::remove_file(&path);
        let w = WriteArchive::create_zip(&path, ZipCompressionOptions::new()).unwrap();
        let returned = w.finish().unwrap();
        assert_eq!(returned, path);
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn modify_archive_round_trip_zip() {
        // Build a seed archive, open it for modification through the
        // typed handle, queue an addition, commit, verify.
        let path = unique_dest("v2_modify_zip", "zip");
        let _ = std::fs::remove_file(&path);
        {
            let mut w = WriteArchive::create_zip(&path, ZipCompressionOptions::new()).unwrap();
            w.add_file_from_data("seed.txt", b"x").unwrap();
            w.finish().unwrap();
        }

        let mut m = ModifyArchive::open(&path).expect("open for modify");
        m.add_entry("added.txt", b"y").expect("add_entry");
        assert_eq!(m.pending_operations().unwrap(), 1);
        m.commit_changes().expect("commit");

        let r = ReadArchive::open(&path).expect("read back");
        let entries = r.list_files().expect("list");
        let names: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        assert!(names.contains(&"seed.txt"));
        assert!(names.contains(&"added.txt"));

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn modify_archive_try_commit_does_not_write_to_disk() {
        // R0075-0039: try_commit_changes must not mutate the archive.
        let path = unique_dest("v2_modify_try_commit", "zip");
        let _ = std::fs::remove_file(&path);
        crate::test_utils::write_zip_fixture(&path, &[("seed.txt", b"x")]);
        let original_modtime = std::fs::metadata(&path).unwrap().modified().unwrap();
        // Sleep briefly so a write would produce a distinguishable
        // mtime even on coarse-grained filesystems.
        std::thread::sleep(std::time::Duration::from_millis(50));

        let mut m = ModifyArchive::open(&path).expect("open");
        m.add_entry("added.txt", b"y").expect("add_entry");

        // Dry-run validation passes (no dup-path conflicts).
        m.try_commit_changes().expect("try_commit_changes");

        // The on-disk archive is unchanged.
        let new_modtime = std::fs::metadata(&path).unwrap().modified().unwrap();
        assert_eq!(
            original_modtime, new_modtime,
            "try_commit_changes must not write to disk"
        );

        // The handle is still usable — pending operations are still
        // queued and a real commit_changes will apply them.
        assert_eq!(m.pending_operations().unwrap(), 1);
        #[cfg(feature = "zip-write")]
        {
            m.commit_changes().expect("real commit after try");
            let r = ReadArchive::open(&path).expect("read back");
            assert_eq!(r.list_files().unwrap().len(), 2);
        }

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn modify_archive_try_commit_rejects_duplicate_path() {
        // R0075-0039: try_commit_changes surfaces the same dup-path
        // error that a real commit_changes would.
        let path = unique_dest("v2_modify_try_dup", "zip");
        let _ = std::fs::remove_file(&path);
        crate::test_utils::write_zip_fixture(&path, &[("seed.txt", b"x")]);

        let mut m = ModifyArchive::open(&path).expect("open");
        // Queue an addition with the same path as an existing entry,
        // without removing the original — this is the
        // retained-vs-added duplicate that `commit_changes` rejects.
        m.add_entry("seed.txt", b"y").expect("add_entry");

        let result = m.try_commit_changes();
        assert!(
            result.is_err(),
            "Duplicate path 'seed.txt' must surface as Err from try_commit_changes"
        );

        // Handle is still alive; clear and confirm.
        m.clear_operations().expect("clear");
        let _ = std::fs::remove_file(&path);
    }

    // ── Parity additions (OI-0076-004) ──────────────────────────────

    #[test]
    fn read_archive_parity_methods_on_zip() {
        let path = unique_dest("v2_read_parity", "zip");
        let _ = std::fs::remove_file(&path);
        crate::test_utils::write_zip_fixture(
            &path,
            &[("a.txt", b"alpha"), ("b.txt", b"beta"), ("c.log", b"gamma")],
        );
        let r = ReadArchive::open(&path).unwrap();

        // entry_count / find_entry / find_entries / list_files_for_limits
        assert_eq!(r.entry_count().unwrap(), 3);
        assert!(r.find_entry("a.txt").unwrap().is_some());
        assert!(r.find_entry("missing").unwrap().is_none());
        assert_eq!(r.find_entries("b.txt").unwrap().len(), 1);
        assert_eq!(r.list_files_for_limits().unwrap().len(), 3);

        // extract_to_memory_with_options
        let bytes = r
            .extract_to_memory_with_options("a.txt", &ExtractionOptions::default())
            .unwrap();
        assert_eq!(bytes, b"alpha");

        // extract_file to a temp dir
        let dest = unique_dest("v2_read_parity_dest", "d");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).unwrap();
        let fopts = ExtractionOptions {
            destination: dest.clone(),
            ..Default::default()
        };
        r.extract_file("a.txt", fopts).unwrap();
        assert_eq!(std::fs::read(dest.join("a.txt")).unwrap(), b"alpha");

        // extract_some (predicate on extension)
        let dest2 = unique_dest("v2_read_parity_some", "d");
        let _ = std::fs::remove_dir_all(&dest2);
        std::fs::create_dir_all(&dest2).unwrap();
        let sopts = ExtractionOptions {
            destination: dest2.clone(),
            ..Default::default()
        };
        r.extract_some(|e| e.path.ends_with(".txt"), sopts).unwrap();
        assert!(dest2.join("a.txt").exists());
        assert!(dest2.join("b.txt").exists());
        assert!(!dest2.join("c.log").exists());

        // extract_by_ids
        let ids: Vec<usize> = r
            .list_files()
            .unwrap()
            .iter()
            .filter(|e| e.path == "c.log")
            .map(|e| e.id)
            .collect();
        let dest3 = unique_dest("v2_read_parity_ids", "d");
        let _ = std::fs::remove_dir_all(&dest3);
        std::fs::create_dir_all(&dest3).unwrap();
        let iopts = ExtractionOptions {
            destination: dest3.clone(),
            ..Default::default()
        };
        r.extract_by_ids(&ids, iopts).unwrap();
        assert!(dest3.join("c.log").exists());

        // detect_multipart (single archive) + crc + symlink scan
        let (is_multi, parts) = r.detect_multipart().unwrap();
        assert!(!is_multi);
        assert_eq!(parts.len(), 1);
        let _ = r.calculate_archive_crc().unwrap();
        assert!(r.check_symlinks().unwrap().is_empty());
        assert_eq!(r.format(), ArchiveFormat::Zip);

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir_all(&dest);
        let _ = std::fs::remove_dir_all(&dest2);
        let _ = std::fs::remove_dir_all(&dest3);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn write_archive_add_directory_recursive_and_entry_count() {
        let src = unique_dest("v2_recursive_src", "d");
        let _ = std::fs::remove_dir_all(&src);
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("root.txt"), b"r").unwrap();
        std::fs::write(src.join("sub").join("leaf.txt"), b"l").unwrap();

        let path = unique_dest("v2_recursive_zip", "zip");
        let _ = std::fs::remove_file(&path);
        let mut w = WriteArchive::create_zip(&path, ZipCompressionOptions::new()).unwrap();
        w.add_directory_recursive(&src).unwrap();
        // Write-mode entry_count reflects write progress.
        assert!(w.entry_count().unwrap() > 0);
        w.finish().unwrap();

        let r = ReadArchive::open(&path).unwrap();
        let names: Vec<String> = r
            .list_files()
            .unwrap()
            .iter()
            .map(|e| e.path.clone())
            .collect();
        assert!(names.iter().any(|n| n.ends_with("root.txt")));
        assert!(names.iter().any(|n| n.ends_with("leaf.txt")));

        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_file(&path);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn modify_archive_reader_replace_and_source_inspection() {
        let path = unique_dest("v2_modify_parity", "zip");
        let _ = std::fs::remove_file(&path);
        {
            let mut w = WriteArchive::create_zip(&path, ZipCompressionOptions::new()).unwrap();
            w.add_file_from_data("keep.txt", b"keep").unwrap();
            w.add_file_from_data("old.txt", b"old").unwrap();
            w.finish().unwrap();
        }

        let mut m = ModifyArchive::open(&path).unwrap();
        // Source inspection — needed to discover entries/ids before editing.
        assert_eq!(m.entry_count().unwrap(), 2);
        assert!(m.find_entry("keep.txt").unwrap().is_some());
        assert_eq!(m.list_files().unwrap().len(), 2);
        assert_eq!(m.find_entries("old.txt").unwrap().len(), 1);

        // add_entry_from_reader + replace_entry
        m.add_entry_from_reader(
            "reader.txt",
            std::io::Cursor::new(b"from-reader".to_vec()),
            Some(11),
        )
        .unwrap();
        m.replace_entry("old.txt", b"new").unwrap();
        m.commit_changes().unwrap();

        let r = ReadArchive::open(&path).unwrap();
        assert_eq!(r.extract_to_memory("reader.txt").unwrap(), b"from-reader");
        assert_eq!(r.extract_to_memory("old.txt").unwrap(), b"new");
        assert_eq!(r.extract_to_memory("keep.txt").unwrap(), b"keep");

        let _ = std::fs::remove_file(&path);
    }

    #[cfg(feature = "zip-write")]
    #[test]
    fn write_archive_drop_without_finish_best_effort_finalizes_zip() {
        // R0076-0088: dropping without finish() runs a best-effort
        // finalize (single owner, no double-finalize, no leak), so a ZIP
        // is still readable. finish() is the path that SURFACES errors.
        let path = unique_dest("v2_write_drop_zip", "zip");
        let _ = std::fs::remove_file(&path);
        {
            let mut w = WriteArchive::create_zip(&path, ZipCompressionOptions::new()).unwrap();
            w.add_file_from_data("d.txt", b"dropped").unwrap();
            // no finish(): Drop best-effort finalizes and warns once.
        }
        let r = ReadArchive::open(&path).expect("best-effort finalize leaves a readable zip");
        assert_eq!(r.extract_to_memory("d.txt").unwrap(), b"dropped");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn write_archive_drop_without_finish_finalizes_libarchive_tar() {
        // R0076-0088: the libarchive backend has NO Drop of its own, so
        // the typed handle's best-effort finalize is what frees the
        // write handle and closes the archive. Without it the handle
        // would leak and the tar would be truncated/unreadable.
        let path = unique_dest("v2_write_drop_tar", "tar");
        let _ = std::fs::remove_file(&path);
        {
            let mut w = WriteArchive::create_libarchive(
                &path,
                LibarchiveCompressionOptions::for_writable(WritableFormat::TAR),
            )
            .unwrap();
            w.add_file_from_data("t.txt", b"tar-dropped").unwrap();
            // no finish()
        }
        let r = ReadArchive::open(&path)
            .expect("libarchive best-effort finalize leaves a readable tar");
        assert_eq!(r.extract_to_memory("t.txt").unwrap(), b"tar-dropped");
        let _ = std::fs::remove_file(&path);
    }
}
