---
type: Reference
title: Public API surface
description: A complete index of everything unified-archive exports — crate-root re-exports, public modules, every public Archive method by mode, and the v2 typed handles.
tags: [api, archive, extraction, creation, modification]
audience: user
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-05T14:29:24Z
sources:
  - { id: crate-root, resource: src/lib.rs }
  - { id: facade, resource: src/archive.rs }
  - { id: mode-split, resource: src/archive/mode_split.rs }
  - { id: inspection, resource: src/inspection.rs }
  - { id: extraction, resource: src/extraction.rs }
  - { id: creation, resource: src/creation.rs }
  - { id: modification, resource: src/modification.rs }
  - { id: entry, resource: src/entry.rs }
synced_hash: 4aa91f6e63036a0a667bcc21fb2a63db71e0d3ec1596aefaf5fe3ca4c8aa4e65
---

# Public API surface

`unified-archive` is a library crate with no binary target. This page indexes what it
exports at version 0.4.0. It lists items and signatures; behaviour and defaults are
documented in [Options and defaults](options-and-defaults.md),
[Errors and warnings](errors-and-warnings.md), and the
[Format support matrix](format-support-matrix.md).

Rustdoc covers every public item. The `v2` module appears in it only when the `v2-api`
feature is enabled.

## `#[non_exhaustive]` types

These public types are marked `#[non_exhaustive]`, by module:

| Module | Types |
|---|---|
| `src/entry.rs` | `EntryType`, `FileAttributes`, `ArchiveEntry` |
| `src/error.rs` | `ArchiveError`, `Operation`, `ArchiveWarning`, `ResultWithWarnings`, `UnsupportedEntryKind`, `EntrySkipReason` |
| `src/format.rs` | `ArchiveFormat`, `Support`, `FormatCapabilities` |
| `src/format/multipart.rs` | `VolumeScheme`, `VolumeName`, `Volume`, `VolumeSet`, `VolumeSetDefect`, `VolumeSetReport` |
| `src/inspection.rs` | `ValidationReport` |
| `src/modification.rs` | `ModificationOptions` |
| `src/options.rs` | `ExtractionOptions`, `CompressionOptions` |
| `src/sfx/result.rs` | `SfxDetectionResult` |
| `src/stream_crc/digest.rs` | `StreamChecksum` |

Re-derive the set with
`grep -rn -A3 '#\[non_exhaustive\]' src --include='*.rs'`; the types under `src/external`
are Windows- and `external-rar-create`-only and are omitted above.

A `match` over any of those enums in downstream code requires a wildcard arm, and none of
the structs can be built by struct literal outside the crate — including with
`..Default::default()`, which the attribute also refuses (`E0639`). Use the constructors and
`with_*` setters instead. The item tables below repeat the marking per type.

`CompressionOptions`, `ExtractionOptions` and `ModificationOptions` gained the attribute in
`d952c59` and `804c005` (2026-08-29 and 2026-09-01), so their struct-literal shape is **not**
source-compatible with earlier releases.

## Crate-root re-exports

These are the paths `use unified_archive::…;` resolves, grouped by area. The declarations
live in `src/lib.rs`.

### Archive handle

| Item | Kind |
|---|---|
| `Archive` | struct — the legacy handle for read, write and modify sessions; **almost every method is `#[deprecated(since = "0.5.0")]`** in favour of `unified_archive::v2` |

`Archive` is `Send` but deliberately not `Sync`: one handle per thread. The `Send` claim is
pinned by a compile-time assertion in `src/archive.rs`.

`a4c51db` (2026-09-10) deprecated nearly all of `Archive`'s methods — every one this page
tabulates below — and moved the implementation to the crate-private `ArchiveState`. The
exceptions are the SFX staging-ceiling constructors and `payload_access`, which have no v2
counterpart yet. `src/archive/facade.rs`'s module doc carries the authoritative count and
the per-method replacements. New code should start from the `v2` handles; the tables below
remain because the facade still compiles and is still what most existing code calls.

### Entries

| Item | Kind |
|---|---|
| `ArchiveEntry` | struct — per-entry metadata |
| `ArchiveEntryBuilder` | struct — fluent builder returned by `ArchiveEntry::file` / `dir_at` |
| `EntryType` | enum — `File`, `Directory`, `Symlink`, `HardLink`, `Other`; `#[non_exhaustive]` |
| `FileAttributes` | struct — `windows: Option<u32>`, `unix_xattr: Option<Vec<(String, Vec<u8>)>>`, `archive_specific: Option<String>`; `#[non_exhaustive]` |

`ArchiveEntry` has no public fields. All fifteen became `pub(crate)` in `db66e9f`
(2026-09-10) and are read through same-named accessors:

`path() -> &str`, `size() -> Option<u64>`, `compressed_size() -> Option<u64>`,
`modified() -> Option<SystemTime>`, `created() -> Option<SystemTime>`,
`accessed() -> Option<SystemTime>`, `crc32() -> Option<u32>`,
`entry_type() -> EntryType`, `permissions() -> Option<u32>`,
`comment() -> Option<&str>`, `attributes() -> Option<&FileAttributes>`,
`raw_path() -> Option<&[u8]>`, `link_target() -> Option<&str>`, `id() -> usize`,
`is_encrypted() -> bool`.

The type is also `#[non_exhaustive]`, so it cannot be built by struct literal from
outside the crate either; use the builders below.

`ArchiveEntry` associated functions and methods:

