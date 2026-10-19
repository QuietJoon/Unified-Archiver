//! # unified-archive
//!
//! Unified, ergonomic Rust library for archive inspection, extraction, and creation.
//!
//! This library provides a consistent, high-level API for working with multiple archive formats
//! (RAR, RAR5, ZIP, 7z, TAR, TAR.GZ, TAR.BZ2, TAR.XZ, TAR.ZST, TAR.LZ4, TAR.LZMA, GZIP, BZIP2,
//! XZ, ZST, LZ4, LZMA, ISO) without requiring format-specific code. Write once, work with any
//! format.
//!
//! ## Features
//!
//! - ✨ **Unified Interface** - Same API for all formats
//! - 🔍 **Automatic Format Detection** - Magic byte and extension-based detection
//! - 🌊 **libarchive-backed Streaming** - True streaming for TAR family, ISO,
//!   and standalone Gzip/Bzip2/Xz; native ZIP/7z/RAR backends buffer the
//!   selected entry into memory before exposing a `Read` adapter, so memory
//!   usage tracks per-entry size for those formats. See [`Archive::extract_to_stream`]
//!   and the per-backend notes in `docs/USER_MANUAL.md` for details.
//! - 🚀 **High Performance** - SIMD CRC32 on supported targets
//! - 🔐 **Encrypted Read Support** - Encrypted archives (RAR, RAR5, ZIP, 7z)
//! - ✅ **Integrity Validation** - CRC32 verification
//! - 📊 **Rich Metadata** - Sizes, timestamps, CRC32, permissions
//! - 🛡️ **SFX Detection and Opening** - Identify and open self-extracting archives across platforms
//! - 🏗️ **Archive Creation** - Create ZIP, 7z, TAR archives with compression
//!
//! ## Quick Examples
//!
//! ### List Archive Contents
//!
//! ```no_run
//! use unified_archive::Archive;
//!
//! let archive = Archive::open("document.zip")?;
//!
//! for entry in archive.list_files()? {
//!     println!("{}: {} bytes (CRC32: {:08X?})",
//!         entry.path(),
//!         entry.size().unwrap_or(0),
//!         entry.crc32()
//!     );
//! }
//! # Ok::<(), unified_archive::ArchiveError>(())
//! ```
//!
//! ### Extract All Files
//!
//! ```no_run
//! use unified_archive::{Archive, ExtractionOptions};
//!
//! let archive = Archive::open("backup.7z")?;
//!
//! let options = ExtractionOptions::new("./output")
//!     .with_preserve_permissions(true)
//!     .with_verify_crc32(true);
//!
//! let result = archive.extract_all(options)?;
//! for warning in result.warnings() {
//!     eprintln!("warning: {warning}");
//! }
//! # Ok::<(), unified_archive::ArchiveError>(())
//! ```
//!
//! ### Extract to Memory
//!
//! ```no_run
//! use unified_archive::Archive;
//!
//! let archive = Archive::open("data.rar")?;
//! let data = archive.extract_to_memory("config.json")?;
//! let text = String::from_utf8(data)?;
//! println!("Config: {}", text);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ### Streaming Extraction
//!
//! Propagate read errors instead of treating them as EOF — corruption
//! and I/O failures surface through `Err`. Pass a [`StreamBound`] to
//! choose the output cap: [`StreamBound::DeclaredSize`] (the safe
//! default) and [`StreamBound::Cap`] report over-production as an
//! `Err`, while [`StreamBound::Unbounded`] forwards bytes verbatim and
//! trusts the source.
//!
//! ```no_run
//! use unified_archive::{Archive, StreamBound};
//! use std::io::Read;
//!
//! let archive = Archive::open("large.zip")?;
//! let mut stream = archive.extract_to_stream("huge_file.bin", StreamBound::DeclaredSize)?;
//!
//! let mut buffer = [0u8; 8192];
//! loop {
//!     let n = stream.read(&mut buffer)?;
//!     if n == 0 { break; }
//!     // Process chunk — note that actual streaming behavior depends on backend
//!     // (libarchive truly streams; native backends may buffer)
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ### Password-Protected Archives
//!
//! ```no_run
//! use unified_archive::Archive;
//!
//! // Check if password is required
//! let archive = Archive::open("secret.rar")?;
//! if archive.is_encrypted()? {
//!     println!("Password required");
//! }
//!
//! // Open with password
//! let archive = Archive::open_encrypted("secret.rar", "mypassword")?;
//! let entries = archive.list_files()?;
//! # Ok::<(), unified_archive::ArchiveError>(())
//! ```
//!
//! ### Create Archives
//!
//! ```no_run
//! # #[cfg(feature = "create")]
//! # {
//! use unified_archive::{Archive, CompressionOptions, WritableFormat};
//!
//! // `CompressionOptions` is `#[non_exhaustive]`, so a struct literal — with
//! // or without `..Default::default()` — does not compile outside the crate.
//! // `for_writable` carries the "this format can be written" invariant; the
//! // fields stay `pub`, so `options.level = …` remains available.
//! let options = CompressionOptions::for_writable(WritableFormat::ZIP);
//!
//! let mut creator = Archive::create("backup.zip", options)?;
//! creator.add_file_from_data("readme.txt", b"Hello, world!")?;
//! creator.add_directory_recursive("./src")?;
//! creator.finish()?;
//! # }
//! # Ok::<(), unified_archive::ArchiveError>(())
//! ```
//!
//! ### Detect Self-Extracting Archives (SFX)
//!
//! ```no_run
//! use unified_archive::Archive;
//!
//! # #[cfg(feature = "sfx")]
//! # {
//! let result = Archive::detect_sfx("installer.exe")?;
//! // `payload_coordinates()` yields the three fields together, or `None` if
//! // this is not an SFX — prefer it over unwrapping the accessors one by one.
//! if let Some((format, offset, stub)) = result.payload_coordinates() {
//!     println!("Found {format:?} archive at offset {offset}");
//!     println!("Stub type: {stub:?}");
//! }
//! # }
//! # Ok::<(), unified_archive::ArchiveError>(())
//! ```
//!
//! ## Supported Formats
//!
//! | Format    | Open | Extract | Create via `Archive::create` | Encrypted Read | SFX Detection |
//! |-----------|------|---------|------------------------------|----------------|---------------|
//! | **RAR**   | ✅   | ✅      | ❌                           | ✅             | ✅            |
//! | **RAR5**  | ✅   | ✅      | ❌                           | ✅             | ✅            |
//! | **ZIP**   | ✅   | ✅      | ✅                           | ✅             | ✅            |
//! | **7z**    | ✅   | ✅      | ✅                           | ✅†            | ✅            |
//! | **TAR**   | ✅   | ✅      | ✅                           | ❌             | ❌            |
//! | **TAR.GZ**| ✅   | ✅      | ✅                           | ❌             | ❌            |
//! | **TAR.BZ2**| ✅  | ✅      | ✅                           | ❌             | ❌            |
//! | **TAR.XZ**| ✅   | ✅      | ✅                           | ❌             | ❌            |
//! | **TAR.ZST**| ✅  | ✅      | ✅‡                          | ❌             | ❌            |
//! | **TAR.LZ4**| ✅  | ✅      | ✅‡                          | ❌             | ❌            |
//! | **TAR.LZMA**| ✅ | ✅      | ✅‡                          | ❌             | ❌            |
//! | **GZIP**  | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **BZIP2** | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **XZ**    | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **ZST**   | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **LZ4**   | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **LZMA**  | ✅   | ✅      | ❌                           | ❌             | ❌            |
//! | **ISO**   | ✅   | ✅      | ❌                           | ❌             | ❌            |
//!
//! *Optional Windows-only RAR creation exists via `external::RarCreator` behind the `external-rar-create` feature.*
//! *† 7z encryption: read-only via `open_encrypted()`; encrypted creation is not supported by `Archive::create()`.*
//! *‡ TAR.ZST / TAR.LZ4 / TAR.LZMA creation needs a libarchive built with the matching zstd / lz4 / lzma write filter; a missing filter fails at writer construction rather than degrading.*
//! Standalone `.gz`/`.bz2`/`.xz` files are supported for read/extract via libarchive's
//! raw-format binding (MADR-0019). Creation of standalone compressed files is out of scope
//! per AD 0018; use the TAR compound variants to produce compressed archives.
//! ZIP encryption is read-only today (MADR-0027): `open_encrypted()` reads
//! WinZip AES and legacy ZipCrypto archives, and `Archive::create()` refuses
//! password-based ZIP creation with `OperationBlocked`. That refusal is a
//! **hold, not a settled rejection** — MADR-0027's original permanent ban was
//! amended to "deferred behind an explicit default-off opt-in", and the owner
//! paused that opt-in on 2026-09-01. The `zip` crate can write AES entries, so
//! nothing upstream prevents it.
//!
//! ## Performance
//!
//! - **CRC32**: SIMD-accelerated checksum validation
//! - **Memory**: <100MB for multi-GB archives with libarchive-backed formats (streaming architecture);
//!   native ZIP (`zip` crate), 7z (SevenZ), and RAR (UnRAR) backends buffer individual entries in memory
//!   during streaming extraction
//! - **Detection**: <100ms for SFX detection (first 1MB scan)
//!
//! ## Architecture
//!
//! This library uses four backend engines:
//! - **zip**: ZIP read/extract/create — the sole ZIP backend for both
//!   encrypted and unencrypted archives (AD 0007 collapse)
//! - **sevenz-rust2**: 7z read/extract (native Rust)
//! - **libarchive**: TAR family, single-file compressed formats, ISO, and archive creation
//! - **UnRAR**: RAR/RAR5 with full CRC32 support (statically linked)
//!
//! Format detection is automatic using magic byte signatures.
//!
//! ## See Also
//!
//! - [Archive] - Main entry point for archive operations
//! - [ArchiveEntry] - File metadata within archives
//! - [ExtractionOptions] - Configure extraction behavior
//! - [ProgressCallback] - Monitor extraction progress

