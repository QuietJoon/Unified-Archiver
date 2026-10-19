//! The public `Archive` facade (AD-0053 D2, ticgit `9448d8`).
//!
//! # Why this file exists
//!
//! `Archive` used to *be* the implementation: thirteen fields and seventy
//! public methods, and the typed v2 handles were built by wrapping one. That
//! made the migration's last step impossible to take — "remove the legacy
//! facade" would have deleted the thing the replacement was made of.
//!
//! The implementation now lives on [`ArchiveState`], which is crate-private.
//! `Archive` is a thin wrapper that owns one and forwards to it; so do
//! [`ReadArchive`](crate::v2::ReadArchive),
//! [`WriteArchive`](crate::v2::WriteArchive) and
//! [`ModifyArchive`](crate::v2::ModifyArchive). Deleting `Archive` therefore
//! deletes a wrapper, not a subsystem.
//!
//! # Deprecation (0.5.0)
//!
//! Sixty-five of the seventy methods carry `#[deprecated]` naming the v2
//! handle and method that replaces them. **Five do not, and that is a finding
//! rather than an oversight** — deprecating a method with no replacement tells
//! a caller to go nowhere:
//!
//! * `open_sfx_with_limits`, `open_at_offset_with_limits` and
//!   `open_with_sfx_progress_and_limits` — [`crate::v2::ReadArchive`] has the
//!   limits-free forms only, so a caller who needs to bound the AD 0040
//!   staging copy has nowhere to go.
//! * `payload_access` — no v2 equivalent at all, and it is the accessor that
//!   answers "did my `max_sfx_payload_size` bind on this handle?".
//! * `commit_changes_with_warnings` — [`crate::v2::ModifyArchive`]'s
//!   `commit_changes` and `try_commit_changes` both return `Result<()>`, so
//!   the warning-carrying commit has no counterpart.
//!
//! DCR-004 already described the typed handles as a *curated subset* of this
//! surface. These five are what that subset costs, and they are what blocks
//! the removal step rather than the deprecation one: `Archive` cannot go while
//! five of its methods are the only way to do something.
//!
//! # Where the documentation lives
//!
//! On the forwarders here, not on `ArchiveState`. Two reasons and they point
//! the same way: rustdoc renders only the public item, so docs on a
//! crate-private method reach nobody; and a caller reading `Archive::open`
//! needs the contract, while a maintainer reading `ArchiveState::open` needs
//! the body, which is right there. The forwarders are one line each, so there
//! is nothing between the documentation and the code it describes.

use crate::archive::{ArchiveState, PayloadAccess};
use crate::entry::ArchiveEntry;
use crate::error::{ArchiveWarning, Result, ResultWithWarnings};
use crate::format::ArchiveFormat;
use crate::inspection::MultipartLayout;
#[cfg(feature = "integrity")]
use crate::inspection::{SizedContentTotal, ValidationReport};
#[cfg(feature = "modify")]
use crate::modification::ModificationOptions;
use crate::options::ExtractionOptions;
#[cfg(feature = "sfx")]
use crate::security::ExtractionLimits;
use std::path::{Path, PathBuf};

/// A handle to an archive file.
///
/// Every operation this crate performs on an existing or new archive goes
/// through one of these, or through one of the typed handles in
/// [`crate::v2`] that supersede it.
///
/// # Relationship to the typed handles
///
/// This type accepts read, write and modify operations on one surface and
/// refuses the illegal combinations at runtime. The v2 handles
/// ([`ReadArchive`](crate::v2::ReadArchive),
/// [`WriteArchive`](crate::v2::WriteArchive),
/// [`ModifyArchive`](crate::v2::ModifyArchive)) split that surface so the
/// refusals become compile errors instead. Both are built on the same
/// internal state, so neither is a reimplementation of the other and moving
/// between them changes no behaviour.
pub struct Archive {
    state: ArchiveState,
}

impl Archive {
    /// The state this facade forwards to.
    ///
    /// Crate-internal, and the only way past the facade: the field itself
    /// is private to this module. Exists for the in-crate tests that were
    /// written against `Archive`'s `pub(crate)` surface before that surface
    /// moved — they still construct through the public constructors, which
    /// is what makes them worth keeping as facade coverage, and then reach
    /// the implementation through here.
    #[cfg(test)]
    #[allow(dead_code)] // not every feature profile's tests reach it
    pub(crate) fn state(&self) -> &ArchiveState {
        &self.state
    }

    /// Mutable counterpart to [`Self::state`].
    #[cfg(test)]
    #[allow(dead_code)] // not every feature profile's tests reach it
    pub(crate) fn state_mut(&mut self) -> &mut ArchiveState {
        &mut self.state
    }