| Signature | Description |
|---|---|
| `fn file(path: impl Into<String>, id: usize) -> ArchiveEntryBuilder` | start a file-typed builder; path not validated |
| `fn try_file(path: impl Into<String>, id: usize) -> Result<ArchiveEntryBuilder, ArchiveError>` | same, rejecting an empty path |
| `fn dir_at(path: impl Into<String>, id: usize) -> ArchiveEntryBuilder` | start a directory-typed builder |
| `fn try_dir_at(path: impl Into<String>, id: usize) -> Result<ArchiveEntryBuilder, ArchiveError>` | same, rejecting an empty path |
| `fn new(path: String, id: usize) -> Self` | file-typed entry directly; marked for v0.4 deprecation |
| `fn directory(path: String, id: usize) -> Self` | directory-typed entry directly; marked for v0.4 deprecation |
| `fn symlink(path: String, id: usize, target: String) -> Self` | symlink-typed entry with `link_target` set |
| `fn compression_fraction(&self) -> Option<f64>` | compressed size divided by uncompressed size |
| `fn expansion_ratio(&self) -> Option<f64>` | uncompressed size divided by compressed size |
| `fn compression_ratio(&self) -> Option<f64>` | legacy ratio accessor |
| `fn is_directory(&self) -> bool` | `entry_type == EntryType::Directory` |
| `fn is_file(&self) -> bool` | `entry_type == EntryType::File` |
| `fn is_symlink(&self) -> bool` | `entry_type == EntryType::Symlink` |
| `fn is_hardlink(&self) -> bool` | `entry_type == EntryType::HardLink` |
| `fn symlink_at(…) -> ArchiveEntryBuilder` | start a symlink-typed builder |
| `fn try_symlink_at(…) -> Result<ArchiveEntryBuilder, ArchiveError>` | same, rejecting an empty path |
| `fn hardlink_at(…) -> ArchiveEntryBuilder` | start a hardlink-typed builder |
| `fn try_hardlink_at(…) -> Result<ArchiveEntryBuilder, ArchiveError>` | same, rejecting an empty path |

`ArchiveEntryBuilder` setters, each taking and returning `self`: `size(u64)`,
`compressed_size(u64)`, `modified(SystemTime)`, `created(SystemTime)`,
`accessed(SystemTime)`, `crc32(u32)`, `permissions(u32)`, `raw_path(Vec<u8>)`,
`link_target(String)`, `comment(String)`, `encrypted(bool)`,
`attributes(FileAttributes)`; terminated by
`build(self) -> Result<ArchiveEntry, ArchiveError>`.

`build` is **fallible** as of `4726550` (2026-09-10): it rejects an empty path and
contradictory kind/field combinations, such as a `crc32` or a size on a directory. A
chain written as if it returned `ArchiveEntry` fails with `E0308`.

### Formats

| Item | Kind |
|---|---|
| `ArchiveFormat` | enum — 18 variants: `SevenZip`, `Zip`, `Rar`, `Rar5`, `Tar`, `TarGzip`, `TarBzip2`, `TarXz`, `TarZst`, `TarLz4`, `TarLzma`, `Gzip`, `Bzip2`, `Xz`, `Zst`, `Lz4`, `Lzma`, `Iso`; `#[non_exhaustive]` |
| `FormatCapabilities` | struct — `encryption_read`, `encryption_write`, `multipart_read`, `multipart_write`, `modification`, `compression_read`, `compression_write`, each a `Support`; `#[non_exhaustive]` |
| `Support` | enum — `Full`, `Partial`, `None`, `BehindFeature { feature: &'static str }`; `#[non_exhaustive]`. `fn is_available(self) -> bool` is `false` for `None` and `BehindFeature` |

`ArchiveFormat` public methods:

| Signature | Description |
|---|---|
| `fn detect(path: &Path) -> Result<Self>` | identify a file by magic bytes, with an extension fallback for a fixed set of formats |
| `fn detect_from_bytes(magic: &[u8]) -> Result<Self>` | identify from a magic-byte prefix alone |
| `fn capabilities(&self) -> FormatCapabilities` | per-operation support record |
| `fn supports_compression(&self) -> bool` | compression in either direction |
| `fn supports_compression_read(&self) -> bool` | read-side compression support |
| `fn supports_compression_write(&self) -> bool` | write-side compression support |
| `fn supports_encryption_read(&self) -> bool` | can read encrypted archives |
| `fn supports_encryption_write(&self) -> bool` | can write encrypted archives |
| `fn supports_encryption(&self) -> bool` | encryption in either direction |
| `fn supports_multipart_read(&self) -> bool` | can read split volumes |
| `fn supports_multipart_write(&self) -> bool` | can write split volumes |
| `fn supports_multipart(&self) -> bool` | split volumes in either direction |
| `fn can_modify(&self) -> bool` | eligible for `Archive::modify` |
| `fn can_create(self) -> bool` | eligible for `Archive::create`; this is the authoritative creation gate |
| `fn extensions(&self) -> &[&str]` | file extensions associated with the format |

`FormatCapabilities::compression(self) -> Support` collapses the read and write compression
fields into one value.

The variant list above is the enum's own declaration order; the crate-doc table in
`src/lib.rs` lists the same 18 formats in a different order. Which of them each operation
accepts is tabulated in the [Format support matrix](format-support-matrix.md).

### Options