// Core modules
// AD 0058: a build with no backend at all is not a supported configuration.
// Every backend is feature-gated, so selecting none leaves `ArchiveBackend`
// with no variants — and a `match` on a reference to an empty enum is not
// accepted, which surfaces as a wall of "non-exhaustive patterns" errors
// pointing at code that is not the problem. Say what is actually wrong.
//
// The floor is `read-minimal` (`read` + `zip-read`), never the empty set: that
// is what AD-0058's profile table has always said, and it is the profile the
// footprint claim is measured against.
#[cfg(not(any(
    feature = "zip-read",
    feature = "zip-write",
    feature = "sevenzip",
    feature = "rar-support",
    feature = "libarchive"
)))]
compile_error!(
    "unified-archive needs at least one backend feature. The minimum useful \
     build is `--features read,zip-read` (AD-0058's `read-minimal` profile); \
     see the `[features]` table in Cargo.toml for the rest."
);

pub mod archive;
pub(crate) mod backend; // D1: ReadBackend trait scaffold (R0068-0029)
pub mod entry;
pub mod error;
pub mod format;
pub mod options;
pub mod password;
pub mod security; // Security utilities
#[cfg(feature = "sfx")]
pub mod sfx;
pub mod stream_crc; // Stream-level CRC32 extraction
pub mod streaming; // Phase 2.4: Streaming extraction // Phase 7: SFX detection