    /// Open an existing archive for reading.
    ///
    /// Detection is content-first: magic bytes win when present (a
    /// RAR file renamed `.zip` opens as RAR), and the extension
    /// promotes ambiguous bare-codec magic to its compound-tar
    /// variant (`.tar.gz` ↔ Gzip → TarGzip). When no magic matches,
    /// a narrow extension fallback covers `.tar`, `.iso`, and the
    /// raw LZMA family (`.lzma`, `.tar.lzma`, `.tlz`); executable
    /// extensions route through [`Archive::open_sfx`]. Compare
    /// [`Archive::extension_format`] against [`Archive::format`] to
    /// detect extension/content mismatches.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::open, or unified_archive::v2::ModifyArchive::open to modify"
    )]
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        ArchiveState::open(path).map(|state| Self { state })
    }

    /// Open an existing encrypted archive for reading.
    ///
    /// Detection works exactly as in [`Archive::open`]; the password is
    /// stored and consulted when entry data is first read, so a wrong one
    /// surfaces from the `extract_*` paths rather than from here.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::open_encrypted"
    )]
    pub fn open_encrypted(path: impl AsRef<Path>, password: impl AsRef<str>) -> Result<Self> {
        ArchiveState::open_encrypted(path, password).map(|state| Self { state })
    }

    /// Detect if a file is a self-extracting archive (SFX)
    ///
    /// Phase 7: Identifies executable files containing embedded archives.
    /// Uses 3-stage detection: executable validation → signature scan →
    /// heuristic offset screening (R0071-0016 — Stage 3 is a cheap
    /// plausibility check that the per-format prefix at the candidate
    /// offset has the expected shape; full archive validation runs
    /// later via [`Archive::open_sfx`]).
    ///
    /// # Performance
    /// - Typical detection: 15-70ms
    /// - Non-executable files: <1ms (early exit)
    /// - Scans first 1MB only for performance
    ///
    /// # Example
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let result = Archive::detect_sfx("installer.exe")?;
    /// if result.is_sfx() {
    ///     println!("Archive offset: {:?}", result.data_offset());
    ///     println!("Format: {:?}", result.archive_format());
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "sfx")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::detect_sfx"
    )]
    pub fn detect_sfx(path: impl AsRef<Path>) -> Result<crate::sfx::SfxDetectionResult> {
        ArchiveState::detect_sfx(path)
    }

    /// Open a self-extracting archive (SFX) for reading
    ///
    /// Convenience method that detects SFX and forwards to `open_at_offset()`.
    ///
    /// # In place, or staged
    ///
    /// A ZIP, RAR or 7z payload behind an SFX-shaped path (one with an
    /// executable extension — `.exe`, `.sh`, ...) is read **in place**:
    /// the backend opens the file you named and starts at the detected
    /// offset, so nothing is copied and no ceiling applies (DCR-015; the
    /// RAR arm needs the `rar-support` feature). Everything else — the
    /// libarchive-backed formats (TAR family, ISO), and any payload
    /// behind a path that does not look executable — is copied
    /// ("staged") into a temporary file
    /// first, which is then opened through the normal archive pipeline
    /// and deleted when the returned handle drops.
    /// [`Archive::payload_access`] reports which one you got, and
    /// [`Archive::open_at_offset`] documents the exact conditions.
    ///
    /// # Returns
    /// - `Err(ArchiveError::Format)` if the file is not an SFX
    /// - Other errors if detection succeeds but the embedded archive cannot be opened
    ///
    /// # Example
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open_sfx("installer.exe")?;
    /// println!("Embedded entries: {}", archive.entry_count()?);
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    ///
    /// # Staging ceiling
    ///
    /// When the payload *is* staged, the copy is capped at
    /// [`ExtractionLimits::default`]'s
    /// [`max_sfx_payload_size`](ExtractionLimits::max_sfx_payload_size)
    /// (AD 0040). Use [`Archive::open_sfx_with_limits`] to supply your
    /// own ceiling. The ceiling bounds a copy, so it does not apply to
    /// an in-place open.
    #[cfg(feature = "sfx")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::open_sfx"
    )]
    pub fn open_sfx(path: impl AsRef<Path>) -> Result<Self> {
        ArchiveState::open_sfx(path).map(|state| Self { state })
    }

    /// [`Archive::open_sfx`] with a caller-supplied staging ceiling.
    ///
    /// Only [`ExtractionLimits::max_sfx_payload_size`] participates —
    /// it is the one limit the staging copy can honour, because staging
    /// happens before any listing exists to apply the entry-count,
    /// size, or ratio gates to. Those still apply later, on the
    /// extraction call made against the returned handle.
    ///
    /// A ceiling bounds a copy, so it has nothing to say about a payload
    /// that is never copied: a ZIP, RAR or 7z payload opened in place is admitted
    /// whatever this value is. Check [`Archive::payload_access`] if that
    /// distinction matters to you.
    ///
    /// ```no_run
    /// use unified_archive::{Archive, Cap, ExtractionLimits};
    ///
    /// // Refuse to stage more than 256 MiB of embedded payload.
    /// let limits = ExtractionLimits::builder()
    ///     .max_sfx_payload_size(Cap::Limited(256 * 1024 * 1024))
    ///     .build();
    /// let archive = Archive::open_sfx_with_limits("installer.exe", &limits)?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "sfx")]
    pub fn open_sfx_with_limits(path: impl AsRef<Path>, limits: &ExtractionLimits) -> Result<Self> {
        ArchiveState::open_sfx_with_limits(path, limits).map(|state| Self { state })
    }

    /// Open a self-extracting archive while observing or cancelling
    /// the staging copy (R0075-0003).
    ///
    /// `Archive::open` on an SFX whose payload has to be staged copies
    /// that payload into a tempfile so the underlying backend can
    /// re-open it at offset zero. For multi-GB installers that copy is
    /// observable; pass an
    /// [`SfxStagingProgress`](crate::SfxStagingProgress) hook to
    /// surface running-byte progress and (optionally) cancel the copy
    /// partway through.
    ///
    /// Returns [`ArchiveError::Cancelled`]
    /// with `operation == "sfx_staging"` when the callback signals
    /// cancellation; the partial tempfile is dropped automatically.
    ///
    /// # The hook is silent when there is no copy
    ///
    /// When the payload is read in place — a ZIP, RAR or 7z payload
    /// behind a path with an executable extension, per
    /// [`Archive::open_at_offset`] (tickets `1ddc37ec`, `5858e17b`;
    /// DCR-015) — no bytes move, so the callback is **never
    /// invoked** (not even once with a zero total) and there is nothing
    /// for it to cancel. That is the intended outcome: the copy this
    /// hook exists to watch did not happen. Callers driving a progress
    /// bar off it should treat "no emissions, `Ok` returned" as instant
    /// completion, and can confirm with [`Archive::payload_access`].
    /// Every input that still stages emits exactly as before — the TAR
    /// family and ISO always, plus any ZIP, RAR or 7z payload whose
    /// in-place conditions decline. As of the RAR and 7z arms that is a
    /// smaller set than it was, which is worth saying plainly: this is a
    /// *staging* observer, not an open observer, and the fraction of SFX
    /// opens it can see anything at all has shrunk.
    ///
    /// `path` must be an SFX. Non-SFX inputs surface the same error
    /// as [`Archive::open_sfx`].
    ///
    /// The staging copy is capped at [`ExtractionLimits::default`]'s
    /// [`max_sfx_payload_size`](ExtractionLimits::max_sfx_payload_size);
    /// [`Archive::open_with_sfx_progress_and_limits`] takes the
    /// caller's ceiling instead.
    #[cfg(feature = "sfx")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::open_with_sfx_progress"
    )]
    pub fn open_with_sfx_progress(
        path: impl AsRef<Path>,
        progress: Option<crate::options::SfxStagingProgress>,
    ) -> Result<Self> {
        ArchiveState::open_with_sfx_progress(path, progress).map(|state| Self { state })
    }

    /// [`Archive::open_with_sfx_progress`] with a caller-supplied
    /// staging ceiling.
    ///
    /// The progress hook observes (and may cancel) the same copy the
    /// ceiling bounds: the cap is checked against the payload's size
    /// *before* the first byte is copied, so an over-cap payload fails
    /// without the callback ever firing. Only
    /// [`ExtractionLimits::max_sfx_payload_size`] participates — see
    /// [`Archive::open_sfx_with_limits`].
    ///
    /// Both are inert on an in-place open, where there is no copy to
    /// bound, watch, or cancel — see
    /// [`Archive::open_with_sfx_progress`].
    #[cfg(feature = "sfx")]
    pub fn open_with_sfx_progress_and_limits(
        path: impl AsRef<Path>,
        progress: Option<crate::options::SfxStagingProgress>,
        limits: &ExtractionLimits,
    ) -> Result<Self> {
        ArchiveState::open_with_sfx_progress_and_limits(path, progress, limits)
            .map(|state| Self { state })
    }

    /// Open an archive from a specific byte offset.
    ///
    /// Opens an archive that doesn't start at byte 0 of the file — primarily
    /// SFX payloads, where the archive data is embedded after an executable
    /// stub.
    ///
    /// `offset == 0` is equivalent to [`Archive::open`].
    /// Offsets greater than or equal to the file's length return an error.
    ///
    /// # In place, or staged (ticket `1ddc37ec`)
    ///
    /// Two ways to reach the embedded archive, and
    /// [`Archive::payload_access`] tells you which one you got:
    ///
    /// * **In place** — the backend opens `path` and starts reading at
    ///   `offset`. Nothing is copied and no ceiling applies. Requires
    ///   an SFX-shaped `path` (executable extension) and a ZIP, RAR or
    ///   7z payload whose signature is found at `offset`. ZIP
    ///   additionally requires `offset` to agree with where the ZIP's
    ///   own end-of-central-directory record says the archive starts;
    ///   RAR relocates itself by scanning for its signature; 7z is
    ///   handed a window that makes `offset` look like byte 0. Each arm
    ///   declines to staging rather than failing if its constructor
    ///   does not accept the payload (DCR-015).
    /// * **Staged** — otherwise, `file_len - offset` bytes are copied
    ///   into a temporary file that is removed when the returned
    ///   [`Archive`] is dropped, and the AD 0040 ceiling bounds that
    ///   copy. This is the path for the libarchive-backed formats (TAR
    ///   family, ISO) and for any input the in-place gates decline.
    ///
    /// The observable archive is the same either way — the same
    /// entries, the same [`Archive::path`], the same
    /// [`Archive::format`], the same extraction results — and so is the
    /// ratio denominator, which excludes the stub on both paths. What
    /// differs is the disk cost, the ceiling, and one exposure:
    ///
    /// # Snapshot exposure
    ///
    /// A staged handle reads a private copy taken at open time, so a
    /// later rewrite of `path` cannot change what it sees. An in-place
    /// handle keeps reading `path` itself, so between this call and the
    /// first operation that parses the archive (AD 0065 freezes the
    /// listing at *first observation*, not at open) a concurrent
    /// rewrite of that file is visible — exactly as it is for an
    /// ordinary [`Archive::open`] of any archive. The
    /// detection→open inode revalidation still applies, so a
    /// same-pathname *replacement* up to the open is refused; what is
    /// no longer copied out of harm's way is the payload itself. Read
    /// the archive promptly, or accept the same exposure every
    /// non-SFX open already has.
    ///
    /// # Arguments
    /// * `path` - Path to the file containing the archive
    /// * `offset` - Byte offset where the archive data begins
    ///
    /// # Example
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// // Open archive embedded at offset 65536
    /// let archive = Archive::open_at_offset("file.bin", 65536)?;
    /// let entries = archive.list_files()?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    ///
    /// # Staging ceiling
    ///
    /// When the payload is staged, the `file_len - offset` bytes copied
    /// are capped at [`ExtractionLimits::default`]'s
    /// [`max_sfx_payload_size`](ExtractionLimits::max_sfx_payload_size)
    /// (AD 0040). Use [`Archive::open_at_offset_with_limits`] to
    /// tighten (or lift) that ceiling. An in-place open copies nothing,
    /// so the ceiling cannot bind on it.
    #[cfg(feature = "sfx")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::open_at_offset"
    )]
    pub fn open_at_offset(path: impl AsRef<Path>, offset: u64) -> Result<Self> {
        ArchiveState::open_at_offset(path, offset).map(|state| Self { state })
    }

    /// [`Archive::open_at_offset`] with a caller-supplied staging
    /// ceiling.
    ///
    /// Only [`ExtractionLimits::max_sfx_payload_size`] participates:
    /// the offset payload is staged before any listing exists, so the
    /// entry-count, size and ratio gates have nothing to run against
    /// yet — they apply to the extraction calls made against the
    /// returned handle.
    ///
    /// `offset == 0` short-circuits to [`Archive::open`] and copies
    /// nothing, so the ceiling is not consulted there. Neither is it
    /// consulted on an in-place open — see
    /// [`Archive::open_at_offset`], and [`Archive::payload_access`] to
    /// find out which path a handle took.
    ///
    /// ```no_run
    /// use unified_archive::{Archive, Cap, ExtractionLimits};
    ///
    /// let limits = ExtractionLimits::builder()
    ///     .max_sfx_payload_size(Cap::Limited(64 * 1024 * 1024))
    ///     .build();
    /// // Fails with `ArchiveError::Format` when the payload after the
    /// // offset is larger than 64 MiB, instead of staging it.
    /// let archive = Archive::open_at_offset_with_limits("file.bin", 65536, &limits)?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "sfx")]
    pub fn open_at_offset_with_limits(
        path: impl AsRef<Path>,
        offset: u64,
        limits: &ExtractionLimits,
    ) -> Result<Self> {
        ArchiveState::open_at_offset_with_limits(path, offset, limits).map(|state| Self { state })
    }

    /// Extract the executable stub from an SFX archive
    ///
    /// Phase 7: Extracts the executable portion of an SFX archive for security analysis.
    /// The stub is the executable code that runs before extracting the embedded archive.
    ///
    /// # Security Note
    /// The extracted stub is executable code and should be analyzed in a sandbox
    /// environment. Never execute untrusted stubs directly.
    ///
    /// # Example
    /// ```no_run
    /// use unified_archive::Archive;
    /// use std::path::PathBuf;
    ///
    /// let detection = Archive::detect_sfx("installer.exe")?;
    /// if detection.is_sfx() {
    ///     // Extract stub for security analysis
    ///     let stub_data = Archive::extract_stub("installer.exe", &detection)?;
    ///     std::fs::write("stub.exe", stub_data)?;
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[cfg(feature = "sfx")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_stub"
    )]
    pub fn extract_stub(
        path: impl AsRef<Path>,
        detection: &crate::sfx::SfxDetectionResult,
    ) -> Result<Vec<u8>> {
        ArchiveState::extract_stub(path, detection)
    }

    /// Get the actually-detected archive format. Determined by
    /// magic-byte inspection during [`Archive::open`] (with the SFX
    /// fallback for executable extensions); the file's filename
    /// extension is **not** consulted unless magic-byte detection
    /// failed. Compare against [`Archive::extension_format`] to
    /// detect cases where the extension lies about content.
    #[deprecated(
        since = "0.5.0",
        note = "use format() on the v2 handle for your mode (ReadArchive / WriteArchive / ModifyArchive)"
    )]
    pub fn format(&self) -> ArchiveFormat {
        self.state.format()
    }

    /// Pure extension-derived format guess for the path this archive
    /// was opened from. Returns `Some(format)` when the extension
    /// cleanly maps to a single supported format, `None` otherwise
    /// (no extension, ambiguous like `.bin`, or unsupported).
    ///
    /// Callers compare this against [`Archive::format`] to detect
    /// extension/content mismatches:
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    /// let archive = Archive::open("download.zip")?;
    /// if let Some(claimed) = archive.extension_format() {
    ///     if claimed != archive.format() {
    ///         eprintln!(
    ///             "warning: extension says {:?} but content is {:?}",
    ///             claimed, archive.format()
    ///         );
    ///     }
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    ///
    /// **SFX caveat.** For an archive opened via
    /// [`Archive::open_sfx`] / [`Archive::open_at_offset`],
    /// [`Archive::format`] returns the *payload* format
    /// (`Zip` / `Rar5` / `SevenZip` / `TarGzip` / …) while
    /// `extension_format` looks at the **outer** SFX path's extension
    /// — typically `.exe`/`.com`/`.scr`/etc., none of which map
    /// cleanly to a single archive format. A genuine SFX therefore
    /// usually returns `None` here. Treat that combination
    /// (`format` = a real archive, `extension_format` = `None`,
    /// caller-facing path has an executable extension) as "outer
    /// claims executable, payload is an archive" — not as a
    /// content/extension mismatch.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extension_format"
    )]
    pub fn extension_format(&self) -> Option<ArchiveFormat> {
        self.state.extension_format()
    }

    /// Best-effort check that the archive contains at least one encrypted
    /// entry.
    ///
    /// Walks the archive's metadata-only listing and returns `true` if any
    /// entry's `is_encrypted` flag is set. This is **not** a guaranteed
    /// "password required?" probe:
    ///
    /// - **Header-encrypted archives** (e.g. 7z with `-mhe`, RAR with `-hp`)
    ///   refuse to surface a listing without the password. Calling
    ///   `is_encrypted` on such a handle will fail when listing fails — the
    ///   error bubbles up rather than producing `false`.
    /// - **Mixed archives** (some entries encrypted, some not) return
    ///   `true`. A `false` result therefore means "no encrypted entries
    ///   were observed in metadata", not "extraction will succeed without a
    ///   password".
    ///
    /// For a guaranteed answer, use [`Archive::open_encrypted`] with the
    /// candidate password and treat
    /// [`ArchiveError::Password`] as
    /// "wrong password / encryption confirmed".
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::is_encrypted"
    )]
    pub fn is_encrypted(&self) -> Result<bool> {
        self.state.is_encrypted()
    }

    /// Check if archive has recovery records
    ///
    /// Recovery records (also called parity data) allow repairing corrupted archives.
    /// Returns true if recovery records are present, false otherwise.
    ///
    /// **Format Support**:
    /// - RAR/RAR5: ✅ Supported (via ROADF_RECOVERY flag)
    /// - 7z: ❌ Not supported (no recovery records)
    /// - ZIP: ❌ Not supported (no recovery records)
    /// - TAR: ❌ Not supported (no recovery records)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("data.rar")?;
    /// if archive.has_recovery_record()? {
    ///     println!("Archive has recovery records for repair");
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::has_recovery_record"
    )]
    pub fn has_recovery_record(&self) -> Result<bool> {
        self.state.has_recovery_record()
    }

    /// Take the advisories the backend produced while reading this
    /// archive, emptying the buffer.
    ///
    /// A backend can hit a condition it *recovers* from — libarchive
    /// returns `ARCHIVE_WARN` for a header field it had to repair or a
    /// format quirk it worked around, and hands back a usable entry. This
    /// crate accepts those, because refusing a read the library completed
    /// would make it stricter than the library it wraps. Accepting them
    /// must not mean hiding them, so the message is kept and reaches you
    /// here as [`ArchiveWarning::BackendAdvisory`](crate::error::ArchiveWarning::BackendAdvisory).
    ///
    /// [`extract_all`](Self::extract_all) already returns a warning list
    /// and appends these to it, so that path needs no extra call. Every
    /// other read — [`list_files`](Self::list_files),
    /// [`extract_file`](Self::extract_file),
    /// [`extract_to_memory`](Self::extract_to_memory),
    /// [`validate_integrity`](Self::validate_integrity) — returns through a
    /// signature with no warning channel. Call this after one of those to
    /// see whether the backend had anything to say.
    ///
    /// Returns an empty vector when there was nothing to report, which is
    /// the overwhelmingly common case, and always for backends other than
    /// libarchive: the ZIP, 7z and UnRAR readers have no equivalent
    /// recoverable-status channel.
    ///
    /// ```no_run
    /// # use unified_archive::Archive;
    /// # fn main() -> unified_archive::Result<()> {
    /// let archive = Archive::open("backup.tar.gz")?;
    /// let entries = archive.list_files()?;
    /// for advisory in archive.take_backend_warnings() {
    ///     eprintln!("{advisory}");
    /// }
    /// # let _ = entries;
    /// # Ok(())
    /// # }
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::take_backend_warnings"
    )]
    pub fn take_backend_warnings(&self) -> Vec<crate::error::ArchiveWarning> {
        self.state.take_backend_warnings()
    }

    /// Get recovery record percentage
    ///
    /// Returns the percentage of archive data allocated for recovery records.
    /// Common values are 2%, 3%, 5%, 10%, etc. Higher percentages allow recovery
    /// from more severe corruption but increase archive size.
    ///
    /// **Format Support**:
    /// - RAR/RAR5: ✅ Supported (parses recovery record blocks)
    /// - 7z: ❌ Not supported (no recovery records)
    /// - ZIP: ❌ Not supported (no recovery records)
    /// - TAR: ❌ Not supported (no recovery records)
    ///
    /// # Range
    /// `1..=1000` for RAR5. The percentage is stored as a vint since RAR
    /// 6.10, which raised the maximum recovery record from 99% to 1000%, so
    /// `rar -rr1000p` produces an ordinary readable archive whose percentage
    /// does not fit a byte. This returned `Option<u8>` until 0.5.0 and
    /// answered `None` for every such archive; widening it to `Option<u16>`
    /// (ticgit 7ca208) is a breaking change taken inside the 0.5.0 window
    /// rather than a major bump of its own.
    ///
    /// A RAR4 archive still cannot report more than 100: that format stores
    /// no percentage field, so the value is derived from the recovery/total
    /// block counts and capped. On the RAR4 path the wider type is
    /// representational only.
    ///
    /// # Returns
    /// - `Ok(Some(percentage))` - Recovery records present with known percentage
    /// - `Ok(None)` - No recovery records present, *or* the record is present
    ///   but its size is not readable here — which is the answer for a
    ///   header-encrypted (`rar -hp`) archive, whose percentage lives in a
    ///   block this password-less byte walk is not permitted to decrypt
    ///   (ticgit 3f8790). `has_recovery_record()` still reports `true` for it.
    /// - `Err(...)` - I/O error or parse error
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("data.rar")?;
    /// match archive.recovery_percentage()? {
    ///     Some(pct) => println!("Archive has {}% recovery records", pct),
    ///     None => println!("No recovery records"),
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::recovery_percentage"
    )]
    pub fn recovery_percentage(&self) -> Result<Option<u16>> {
        self.state.recovery_percentage()
    }

    /// Check if archive uses solid compression
    ///
    /// Solid compression compresses all files together as a single stream,
    /// providing better compression ratios but slower random access.
    ///
    /// **Format Support**:
    /// - RAR/RAR5: ✅ Full support (via archive header flags)
    /// - 7z: ✅ Supported (via block structure)
    /// - ZIP: ❌ Not applicable (always non-solid)
    /// - TAR: ❌ Not applicable (uncompressed container)
    ///
    /// Modify-mode handles answer for the on-disk source archive;
    /// pending (uncommitted) operations are not reflected. After
    /// [`Archive::commit_changes`] the file is rewritten and the
    /// source's solid layout is not necessarily preserved.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("data.rar")?;
    /// if archive.is_solid()? {
    ///     println!("Archive uses solid compression");
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::is_solid"
    )]
    pub fn is_solid(&self) -> Result<bool> {
        self.state.is_solid()
    }

    /// Check that this handle actually points at a usable archive.
    ///
    /// [`Archive::open`] does not parse the archive — it detects the
    /// format and builds a handle. `open` returning `Ok` therefore does
    /// **not** mean the file is a valid archive; parsing happens on the
    /// first call that needs the contents, so a corrupt ZIP opens
    /// successfully and fails at [`Archive::list_files`]. That
    /// first-operation timing is the documented contract (AD 0052). Two
    /// backends check a little more at open-time and so fail earlier:
    /// libarchive-backed formats probe the first entry header inside
    /// `open`, and RAR reads the archive's main header. Neither looks
    /// past that point, so damage further in still surfaces here.
    ///
    /// `validate` is the explicit way to ask the question `open` leaves
    /// open. It forces that first parse now and reports its outcome:
    /// `Ok(())` means the directory / TOC / header stream parsed and the
    /// archive is readable; an `Err` is the same error the next real
    /// operation would have returned.
    ///
    /// # `validate` vs [`Archive::validate_integrity`]
    ///
    /// Two similar names, two very different costs — pick deliberately:
    ///
    /// - **`validate`** reads *metadata only*: one central-directory /
    ///   TOC / header-stream parse, `O(entries)`. No payload byte is
    ///   decoded. Answers **"can this archive be read at all?"**
    /// - **[`Archive::validate_integrity`]** decodes and checksums
    ///   **every entry's payload**, `O(uncompressed bytes)`, and returns
    ///   a per-entry [`crate::ValidationReport`]. Answers **"is every
    ///   stored byte intact?"**
    ///
    /// The gap between them is orders of magnitude on any real archive.
    /// Reaching for `validate_integrity` to answer a well-formedness
    /// question pays a full decompression pass for it.
    ///
    /// # Cost is paid once, not twice
    ///
    /// The parse `validate` forces is the very parse
    /// [`Archive::list_files`] would have forced, and it is memoised for
    /// the lifetime of the handle (AD 0065 frozen listing cache), so a
    /// later `list_files` is served from that cache rather than parsing
    /// again. Calling `validate` before working with an archive costs
    /// nothing beyond what the first operation was going to cost anyway.
    ///
    /// # Errors
    ///
    /// - the format error the first parse produces for a corrupt,
    ///   truncated, misdetected, or missing input;
    /// - [`ArchiveError::WriteModeOnly`] for a write-mode handle — there
    ///   is no archive to validate until [`Archive::finish`] has run.
    ///   Modify-mode handles validate normally.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("maybe-corrupt.zip")?;
    /// // `open` succeeded, which says nothing about the contents:
    /// match archive.validate() {
    ///     Ok(()) => println!("readable; listing is already parsed and cached"),
    ///     Err(e) => println!("not a usable archive: {e}"),
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::validate"
    )]
    pub fn validate(&self) -> Result<()> {
        self.state.validate()
    }

    /// Get the archive file path
    #[deprecated(
        since = "0.5.0",
        note = "use path() on the v2 handle for your mode (ReadArchive / WriteArchive / ModifyArchive)"
    )]
    pub fn path(&self) -> &Path {
        self.state.path()
    }

    /// Whether this handle's bytes were copied to a tempfile before the
    /// backend saw them, or are read straight out of the file
    /// [`Archive::path`] names.
    ///
    /// The answer is [`PayloadAccess::InPlace`] for every ordinary
    /// archive (nothing to copy) and for an SFX/offset open that a
    /// backend could serve from the original file;
    /// [`PayloadAccess::Staged`] when the embedded payload was copied
    /// out under the AD 0040 ceiling
    /// ([`crate::ExtractionLimits::max_sfx_payload_size`]).
    ///
    /// Why it is public: the ceiling bounds a copy, so it binds on one
    /// of these and cannot bind on the other. Without a way to ask,
    /// "did my `max_sfx_payload_size` have any effect on this handle?"
    /// is unanswerable — and the answer decides whether a multi-GB SFX
    /// needs temp-volume headroom.
    ///
    /// ```no_run
    /// use unified_archive::{Archive, archive::PayloadAccess};
    ///
    /// # #[cfg(feature = "sfx")]
    /// # {
    /// let archive = Archive::open_sfx("installer.exe")?;
    /// match archive.payload_access() {
    ///     PayloadAccess::InPlace => println!("read in place; no temp space used"),
    ///     PayloadAccess::Staged => println!("payload copied to a tempfile"),
    /// }
    /// # }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    pub fn payload_access(&self) -> PayloadAccess {
        self.state.payload_access()
    }

    /// Finish and close archive (for Write mode)
    ///
    /// This method finalizes the archive and writes all pending data.
    /// It must be called for archives in Write mode to ensure data is flushed.
    ///
    /// For Read mode archives this is a no-op. For Modify mode archives
    /// with pending operations it returns
    /// [`ArchiveError::OperationBlocked`]
    /// rather than silently dropping queued additions / removals
    /// (R0070-0005). Modify-mode handles with no pending operations are
    /// closed silently — they are equivalent to a `Drop` in that case.
    /// Call [`Archive::commit_changes`] to apply queued operations or
    /// [`Archive::clear_operations`] to discard them before `finish` /
    /// `close`.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::finish"
    )]
    pub fn finish(self) -> Result<()> {
        self.state.finish()
    }

    /// Close the archive (called automatically on drop).
    ///
    /// Same contract as [`Archive::finish`] including the
    /// pending-modify-operations rejection.
    #[deprecated(since = "0.5.0", note = "use unified_archive::v2::WriteArchive::close")]
    pub fn close(self) -> Result<()> {
        self.state.close()
    }

    /// Create a new archive
    ///
    /// # Arguments
    /// * `path` - Output archive path
    /// * `options` - Compression settings
    ///
    /// # Returns
    /// * `Ok(Archive)` - Archive handle in Write mode
    /// * `Err` - If creation fails
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::create"
    )]
    pub fn create(
        path: impl AsRef<Path>,
        options: crate::options::CompressionOptions,
    ) -> Result<Self> {
        ArchiveState::create(path, options).map(|state| Self { state })
    }

    /// Create a new ZIP archive (R0075-0081).
    ///
    /// Type-checked entrypoint that pairs with
    /// [`crate::ZipCompressionOptions`]. Fields that ZIP creation
    /// does not honour (`password`, `split_size`) are absent from
    /// the builder, so misconfigurations rejected at runtime by
    /// the legacy [`Self::create`] are caught at compile time.
    ///
    /// Functionally equivalent to
    /// `Self::create(path, opts.into())` — the lowering goes
    /// through the same writer construction path so any landed
    /// behavioural fix applies to both surfaces.
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::create_zip"
    )]
    pub fn create_zip(
        path: impl AsRef<Path>,
        opts: crate::options::ZipCompressionOptions,
    ) -> Result<Self> {
        ArchiveState::create_zip(path, opts).map(|state| Self { state })
    }

    /// Create a new 7-Zip archive (R0075-0081).
    ///
    /// Type-checked entrypoint that pairs with
    /// [`crate::SevenZCompressionOptions`]. Encrypted 7-Zip creation is
    /// deferred behind an explicit opt-in that has not shipped
    /// (MADR-0027), so the builder exposes no password setter
    /// (R0081-0005) — there is no encrypted-creation state to reject here.
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::create_seven_zip"
    )]
    pub fn create_seven_zip(
        path: impl AsRef<Path>,
        opts: crate::options::SevenZCompressionOptions,
    ) -> Result<Self> {
        ArchiveState::create_seven_zip(path, opts).map(|state| Self { state })
    }

    /// Create a new libarchive-backed archive (R0075-0081).
    ///
    /// Type-checked entrypoint that pairs with
    /// [`crate::LibarchiveCompressionOptions`]. The format is
    /// validated against [`ArchiveFormat::can_create`] inside
    /// `Self::create`; passing a non-libarchive-creatable format
    /// surfaces the same `OperationBlocked` as the legacy path.
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::create_libarchive"
    )]
    pub fn create_libarchive(
        path: impl AsRef<Path>,
        opts: crate::options::LibarchiveCompressionOptions,
    ) -> Result<Self> {
        ArchiveState::create_libarchive(path, opts).map(|state| Self { state })
    }

    /// Add a file to archive from byte data
    ///
    /// # Arguments
    /// * `path` - Path within archive
    /// * `data` - File content bytes
    ///
    /// # Returns
    /// * `Ok(())` - File added successfully
    /// * `Err` - If archive not in Write mode or add fails
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::add_file_from_data"
    )]
    pub fn add_file_from_data(&mut self, path: &str, data: &[u8]) -> Result<()> {
        self.state.add_file_from_data(path, data)
    }

    /// Add a file to archive from filesystem path
    ///
    /// The file will be stored with its original filename. Per AD 0064
    /// (non-UTF-8 path policy — Option A), the source file name must
    /// be valid UTF-8: silent lossy substitution at this boundary is
    /// rejected so a non-UTF-8 source filename does not get truncated
    /// to a different archive entry name. Callers with non-UTF-8
    /// filenames should pass an explicit archive path via
    /// [`Self::add_file_from_path_as`].
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::add_file_from_path"
    )]
    pub fn add_file_from_path(&mut self, path: impl AsRef<Path>) -> Result<()> {
        self.state.add_file_from_path(path)
    }

    /// Add a file to archive from filesystem path with custom archive path
    ///
    /// # Arguments
    /// * `fs_path` - Path on filesystem to read from
    /// * `archive_path` - Path to store as within archive
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::add_file_from_path_as"
    )]
    pub fn add_file_from_path_as(
        &mut self,
        fs_path: impl AsRef<Path>,
        archive_path: &str,
    ) -> Result<()> {
        self.state.add_file_from_path_as(fs_path, archive_path)
    }

    /// Add a directory entry to archive (without contents)
    ///
    /// A directory path is emitted at most once (R0081-0038): if an
    /// earlier add already staged this normalized path as a directory,
    /// the call is a no-op success rather than a duplicate
    /// central-directory record.
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::add_directory"
    )]
    pub fn add_directory(&mut self, path: &str) -> Result<()> {
        self.state.add_directory(path)
    }

    /// Add a directory recursively to archive
    ///
    /// All files within the directory tree are added to the archive.
    ///
    /// Per AD 0064 (non-UTF-8 path policy — Option A), every source path
    /// component must be valid UTF-8, matching
    /// [`Self::add_file_from_path`]. A tree holding one badly named file
    /// fails as a whole rather than archiving that file under a lossy
    /// `U+FFFD` rendering of its name: a recursive add has no per-entry
    /// rename hook, so there is nowhere to supply a corrected name.
    /// Rename or exclude the file, or add it individually with
    /// [`Self::add_file_from_path_as`].
    ///
    /// # One observation of the source tree (OI-0080-005)
    ///
    /// The tree is walked **once**. That single walk builds a
    /// `SourceManifest` (a crate-internal type, so this name is not a
    /// link) — every entry with its path, kind, size,
    /// mtime, unix mode and (on Unix) inode identity — reserves each
    /// archive path in the facade's `write_namespace` tracker as it
    /// goes, and rejects symlinks / special files (R0080-0033) and the
    /// writer's own output archive found inside the tree (R0080-0036)
    /// before any byte is written. The write phase then emits *exactly*
    /// what the manifest holds, in walk order.
    ///
    /// Previously the facade pre-walked for path reservations and each
    /// backend walked the tree again to do the I/O, so the archived set
    /// came from the *second* observation: a file removed in between
    /// disappeared from the archive with no diagnostic, and a file
    /// created in between was written without ever being reserved.
    ///
    /// Each source is re-checked against its recorded observation
    /// immediately before it is handed to the backend, and the drift
    /// classes are reported separately so a caller restoring a backup
    /// can tell them apart:
    ///
    /// * gone — `Io` error with [`std::io::ErrorKind::NotFound`];
    /// * different size — `Corruption`, naming both byte counts and
    ///   whether the source grew or shrank;
    /// * different object at the path (kind or inode changed) —
    ///   `OperationBlocked` "was replaced";
    /// * rewritten in place at the same size — `OperationBlocked`
    ///   "was modified in place".
    ///
    /// A file that *appears* after the walk is excluded by design: the
    /// manifest is the pinned snapshot, and noticing an addition would
    /// need the second walk this design removes.
    ///
    /// # Failure atomicity
    ///
    /// R0075-0006 / R0080-0032 / R0001-0042: the reservations live in a
    /// namespace transaction, so a rejection during the walk (namespace
    /// conflict with an earlier `add_file_*` / `add_directory*` entry, a
    /// tree holding both a file at `a` and a directory at `a/`, a
    /// symlink, or the output archive) leaves the live tracker exactly
    /// as the previous adds left it. A failure *during* the write phase
    /// likewise releases the reservations, but entries already emitted
    /// stay in the output stream — as before, a partway recursive add
    /// leaves a partial archive that the caller should discard.
    #[cfg(feature = "create")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::WriteArchive::add_directory_recursive"
    )]
    pub fn add_directory_recursive(&mut self, path: impl AsRef<Path>) -> Result<()> {
        self.state.add_directory_recursive(path)
    }

    /// Extract all files from archive (FR-019: Multi-part, FR-022: Symlink warnings)
    ///
    /// Extracts all files to the destination directory, preserving directory structure.
    ///
    /// **Symlinks and Hard Links (FR-022)**: Symbolic links and hard links are **skipped**
    /// during extraction with warnings on all backends. Libarchive reads link types from
    /// archive metadata; ZipReader uses
    /// `is_symlink()`; SevenZ inspects `windows_attributes`; UnRAR uses `redir_type`.
    /// Use [`Archive::check_symlinks()`] to scan for links before extraction.
    ///
    /// # Multi-Part Archives
    ///
    /// End-to-end split-volume extraction is currently supported for RAR/RAR5
    /// archives only. ZIP split volumes (`.z01`, `.z02`, ...) are not supported.
    /// 7z numeric split volumes (`.001`, `.002`, ...) are *read* as one
    /// concatenated archive since 2026-09-05 (OI-0080-004); it is their routing
    /// through the volume-set parser that remains the open question R0080-0093.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::{Archive, ExtractionOptions};
    ///
    /// // Check for symlinks before extraction
    /// let archive = Archive::open("data.tar.gz")?;
    /// let warnings = archive.check_symlinks()?;
    /// if !warnings.is_empty() {
    ///     eprintln!("Note: {} symlinks will be skipped", warnings.len());
    /// }
    ///
    /// // Extract (symlinks automatically skipped)
    /// let options = ExtractionOptions::new("output");
    /// let result = archive.extract_all(options)?;
    /// for warning in result.warnings() {
    ///     eprintln!("warning: {warning}");
    /// }
    ///
    /// // Multi-part archive (RAR/RAR5 only; open the first part)
    /// let archive = Archive::open("backup.part1.rar")?;
    /// let (is_multipart, parts) = archive.detect_multipart()?;
    /// if is_multipart {
    ///     println!("Extracting {} parts...", parts.len());
    /// }
    /// let options = ExtractionOptions::new("output");
    /// let _ = archive.extract_all(options)?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_all"
    )]
    pub fn extract_all(&self, options: ExtractionOptions) -> Result<ResultWithWarnings<()>> {
        self.state.extract_all(options)
    }

    /// Extract a single file from archive
    ///
    /// Rejects directory and link entries — `extract_file` only
    /// materialises regular file payloads (R0070-0027). Use
    /// [`Archive::extract_some`] / [`Archive::extract_files`] /
    /// [`Archive::extract_all`] for archives whose selection includes
    /// directories.
    ///
    /// # Progress and cancellation
    ///
    /// [`ExtractionOptions::progress`] is honoured, at **entry
    /// granularity**: the callback is invoked once at `0` before the
    /// payload is written and once at the entry's declared size after
    /// it is, both against a total of that same declared size (`0` when
    /// the format declares none — the same denominator convention the
    /// bulk paths use, where an undeclared size contributes nothing).
    /// A [`ControlFlow::Break`](std::ops::ControlFlow::Break) vote
    /// surfaces [`ArchiveError::Cancelled`] with
    /// `operation == "extract_file"`; from the first sample that aborts
    /// before anything is written, from the second it reports a
    /// completed write the same way `extract_all`'s 100% notification
    /// does.
    ///
    /// Mid-payload samples are what this path does *not* give you: the
    /// per-backend single-entry writers take no chunk hook, so a
    /// multi-GiB single entry reports twice and not per chunk. Use
    /// [`Archive::extract_by_ids`] with the entry's id (or
    /// [`Archive::extract_files`] with its path) when a byte-granular
    /// bar over one entry matters — those route through the bulk core,
    /// which polls inside the copy loop.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_file"
    )]
    pub fn extract_file(&self, file_path: &str, options: ExtractionOptions) -> Result<()> {
        self.state.extract_file(file_path, options)
    }

    /// Extract a single file to memory.
    ///
    /// Returns the file contents as a `Vec<u8>` without writing to disk.
    ///
    /// # Limits and DOS surface
    ///
    /// This function applies [`ExtractionLimits::default`] before dispatching
    /// to the backend: the entry-count budget bounds the preflight listing,
    /// the metadata gate rejects an over-limit declared size, and the
    /// backend receives `min(max_file_size, max_total_size)` as a decoded-byte
    /// ceiling so an over-producing decoder is stopped too (R0001-0004 /
    /// R0001-0005). For caller-supplied limits, use
    /// [`Archive::extract_to_memory_with_options`].
    ///
    /// The compression-ratio guard is applied **per entry**, so an archive with
    /// many moderately-bloating entries can still exhaust caller memory if the
    /// entries are fetched serially without a running total on the caller side.
    ///
    /// # Ambiguous names
    ///
    /// `file_path` is a `&str`, so entries sharing a name — including two
    /// non-UTF-8 names that lossy-decode to the same string — cannot be told
    /// apart here. This refuses rather than picking one, and directs the
    /// caller to [`Archive::extract_by_ids`]. There is no by-ID form of this
    /// method today: resolving such a collision means extracting to disk.
    #[cfg_attr(not(feature = "read"), allow(dead_code))]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_to_memory"
    )]
    pub fn extract_to_memory(&self, file_path: &str) -> Result<Vec<u8>> {
        self.state.extract_to_memory(file_path)
    }

    /// Extract a single file to memory with caller-supplied options.
    ///
    /// Same as [`Archive::extract_to_memory`] but honors:
    /// - `options.limits` — applied to the per-entry safety pre-check.
    /// - `options.password` — when `Some`, the archive is reopened via
    ///   [`Archive::open_encrypted`] before the read, mirroring the
    ///   password-aware behavior of [`Archive::extract_all`] /
    ///   [`Archive::extract_file`]. Formats that do not support encryption
    ///   return the same `Unsupported` error as [`Archive::open_encrypted`]
    ///   (R0072-0002); use [`Archive::open`] when extracting from
    ///   non-encryptable formats.
    /// - `options.verify_crc32` — gated up front. Setting `true` for a
    ///   backend that cannot verify CRC32 in-memory (libarchive-backed
    ///   TAR family, ISO, standalone Gzip/Bzip2/Xz/Zst/Lz4/Lzma) returns
    ///   [`ArchiveError::Unsupported`] before any I/O runs.
    ///
    /// Other fields (`destination`, `overwrite`, `preserve_*`, `filter`,
    /// `progress`) describe disk-write semantics or selective traversal
    /// and have no effect on a single in-memory read; they are ignored by
    /// this entry point.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_to_memory_with_options"
    )]
    pub fn extract_to_memory_with_options(
        &self,
        file_path: &str,
        options: &ExtractionOptions,
    ) -> Result<Vec<u8>> {
        self.state
            .extract_to_memory_with_options(file_path, options)
    }

    /// Extract a single file to a bounded (or explicitly unbounded)
    /// stream.
    ///
    /// Returns a [`StreamingExtractor`](crate::streaming::StreamingExtractor) that
    /// implements [`Read`](std::io::Read). Only libarchive-backed formats (TAR,
    /// TAR.GZ, TAR.BZ2, TAR.XZ) truly stream — ZipReader, SevenZ,
    /// and UnRAR backends currently materialize the entry into memory before
    /// wrapping it in a [`Cursor`](std::io::Cursor). This is the pull API's
    /// documented cost; DEF-004 closed on 2026-09-05 with the separate
    /// caller-supplied sink route (AD-0035 amendment). For bounded memory use
    /// on those backends, check entry size
    /// via [`find_entry`](Self::find_entry) before extraction.
    ///
    /// # Limits and DOS surface
    ///
    /// Applies [`ExtractionLimits::default`] to the entry metadata in the
    /// safety pre-check, then shapes the output cap on the returned
    /// reader according to `bound` (I2 / AD 0062 A.2):
    ///
    /// - [`StreamBound::DeclaredSize`](crate::streaming::StreamBound::DeclaredSize)
    ///   — hold the stream to **exactly** the entry's declared
    ///   uncompressed size, degrading to a ceiling-only cap at the
    ///   effective entry limit when the entry declares no size. This is
    ///   the safe default.
    /// - [`StreamBound::Cap`](crate::streaming::StreamBound::Cap)`(n)` —
    ///   ceiling-only cap at `n` bytes: a budget, not an assertion about
    ///   the entry's size.
    /// - [`StreamBound::Unbounded`](crate::streaming::StreamBound::Unbounded)
    ///   — no caller-chosen output cap (see the variant's trust caveat).
    ///
    /// R0001-0007 / R0001-0011: under every bound the backend's
    /// materialization step receives
    /// `min(bound-derived cap, max_file_size, max_total_size)`, so a
    /// staging backend (ZIP/7z/RAR buffer or stage the entry before
    /// returning the reader) cannot decode an entry larger than the
    /// caller actually asked for. With `Cap(n)` on a bigger entry that
    /// means the extract call itself fails on those backends, where the
    /// incremental libarchive path instead serves a prefix up to `n`.
    /// R0001-0008: the `DeclaredSize` size comes from the entry listing,
    /// not from the materialized buffer length.
    ///
    /// Under a hard cap, an archive that emits more bytes than its header
    /// promised does **not** reach a silent EOF at the cap:
    /// [`Read::read`](std::io::Read::read) surfaces an
    /// [`InvalidData`](std::io::ErrorKind::InvalidData) error so callers
    /// can tell a complete entry from one cut off at the limit
    /// (AD 0062 A.2 / R0080-0007 / DCR-006). Under `DeclaredSize` with a
    /// known declared size the converse also holds: a stream that ends
    /// *before* the declaration surfaces an
    /// [`UnexpectedEof`](std::io::ErrorKind::UnexpectedEof) error rather
    /// than a short read (R0001-0011 / OI-0001-001). Both read verdicts
    /// are sticky — a retry replays the error rather than falling through
    /// to `Ok(0)` (R3 / ti-4ba1ff1a).
    ///
    /// # Where a violation surfaces (DCR-006 Amendments 4 and 5)
    ///
    /// **Under [`StreamBound::DeclaredSize`](crate::StreamBound::DeclaredSize)**
    /// every bound violation surfaces **no later than the read that
    /// observes it, and never as silent success**. A backend that observes
    /// it while materializing reports it earlier, as a typed
    /// [`ArchiveError`] from this call — there, an earlier delivery of the
    /// same verdict. Budget-exceeded pairs
    /// [`ArchiveError::OperationBlocked`] with
    /// [`InvalidData`](std::io::ErrorKind::InvalidData); truncation and
    /// over-production under the declaration pair
    /// [`ArchiveError::Corruption`] with
    /// [`UnexpectedEof`](std::io::ErrorKind::UnexpectedEof) and
    /// [`InvalidData`](std::io::ErrorKind::InvalidData) respectively. The
    /// full table is on [`StreamBound`](crate::StreamBound).
    ///
    /// **Under `Cap(n)` and `Unbounded` only the budget row is uniform.**
    /// Those bounds do not ask about the declaration, so declaration
    /// integrity is enforced incidentally by the staging backends (ZIP, 7z
    /// and RAR) and not at all by libarchive, where a truncated entry
    /// reads to a clean short EOF. That is a different verdict, not an
    /// earlier one — choose `DeclaredSize` when you need the check on
    /// every backend, and `DeclaredSize` + [`Read::take`](std::io::Read::take)
    /// when you need a window as well.
    ///
    /// Under `DeclaredSize`, one handler covers both arrival points:
    ///
    /// ```no_run
    /// use unified_archive::{Archive, ArchiveError, StreamBound};
    /// use std::io::{ErrorKind, Read};
    ///
    /// # fn damaged(_: &str) {}
    /// let archive = Archive::open("input.tar")?;
    /// let mut stream = match archive.extract_to_stream("payload.bin", StreamBound::DeclaredSize) {
    ///     Ok(s) => s,
    ///     // Arrival point 1: a staging backend saw it while materializing.
    ///     Err(e @ (ArchiveError::Corruption { .. } | ArchiveError::OperationBlocked { .. })) => {
    ///         damaged(&e.to_string());
    ///         return Ok(());
    ///     }
    ///     Err(e) => return Err(e.into()),
    /// };
    ///
    /// let mut buf = [0u8; 8192];
    /// loop {
    ///     match stream.read(&mut buf) {
    ///         Ok(0) => break,
    ///         Ok(_n) => { /* consume the chunk */ }
    ///         // Arrival point 2: the incremental path saw it on a read.
    ///         Err(e) if matches!(e.kind(), ErrorKind::UnexpectedEof | ErrorKind::InvalidData) => {
    ///             damaged(&e.to_string());
    ///             break;
    ///         }
    ///         Err(e) => return Err(e.into()),
    ///     }
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// For caller-supplied limits, password, or CRC verification, use
    /// [`Archive::extract_to_stream_with_options`].
    ///
    /// # Example
    /// ```no_run
    /// use unified_archive::{Archive, StreamBound};
    /// use std::io::Read;
    ///
    /// let archive = Archive::open("big.tar")?;
    /// let mut stream = archive.extract_to_stream("big_file.bin", StreamBound::DeclaredSize)?;
    ///
    /// let mut buffer = [0u8; 8192];
    /// loop {
    ///     // Surface read errors (cap overrun, corruption, I/O) as
    ///     // errors instead of mistaking them for EOF; a hostile
    ///     // archive can over-produce past its declared size
    ///     // (AD 0062 A.2 / R0080-0007).
    ///     let n = stream.read(&mut buffer)?;
    ///     if n == 0 { break; }
    ///     // Chunked read. NOTE: only libarchive-backed formats
    ///     // (TAR, ISO, …) stream without first buffering the entry;
    ///     // ZIP/7z/RAR materialize the entry before this loop starts.
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_to_stream"
    )]
    pub fn extract_to_stream(
        &self,
        file_path: &str,
        bound: crate::streaming::StreamBound,
    ) -> Result<crate::streaming::StreamingExtractor> {
        self.state.extract_to_stream(file_path, bound)
    }

    /// Extract a single file to a stream with caller-supplied options and
    /// an explicit [`StreamBound`](crate::streaming::StreamBound).
    ///
    /// Same as [`Archive::extract_to_stream`] but honors:
    /// - `options.limits` — applied to the per-entry safety pre-check, as
    ///   the hard ceiling on the backend materialization budget
    ///   (`min(max_file_size, max_total_size)`, R0001-0011), and (for
    ///   [`StreamBound::DeclaredSize`](crate::streaming::StreamBound::DeclaredSize))
    ///   as the unknown-size hard-cap fallback.
    /// - `options.password` — when `Some`, the archive is reopened via
    ///   [`Archive::open_encrypted`] before the read, mirroring the
    ///   password-aware behavior of the disk extraction paths.
    /// - `options.verify_crc32` — gated up front. Backends that cannot
    ///   verify CRC32 on a streaming read return
    ///   [`ArchiveError::Unsupported`] before any I/O runs.
    ///
    /// Other fields (`destination`, `overwrite`, `preserve_*`, `filter`,
    /// `progress`) describe disk-write or selective traversal semantics
    /// and have no effect on a single stream read.
    ///
    /// `bound` shapes the backend budget and the output cap exactly as
    /// documented on [`Archive::extract_to_stream`];
    /// [`StreamBound::DeclaredSize`](crate::streaming::StreamBound::DeclaredSize)
    /// uses the effective entry ceiling —
    /// `min(options.limits.max_file_size, options.limits.max_total_size)`
    /// — as the unknown-size fallback (R0001-0011).
    ///
    /// Violation classification is identical to
    /// [`Archive::extract_to_stream`]'s: a bound violation arrives either
    /// as a typed [`ArchiveError`] from this call (staging backends) or as
    /// an [`io::Error`](std::io::Error) from a later read (the incremental
    /// libarchive path). Under
    /// [`StreamBound::DeclaredSize`](crate::StreamBound::DeclaredSize) the
    /// two pair; under `Cap(n)` and `Unbounded` only the budget row is
    /// uniform across backends — see the table on
    /// [`StreamBound`](crate::StreamBound) (DCR-006 Amendments 4 and 5).
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_to_stream_with_options"
    )]
    pub fn extract_to_stream_with_options(
        &self,
        file_path: &str,
        options: &ExtractionOptions,
        bound: crate::streaming::StreamBound,
    ) -> Result<crate::streaming::StreamingExtractor> {
        self.state
            .extract_to_stream_with_options(file_path, options, bound)
    }

    /// Core selective extraction primitive (AD 0029).
    ///
    /// Traverses the archive once with a shared handle, materializing only
    /// entries for which `predicate` returns true. Link entries in the
    /// selection are surfaced as `SkippedSymlink`/`SkippedHardLink` warnings
    /// per FR-022 — they do not produce errors.
    ///
    /// # Bomb-detection caveat for selective extraction
    ///
    /// The archive-level compression-ratio guard
    /// (`ExtractionLimits::max_compression_ratio`) uses the archive's full
    /// on-disk size as the denominator and the **selected** uncompressed
    /// size as the numerator. For very small selections from CRC-less
    /// compressed formats (TAR.GZ, TAR.BZ2, TAR.XZ — which lack per-entry
    /// compressed sizes) this is more permissive than a true per-entry
    /// ratio would be: a hostile archive could pack a single huge entry
    /// and rely on the small selection to pull the computed ratio below
    /// the threshold. When extracting subsets from untrusted archives in
    /// those formats, tighten `ExtractionLimits::max_total_size` and
    /// `max_file_size` rather than relying on the ratio alone.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_some"
    )]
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

    /// Extract files matching a predicate.
    ///
    /// Thin wrapper over [`Archive::extract_some`] — single-pass through the
    /// archive with warning-aware return (FR-022).
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_filtered"
    )]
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

    /// Extract multiple files by their paths.
    ///
    /// Validates every path exists in the archive, then delegates to
    /// [`Archive::extract_some`] — the archive is traversed once per
    /// AD 0029 regardless of how many paths are selected.
    ///
    /// # Arguments
    ///
    /// * `paths` - Array of file paths within the archive to extract
    /// * `options` - Extraction options including destination directory
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::{Archive, ExtractionOptions};
    ///
    /// let archive = Archive::open("backup.zip")?;
    /// archive.extract_files(
    ///     &["readme.txt", "src/main.rs", "config.json"],
    ///     ExtractionOptions::new("./output"),
    /// )?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_files"
    )]
    pub fn extract_files(
        &self,
        paths: &[&str],
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>> {
        self.state.extract_files(paths, options)
    }

    /// Extract files by their IDs.
    ///
    /// Extracts files using their sequential indices (0-based) from the
    /// archive's file list. The ID is consistent across all archive formats
    /// and represents the position returned by `list_files()`.
    ///
    /// Validates every ID, then delegates to [`Archive::extract_some`] — the
    /// archive is traversed once per AD 0029 regardless of how many IDs are
    /// selected.
    ///
    /// # Reaching an entry whose name is not valid UTF-8
    ///
    /// This is the supported route, and it is why no by-raw-bytes selector
    /// exists (AD 0064, amended 2026-09-03). Selection here is positional:
    /// an ID indexes the listing and no name string participates, so an
    /// entry is reachable even when its archived name cannot be spelled as
    /// a `&str`. Pair it with [`ArchiveEntry::raw_path`](crate::ArchiveEntry::raw_path),
    /// which carries the exact stored bytes — find by bytes, act by ID:
    ///
    /// ```no_run
    /// # use unified_archive::{Archive, ExtractionOptions};
    /// # let archive = Archive::open("names.tar")?;
    /// let entries = archive.list_files()?;
    /// let wanted = entries
    ///     .iter()
    ///     .find(|e| e.raw_path() == Some(&b"caf\xFF.txt"[..]))
    ///     .expect("the entry is listed");
    /// archive.extract_by_ids(&[wanted.id()], ExtractionOptions::new("./out"))?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    ///
    /// The `&str`-keyed routes cannot always do this: two distinct raw
    /// names can lossy-decode to the same string, and those routes refuse
    /// the ambiguity rather than guess — pointing here. An ID is unique by
    /// construction, so a raw-bytes key would be no less ambiguous than the
    /// lossy one it replaced, only less often.
    ///
    /// **What this does not promise: a byte-faithful destination name.**
    /// The right entry is selected and its exact bytes are written, but the
    /// file lands under the lossy name, because the destination hand-off is
    /// still lossy (OI-0076-001 Required Actions 2 and 4). Two entries whose
    /// names collide therefore also collide on disk.
    ///
    /// # Arguments
    ///
    /// * `ids` - Array of file IDs (indices) to extract
    /// * `options` - Extraction options including destination directory
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::{Archive, ExtractionOptions};
    ///
    /// let archive = Archive::open("backup.rar")?;
    /// let entries = archive.list_files()?;
    ///
    /// // Print files with IDs
    /// for entry in entries.iter() {
    ///     println!("[{}] {}", entry.id(), entry.path());
    /// }
    ///
    /// // Extract files with IDs 0 and 2
    /// archive.extract_by_ids(
    ///     &[0, 2],
    ///     ExtractionOptions::new("./output"),
    /// )?;
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::extract_by_ids"
    )]
    pub fn extract_by_ids(
        &self,
        ids: &[usize],
        options: ExtractionOptions,
    ) -> Result<ResultWithWarnings<()>> {
        self.state.extract_by_ids(ids, options)
    }

    /// List all files in the archive
    ///
    /// Returns cached `&[ArchiveEntry]` (zero-cost repeated access).
    /// - First call: reads from backend, caches in `OnceCell`
    /// - Subsequent calls: returns cached slice (O(1), no allocation)
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::list_files, or unified_archive::v2::ModifyArchive::list_files in modify mode"
    )]
    pub fn list_files(&self) -> Result<&[ArchiveEntry]> {
        self.state.list_files()
    }

    /// List files for limit checking (metadata only, no CRC32 computation)
    ///
    /// Same contract as [`list_files`](Self::list_files) but without the
    /// facade `OnceCell` caching step — used by callers that want a
    /// listing without populating the facade cache. The backend-level
    /// cache (AD 0065) still serves the walk; one `Vec` clone pays for
    /// the owned-return contract.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::list_files_for_limits"
    )]
    pub fn list_files_for_limits(&self) -> Result<Vec<ArchiveEntry>> {
        self.state.list_files_for_limits()
    }

    /// Get count of entries in archive.
    ///
    /// **Mode-dependent semantics.** The meaning of the
    /// returned count differs by archive mode:
    ///
    /// - **Read / Modify mode** — returns the number of entries listed
    ///   in the archive's central directory / TOC. This is the number
    ///   of entries [`Archive::list_files`] would surface.
    /// - **Write mode** — returns the number of entries the writer has
    ///   already emitted (i.e. successful `add_*` calls). This is the
    ///   *write-progress* count, not the eventual entry count of the
    ///   completed archive — additional entries may still be added
    ///   before [`Archive::finish`].
    ///
    /// Callers that care about the difference already know which they
    /// have, because the mode is fixed by the constructor they called —
    /// [`Archive::open`] yields a read handle, [`Archive::create`] a write
    /// one. The mode is not otherwise observable: there is no `mode()`
    /// accessor on this type, which is one of the things the typed v2
    /// handles fix by making the distinction the type rather than a field.
    #[deprecated(
        since = "0.5.0",
        note = "use entry_count() on the v2 handle for your mode (ReadArchive / WriteArchive / ModifyArchive)"
    )]
    pub fn entry_count(&self) -> Result<usize> {
        self.state.entry_count()
    }

    /// Find a specific entry by path.
    ///
    /// **First-match-only contract.** Archives may
    /// legitimately contain duplicate paths (ZIP/7z central
    /// directories permit this); this helper returns the *first*
    /// match in `list_files()` order. Callers that need
    /// duplicate-aware lookup should use [`find_entries`](Self::find_entries)
    /// or `extract_by_ids`, which keys on
    /// [`ArchiveEntry::id`] instead.
    ///
    /// Performs O(n) linear search through all entries.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::find_entry, or unified_archive::v2::ModifyArchive::find_entry in modify mode"
    )]
    pub fn find_entry(&self, path: &str) -> Result<Option<ArchiveEntry>> {
        self.state.find_entry(path)
    }

    /// Find every entry whose path matches `path`.
    ///
    /// Returns *all* entries with the given path in `list_files()`
    /// order. Most archives have unique paths and this returns a
    /// single-element vector, but ZIP/7z central directories can
    /// legitimately contain duplicate paths (e.g. an archive that
    /// shadows an older entry with a newer one); callers that need
    /// every match should use this instead of [`find_entry`](Self::find_entry).
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::find_entries, or unified_archive::v2::ModifyArchive::find_entries in modify mode"
    )]
    pub fn find_entries(&self, path: &str) -> Result<Vec<ArchiveEntry>> {
        self.state.find_entries(path)
    }

    /// Validate integrity of all entries by verifying checksums
    ///
    /// This method performs actual integrity verification by:
    /// - RAR/RAR5: Using UnRAR's test mode (RAR_TEST) - no disk extraction
    /// - ZIP: Extracting to memory and verifying CRC32
    /// - 7z: Extracting to memory with built-in CRC32 verification
    /// - TAR/etc: Extracting to memory and verifying checksums
    ///
    /// Returns a report with the number of files validated and list of failures.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("data.rar")?;
    /// let report = archive.validate_integrity()?;
    ///
    /// if report.failed().is_empty() {
    ///     println!("✓ All {} files validated successfully", report.validated());
    /// } else {
    ///     println!("✗ {} files failed validation:", report.failed().len());
    ///     for path in report.failed() {
    ///         println!("  - {}", path);
    ///     }
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::validate_integrity"
    )]
    pub fn validate_integrity(&self) -> Result<ValidationReport> {
        self.state.validate_integrity()
    }

    /// Cheap archive-level CRC32 summary built from the listing's
    /// CRC32 metadata only.
    ///
    /// Computes the wrapping arithmetic sum of every entry's
    /// **already-stored** CRC32 — the same value 7-Zip displays as the
    /// "archive CRC". Entries whose listing has no CRC32 (libarchive
    /// formats: TAR, TAR.GZ, TAR.BZ2, TAR.XZ, ISO; standalone Gzip /
    /// Bzip2 / Xz) contribute nothing to the sum.
    ///
    /// # Format independence (R0072-0011)
    ///
    /// This method is **format-independent only when every entry of
    /// every archive being compared exposes a CRC32 in its listing**.
    /// RAR always does. ZIP and 7z do for the ordinary case but not
    /// unconditionally: an AE-2 AES ZIP entry stores the specification's
    /// placeholder rather than a checksum and lists `None` (DCR-012), and
    /// 7z's kCRC digest is optional, so an entry written without it lists
    /// `None` too. A ZIP and a TAR.GZ holding the same files never agree —
    /// TAR.GZ has no per-entry CRC32 metadata at all.
    ///
    /// For a true content-identity hash that handles CRC-less formats
    /// uniformly, use [`Archive::calculate_manifest_digest`], which
    /// streams each entry's payload through a CRC32 hasher when the
    /// listing does not carry one (AD 0047 / `docs/STREAM_CRC32.md`).
    ///
    /// # A zero result is ambiguous
    ///
    /// A returned `0` can mean any of three distinct states, and this
    /// method cannot tell them apart:
    ///
    /// - the archive is empty;
    /// - no entry exposes a CRC32 in its listing (every CRC-less format
    ///   named above), so nothing contributed to the sum;
    /// - the summed CRC32s genuinely wrap to `0` — a valid CRC32 value
    ///   and a valid sum (AD 0012), not a sentinel.
    ///
    /// Treat the result as a cheap fingerprint, not a presence check. To
    /// distinguish "no checksummable content" from a real zero sum, use
    /// [`Archive::calculate_manifest_digest`], which streams payloads for
    /// CRC-less entries and never conflates the empty and zero cases.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("file.zip")?;
    /// let crc = archive.calculate_archive_crc()?;
    /// println!("Archive CRC: {:08X}", crc);
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::calculate_archive_crc"
    )]
    pub fn calculate_archive_crc(&self) -> Result<u32> {
        self.state.calculate_archive_crc()
    }

    /// Calculate the manifest digest for archive identity
    ///
    /// Computes a CRC32-based digest from sorted per-entry CRC32 values.
    /// This is deterministic: same entries (regardless of order in archive)
    /// produce the same digest — unconditionally, duplicate-path archives
    /// included (DCR-012). See
    /// [`Self::calculate_content_multiset_digest_and_size`] for how
    /// CRC-less formats materialise the per-entry CRC32.
    ///
    /// Used by AdvancedDeduplicator for content-identity matching — two archives
    /// with identical file contents produce the same manifest_digest even if
    /// compressed differently or stored in different archive formats.
    ///
    /// Unlike [`Self::calculate_archive_crc`] (wrapping sum — less collision-resistant),
    /// this method sorts individual CRC32 hex representations and hashes the
    /// joined string, preserving per-entry identity.
    ///
    /// Returns empty string if the archive contains no file entries.
    ///
    /// **Naming note.** The historical name "manifest"
    /// suggests the digest covers paths and metadata — it does not.
    /// The digest is a *content multiset* hash: archives with the same
    /// per-entry CRC32 set produce the same digest regardless of
    /// filenames, directory layout, modification times, or
    /// permissions. New callers should prefer
    /// [`Self::calculate_content_multiset_digest_and_size`], which
    /// names the contract correctly and computes the total size in
    /// one pass. This shim is kept for source-compat.
    ///
    /// # Algorithm
    ///
    /// 1. For each file entry, resolve a CRC32:
    ///    - Use `entry.crc32()` when the listing carries one (most ZIP, 7z
    ///      and RAR5 entries).
    ///    - Otherwise — the TAR family and ISO always, plus AE-2 AES ZIP
    ///      entries and 7z entries lacking the optional kCRC digest —
    ///      stream the entry through a CRC32 hasher so the digest remains
    ///      a content-identity hash.
    /// 2. Convert each CRC32 to 8-char hex — one element per file entry,
    ///    so repeated contents appear as repeated elements
    /// 3. Sort lexicographically
    /// 4. Join with ","
    /// 5. CRC32-hash the joined string
    /// 6. Return as 8-char lowercase hex
    ///
    /// # Password required for AE-2 AES ZIP entries
    ///
    /// Inherited from
    /// [`Self::calculate_content_multiset_digest_and_size`]: AE-2 entries
    /// list no CRC32 (DCR-012), so their payloads are decrypted and read,
    /// and a handle opened without a password errors instead of returning
    /// a digest. See that method for the full note, including the
    /// still-mislabelled error variant (ticgit `9bdf2c`).
    ///
    /// # Performance
    ///
    /// On CRC-less formats (TAR, TAR+gz/bz2/xz, ISO) each file entry is
    /// decompressed to compute its CRC32. Since OI-0001-009 (ticgit
    /// `82bf8fd4`) the libarchive backend resolves them in a single
    /// traversal instead of re-opening the archive per entry, so a
    /// compressed TAR is decompressed once rather than once per member —
    /// still use [`Self::calculate_archive_crc`] when a cheaper summary
    /// suffices, since every payload is read either way.
    ///
    /// # Truncated entries (R6 / DCR-011)
    ///
    /// Inherited from
    /// [`Self::calculate_content_multiset_digest_and_size`]: a CRC-less
    /// entry whose payload does not match its declared size returns
    /// [`ArchiveError::Corruption`]
    /// rather than a digest computed over the short payload.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("file.zip")?;
    /// let digest = archive.calculate_manifest_digest()?;
    /// if !digest.is_empty() {
    ///     println!("Manifest digest: {}", digest);
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::calculate_manifest_digest"
    )]
    pub fn calculate_manifest_digest(&self) -> Result<String> {
        self.state.calculate_manifest_digest()
    }

    /// Calculate content-multiset digest and total uncompressed file size in
    /// a single pass over the entry list (R0070-0089).
    ///
    /// The previous `calculate_manifest_summary` implementation called
    /// `calculate_manifest_digest` separately, which re-walked the
    /// listing and re-computed CRC32 for every entry on CRC-less
    /// formats. Folding the two passes into one halves the cost on
    /// TAR/ISO-like backends where CRC32 is materialised by streaming
    /// the entry payload.
    ///
    /// `digest` represents content identity, not archive layout —
    /// archives with the same files but different names / directory
    /// structures produce identical digests, with no remaining
    /// exception (DCR-012). The naming
    /// "manifest digest" is misleading because no path data
    /// participates; the new helper name (`content_multiset_digest`)
    /// makes that explicit (R0070-0088). The legacy
    /// `calculate_manifest_digest` / `calculate_manifest_summary`
    /// methods are kept as thin shims for source-compat.
    ///
    /// # What the digest is a function of
    ///
    /// The sorted multiset of per-file-entry CRC32 values, and nothing
    /// else. Not paths, not directory layout, not entry order, not
    /// timestamps or permissions, not the compression method, and not
    /// which entries happen to share a name. Non-file entries
    /// (directories, symlinks, hard links) do not participate at all;
    /// an archive with no file entries returns the empty string.
    /// Collision resistance is CRC32-grade — the final fold is 32 bits
    /// wide, so this is an identity hint, not a cryptographic identity
    /// (AD-0047 amendment (a)).
    ///
    /// The digest is defined over the archive's **listing** multiset,
    /// not over what an extraction would materialise on disk. A
    /// shadowed duplicate contributes an element even though unpacking
    /// materialises only the surviving occurrence, and `total_size`
    /// likewise sums every occurrence. A caller who needs "the same
    /// files in the same places", or "the same files after extraction",
    /// must not use this method: it does not answer those questions and
    /// never did.
    ///
    /// # Duplicate entry paths
    ///
    /// Archives may legitimately repeat a path (TAR append/update
    /// semantics; ZIP/7z central directories permit shadowed entries).
    /// Each occurrence contributes one ordinary element — no occurrence
    /// ordinal, no positional suffix, nothing derived from the path. Two
    /// archives holding the same multiset of file contents therefore
    /// digest identically whether the duplicates share one path or
    /// occupy distinct paths (DCR-012 / OI-0001-008).
    ///
    /// Multiplicity is still significant: `n` copies of one payload
    /// contribute `n` elements, so a listing of `a.txt` alone and a
    /// listing of `a.txt` + `b.txt` with identical contents do *not*
    /// collide.
    ///
    /// On CRC-less formats (TAR family, ISO) the per-entry CRC32 is
    /// resolved by streaming each entry *by its stable listing id*
    /// (ti-2a6e3153), so every occurrence hashes its own payload and two
    /// duplicate-path archives that differ only in a shadowed payload
    /// digest differently. With the ordinal gone that id-keyed
    /// resolution is the only thing standing between those two archives:
    /// nothing in the *encoding* distinguishes them any more. Reverting
    /// the resolver to a by-path walk would produce a silent false
    /// positive.
    ///
    /// # Encoding change in 0.4.0 (DCR-012)
    ///
    /// Duplicate-path archives previously carried a zero-based per-path
    /// occurrence ordinal in the digest input (`<crc32-hex>#<ordinal>`,
    /// R0079-0028); their digests changed value once when it was
    /// removed. Unique-path archives are unaffected — ordinal 0 already
    /// emitted the bare hex, so their digests are byte-identical. The
    /// ordinal was a compensating control over the by-path CRC-less
    /// resolver that ticgit `2a6e3153` replaced; once resolution became
    /// id-keyed the ordinal encoded archive layout and nothing else,
    /// contradicting this method's own contract.
    ///
    /// The bump is a *minor* one despite no signature changing: a
    /// public-API diff against 0.3.1 shows no added, removed or altered
    /// `pub` item. What changed is the value this method returns, which
    /// callers compare against stored results, so code that still
    /// compiles no longer still agrees.
    ///
    /// # Password required for AE-2 AES ZIP entries
    ///
    /// **Behaviour change (DCR-012).** An AE-2 AES entry stores the
    /// specification's placeholder 0 in its CRC32 field rather than a
    /// checksum, so the listing reports `crc32: None` and this method
    /// resolves the value by decrypting and reading the payload. That
    /// needs the password.
    ///
    /// Consequently, on an archive holding AE-2 entries this method — and
    /// [`Self::calculate_manifest_digest`] and
    /// [`Self::calculate_manifest_summary`], which delegate to it —
    /// **requires a handle opened with
    /// [`Archive::open_encrypted`](crate::Archive::open_encrypted)**.
    /// Called on a password-less handle it returns an error instead of the
    /// `Ok` it previously produced. It previously produced that `Ok` by
    /// folding the placeholder 0 into the digest for every AE-2 entry,
    /// which made two AES ZIPs with entirely different contents collide —
    /// so the old success was wrong, not merely cheaper.
    ///
    /// Which error is raised is not yet what it should be: the ZIP
    /// no-password read path classifies the failure as
    /// [`ArchiveError::Format`] carrying a "Password required to decrypt
    /// file" message rather than [`ArchiveError::Password`]. That
    /// mislabel predates this change and is tracked as ticgit `9bdf2c`;
    /// do not pattern-match on `Format` to detect a missing password.
    ///
    /// Plaintext, ZipCrypto and AE-1 entries are unaffected — their
    /// listings carry a real CRC32 and never stream here.
    ///
    /// # Performance
    ///
    /// Entries that carry a per-entry CRC32 in their metadata cost one
    /// listing walk and no payload reads at all. That is every RAR5 file
    /// entry, every ZIP entry except the AE-2 AES case below, and every 7z
    /// entry that was written with the format's *optional* kCRC digest.
    ///
    /// On CRC-less formats (TAR family, ISO) every file entry's payload is
    /// decoded to materialise its CRC32. Since OI-0001-009 (ticgit
    /// `82bf8fd4`) the libarchive backend resolves all of them in a
    /// **single traversal** rather than re-opening the archive once per
    /// entry, so the cost is linear in the archive's bytes: a compressed
    /// TAR is decompressed once, not once per member. Prefer
    /// [`Self::calculate_archive_crc`] when a cheap summary suffices —
    /// this call still reads every payload, and still reports no progress.
    ///
    /// Two cases make a nominally CRC-carrying format pay payload cost.
    /// An AE-2 AES ZIP entry has no checksum to read, so each is decrypted
    /// and read in full (and, per the section above, a password is
    /// required); a 7z entry written without the optional kCRC digest is
    /// read in full for the same reason. Neither is resolved by a
    /// sequential walk — ZIP seeks into the indexed central directory, and
    /// sevenz-rust2 seeks by index into the TOC it materialized on open.
    ///
    /// # Truncated entries (R6 / DCR-011)
    ///
    /// On CRC-less formats the payload stream used to resolve a per-entry
    /// CRC32 is held to the listing's declared size **exactly**. An entry
    /// whose payload ends before its declaration — the shape a truncated
    /// TAR/CPIO/ISO member takes, where no per-entry checksum exists to
    /// catch it — now returns
    /// [`ArchiveError::Corruption`]
    /// naming that entry, instead of digesting the short payload and
    /// reporting success. Over-production past the declaration returns the
    /// same error. The digest surface is therefore a truncation detector on
    /// the TAR family and ISO, not only a content hash.
    ///
    /// Entries whose listing carries no size (raw gzip/bzip2/xz single-file
    /// readers) get no invented declaration: they keep a ceiling-only bound
    /// at the crate-default per-file limit, and an early end of stream stays
    /// an ordinary EOF. An entry whose listing *does* carry a CRC32 never
    /// streams here at all — which is most ZIP, 7z and RAR5 entries, but
    /// not the AE-2 AES ZIP or kCRC-less 7z exceptions named above.
    ///
    /// # The size term is typed, and may be incomplete (OI-0001-007)
    ///
    /// **Breaking change in 0.5.0.** The second element was a bare `u64`
    /// and is now a [`SizedContentTotal`]. It always was a partial sum —
    /// an entry whose listing declares no size contributed nothing, and
    /// the `u64` had no way to say so. The two populations that hit this
    /// are named in the section above: raw single-file `.gz`/`.bz2`/`.xz`
    /// members, and libarchive entries with an unset size field
    /// (R0001-0014). An all-`.gz` handle therefore returned a confident
    /// `0`.
    ///
    /// Migration is mechanical and the compiler finds every site:
    /// `total.sized_bytes()` restores the old number exactly, and
    /// `total.exact()` is the one to reach for when the caller was
    /// treating it as the archive's true size. See
    /// [`SizedContentTotal`] for why this is a struct rather than an
    /// `Option<u64>` (which would discard the partial sum) or a tuple.
    ///
    /// The digest is unaffected: unsized entries are hashed like any
    /// other, so an incomplete total sits beside a complete digest.
    #[cfg(feature = "integrity")]
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::calculate_content_multiset_digest_and_size"
    )]
    pub fn calculate_content_multiset_digest_and_size(
        &self,
    ) -> Result<(String, SizedContentTotal)> {
        self.state.calculate_content_multiset_digest_and_size()
    }

    /// Calculate content-multiset digest and total uncompressed file size.
    ///
    /// Thin shim over [`Self::calculate_content_multiset_digest_and_size`]
    /// kept for source-compat. New callers should prefer the typed
    /// helper directly (R0070-0088 / R0070-0089).
    ///
    /// # Why this shim moved with the primary (OI-0001-007)
    ///
    /// The shim exists for source-compat, so keeping its historical
    /// `(String, u64)` shape was the obvious call and is the wrong one.
    /// The only `u64` it could return is `SizedContentTotal::sized_bytes`
    /// — the partial sum — which means source-compat here would preserve
    /// a number that is silently short on raw `.gz`/`.bz2`/`.xz` handles
    /// and on libarchive entries with an unset size field, in a method
    /// whose own name promises a *summary*. Compatibility that keeps code
    /// compiling while it keeps producing the wrong figure is worse than
    /// the compile error: the error is found once, the figure is found by
    /// a user. So the shim returns [`SizedContentTotal`] too, and the
    /// 0.5.0 breaking window pays for it. Callers that genuinely want the
    /// old number say `.sized_bytes()` and have said so on purpose.
    ///
    /// # Performance
    ///
    /// Inherited from the underlying helper, and the reason this is not a
    /// metadata-only call: on formats without per-entry CRC32 in their
    /// metadata every payload is decompressed to compute one. Since
    /// OI-0001-009 the libarchive backend resolves all of them in a single
    /// traversal, so a compressed TAR is decompressed once rather than once
    /// per member — linear in the archive's bytes, not quadratic in its
    /// entry count. It is still a full read. When a cheap summary is all
    /// that is wanted, [`Self::calculate_archive_crc`] reads listing
    /// metadata only. See
    /// [`Self::calculate_content_multiset_digest_and_size`] for the full
    /// note.
    ///
    /// # Password required for AE-2 AES ZIP entries
    ///
    /// Inherited from the underlying helper: AE-2 entries list no CRC32
    /// (DCR-012), so their payloads are decrypted and read, and a handle
    /// opened without a password errors instead of returning a summary.
    /// See [`Self::calculate_content_multiset_digest_and_size`] for the
    /// full note.
    ///
    /// # Truncated entries (R6 / DCR-011)
    ///
    /// Inherited from the underlying helper: a CRC-less entry whose payload
    /// does not match its declared size returns
    /// [`ArchiveError::Corruption`]
    /// instead of a summary computed over the short payload.
    #[cfg(feature = "integrity")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::calculate_manifest_summary"
    )]
    pub fn calculate_manifest_summary(&self) -> Result<(String, SizedContentTotal)> {
        self.state.calculate_manifest_summary()
    }

    /// Detect if this archive is part of a multi-part archive set (FR-019)
    ///
    /// Multi-part archives split data across multiple files. End-to-end
    /// split-volume support currently covers RAR/RAR5 archives only.
    /// ZIP split-volume names may be discovered heuristically, but ZIP split
    /// extraction is not supported end-to-end. 7z numeric split volumes are
    /// read as one concatenated archive (OI-0080-004, 2026-09-05); their
    /// grouping through the volume-set parser is the open question R0080-0093.
    ///
    /// Recognized naming schemes: ZIP split sets (`x.zip` + `x.zNN`),
    /// new-style RAR volumes (`x.partN.rar`), old-style RAR volumes
    /// (`x.rar` + `x.rNN`, rolling into `x.sNN` after `.r99`;
    /// R0079-0029), and pure numeric suffixes (`x.001`, `x.002`, ...).
    /// Sibling volumes are matched by file name only — their contents
    /// are never opened.
    ///
    /// Name classification, grouping and volume order are delegated to
    /// [`crate::format::multipart`], and the set is *anchored* on the
    /// member that was opened. Every member of one set therefore reports
    /// the same list: opening `x.rar`, `x.r00` or `x.r01` of an old-style
    /// set all return the whole series (OI-0001-006), and a directory
    /// holding a second, larger set cannot capture this handle.
    ///
    /// Returns `(is_multipart, part_files)` where:
    /// - `is_multipart`: true if this archive is part of a multi-part set
    /// - `part_files`: list of all detected part files in the set (sorted)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("backup.part1.rar")?;
    /// let (is_multipart, parts) = archive.detect_multipart()?;
    /// if is_multipart {
    ///     println!("Found {} parts: {:?}", parts.len(), parts);
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::detect_multipart"
    )]
    pub fn detect_multipart(&self) -> Result<(bool, Vec<PathBuf>)> {
        self.state.detect_multipart()
    }

    /// The typed volume-set report for this archive: which files form its
    /// set, in what order, and **what is wrong with it**.
    ///
    /// This is the answer [`Self::detect_multipart`] and
    /// [`Self::multipart_layout`] cannot give. Both reduce the set to a list
    /// of paths, which can say "these three files" but not "and a fourth is
    /// missing between them". A hole, a duplicated volume number and a
    /// foreign sibling all arrive here as [`crate::format::multipart::VolumeSetDefect`]s; through the
    /// other two they arrive as a shorter list, or as no signal at all.
    ///
    /// Nothing is recomputed to provide this. The parser already produced a
    /// report on every `detect_multipart` call and the tuple simply discarded
    /// it — which is why this is an additive method rather than a change to
    /// either existing shape. [`MultipartLayout`] is deliberately left alone:
    /// widening it would be a breaking change to a type callers match on, and
    /// a caller who does not care about defects should not have to.
    ///
    /// # Errors
    ///
    /// Write-mode handles are refused: multipart discovery would walk the
    /// destination directory for siblings of an archive still being written
    /// and report filesystem noise as a set. An unreadable parent directory
    /// surfaces as [`ArchiveError::Io`] rather than as "not multipart", so a
    /// permission problem is distinguishable from an honest single-volume
    /// answer.
    ///
    /// # Formats that cannot be multi-volume
    ///
    /// A format whose `supports_multipart()` is false reports
    /// [`crate::format::multipart::VolumeSetReport::Unvolumed`] without scanning the directory at all.
    /// It no longer includes 7z: `multipart_read` became `Support::Full` on
    /// 2026-09-05 (OI-0080-004) and `supports_multipart()` derives from it, so
    /// a 7z set is scanned rather than reported `Unvolumed`. R0080-0093, the
    /// routing question, is still recorded as open and no test pins what a 7z
    /// volume set reports here.
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::volume_set_report"
    )]
    pub fn volume_set_report(&self) -> Result<crate::format::multipart::VolumeSetReport> {
        self.state.volume_set_report()
    }

    /// Detect this archive's multipart layout, returning a typed
    /// [`MultipartLayout`] (R0075-0083).
    ///
    /// Replaces the historical `(bool, Vec<PathBuf>)` shape from
    /// [`Self::detect_multipart`]. Single-part archives surface as
    /// [`MultipartLayout::Single { path }`](MultipartLayout::Single)
    /// with `path` equal to the source archive; multipart archives
    /// surface as [`MultipartLayout::Multi { parts }`](MultipartLayout::Multi)
    /// with all detected volumes in volume order.
    ///
    /// New code should prefer this method. `detect_multipart` is kept
    /// non-deprecated for v0.3 to avoid migration noise across
    /// existing call sites; v0.4 will deprecate it formally.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::{Archive, MultipartLayout};
    ///
    /// let archive = Archive::open("backup.part1.rar")?;
    /// match archive.multipart_layout()? {
    ///     MultipartLayout::Single { path } => {
    ///         println!("Single archive at {}", path.display());
    ///     }
    ///     MultipartLayout::Multi { parts } => {
    ///         println!("Multipart set with {} volumes", parts.len());
    ///     }
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::multipart_layout"
    )]
    pub fn multipart_layout(&self) -> Result<MultipartLayout> {
        self.state.multipart_layout()
    }

    /// Check for symlinks in archive and return warnings (FR-022)
    ///
    /// Scans entries for symlink and hard link types. All backends now classify
    /// link entries: libarchive reads link types from archive metadata,
    /// ZipReader uses `is_symlink()`, SevenZ inspects
    /// `windows_attributes` (Unix mode + reparse point), and UnRAR uses `redir_type`
    /// for symlinks, junctions, and hard links.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use unified_archive::Archive;
    ///
    /// let archive = Archive::open("data.tar.gz")?;
    /// let warnings = archive.check_symlinks()?;
    /// for warning in &warnings {
    ///     eprintln!("Warning: {}", warning);
    /// }
    /// # Ok::<(), unified_archive::ArchiveError>(())
    /// ```
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ReadArchive::check_symlinks"
    )]
    pub fn check_symlinks(&self) -> Result<Vec<ArchiveWarning>> {
        self.state.check_symlinks()
    }

    /// Open an existing archive for in-place modification, with the
    /// default [`ModificationOptions`].
    ///
    /// Queued edits are applied by [`Archive::commit_changes`]; nothing
    /// touches the archive on disk until then.
    #[cfg(feature = "modify")]
    #[cfg_attr(not(feature = "libarchive"), allow(unreachable_code, unused_variables))]
    #[deprecated(since = "0.5.0", note = "use unified_archive::v2::ModifyArchive::open")]
    pub fn modify(path: impl AsRef<Path>) -> Result<Self> {
        ArchiveState::modify(path).map(|state| Self { state })
    }

    /// Open an archive for modification with explicit [`ModificationOptions`].
    ///
    /// Behaves identically to [`Archive::modify`] except the supplied
    /// `options` are honored at `commit_changes()` time. When `None` is
    /// desired (i.e. defaults), call `modify(path)` instead.
    ///
    /// Honored fields:
    /// - `create_backup` + `backup_suffix`: original archive is copied to
    ///   `<path>.<backup_suffix>` immediately before the temp file is renamed
    ///   into place.
    /// - `preserve_metadata`: when true, `commit_changes()` preserves
    ///   modification time, access time, creation/birth time, and Unix
    ///   permissions via metadata-aware add helpers on both ZipWriter
    ///   and libarchive backends. The ZIP writer attaches a 0x5455
    ///   ("Universal Time") extra-field block; the libarchive writer
    ///   uses `archive_entry_set_atime` / `archive_entry_set_birthtime`.
    ///   `Archive::open(...).list_files()` surfaces these timestamps
    ///   back through `accessed` and `created` for ZIP archives: the
    ///   sole `zip`-crate backend reads the 0x5455 extended-timestamp
    ///   extra field from each central-directory record (OI-0065-002).
    /// - `compression`: overrides compression settings during archive recreation.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::open_with_options"
    )]
    pub fn modify_with_options(
        path: impl AsRef<Path>,
        options: ModificationOptions,
    ) -> Result<Self> {
        ArchiveState::modify_with_options(path, options).map(|state| Self { state })
    }

    /// Add an entry to archive (for Modify mode) — snapshot semantic.
    ///
    /// The byte slice is captured into an owned `Vec<u8>` at call
    /// time, so the caller can mutate or drop the source slice
    /// immediately and the data is safe inside the tracker. Commit
    /// is retryable indefinitely because the bytes are owned.
    /// Changes are applied when `commit_changes()` is called.
    /// In Write mode, use `add_file_from_data()` instead.
    ///
    /// For a 5 GB add that would blow RAM through the snapshot path,
    /// prefer [`Archive::add_entry_from_path`] (live filesystem
    /// path) or [`Archive::add_entry_from_reader`] (owned reader);
    /// both stream the payload at commit time without buffering the
    /// entire entry.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::add_entry"
    )]
    pub fn add_entry(&mut self, path: &str, data: &[u8]) -> Result<()> {
        self.state.add_entry(path, data)
    }

    /// Add an entry from a filesystem path (for Modify mode) — live
    /// path captured at call time and streamed at commit time
    /// (AD 0062 A.4).
    ///
    /// Routes through the writer's `add_file_from_path` helper so
    /// when `preserve_metadata = true` on the active
    /// [`ModificationOptions`], source mtime / atime / btime / Unix
    /// permissions flow into the new archive entry automatically.
    /// Only the path is captured here — commit reopens it and
    /// archives its contents then (the live-path design, AD 0062
    /// A.4). A same-path replacement written before `commit_changes()`
    /// is picked up silently: the current contents are archived. The
    /// commit returns the underlying I/O error only when the source is
    /// deleted or rendered unreadable by commit time; other queued
    /// entries are unaffected.
    ///
    /// This is the recommended path for large file adds — the
    /// payload never buffers in RAM and the writer's per-backend
    /// fast path handles compression directly from the file.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::add_entry_from_path"
    )]
    pub fn add_entry_from_path(&mut self, archive_path: &str, fs_path: &Path) -> Result<()> {
        self.state.add_entry_from_path(archive_path, fs_path)
    }

    /// Add an entry from an owned reader (for Modify mode) — live
    /// stream captured at call time and consumed at commit time
    /// (AD 0062 A.4).
    ///
    /// `size`:
    /// - `Some(n)` is trusted as the libarchive-header value.
    ///   Length mismatches between the declared `n` and the actual
    ///   stream length surface as
    ///   [`ArchiveError::Corruption`](crate::ArchiveError) at
    ///   commit time.
    /// - `None` triggers tempfile staging via
    ///   `stage_unknown_size_entry` (also used for retained-entry
    ///   streaming) so the reader is drained chunk-by-chunk into a
    ///   tempfile to learn the actual length before the libarchive
    ///   header is written. RAM stays bounded by the streaming
    ///   chunk size regardless of entry size.
    ///
    /// **Reader is consumed; retry requires a fresh `modify()` handle.**
    /// [`Archive::commit_changes`] takes `self` by
    /// value, so a commit failure consumes both the partially-drained
    /// reader and the modify handle. Use
    /// [`Archive::clear_operations`] *before* calling
    /// `commit_changes` if you need to swap out a reader-source entry;
    /// after a failed commit, open a fresh `Archive::modify()` and
    /// requeue.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::add_entry_from_reader"
    )]
    pub fn add_entry_from_reader<R>(
        &mut self,
        archive_path: &str,
        reader: R,
        size: Option<u64>,
    ) -> Result<()>
    where
        R: std::io::Read + Send + 'static,
    {
        self.state.add_entry_from_reader(archive_path, reader, size)
    }

    /// Add a directory entry to archive (for Modify mode)
    ///
    /// In Modify mode, this tracks the directory addition. Changes are applied
    /// when `commit_changes()` is called.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::add_directory_entry"
    )]
    pub fn add_directory_entry(&mut self, path: &str) -> Result<()> {
        self.state.add_directory_entry(path)
    }

    /// Remove an entry from archive (for Modify mode) by path.
    ///
    /// Marks **every** source entry carrying this path for removal. Archives
    /// that legitimately contain duplicate paths (ZIP/7z) have each record
    /// removed — use [`Archive::remove_entry_by_id`] to target a single
    /// record.
    ///
    /// Returns the number of source entries that matched and were queued for
    /// removal. Zero means the path did not appear in the source listing —
    /// callers who need strict removal semantics should check the return
    /// value. Changes are applied when `commit_changes()` is called.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::remove_entry"
    )]
    pub fn remove_entry(&mut self, path: &str) -> Result<usize> {
        self.state.remove_entry(path)
    }

    /// Remove a single entry from archive (for Modify mode) by its ID.
    ///
    /// Targets the exact entry at positional index `id` within `list_files()`
    /// order — the precise removal API for archives containing duplicate
    /// paths.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::remove_entry_by_id"
    )]
    pub fn remove_entry_by_id(&mut self, id: usize) -> Result<()> {
        self.state.remove_entry_by_id(id)
    }

    /// Replace an entry in archive (for Modify mode).
    ///
    /// Convenience method that removes **every** entry with the given path
    /// and adds a single new one. For archives with duplicate paths use
    /// [`Archive::remove_entry_by_id`] + [`Archive::add_entry`] explicitly.
    ///
    /// **No-match note:** if `path` does not exist in the source listing,
    /// the underlying [`remove_entry`](Self::remove_entry) silently
    /// returns zero matches and the new entry is added regardless,
    /// leaving the archive shape equivalent to a plain `add_entry(path,
    /// data)`. Callers that need strict replace-or-fail semantics
    /// should call `remove_entry(path)?` themselves and check its
    /// return value before adding. The intentional silent-add shape
    /// mirrors `tar --update` and matches the contract documented on
    /// `remove_entry`.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::replace_entry"
    )]
    pub fn replace_entry(&mut self, path: &str, data: &[u8]) -> Result<()> {
        self.state.replace_entry(path, data)
    }

    /// Replace an entry from a filesystem path (AD 0062 A.4).
    ///
    /// Symmetric `_from_path` companion to [`Self::replace_entry`].
    /// Equivalent to `remove_entry(path)` followed by
    /// `add_entry_from_path(path, fs_path)`. The same zero-match-is-
    /// silent semantic applies — if the path does not exist in the
    /// source listing, the new entry is added regardless.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::replace_entry_from_path"
    )]
    pub fn replace_entry_from_path(&mut self, path: &str, fs_path: &Path) -> Result<()> {
        self.state.replace_entry_from_path(path, fs_path)
    }

    /// Replace an entry from an owned reader (AD 0062 A.4).
    ///
    /// Symmetric `_from_reader` companion to [`Self::replace_entry`].
    /// `size` follows the same `Some` / `None` contract as
    /// [`Self::add_entry_from_reader`].
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::replace_entry_from_reader"
    )]
    pub fn replace_entry_from_reader<R>(
        &mut self,
        path: &str,
        reader: R,
        size: Option<u64>,
    ) -> Result<()>
    where
        R: std::io::Read + Send + 'static,
    {
        self.state.replace_entry_from_reader(path, reader, size)
    }

    /// Get pending operations count.
    ///
    /// Returns the total queued additions, removals, and directory entries,
    /// or `OperationBlocked` if the archive is not in Modify mode (rather
    /// than silently returning zero, which hid misuse from read/write
    /// handles).
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::pending_operations"
    )]
    pub fn pending_operations(&self) -> Result<usize> {
        self.state.pending_operations()
    }

    /// Clear pending operations.
    ///
    /// Returns `OperationBlocked` if the archive is not in Modify mode
    /// rather than silently no-oping.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::clear_operations"
    )]
    pub fn clear_operations(&mut self) -> Result<()> {
        self.state.clear_operations()
    }

    /// Commit changes to archive (for Modify mode).
    ///
    /// Applies all tracked modifications (additions, removals, replacements) to the archive.
    /// This creates a new archive with the modifications and replaces the original.
    ///
    /// # Process
    /// 1. Validate the pending commit (namespace conflicts, retained-path
    ///    shape, statically-knowable option gates).
    /// 2. Create a temporary archive in the same format.
    /// 3. Copy retained entries from the original — except symlinks,
    ///    hard links and other non-regular entries, which the rewrite
    ///    **drops with a warning** (see below).
    /// 4. Materialise queued sources (buffered / path / reader) and write them.
    /// 5. Atomically rename the temp file over the original (with optional
    ///    backup), carrying the original file's own permissions across the
    ///    replace (R0079-0021).
    ///
    /// # Dropped link / special entries (FR-022)
    ///
    /// The rewrite can only re-emit regular files and directories, so a
    /// retained symlink, hard link, or other non-regular entry
    /// (FIFO, socket, device node) is **dropped** — the committed
    /// archive does not contain it. This is lossy and it is not
    /// silent: one
    /// [`ArchiveWarning::SkippedUnsupportedEntry`](crate::error::ArchiveWarning)
    /// carrying the entry path and kind is emitted per dropped entry.
    /// The operation is **not** refused and the entry is **not**
    /// re-emitted in some substitute form.
    ///
    /// This method discards those warnings to keep its `Result<()>`
    /// signature. Call
    /// [`Archive::commit_changes_with_warnings`] instead to receive
    /// them; that is the only way to learn which entries the round-trip
    /// lost.
    ///
    /// # Crash safety and temporary files
    ///
    /// The rewrite is copy-on-write: every byte lands in a sibling
    /// staging file named `<archive>.tmp.<pid>.<nanos>.<counter>` and
    /// the original is only replaced by a single atomic rename at the
    /// very end. There is deliberately **no journal** (DEF-005): a
    /// crash, kill, or power loss mid-rewrite therefore leaves the
    /// original archive byte-for-byte intact — either the rename
    /// happened and the new archive is installed, or it did not and
    /// nothing was touched.
    ///
    /// The accepted cost is an orphaned staging file: a process that
    /// dies mid-rewrite cannot clean up after itself. Every *error*
    /// path removes its own staging file (and a partially written
    /// backup, and a backup orphaned by a failed rename), so a
    /// returned `Err` never leaks one; only an abnormal process exit
    /// does. Such orphans are inert, are never read back, and are
    /// recognizable by the `.tmp.<pid>.<nanos>.<counter>` suffix
    /// appended after the original extension.
    ///
    /// # Metadata preservation on the replaced archive
    ///
    /// The atomic rename installs a **new inode** in place of the
    /// original, so only metadata this method explicitly re-applies
    /// survives. The contract is **mode bits only**: the original
    /// archive's Unix permission bits are copied onto the replacement
    /// before the rename (R0079-0021) so the swap cannot silently
    /// widen access (e.g. a `0600` archive resurfacing as `0644`).
    /// That is a security guarantee (anti-widening), not a general
    /// metadata-faithfulness guarantee.
    ///
    /// Everything else tied to the original inode is **lost**:
    /// ownership (uid/gid), POSIX ACLs, extended attributes / security
    /// labels (SELinux, xattrs), and the file's own timestamps (the
    /// replacement carries the rewrite's wall-clock times). Callers
    /// that depend on any of these must re-apply them after commit.
    /// See `Limitations.md` (modification section) for the
    /// user-facing statement of this behavior.
    ///
    /// # Consume-on-error contract
    ///
    /// `commit_changes` takes `self` by value. The handle is consumed
    /// regardless of whether the commit succeeds or fails — including
    /// for **recoverable** failures like duplicate planned outputs,
    /// invalid backup suffixes, or mid-rewrite I/O errors. Callers
    /// who need preflight validation should:
    ///
    /// - Use [`Archive::pending_operations`] to inspect the queue before
    ///   committing.
    /// - Call [`Archive::clear_operations`] to discard queued reader
    ///   sources without materialising them (helpful when a reader
    ///   has gone bad).
    /// - For the consumed handle path: open a fresh
    ///   [`Archive::modify`] handle after a failed commit and
    ///   re-queue. The advisory lock from the previous handle is
    ///   released on drop, so the new `modify()` call can re-acquire
    ///   it.
    ///
    /// A non-consuming `try_commit_changes(&mut self)` is exposed via
    /// [`crate::v2::ModifyArchive`] (behind the `v2-api` feature) for
    /// callers that want to validate their queued operations without
    /// throwing the handle away on rejection (R0075-0039).
    ///
    /// # Errors
    /// Returns error if not in Modify mode or if I/O operations fail.
    #[cfg(feature = "modify")]
    #[deprecated(
        since = "0.5.0",
        note = "use unified_archive::v2::ModifyArchive::commit_changes"
    )]
    pub fn commit_changes(self) -> Result<()> {
        self.state.commit_changes()
    }

    /// [`Archive::commit_changes`], returning the warnings the rewrite
    /// produced instead of dropping them.
    ///
    /// **Carries no `#[deprecated]`, and that is deliberate:** neither of
    /// the v2 handle's commit methods returns warnings, so there is
    /// nowhere to point a caller who needs them. See this module's
    /// documentation for the other four methods in the same position, and
    /// ticgit `7dd69d` for the gap.
    #[cfg(feature = "modify")]
    pub fn commit_changes_with_warnings(self) -> Result<ResultWithWarnings<()>> {
        self.state.commit_changes_with_warnings()
    }
}