| Item | Kind |
|---|---|
| `ExtractionOptions` | struct — destination, password, overwrite, permission/time preservation, CRC verification, limits, filter, progress |
| `CompressionOptions` | struct — format, level, password, split size, progress |
| `CompressionLevel` | enum — `Store`, `Fastest`, `Fast`, `Normal`, `Maximum`, `Ultra` |
| `ZipCompressionOptions` | struct — typed builder pairing with `Archive::create_zip` |
| `SevenZCompressionOptions` | struct — typed builder pairing with `Archive::create_seven_zip` |
| `LibarchiveCompressionOptions` | struct — typed builder pairing with `Archive::create_libarchive` |
| `EntryFilter` | type alias — `Box<dyn FnMut(&ArchiveEntry) -> bool + Send>` |
| `entry_filter_from_fn` | function — `fn entry_filter_from_fn<F>(f: F) -> EntryFilter where F: Fn(&ArchiveEntry) -> bool + Send + 'static` |
| `ProgressCallback` | trait — `pub trait ProgressCallback: Send`, with `fn on_progress(&mut self, processed: u64, total: Option<u64>) -> ControlFlow<()>`; blanket-implemented for `F` where `F: FnMut(u64, Option<u64>) -> ControlFlow<()> + Send` |
| `SfxStagingProgress` | struct — `new(impl FnMut(u64) + Send + 'static)`, `with_cancel(impl FnMut(u64) -> bool + Send + 'static)` |

`entry_filter_from_fn` takes `Fn`, not `FnMut`, even though the `EntryFilter` alias it
returns is a boxed `FnMut`. A closure that needs to mutate captured state has to be boxed
directly.

Methods on these types:

Both option types are `#[non_exhaustive]` with `pub(crate)` fields, so struct literals and
field access do not compile outside the crate. Build with the constructor, chain `with_*`
setters, read back through the getters.

- `ExtractionOptions`: constructor `new(destination: impl Into<PathBuf>) -> Self`, plus
  `Default` (destination `"."`).
  Setters: `with_password`, `with_overwrite`, `with_preserve_permissions`,
  `with_preserve_times`, `with_verify_crc32`, `with_limits`, `with_filter`,
  `with_boxed_filter`, `with_progress`, `with_boxed_progress` — each taking and returning
  `self`.
  Getters: `destination_ref`, `password_ref`, `overwrite`, `preserve_permissions`,
  `preserve_times`, `verify_crc32`, `limits_ref`, `has_filter`, `has_progress`.
  `6c0b44e` (2026-09-10) gave the setters their `with_` prefixes so the bare names could
  become getters; code calling `.password(…)` or `.verify_crc32(true)` as setters predates
  that and no longer compiles.
- `CompressionOptions`: constructors `for_writable(WritableFormat) -> Self` for a literal
  format and `try_new(ArchiveFormat) -> Result<Self>` for a computed one.
  `new(ArchiveFormat)` is **deprecated** (it accepts read-only formats and defers the
  rejection to `Archive::create`; removed in 0.6.0), as is the `password(…)` setter.
  Setters: `with_level`, `with_progress`, `with_boxed_progress`.
  Getters: `format`, `level`, `split_size`, `password_ref`, `has_progress`.
  Also `strip_progress(&self) -> Self` (a copy without the progress callback, which cannot
  be cloned), `validate_for_format(&self) -> Result<()>`, `Default`, and a hand-written
  `Debug` that omits the password. It does not implement `Clone`.
- `ZipCompressionOptions` and `SevenZCompressionOptions`: `new() -> Self`,
  `level(mut self, l: CompressionLevel) -> Self`,
  `progress(mut self, p: Box<dyn ProgressCallback>) -> Self`, `Default`, and
  `Into<CompressionOptions>`. Neither exposes a password setter.
- `LibarchiveCompressionOptions`: `new(format: ArchiveFormat) -> Self`, the same `level` and
  `progress` setters, and `Into<CompressionOptions>`. It has no `Default` because the format
  is required.

Every field, default, and rejection rule: [Options and defaults](options-and-defaults.md).

### Security

| Item | Kind |
|---|---|
| `ExtractionLimits` | struct — the extraction resource ceilings; fields are private, read through accessors |
| `ExtractionLimitsBuilder` | struct — builder returned by `ExtractionLimits::builder()` |
| `Cap` | enum — `Limited(u64)`, `Unlimited`; `From<u64>` |
| `CompressionRatio` | struct — a validated numerator/denominator pair |

`ExtractionLimits` accessors: `max_total_size() -> Cap`, `max_file_size() -> Cap`,
`max_compression_ratio() -> Option<CompressionRatio>`, `max_entry_count() -> Cap`,
`max_sfx_payload_size() -> Cap`, `reject_unsafe_paths() -> bool`, plus
`builder() -> ExtractionLimitsBuilder`.

`ExtractionLimitsBuilder` methods: `max_total_size(impl Into<Cap>)`,
`max_file_size(impl Into<Cap>)`, `max_entry_count(impl Into<Cap>)`,
`max_compression_ratio(CompressionRatio)`, `unlimited_compression_ratio()`,
`max_sfx_payload_size(impl Into<Cap>)`, `reject_unsafe_paths(bool)`, and
`build() -> ExtractionLimits`.

`Cap` methods: `get() -> u64`, `to_option() -> Option<u64>`, `as_usize() -> usize`,
`exceeded_by(u64) -> bool`, `is_unlimited() -> bool` — all `const`.

`CompressionRatio`: `new(numerator: u64, denominator: u64) -> Result<Self>`,
`whole(ratio: u64) -> Result<Self>`, `numerator() -> u64`, `denominator() -> u64`.