// Operation modules. AD 0062 A.1: visibility tightened to
// `pub(crate)` — the curated facade re-exports below are the only
// public entry points, so backend renames and module reorganisations
// stay non-breaking.
#[cfg(feature = "create")]
pub(crate) mod creation;
pub(crate) mod extraction;
/// Shared inode-identity primitive for the by-name revalidation guards
/// (DCR-007 / OI-0081-001 / R0080-0061).
pub(crate) mod fs_identity;
pub(crate) mod inspection;
#[cfg(feature = "v2-api")]
pub(crate) mod member_fingerprints;
#[cfg(feature = "modify")]
pub(crate) mod modification;
/// `Read + Seek` view of a byte range inside a larger file — how an SFX
/// payload is opened where it lies instead of being copied out (DEF-001).
// Shared by the 7z and RAR backends (offset-windowed and multi-volume
// sources). Not dead code — but in a build with *neither* feature it has
// no caller, and the minimal profile is the only place that shows.
#[cfg_attr(
    not(any(feature = "sevenzip", feature = "rar-support")),
    allow(dead_code)
)]
pub(crate) mod payload_window;
#[cfg_attr(
    not(any(feature = "sevenzip", feature = "rar-support")),
    allow(dead_code)
)]
#[cfg(feature = "sevenzip")]
pub(crate) mod volume_chain;
/// Shared write-path namespace bookkeeping — see the module docs. Selected by
/// either write operation, because both gates run through it.
#[cfg(any(feature = "create", feature = "modify"))]
pub(crate) mod write_namespace;