The raw policy fragments (`check_extraction_safe`, `check_single_entry_safe`,
`sanitize_entry_path`, `verify_crc32`, and their siblings) are `pub(crate)` and are not part
of the public surface; the facade establishes their invariants. See
[The extraction safety model](../../../explanation/user/en/extraction-safety-model.md).

### SFX

| Item | Kind |
|---|---|
| `SfxDetectionResult` | struct — private fields, read through accessors; `#[non_exhaustive]` |
| `SfxConfidence` | enum — `NotSfx`, `Probable`, `Confirmed` |
| `StubType` | enum — `WindowsPE`, `LinuxELF`, `MacOSMachO`, `ScriptInterpreter`, `Unknown` |

`SfxDetectionResult` accessors: `is_sfx() -> bool`, `archive_format() -> Option<ArchiveFormat>`,
`data_offset() -> Option<u64>`, `stub_type() -> Option<StubType>`,
`confidence() -> SfxConfidence`, `is_probable() -> bool`, `is_confirmed() -> bool`,
`evidence() -> &[String]`, `payload_coordinates() -> Option<(ArchiveFormat, u64, StubType)>`,
`summary() -> String`. Public constructors: `not_sfx()` and
`probable(StubType, ArchiveFormat, u64, Vec<String>)`. `Default` yields `not_sfx()`.

`src/sfx/result.rs` also declares `detected(StubType, ArchiveFormat, u64)`, but it is
`#[cfg(test)] pub(crate)` — compiled only in test builds and crate-private, so it is not
callable from outside the crate. It is the only constructor that sets
`SfxConfidence::Confirmed`, so no public API produces a `Confirmed` result. See
[How SFX detection decides](../../../explanation/developer/en/sfx-detection-pipeline.md).

`StubType`: `detect(bytes: &[u8]) -> StubType`, `description() -> &'static str`,
`is_native() -> bool`, `is_known() -> bool`.

### Stream checksums

| Item | Kind |
|---|---|
| `StreamChecksum` | struct — `crc32: Option<u32>`, `crc64: Option<u64>`, `uncompressed_size: Option<u64>`, `check_type: CheckType` |
| `CheckType` | enum — `None`, `Crc32`, `Crc64`, `Sha256`, `Unknown` |
| `extract_gzip_stream_crc` | `fn(path: impl AsRef<Path>) -> Result<StreamChecksum>` |
| `extract_bzip2_stream_crc` | `fn(path: impl AsRef<Path>) -> Result<StreamChecksum>` |
| `extract_xz_stream_check` | `fn(path: impl AsRef<Path>) -> Result<StreamChecksum>` |
| `extract_stream_checksum` | `fn(path: impl AsRef<Path>) -> Result<StreamChecksum>` — dispatches on magic bytes |

`StreamChecksum` methods: `crc32_value() -> Option<u32>` and `crc64_value() -> Option<u64>`,
each returning the value only when `check_type` matches.

### Streaming

| Item | Kind |
|---|---|
| `StreamBound` | enum — `DeclaredSize`, `Cap(u64)`, `Unbounded` |
| `StreamingExtractor` | struct implementing `std::io::Read` |

`StreamingExtractor` methods: `total_size() -> Option<u64>`, `bytes_read() -> u64`,
`progress() -> Option<f64>`, `take_bounded(self, fallback: u64) -> std::io::Take<Self>`.
Its constructors are crate-private — instances come from `Archive::extract_to_stream` and
`Archive::extract_to_stream_with_options`. See
[Streaming and memory behaviour](../../../explanation/developer/en/streaming-and-memory.md).

### Errors

| Item | Kind |
|---|---|
| `ArchiveError` | enum — the crate's single error type; `#[non_exhaustive]` |
| `Operation` | enum — stable operation labels carried in error fields; `#[non_exhaustive]` |
| `Result` | type alias — `Result<T> = std::result::Result<T, ArchiveError>` |

| `ArchiveWarning` | enum — non-fatal findings carried alongside a success; `#[non_exhaustive]` |
| `ResultWithWarnings<T>` | struct — a value plus its warnings; `#[non_exhaustive]`, fields `pub(crate)`, read through `value()`, `warnings()`, `has_warnings()`, `into_value()`, `into_parts()` |

All five resolve at the crate root: `src/lib.rs` has
`pub use error::{ArchiveError, ArchiveWarning, Operation, Result, ResultWithWarnings};`,
present since `b778c2a` (2026-08-21). `unified_archive::error::…` also works, since `error`
is a public module.
Full detail: [Errors and warnings](errors-and-warnings.md).

### Password

| Item | Kind |
|---|---|
| `Password` | struct — wraps a secret string; `Debug` and `Display` both redact |

`Password::new(impl Into<String>)`, `Password::as_str(&self) -> &str`, plus
`From<String>`, `From<&str>`, and `From<&String>`.

### Also re-exported

| Item | Declared in | Kind |
|---|---|---|
| `MultipartLayout` | `src/inspection.rs` | enum — `Single { path: PathBuf }`, `Multi { parts: Vec<PathBuf> }` |
| `ValidationReport` | `src/inspection.rs` | struct — `#[non_exhaustive]`; counts read through `total_entries()`, `total_files()`, `validated()`, `failed() -> &[String]`, `is_clean()` |
| `SizedContentTotal` | `src/inspection.rs` | struct — the typed size term returned beside a content digest; `sized_bytes()`, `exact()`, `is_complete()`, `sized_entries()`, `unsized_entries()` |
| `ModificationOptions` | `src/modification.rs` | struct — `#[non_exhaustive]`; `new()`, `with_backup(&str)`, `with_compression(..)`, `without_metadata_preservation()`, `Default` |
| `RateLimiter` | `src/options.rs` | struct — progress-callback throttle; also at `unified_archive::options::RateLimiter` |
| `WritableFormat` | `src/options/writable_format.rs` | struct — a format proven creatable; `new()`, `ALL`, and `ZIP`/`SEVEN_ZIP`/`TAR`/`TAR_GZIP`/… constants |

`inspection` and `modification` are `pub(crate)` modules, so the types declared there are
reachable only through the crate-root re-export.

`ModificationOptions` settings, with the values `new()` (and therefore `Default`) sets:

| Setting | Type | `new()` value | Read with | Set with |
|---|---|---|---|---|
| preserve metadata | `bool` | `true` | `preserve_metadata()` | `without_metadata_preservation()` |
| create backup | `bool` | `false` | `create_backup()` | `with_backup(&str)` |
| backup suffix | `String` | `".bak"` | `backup_suffix()` | `with_backup(&str)` |
| compression | `Option<CompressionOptions>` | `None` | `compression_ref()` | `with_compression(..)` |

The type is `#[non_exhaustive]` with `pub(crate)` fields, so neither a struct literal nor a
field assignment compiles outside the crate. `with_backup` sets create-backup to `true` and
the suffix to its argument, falling back to `".bak"` when the argument is empty or contains
`/` or `\`; `commit_changes` re-validates the suffix anyway, because the crate itself can
still set it without going through the builder.

## Public modules

| Module | Gate | Contents |
|---|---|---|
| `archive` | — | `Archive`; `archive::mode_split` when `v2-api` is on. `ArchiveMode` and `ArchiveBackend` are `pub(crate)`. |
| `entry` | — | `ArchiveEntry`, `ArchiveEntryBuilder`, `EntryType`, `FileAttributes` |
| `error` | — | `ArchiveError`, `Operation`, `Result`, `ArchiveWarning`, `ResultWithWarnings`. The `ops` label constants are `pub(crate)`. |
| `format` | — | `ArchiveFormat`, `FormatCapabilities`, `Support`, and `format_from_extension(path: &Path) -> Option<ArchiveFormat>` |
| `options` | — | every options type above, plus `RateLimiter` (`new()`, `with_interval(Duration)`, `should_update()`, `should_call()`, `Default`) |
| `password` | — | `Password` |
| `security` | — | the limit types above, the process-wide write-side naming policy `ArchivePathPolicy` with `archive_path_policy()`, `set_archive_path_policy()`, `with_archive_path_policy()` and `validate_archive_internal_path_as()`, plus the `pub` constants `DEFAULT_MAX_TOTAL_SIZE`, `DEFAULT_MAX_FILE_SIZE`, `DEFAULT_MAX_COMPRESSION_RATIO`, `DEFAULT_MAX_ENTRY_COUNT`, `DEFAULT_MAX_SFX_PAYLOAD_SIZE`, `MAX_COMMENT_SIZE` |
| `sfx` | `feature = "sfx"` | submodules `detection`, `result`, `stub_types`; re-exports `detect_sfx`, `SfxConfidence`, `SfxDetectionResult`, `StubType`. `sfx::limits` and `sfx::signatures` are `pub(crate)`. |
| `stream_crc` | — | `StreamChecksum`, `CheckType`, and the four extraction functions |
| `streaming` | — | `StreamBound`, `StreamingExtractor` |
| `v2` | `feature = "v2-api"` | `ReadArchive`, `WriteArchive`, `ModifyArchive` |
| `external` | `target_os = "windows"` **and** `feature = "external-rar-create"` | `RarCreator` — a WinRAR command-line bridge |
| `ffi` | `#[doc(hidden)]` | **not** part of the supported surface (see below) |

`backend`, `creation`, `extraction`, `fs_identity`, `inspection`, and `modification` are
`pub(crate)` modules: their `Archive` methods are public, the modules themselves are not.

`sfx::detect_sfx` is the free function form of the detector,
`fn detect_sfx<P: AsRef<Path>>(path: P) -> Result<SfxDetectionResult>`; `Archive::detect_sfx`
delegates to it.

`external::RarCreator` methods: `new<P: AsRef<Path>>(output_path: P) -> Result<Self>`,
`with_rar_exe_path<P, R>(output_path: P, rar_exe_path: R) -> Result<Self>`,
`set_compression_level(&mut self, level: CompressionLevel)`,
`set_password(&mut self, password: impl Into<String>)`,
`add_file<P: AsRef<Path>>(&mut self, path: P) -> Result<()>`,
`add_directory<P: AsRef<Path>>(&mut self, path: P) -> Result<()>`,
`entry_count(&self) -> usize`, `create(self) -> Result<()>`, `rar_exe_path(&self) -> &Path`.
Feature detail: [Cargo features and MSRV](../../developer/en/cargo-features.md).

### The `ffi` module

`ffi` is declared `#[doc(hidden)] pub mod ffi`. It is public only so that integration tests
under `tests/` — which link against the non-test build — can reach backend types directly.
Rustdoc omits it. Nothing inside it is covered by the crate's compatibility promise; the
supported form of the same functionality is the crate-root re-exports and the `Archive`
methods listed above.

## `Archive` methods

Every method below is on `Archive`. Signatures are as written in the source, with `Self`
spelled out where it aids reading. `Result<T>` is the crate alias.

### Opening and detection