#[cfg(test)]
pub(crate) mod test_utils;

// FFI layer (AD 0062 A.1).
//
// Marked `#[doc(hidden)]` rather than `pub(crate)` so internal
// integration tests under `tests/` (which link against the
// non-test build of the library) can still reach backend types
// they exercise directly — `tests/unrar_crc32_test.rs`,
// `tests/integration/directory_entry_single_file.rs`, and
// `tests/integration/link_skip_single_file.rs` deliberately probe
// backend-specific behaviour that the facade abstracts away. Doc
// generation skips the module so it stays out of the published API
// surface; new callers should rely on the facade re-exports.
#[doc(hidden)]
pub mod ffi;

// External tool integrations
#[cfg(all(target_os = "windows", feature = "external-rar-create"))]
pub mod external;

// Public API re-exports
pub use archive::Archive;

/// D2 typed-handle split (R0068-0027 / AD 0053). Behind the
/// `v2-api` cargo feature, **enabled by default since 2026-09-03**. Consumers who
/// want the legacy facade alone can build with `default-features = false`.
///
/// External callers opt in by enabling `v2-api`:
///
/// ```toml
/// unified-archive = { version = "0.3", features = ["v2-api"] }
/// ```
///
/// And import the typed handles via `unified_archive::v2`:
///
/// ```ignore
/// // requires --features v2-api
/// use unified_archive::v2::{ReadArchive, WriteArchive, ModifyArchive};
/// ```
#[cfg(feature = "v2-api")]
pub mod v2 {
    pub use crate::archive::mode_split::{ModifyArchive, ReadArchive, WriteArchive};
}
pub use entry::{ArchiveEntry, ArchiveEntryBuilder, EntryType, FileAttributes};
// `ArchiveWarning` and `ResultWithWarnings` are re-exported because the
// facade hands them back directly: `Archive::extract_all` returns
// `Result<ResultWithWarnings<()>>` and `Archive::check_symlinks` returns
// `Result<Vec<ArchiveWarning>>`. Without these, a caller has to reach into
// `unified_archive::error` to name types the curated facade produced.
pub use error::{ArchiveError, ArchiveWarning, Operation, Result, ResultWithWarnings};
pub use format::{ArchiveFormat, FormatCapabilities, Support};
// `SizedContentTotal` is the typed size term
// `calculate_content_multiset_digest_and_size` (and its shims, and the
// `ReadArchive` mirrors) returns, so it must be nameable here for the same
// reason `ValidationReport` is: `inspection` itself is `pub(crate)`, and a
// public method returning a type the caller cannot name is not a public
// method (OI-0001-007).
pub use inspection::{MultipartLayout, SizedContentTotal, ValidationReport};
#[cfg(feature = "v2-api")]
pub use member_fingerprints::{
    MemberFingerprint, MemberFingerprintOptions, MemberFingerprintReport,
};
#[cfg(feature = "modify")]
pub use modification::ModificationOptions; // Phase 6: Archive modification
pub use options::{
    CompressionLevel, CompressionOptions, EntryFilter, ExtractionOptions,
    LibarchiveCompressionOptions, ProgressCallback, RateLimiter, SevenZCompressionOptions,
    SfxStagingProgress, WritableFormat, ZipCompressionOptions, entry_filter_from_fn,
};
pub use password::Password;
// Narrow the public surface to what callers reasonably
// audit. The raw policy fragments (`check_archive_ratio`,
// `check_extraction_safe`, `check_single_entry_safe`,
// `check_single_entry_safe_with_archive`, `sanitize_entry_path`,
// `verify_crc32`) accept caller-constructed
// entry slices and paths, so exposing them invited callers to drive
// the policy without the invariants the facade normally establishes.
// They are demoted to `pub(crate)` and the few that remain useful as
// public API are kept here.
pub use security::{Cap, CompressionRatio, ExtractionLimits, ExtractionLimitsBuilder};
#[cfg(feature = "sfx")]
pub use sfx::{SfxConfidence, SfxDetectionResult, StubType}; // Phase 7: SFX detection
pub use stream_crc::{
    CheckType, StreamChecksum, extract_bzip2_stream_crc, extract_gzip_stream_crc,
    extract_stream_checksum, extract_xz_stream_check,
};
pub use streaming::{StreamBound, StreamingExtractor}; // Phase 2.4 // Security utilities