| Signature | Description |
|---|---|
| `fn open(path: impl AsRef<Path>) -> Result<Self>` | detect the format and open a read handle |
| `fn open_encrypted(path: impl AsRef<Path>, password: impl AsRef<str>) -> Result<Self>` | open a read handle with a password for encrypted content |
| `fn open_at_offset(path: impl AsRef<Path>, offset: u64) -> Result<Self>` | open the archive embedded at a byte offset. ZIP, RAR and 7z payloads behind an SFX-shaped path are opened **in place** at the offset — nothing is copied and no staging ceiling applies (DCR-015). Only the libarchive formats, and inputs the in-place gate declines, are staged to a temporary file. `offset == 0` is equivalent to `Archive::open` |
| `fn open_sfx_with_limits(path: impl AsRef<Path>, limits: &ExtractionLimits) -> Result<Self>` | `sfx` feature. As `open_sfx`, with the staging ceiling taken from `limits` instead of the default. **Not** deprecated: there is no v2 counterpart |
| `fn open_with_sfx_progress_and_limits(path: impl AsRef<Path>, progress: Option<SfxStagingProgress>, limits: &ExtractionLimits) -> Result<Self>` | `sfx` feature. Staging progress and ceiling together. **Not** deprecated |
| `fn open_at_offset_with_limits(path: impl AsRef<Path>, offset: u64, limits: &ExtractionLimits) -> Result<Self>` | `sfx` feature. As `open_at_offset`, bounding any staging copy it still has to make. **Not** deprecated |
| `fn open_sfx(path: impl AsRef<Path>) -> Result<Self>` | detect a self-extracting archive and open its embedded payload |
| `fn open_with_sfx_progress(path: impl AsRef<Path>, progress: Option<SfxStagingProgress>) -> Result<Self>` | same, reporting and optionally cancelling payload staging |
| `fn detect_sfx(path: impl AsRef<Path>) -> Result<SfxDetectionResult>` | run the SFX detection pipeline without opening the payload |
| `fn extract_stub(path: impl AsRef<Path>, detection: &SfxDetectionResult) -> Result<Vec<u8>>` | read the executable stub bytes that precede a detected payload |

Companion recipes: [How to detect and open a self-extracting archive](../../../how-to/user/en/handle-self-extracting-archives.md)
and [How to open password-protected archives](../../../how-to/user/en/open-password-protected-archives.md).

### Handle metadata

| Signature | Description |
|---|---|
| `fn format(&self) -> ArchiveFormat` | the format the handle was opened as |
| `fn extension_format(&self) -> Option<ArchiveFormat>` | the format the file extension suggests, if any |
| `fn path(&self) -> &Path` | the caller-facing path, which for an SFX handle stays the outer executable |
| `fn is_encrypted(&self) -> Result<bool>` | whether the archive reports encrypted content |
| `fn has_recovery_record(&self) -> Result<bool>` | RAR recovery-record presence; `WriteModeOnly` on a write handle |
| `fn recovery_percentage(&self) -> Result<Option<u8>>` | RAR recovery-record size as a percentage; `WriteModeOnly` on a write handle |
| `fn is_solid(&self) -> Result<bool>` | whether the archive is solid-compressed; `WriteModeOnly` on a write handle |

### Inspection

| Signature | Description |
|---|---|
| `fn list_files(&self) -> Result<&[ArchiveEntry]>` | full listing, cached in the handle after the first call |
| `fn list_files_for_limits(&self) -> Result<Vec<ArchiveEntry>>` | owned listing that does not populate the handle cache |
| `fn entry_count(&self) -> Result<usize>` | listed entries in read/modify mode; entries already written in write mode |
| `fn find_entry(&self, path: &str) -> Result<Option<ArchiveEntry>>` | first entry with an exactly matching path |
| `fn find_entries(&self, path: &str) -> Result<Vec<ArchiveEntry>>` | every entry with that path, for archives holding duplicates |
| `fn validate_integrity(&self) -> Result<ValidationReport>` | verify entry checksums and report totals plus failures |
| `fn calculate_archive_crc(&self) -> Result<u32>` | wrapping sum of the entries' CRC32 values |
| `fn calculate_content_multiset_digest_and_size(&self) -> Result<(String, SizedContentTotal)>` | content-identity digest and the typed size total in one pass |
| `fn calculate_manifest_digest(&self) -> Result<String>` | source-compatible shim returning only the digest |
| `fn calculate_manifest_summary(&self) -> Result<(String, SizedContentTotal)>` | shim for the digest-and-size pair. The size term became `SizedContentTotal` in `62129b9` (2026-09-03) so that an archive with unsized entries cannot report a total that looks exact; destructuring it as `u64` does not compile |
| `fn detect_multipart(&self) -> Result<(bool, Vec<PathBuf>)>` | legacy multipart probe; `WriteModeOnly` on a write handle |
| `fn multipart_layout(&self) -> Result<MultipartLayout>` | typed replacement for `detect_multipart` |
| `fn validate(&self) -> Result<()>` | structural validation of the open handle |
| `fn volume_set_report(&self) -> Result<VolumeSetReport>` | the typed volume-set verdict, including which volumes are missing |
| `fn take_backend_warnings(&self) -> Vec<ArchiveWarning>` | drain warnings the backend accumulated outside a `ResultWithWarnings` |
| `fn check_symlinks(&self) -> Result<Vec<ArchiveWarning>>` | warnings for the link entries extraction would skip |

The digest is a content multiset: archives with identical file contents but different paths
produce the same value. See
[What archive checksums actually prove](../../../explanation/user/en/checksums-and-integrity.md).

### Extraction

| Signature | Description |
|---|---|
| `fn extract_all(&self, options: ExtractionOptions) -> Result<ResultWithWarnings<()>>` | extract every entry to `options.destination` |
| `fn extract_file(&self, file_path: &str, options: ExtractionOptions) -> Result<()>` | extract one entry by path to disk |
| `fn extract_files(&self, paths: &[&str], options: ExtractionOptions) -> Result<ResultWithWarnings<()>>` | extract a named set of entries; an empty slice is a no-op |
| `fn extract_by_ids(&self, ids: &[usize], options: ExtractionOptions) -> Result<ResultWithWarnings<()>>` | extract by listing id; an empty slice is a no-op |
| `fn extract_some<F>(&self, predicate: F, options: ExtractionOptions) -> Result<ResultWithWarnings<()>> where F: FnMut(&ArchiveEntry) -> bool` | extract the entries a predicate accepts |
| `fn extract_filtered<F>(&self, predicate: F, options: ExtractionOptions) -> Result<ResultWithWarnings<()>> where F: FnMut(&ArchiveEntry) -> bool` | delegates to `extract_some` |
| `fn extract_to_memory(&self, file_path: &str) -> Result<Vec<u8>>` | decode one entry into a `Vec<u8>` with default options |
| `fn extract_to_memory_with_options(&self, file_path: &str, options: &ExtractionOptions) -> Result<Vec<u8>>` | same, honouring password, limits, and CRC verification |
| `fn extract_to_stream(&self, file_path: &str, bound: StreamBound) -> Result<StreamingExtractor>` | expose one entry as a `Read` under the chosen output bound |
| `fn extract_to_stream_with_options(&self, file_path: &str, options: &ExtractionOptions, bound: StreamBound) -> Result<StreamingExtractor>` | same, honouring password and limits |

Choosing among these: [How to pick the right extraction call](../../../how-to/user/en/choose-an-extraction-api.md).

### Creation

Creation handles come from the associated functions; the `add_*` methods then require
`&mut self` and a write-mode handle.

| Signature | Description |
|---|---|
| `fn create(path: impl AsRef<Path>, options: CompressionOptions) -> Result<Self>` | open a write handle after validating the options against the format |
| `fn create_zip(path: impl AsRef<Path>, opts: ZipCompressionOptions) -> Result<Self>` | typed ZIP entry point |
| `fn create_seven_zip(path: impl AsRef<Path>, opts: SevenZCompressionOptions) -> Result<Self>` | typed 7z entry point |
| `fn create_libarchive(path: impl AsRef<Path>, opts: LibarchiveCompressionOptions) -> Result<Self>` | typed libarchive entry point; rejects `ArchiveFormat::Zip` |
| `fn add_file_from_data(&mut self, path: &str, data: &[u8]) -> Result<()>` | write one entry from a byte slice |
| `fn add_file_from_path(&mut self, path: impl AsRef<Path>) -> Result<()>` | write one entry, reusing the filesystem path as the archive path |
| `fn add_file_from_path_as(&mut self, fs_path: impl AsRef<Path>, archive_path: &str) -> Result<()>` | write one entry under a chosen archive path |
| `fn add_directory(&mut self, path: &str) -> Result<()>` | write an explicit directory entry |
| `fn add_directory_recursive(&mut self, path: impl AsRef<Path>) -> Result<()>` | walk a filesystem directory and write its contents |

Recipe: [How to create an archive in a given format](../../../how-to/user/en/create-an-archive.md).

### Modification

A modify handle queues operations and applies them at commit time.

| Signature | Description |
|---|---|
| `fn modify(path: impl AsRef<Path>) -> Result<Self>` | open a modify handle, taking an advisory lock on the file |
| `fn modify_with_options(path: impl AsRef<Path>, options: ModificationOptions) -> Result<Self>` | same, with backup and metadata-preservation settings |
| `fn add_entry(&mut self, path: &str, data: &[u8]) -> Result<()>` | queue an addition from a byte slice |
| `fn add_entry_from_path(&mut self, archive_path: &str, fs_path: &Path) -> Result<()>` | queue an addition read from disk at commit time |
| `fn add_entry_from_reader<R>(&mut self, archive_path: &str, reader: R, size: Option<u64>) -> Result<()> where R: Read + Send + 'static` | queue an addition from an owned reader |
| `fn add_directory_entry(&mut self, path: &str) -> Result<()>` | queue an explicit directory entry |
| `fn remove_entry(&mut self, path: &str) -> Result<usize>` | queue removal of every record with that path; returns how many matched |
| `fn remove_entry_by_id(&mut self, id: usize) -> Result<()>` | queue removal of one record by its listing index |
| `fn replace_entry(&mut self, path: &str, data: &[u8]) -> Result<()>` | remove then add, from a byte slice |
| `fn replace_entry_from_path(&mut self, path: &str, fs_path: &Path) -> Result<()>` | remove then add, from disk |
| `fn replace_entry_from_reader<R>(&mut self, path: &str, reader: R, size: Option<u64>) -> Result<()> where R: Read + Send + 'static` | remove then add, from an owned reader |
| `fn pending_operations(&self) -> Result<usize>` | queued additions, removals, and directory entries; `OperationBlocked` outside modify mode |
| `fn clear_operations(&mut self) -> Result<()>` | discard the queue; `OperationBlocked` outside modify mode |
| `fn commit_changes(mut self) -> Result<()>` | apply the queue by rewriting the archive; consumes the handle |
| `fn commit_changes_with_warnings(self) -> Result<ResultWithWarnings<()>>` | `modify` feature. As `commit_changes`, returning the warnings the rewrite produced (entries dropped, metadata not representable) instead of discarding them |

Why the archive is rewritten: [Why modification rewrites the archive](../../../explanation/developer/en/modification-is-a-rewrite.md).
Recipe: [How to add, replace, or remove entries in an existing archive](../../../how-to/user/en/modify-a-zip-or-7z.md).

### Lifecycle

| Signature | Description |
|---|---|
| `fn finish(mut self) -> Result<()>` | finalize a write handle; consumes it |
| `fn close(self) -> Result<()>` | delegates to `finish`, same contract |

`finish` behaves by mode: read handles are a no-op; write handles finalize the backend; a
modify handle with queued operations returns `OperationBlocked` naming the pending count
rather than dropping them, and a modify handle with an empty queue closes silently. A write
handle poisoned by an earlier failure returns `OperationBlocked` instead of finalizing.

`Archive` implements `Drop`. On drop of a write-mode handle that was never finalized, it
attempts the finalize anyway and prints a message to standard error naming the path — either
that the silent finalize failed, or that a poisoned handle was dropped and the output should
not be considered durable. Modify-mode and read-mode drops do nothing: `commit_changes` is
the durability boundary for modify handles. Drop cannot return an error, so `finish` or
`close` is the only way to observe a finalize failure.

## v2 typed handles (`v2-api` feature)

With `features = ["v2-api"]`, `unified_archive::v2` exports three handles that split the
`Archive` sum type by mode. They delegate to `Archive` rather than reimplementing it, so
behaviour is unchanged; the change is structural — a `WriteArchive` cannot be passed to an
extraction call, and `WriteArchive::finish` consumes the handle. They are additive; `v2-api` has been in the default feature set since 2026-09-03. To
build without them, select an explicit feature set that omits `v2-api` — note that
`v2-api` implies `read`, `integrity`, `create` and `modify`, and `modify` implies
`libarchive`.

### `ReadArchive`

Constructors: `open(path: impl AsRef<Path>)`, `open_encrypted(path, password: impl AsRef<str>)`,
`open_at_offset(path, offset: u64)`, `open_sfx(path)`,
`open_with_sfx_progress(path, progress)`. Associated functions
`detect_sfx(path) -> Result<SfxDetectionResult>` and
`extract_stub(path, detection: &SfxDetectionResult) -> Result<Vec<u8>>` need no handle.

Methods mirror the read side of `Archive`: `path`, `format`, `extension_format`,
`is_encrypted`, `is_solid`, `has_recovery_record`, `recovery_percentage`, `list_files`,
`list_files_for_limits`, `entry_count`, `find_entry`, `find_entries`, `validate`,
`validate_integrity`, `multipart_layout`, `detect_multipart`, `volume_set_report`,
`check_symlinks`, `calculate_archive_crc`, `calculate_manifest_digest`,
`calculate_manifest_summary`, `calculate_content_multiset_digest_and_size`,
`take_backend_warnings`, `extract_all`, `extract_file`, `extract_files`, `extract_by_ids`,
`extract_some`, `extract_filtered`, `extract_to_memory`, `extract_to_memory_with_options`,
`extract_to_stream`, `extract_to_stream_with_options`. The read-side `Archive` methods with no
counterpart here are `open_sfx_with_limits`, `open_at_offset_with_limits`,
`open_with_sfx_progress_and_limits` and `payload_access`, which is why those carry no
`#[deprecated]`.

`consumed_volumes(&self) -> Vec<PathBuf>` has no equivalent on `Archive`: it returns the volume
files the archive actually read, open member first, where `volume_set_report` returns the files
named like its volumes. For RAR these are the volumes UnRAR reported opening during the listing
walk; for a 7z `.001` set, the shortest prefix of the chain that reaches the end the start
header declares; for every other archive, `vec![path]`. It is complete once `list_files`
(or `validate`) has returned `Ok`, and empty before that and after a failed listing. A listing
that needs a volume it cannot have fails with `ArchiveError::MissingVolume`, in both formats.

### `WriteArchive`

Constructors: `create(path, options: CompressionOptions)`, `create_zip(path, opts)`,
`create_seven_zip(path, opts)`, `create_libarchive(path, opts)`.

Methods: `path`, `format`, `add_file_from_data`, `add_file_from_path`,
`add_file_from_path_as`, `add_directory`, `add_directory_recursive`, `entry_count`, and the
consuming `finish(mut self) -> Result<PathBuf>` / `close(self) -> Result<PathBuf>` — both
return the written archive's path, where `Archive::finish` returns `()`. `WriteArchive`
implements `Drop`, which finalizes an unfinished handle once and warns, leaving the inner
`Archive`'s own `Drop` to do nothing.

### `ModifyArchive`

Constructors: `open(path)`, `open_with_options(path, opts: ModificationOptions)`.

Methods: `path`, `format`, `add_entry`, `add_entry_from_path`, `add_entry_from_reader`,
`add_directory_entry`, `replace_entry`, `replace_entry_from_path`,
`replace_entry_from_reader`, `list_files`, `entry_count`, `find_entry`, `find_entries`,
`remove_entry`, `remove_entry_by_id`, `clear_operations`, `pending_operations`,
`try_commit_changes(&mut self) -> Result<()>`, and `commit_changes(mut self) -> Result<()>`.

`try_commit_changes` has no equivalent on `Archive`: it validates and applies the queue
without consuming the handle, so a rejected commit leaves the handle usable.

Both `v2` paths resolve to the same types: `unified_archive::v2::ReadArchive` and
`unified_archive::archive::mode_split::ReadArchive`.
