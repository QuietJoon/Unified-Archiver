---
type: Reference
title: Options and defaults
description: Field-by-field description of every option and limit type in unified-archive, with types, defaults, and per-backend semantics.
tags: [config, api, extraction, creation, modification, security]
audience: user
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-06T23:41:13Z
sources:
  - { id: options, resource: src/options.rs }
  - { id: security, resource: src/security.rs }
  - { id: modification, resource: src/modification.rs }
  - { id: streaming, resource: src/streaming.rs }
  - { id: password, resource: src/password.rs }
  - { id: zip-writer, resource: src/ffi/zip_writer.rs }
  - { id: libarchive-writer, resource: src/ffi/libarchive_wrapper/writer.rs }
synced_hash: e9a1c0660c23bcfbd4643ee4289fe8c3e802dd4cf15a13ec35dfd566870b57c2
---

# Options and defaults

Every configuration type the public API accepts, with its fields, types, defaults, and the
semantics the code records. The write-side naming policy
`unified_archive::security::ArchivePathPolicy`, which `set_archive_path_policy` and
`with_archive_path_policy` install, is not covered here. Format-level capability questions belong to
[Format support matrix](../../../reference/user/en/format-support-matrix.md); error variants named
here are described in [Errors and warnings](../../../reference/user/en/errors-and-warnings.md).

## `ExtractionOptions`

Defined in `src/options.rs`. The struct is `#[non_exhaustive]` and its fields are `pub(crate)`, so
code outside the crate can neither build it with a struct literal (the `..Default::default()` form
included) nor read or assign a field. Construct it with `ExtractionOptions::new`, change it with the
`with_*` setters, and read it back through the accessors in the table. It derives nothing: there is
no `Debug` and no `Clone`, because `filter` and `progress` hold boxed trait objects.

| Field | Type | Default | Accessor | Setter |
|---|---|---|---|---|
| `destination` | `PathBuf` | `new`: the argument. `Default`: `PathBuf::from(".")` | `destination_ref() -> &Path` | none; pass it to `new` |
| `password` | `Option<Password>` | `None` | `password_ref() -> Option<&Password>` | `with_password(impl Into<String>)` |
| `overwrite` | `bool` | `false` | `overwrite()` | `with_overwrite(bool)` |
| `preserve_permissions` | `bool` | `true` | `preserve_permissions()` | `with_preserve_permissions(bool)` |
| `preserve_times` | `bool` | `true` | `preserve_times()` | `with_preserve_times(bool)` |
| `verify_crc32` | `bool` | `false` | `verify_crc32()` | `with_verify_crc32(bool)` |
| `limits` | `ExtractionLimits` | `ExtractionLimits::default()` | `limits_ref() -> &ExtractionLimits` | `with_limits(ExtractionLimits)` |
| `filter` | `Option<EntryFilter>` | `None` | `has_filter() -> bool` | `with_filter`, `with_boxed_filter` |
| `progress` | `Option<Box<dyn ProgressCallback>>` | `None` | `has_progress() -> bool` | `with_progress`, `with_boxed_progress` |

`ExtractionOptions::new(destination: impl Into<PathBuf>)` takes the defaults above for every other
field. `ExtractionOptions::default()` still exists, but it leaves `destination` at the process
working directory, so prefer `new`. Every setter consumes and returns `self` for chaining.
`with_password` wraps its argument in a `Password`. `with_filter` takes a closure
(`impl FnMut(&ArchiveEntry) -> bool + Send + 'static`) and `with_progress` takes
`impl ProgressCallback + 'static`; both box the value themselves.
`with_boxed_filter(Option<EntryFilter>)` and
`with_boxed_progress(Option<Box<dyn ProgressCallback>>)` install an already-boxed value, or clear
it with `None`. The two callbacks are never handed back out: `has_filter()` and `has_progress()`
report only whether one is installed.

`with_overwrite(false)` (the default) means extraction fails with an error when an output file
already exists rather than replacing it.

### `preserve_permissions`

Unix mode bits on extracted files. Per-backend behaviour as recorded in the field's
documentation:

- **ZIP** — Unix mode bits from the central directory are applied, masked to the permission bits,
  when the entry was written by a Unix-style host. Entries without Unix metadata keep the staging
  file's default mode.
- **7z** — applied when the archive stores a Unix mode in the upper half of the attribute field
  (the p7zip convention).
- **RAR / RAR5** — honoured as an opt-out, on Unix only. The UnRAR library stamps the entry's mode
  on the file it writes. With `false` the extractor then resets the file to its own `0o600`
  staging mode; with `true` it keeps the mode UnRAR applied. On other platforms the flag makes no
  difference for this backend.
- **libarchive-backed** (TAR family, ISO, standalone compressed streams) — honoured through
  `ARCHIVE_EXTRACT_PERM`.

On non-Unix platforms the flag has no effect for the native Rust backends (ZIP and 7z).

### `preserve_times`

Modification times on extracted files:

- **ZIP** — the DOS-precision (two-second) modification time is applied to each extracted file.
- **7z** — the NT-time modification timestamp is applied when the archive carries one.
- **RAR / RAR5** — honoured as an opt-out, on every platform. The UnRAR library stamps the
  archived modification time on the file it writes. With `false` the extractor overwrites it with
  the current time after the write; with `true` the archived time stays.
- **libarchive-backed** — honoured through `ARCHIVE_EXTRACT_TIME`.

The native Rust backends restore only the modification time. Accessed and created times are
listing-only metadata there.

### `verify_crc32`

Per-entry CRC32 verification during extraction:

- **ZIP** — explicit per-entry CRC32 verification is honoured.
- **7z** — CRC32 always validates regardless of this flag, because the codec checks integrity
  unconditionally. Setting `false` expresses "I do not require CRC32" without changing behaviour.
- **RAR / RAR5** — same as 7z: CRC32 always validates.
- **libarchive-backed** — no per-entry CRC32 is surfaced. An extraction configured with
  `with_verify_crc32(true)` returns `ArchiveError::Unsupported`; the wrapping codec's own integrity
  check still runs.

The gate runs before any I/O, on every extraction entry point, so an unsupported request fails
before files are written. What a CRC32 match does and does not prove is discussed in
[What archive checksums actually prove](../../../explanation/user/en/checksums-and-integrity.md).

## `CompressionLevel`

An enum with six variants, in declaration order: `Store`, `Fastest`, `Fast`, `Normal`, `Maximum`,
`Ultra`. Derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`. It has no default of its own; the
options types that carry it default to `Normal`.

Backends map the variants onto their own scales:

| Variant | ZIP writer | libarchive writer (`compression-level`) |
|---|---|---|
| `Store` | stored method, no deflate level | `0` (`1` for `TarZst`) |
| `Fastest` | deflate, level 1 | `1` |
| `Fast` | deflate, level 3 | `3` |
| `Normal` | deflate, level 6 | `6` |
| `Maximum` | deflate, level 8 | `8` |
| `Ultra` | deflate, level 9 | `9` |

For the libarchive writer the value is set as a filter option on the `Tar*` formats and as a format
option on ZIP and 7z. A libarchive that ignores the option returns a warning status, which the
writer converts into `ArchiveError::Format` rather than silently falling back to the codec default.

## `CompressionOptions`

Defined in `src/options.rs`. The struct is `#[non_exhaustive]` and every field is `pub(crate)`, so
code outside the crate can neither build it with a struct literal (the `..Default::default()` form
included) nor read or assign a field. Construct it with one of the constructors below, change it
with the `with_*` setters, and read it back through the accessors in the table. It is the value
`v2::WriteArchive::create` takes.

| Field | Type | Default | Accessor |
|---|---|---|---|
| `format` | `ArchiveFormat` | The constructor's argument. `Default`: `ArchiveFormat::Zip` | `format()` |
| `level` | `CompressionLevel` | `CompressionLevel::Normal` | `level()` |
| `password` | `Option<Password>` | `None` | `password_ref() -> Option<&Password>` |
| `split_size` | `Option<u64>` | `None` | `split_size()` |
| `progress` | `Option<Box<dyn ProgressCallback>>` | `None` | `has_progress() -> bool` |

Constructors, each taking the defaults above for every field but `format`:

- `for_writable(WritableFormat) -> Self` — for a format known at compile time. A `WritableFormat`
  can only hold a creatable format, so the result never fails the creatability rule of
  `validate_for_format`.
- `try_new(ArchiveFormat) -> Result<Self>` — for a format computed at run time. A format
  `ArchiveFormat::can_create()` rejects fails here, with the same `OperationBlocked` the create
  call would report.
- `Default` — the same value as `for_writable(WritableFormat::ZIP)`.
- `new(ArchiveFormat) -> Self` — deprecated since 0.5.0 and scheduled for removal in 0.6.0. It
  accepts any format, read-only ones included, and leaves the rejection to the create call.

Methods:

- `with_level(self, CompressionLevel) -> Self` — sets the level.
- `with_progress(self, impl ProgressCallback + 'static) -> Self` — boxes and installs a callback.
- `with_boxed_progress(self, Option<Box<dyn ProgressCallback>>) -> Self` — installs an
  already-boxed callback, or clears it with `None`.
- `password(self, impl Into<String>) -> Self` — deprecated since 0.5.0, with no removal version.
  It stores a `Password`, but the create call rejects every password (rule 2 below), so every value
  it produces is unusable until encrypted creation ships.
- `strip_progress(&self) -> Self` — see below.
- `validate_for_format(&self) -> Result<()>` — see below.

`split_size` has no setter: the create call rejects every `Some` value (rule 3 below).

There is a hand-written `Debug` implementation. It prints `format`, `level`, `split_size`,
`password` as `Some("***")` or `None`, and `progress` as the boolean `is_some()`.

### Why it is not `Clone`

`progress` is a `Box<dyn ProgressCallback>`, which cannot be cloned. An earlier `Clone`
implementation dropped the callback silently, so a cloned options value stopped emitting progress
without the caller noticing. The implementation was removed rather than kept lossy.

### `strip_progress`

Returns a new `CompressionOptions` carrying the same `format`, `level`, `password`, and
`split_size`, with `progress` set to `None`. The original callback stays on `self` unless the
returned value is assigned back. This is the explicit replacement for the removed `Clone`.

### `validate_for_format`

An optional preflight that reports `ArchiveError::OperationBlocked` for a configuration the create
call would reject. Every create entry point (`v2::WriteArchive::create`, the typed `create_zip`,
`create_seven_zip` and `create_libarchive`, and the deprecated `Archive` methods of the same names)
calls the same method internally, so the rules below give the same answer at the preflight and at
the create call. Refusals decided elsewhere are outside the preflight: `create_libarchive` refusing
ZIP, a writer backend disabled by Cargo features (`ArchiveError::Unsupported`), writer construction
failing when the linked libarchive lacks the write filter for TAR.ZST, TAR.LZ4 or TAR.LZMA, and an
output path that already exists. The rules, in the order they are checked:

1. `format` must satisfy `ArchiveFormat::can_create()`. Otherwise the reason reads
   `format {:?} is not supported for creation via Archive::create`.
2. `password` must be `None`, for every format. Otherwise the reason reads
   `encrypted creation for {:?} is not supported (MADR-0027); password must be None`.
3. `split_size` must be `None`, for every format. Otherwise the reason reads
   `split_size is not supported by any backend yet (DEF-002); leave it None`.

The operation label on all three is the crate's `create` operation constant.

### Format-specific builders

Three narrower builders exist. Each exposes only the fields its format honours, so a password or a
split size cannot be expressed at all rather than being rejected at run time. A
`LibarchiveCompressionOptions` built for ZIP, or for a non-creatable format through the deprecated
`new(format)`, is still refused at the create call (see below). The builders' fields are
`pub(crate)`; values are set through the methods.

| Type | Fields exposed | Constructor | `Default` | Paired constructor |
|---|---|---|---|---|
| `ZipCompressionOptions` | `level`, `progress` | `new()` | yes, equals `new()` | `v2::WriteArchive::create_zip` |
| `SevenZCompressionOptions` | `level`, `progress` | `new()` | yes, equals `new()` | `v2::WriteArchive::create_seven_zip` |
| `LibarchiveCompressionOptions` | `format`, `level`, `progress` | `for_writable(WritableFormat)`, `try_new(ArchiveFormat)` | none | `v2::WriteArchive::create_libarchive` |

The deprecated `Archive::create_zip`, `Archive::create_seven_zip` and `Archive::create_libarchive`
take the same builders.

All three provide `level(self, CompressionLevel) -> Self` and
`progress(self, Box<dyn ProgressCallback>) -> Self`; `LibarchiveCompressionOptions` also has
`format(&self) -> ArchiveFormat`. Every constructor starts at `CompressionLevel::Normal` with no
progress callback.

Neither ZIP nor 7z builder exposes a `password` field: create-time encryption is not supported for
any format, so there is no encrypted-creation state to construct.
`LibarchiveCompressionOptions` takes the format up front. `try_new` refuses a format
`can_create()` rejects at construction, and `for_writable` cannot be handed one at all, because its
`WritableFormat` argument already carries that check. `LibarchiveCompressionOptions::new(format)` is
deprecated since 0.5.0 and scheduled for removal in 0.6.0; it accepts any format and leaves the
refusal to the create call. ZIP is creatable, but not through this backend, so
`create_libarchive` refuses it at the call whichever constructor built the value.

Each builder lowers into `CompressionOptions` through a `From` implementation:

- `From<ZipCompressionOptions>` sets `format: ArchiveFormat::Zip`, carries `level` and `progress`,
  and sets `password: None`, `split_size: None`.
- `From<SevenZCompressionOptions>` sets `format: ArchiveFormat::SevenZip` and is otherwise
  identical.
- `From<LibarchiveCompressionOptions>` carries `format`, `level`, and `progress`, and sets
  `password: None`, `split_size: None`.

`create_zip` and `create_seven_zip`, on `v2::WriteArchive` and on `Archive` alike, are exactly
`create(path, opts.into())`. `create_libarchive` first rejects `ArchiveFormat::Zip` with
`OperationBlocked` and then does the same.

### `WritableFormat`

Defined in `src/options/writable_format.rs` and re-exported at the crate root. A newtype over
`ArchiveFormat` whose only invariant is that `ArchiveFormat::can_create()` accepts the wrapped
format. Derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`.

| Item | Signature | Notes |
|---|---|---|
| `new` | `fn new(format: ArchiveFormat) -> Result<Self>` | Returns `ArchiveError::OperationBlocked`, with the operation and wording the create call uses, for a format `can_create()` rejects. |
| associated constants | `WritableFormat::ZIP`, `WritableFormat::SEVEN_ZIP`, `WritableFormat::TAR`, `WritableFormat::TAR_GZIP`, ... | One per creatable format; no check needed. |
| `ALL` | `const ALL: &'static [Self]` | Every creatable format, in `ArchiveFormat` declaration order. |
| `format` | `const fn format(self) -> ArchiveFormat` | The wrapped format. |

`TryFrom<ArchiveFormat>` routes through `new`, and `From<WritableFormat> for ArchiveFormat`
unwraps the value. The invariant describes the format, not the build: TAR.ZST, TAR.LZ4 and
TAR.LZMA creation also needs a libarchive built with the matching write filter, so a
`WritableFormat` can still fail when the writer is constructed.

## `ModificationOptions`

Defined in `src/modification.rs`. The struct is `#[non_exhaustive]` and its fields are
`pub(crate)`, so code outside the crate can neither build it with a struct literal (the
`..Default::default()` form included) nor read or assign a field. Construct it with `new()`, change
it with `with_backup`, `without_metadata_preservation` and `with_compression`, and read it back
through the accessors in the table. Pass it to `v2::ModifyArchive::open_with_options`. Derives
`Debug` only — not `Clone`, because `compression` embeds a `CompressionOptions` and therefore a
non-cloneable progress callback.

| Field | Type | Default (`new` / `Default`) | Accessor |
|---|---|---|---|
| `preserve_metadata` | `bool` | `true` | `preserve_metadata()` |
| `create_backup` | `bool` | `false` | `create_backup()` |
| `backup_suffix` | `String` | `".bak"` | `backup_suffix() -> &str` |
| `compression` | `Option<CompressionOptions>` | `None` | `compression_ref() -> Option<&CompressionOptions>` |

`ModificationOptions::default()` is `ModificationOptions::new()`.

### `preserve_metadata`

When `true`, the commit re-emits `modified`, `accessed`, and `created` times where the source
listing exposes them, plus Unix permissions on backends that support them. The libarchive writer
uses `archive_entry_set_atime` and `archive_entry_set_birthtime`; the ZIP writer attaches a `0x5455`
"Universal Time" extra-field block so accessed and created times survive the rewrite.

It applies to **regular file entries only**. Retained directory entries are re-emitted with
backend-default permissions (`0o755` on libarchive) and the rewrite's wall-clock time regardless of
this flag.

### `compression`

Set with `with_compression(self, Option<CompressionOptions>) -> Self`; `None` restores the format
defaults (`CompressionLevel::Normal`, no password). When `Some`, `level` and `progress` participate
in the rewrite; a `password`, which only the deprecated `CompressionOptions::password` can set, is
rejected by the create path, and `split_size` has no setter, so it stays `None`. The rewrite must
keep the source container format: the commit rejects an override whose `format` disagrees with the
archive's detected format rather than substituting either side.

### `with_backup(suffix)`

Makes `create_backup()` return `true` and records `suffix` as the value `backup_suffix()` returns.
`suffix` must be a sibling-file suffix such as `.bak` or `.orig`; the backup is always written as
`<archive_path><suffix>` next to the source.

A suffix that is empty or contains `/` or `\` is invalid. In that case the supplied value is
ignored and `.bak` is used instead. Debug builds additionally fire a `debug_assert!`; release
builds keep the silent fallback so a programming mistake does not escalate to a panic. The commit
path re-validates the suffix, which is the load-bearing check.

### `without_metadata_preservation()`

Makes `preserve_metadata()` return `false`; consumes and returns `self`.

## `ExtractionLimits`

Defined in `src/security.rs`. Derives `Debug` and `Clone`. All fields are **private**; construct
with `ExtractionLimits::default()` or `ExtractionLimits::builder()`, and read through the
accessors. Each ceiling is a typed `Cap` or `CompressionRatio` rather than a raw number with a
sentinel value.

| Accessor | Return type | Default |
|---|---|---|
| `max_total_size()` | `Cap` | `Cap::Limited(DEFAULT_MAX_TOTAL_SIZE)` |
| `max_file_size()` | `Cap` | `Cap::Limited(DEFAULT_MAX_FILE_SIZE)` |
| `max_compression_ratio()` | `Option<CompressionRatio>` | `Some(1000 / 1)` |
| `max_entry_count()` | `Cap` | `Cap::Limited(DEFAULT_MAX_ENTRY_COUNT as u64)` |
| `max_sfx_payload_size()` | `Cap` | `Cap::Limited(DEFAULT_MAX_SFX_PAYLOAD_SIZE)` |
| `reject_unsafe_paths()` | `bool` | `false` |

`max_total_size` bounds the cumulative uncompressed size across all extracted entries;
`max_file_size` bounds any single entry; `max_entry_count` bounds the number of entries.

`max_sfx_payload_size` caps the copy an SFX or offset open makes when it stages the embedded
payload into a temporary file. Only the openers that take an `ExtractionLimits` read it:
`Archive::open_sfx_with_limits`, `Archive::open_with_sfx_progress_and_limits` and
`Archive::open_at_offset_with_limits`. A staged payload larger than the cap fails the open with
`ArchiveError::Format` before any byte is copied. These three are not deprecated, because
`v2::ReadArchive` has no counterpart that takes limits. The limits-free openers
(`v2::ReadArchive::open_sfx`, `open_with_sfx_progress` and `open_at_offset`, and the deprecated
`Archive` methods of the same names) use the default `DEFAULT_MAX_SFX_PAYLOAD_SIZE` (16 GiB)
whenever they stage. So do the SFX fallbacks that `v2::ReadArchive::open` and `open_encrypted` (and
their deprecated `Archive` twins) take when magic-byte detection fails on a path with an executable
extension. The `open_encrypted` fallback stages every SFX payload, ZIP, RAR and 7z included.

The cap applies only to a staged payload. A ZIP, RAR or 7z payload behind a path with an
executable extension is normally read in place, with nothing copied, and is admitted whatever the
cap says; `Archive::payload_access()` reports which of the two a handle took.
`open_at_offset_with_limits` with an offset of `0` is an ordinary open and does not consult the
cap either.

`reject_unsafe_paths` chooses between repairing and refusing a hostile entry name. With the default
of `false`, extraction keeps the lossy path-repair baseline: traversal, root and current-directory
components are dropped and the rest of the name is extracted. With `true`, the pre-extraction gate
fails the whole extraction with `ArchiveError::OperationBlocked` (operation `extract`, reason
containing `unsafe path components`) when the name of any entry it is about to extract carries an
absolute prefix, a `..` segment or a `.` segment. It does so before the destination directory is
created or any entry is written. The gate runs on the routes that write to disk (`extract_all`,
`extract_file` and the selective extractors). `extract_to_memory` and `extract_to_stream` never
turn an entry name into a path, and they do not consult the flag. The repair baseline and its
trade-offs are explained in
[The extraction safety model](../../../explanation/user/en/extraction-safety-model.md).

### Named default constants

Declared in `src/security.rs` and reachable as `unified_archive::security::<NAME>`.

| Constant | Type | Value | Value in bytes |
|---|---|---|---|
| `DEFAULT_MAX_TOTAL_SIZE` | `u64` | `10 * 1024 * 1024 * 1024` | 10 737 418 240 |
| `DEFAULT_MAX_FILE_SIZE` | `u64` | `1024 * 1024 * 1024` | 1 073 741 824 |
| `DEFAULT_MAX_COMPRESSION_RATIO` | `u64` | `1000` | not a byte count; the numerator of a `1000:1` ratio |
| `DEFAULT_MAX_ENTRY_COUNT` | `usize` | `100_000` | not a byte count; an entry count |
| `DEFAULT_MAX_SFX_PAYLOAD_SIZE` | `u64` | `16 * 1024 * 1024 * 1024` | 17 179 869 184 |
| `MAX_COMMENT_SIZE` | `u32` | `u16::MAX as u32` | 65 535 |

`MAX_COMMENT_SIZE` is not part of `ExtractionLimits`. It is the largest archive comment the ZIP
end-of-central-directory record can encode in its `u16` length field. The ZIP writer refuses a
longer comment with `ArchiveError::OperationBlocked` instead of truncating the field. Outside the
hidden `ffi` module, the only comment it writes is the one a modify commit carries over from the
source ZIP.

### `unlimited()`

`ExtractionLimits::unlimited()` sets every `Cap` to `Cap::Unlimited` and the ratio to `None`. It
is **`pub(crate)`**: not callable from outside the crate. It is the typed successor to a removed
public constructor that used sentinel numbers. The crate passes it to the per-entry stream where
no per-entry ceiling may apply: in the content-multiset digest, which bounds itself by each entry's
declared size instead, and in the modify commit's replay of retained entries, which re-reads bytes
the source archive already holds after the commit-level checks have run
(`grep -rn 'ExtractionLimits::unlimited()' src` lists the call sites). There is no single public
call that disables every gate; a caller wanting that must set each ceiling through the builder.

### `Cap`

`unified_archive::Cap` is a single resource ceiling. Derives `Debug`, `Clone`, `Copy`,
`PartialEq`, `Eq`. Two variants: `Cap::Limited(u64)` and `Cap::Unlimited`. It replaces a former
`u64::MAX` sentinel, so "unlimited" is a distinct state rather than an extreme number.

| Method | Signature | Behaviour |
|---|---|---|
| `get` | `const fn get(self) -> u64` | The raw ceiling; `u64::MAX` for `Unlimited`. |
| `to_option` | `const fn to_option(self) -> Option<u64>` | `Some(v)` when limited, `None` when unlimited. |
| `as_usize` | `const fn as_usize(self) -> usize` | The ceiling as `usize`, saturating on 32-bit targets; `usize::MAX` for `Unlimited`. |
| `exceeded_by` | `const fn exceeded_by(self, value: u64) -> bool` | `value > v` when limited; always `false` for `Unlimited`. |
| `is_unlimited` | `const fn is_unlimited(self) -> bool` | `true` only for `Unlimited`. |

`From<u64> for Cap` produces `Cap::Limited(value)`. `Cap::Unlimited` must be written explicitly.
All five methods are `#[must_use]`.

### `CompressionRatio`

`unified_archive::CompressionRatio` is a maximum compression ratio held as an exact rational
`numerator / denominator`, both strictly positive. Derives `Debug`, `Clone`, `Copy`, `PartialEq`,
`Eq`. Both fields are private.

| Item | Signature | Notes |
|---|---|---|
| `new` | `fn new(numerator: u64, denominator: u64) -> Result<Self>` | Returns `ArchiveError::OperationBlocked` with operation `extraction_limits` when either operand is zero. |
| `whole` | `fn whole(ratio: u64) -> Result<Self>` | Equals `new(ratio, 1)`; the shipped default is `1000:1`. |
| `numerator` | `const fn numerator(self) -> u64` | `#[must_use]`. |
| `denominator` | `const fn denominator(self) -> u64` | `#[must_use]`. |

Because the constructors are the only way in and both reject zero, an invalid ratio cannot exist.
The gate compares `uncompressed * denominator > numerator * compressed` in `u128`, so the decision
is exact for every `u64` input; there is no floating-point value anywhere in the comparison. "No
limit" is expressed by `ExtractionLimits::max_compression_ratio()` being `None`, not by an extreme
ratio.

The ratio check treats a zero compressed size with a non-zero uncompressed size as a violation
rather than an undefined ratio to wave through; both zero passes.

### `ExtractionLimitsBuilder`

Returned by `ExtractionLimits::builder()`, which starts from the shipped defaults. Derives `Debug`
and `Clone`. Every method is `#[must_use]`, infallible, and chainable; the only fallible step is
constructing the `CompressionRatio` beforehand.

| Method | Signature | Effect |
|---|---|---|
| `max_total_size` | `(self, cap: impl Into<Cap>) -> Self` | Sets the cumulative-size ceiling. |
| `max_file_size` | `(self, cap: impl Into<Cap>) -> Self` | Sets the single-entry ceiling. |
| `max_entry_count` | `(self, cap: impl Into<Cap>) -> Self` | Sets the entry-count ceiling. |
| `max_compression_ratio` | `(self, ratio: CompressionRatio) -> Self` | Enables the ratio gate at `ratio`. |
| `unlimited_compression_ratio` | `(self) -> Self` | Sets the ratio to `None`, disabling that gate. |
| `max_sfx_payload_size` | `(self, cap: impl Into<Cap>) -> Self` | Sets the staged-payload ceiling that `Archive::open_sfx_with_limits`, `Archive::open_with_sfx_progress_and_limits` and `Archive::open_at_offset_with_limits` enforce. |
| `reject_unsafe_paths` | `(self, reject: bool) -> Self` | `true` makes the pre-extraction gate refuse, rather than repair, unsafe entry names. |
| `build` | `(self) -> ExtractionLimits` | Returns the finished value. Always valid. |

Any ceiling not overridden keeps its default. Because the `Cap` setters take `impl Into<Cap>`, a
bare `u64` and `Cap::Unlimited` are both accepted.

## `EntryFilter`

```rust
pub type EntryFilter = Box<dyn FnMut(&ArchiveEntry) -> bool + Send>;
```

Returning `true` selects the entry. The bound is `FnMut`, not `Fn`, so stateful closures such as
counters, accumulators, and dedup tables work without interior-mutability wrappers. The bound is
`Send` only, not `Send + Sync`, because filters are invoked synchronously during selective
extraction; closures capturing non-`Sync` values are therefore accepted.

A plain `Fn` closure satisfies `FnMut`, so direct `Box::new(closure)` call sites keep compiling.
`Box<dyn Fn>` does not coerce to `Box<dyn FnMut>`, so a caller holding an already-boxed `Fn` must
rebox.

`entry_filter_from_fn` lifts a known-`Fn` closure or function pointer into the type without the
`Box::new` ceremony:

```rust
pub fn entry_filter_from_fn<F>(f: F) -> EntryFilter
where
    F: Fn(&ArchiveEntry) -> bool + Send + 'static;
```

## `ProgressCallback`

```rust
pub trait ProgressCallback: Send {
    fn on_progress(&mut self, processed: u64, total: Option<u64>) -> std::ops::ControlFlow<()>;
}
```

`processed` is the number of bytes processed so far; `total` is the total to process when known.
Returning `ControlFlow::Continue(())` continues the operation; `ControlFlow::Break(())` cancels
it.

The supertrait bound is `Send` only. Callbacks are invoked through `&mut self` from a single
thread per archive operation, so `Sync` is not required, and closures capturing `Cell` or
`RefCell` need no `Mutex` wrapper.

A blanket implementation covers closures:

```rust
impl<F> ProgressCallback for F
where
    F: FnMut(u64, Option<u64>) -> std::ops::ControlFlow<()> + Send
```

**Re-entrancy constraint.** The callback must not perform any archive operation — open, list,
extract, create, and so on — from inside `on_progress`. Backends invoke it synchronously while
holding backend-internal state, and for UnRAR the call happens while the process-global UnRAR lock
is held. Re-entering the archiver on the same thread during an UnRAR operation is detected and
rejected, because it would otherwise deadlock that non-reentrant lock and hang every UnRAR
operation in the process.

## `RateLimiter`

Defined in `src/options.rs` and re-exported at the crate root, so both
`unified_archive::RateLimiter` and `unified_archive::options::RateLimiter` name it. It throttles
progress-callback frequency using `std::time::Instant`.

| Item | Signature | Behaviour |
|---|---|---|
| `new` | `fn new() -> Self` | Interval of 16 ms, roughly 60 updates per second. |
| `with_interval` | `fn with_interval(interval: Duration) -> Self` | Custom interval. |
| `should_update` | `fn should_update(&mut self) -> bool` | `true` when the interval has elapsed; records the new instant. |
| `should_call` | `fn should_call(&mut self) -> bool` | Alias for `should_update`. |

`Default` equals `new()`. The first call always returns `true`: the last-update instant starts as
`None` and is used as the "first call must pass" flag, so `with_interval(Duration::MAX)` behaves
the same as the default constructor on its first call and never underflows on platforms whose
`Instant` is monotonic from boot.

## `StreamBound`

Defined in `src/streaming.rs`. Derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`. It selects how
`v2::ReadArchive::extract_to_stream` and `v2::ReadArchive::extract_to_stream_with_options` (and the
deprecated `Archive` methods of the same names) cap the returned `StreamingExtractor`. There is no
default; the value is a required argument.

| Variant | Cap |
|---|---|
| `DeclaredSize` | Exactly the entry's declared uncompressed size, taken from the preflight listing. Degrades to a ceiling-only cap at the effective entry limit — `min(max_file_size, max_total_size)` — when the entry declares no size. |
| `Cap(u64)` | Ceiling-only at `n` bytes: a caller-chosen budget, not an assertion about the entry's size. |
| `Unbounded` | No caller-chosen output cap; decoded bytes are forwarded verbatim. |

Under `DeclaredSize` and `Cap(n)`, production past the cap surfaces as an
`io::ErrorKind::InvalidData` read error rather than a silent EOF at the cap. Under `DeclaredSize`
with a known declared size, an end of stream *below* the declaration surfaces as a sticky
`io::ErrorKind::UnexpectedEof` read error rather than a short read. Under `Unbounded` a hostile
archive whose decoded size exceeds its declared size can drive a caller-side `read_to_end` to
allocate up to the effective entry limit.

The `ExtractionLimits` size and ratio pre-check runs identically for all three variants. The bound
shapes both the returned reader's cap and the budget the backend may materialize while preparing it
(`min(bound, max_file_size, max_total_size)`), so on ZIP, 7z and RAR — which buffer or stage the
entry first — a `Cap(n)` below the declared size fails at the extract call with
`ArchiveError::OperationBlocked` instead of returning a reader. Memory behaviour per backend is
covered in [Streaming and memory behaviour](../../../explanation/developer/en/streaming-and-memory.md).

## `SfxStagingProgress`

Defined in `src/options.rs`. When an SFX open has to stage the embedded payload, it copies the
payload into a temporary file so a normal backend can reopen it at offset zero. This type is the
hook that observes that copy and may abort it. Pass it, wrapped in `Some`, to
`v2::ReadArchive::open_with_sfx_progress`, or to `Archive::open_with_sfx_progress_and_limits` to
stage under your own ceiling; `Archive::open_with_sfx_progress` is deprecated in favour of the v2
method.

Not every SFX open stages. A ZIP, RAR or 7z payload behind a path with an executable extension,
such as `.exe` or `.sh` (the full list is `extension_suggests_executable` in `src/format.rs`), is
normally read in place. Nothing is copied, so the callback is never invoked and there is nothing to
cancel: the open returns `Ok` with no emissions. On an `Archive` handle, `payload_access()` returns
`PayloadAccess::InPlace` in that case; `v2::ReadArchive` has no equivalent. Every libarchive-backed
payload (the TAR family, ISO and the standalone compressed streams) always stages, as does any ZIP,
RAR or 7z payload whose in-place conditions decline.

| Constructor | Signature | Behaviour |
|---|---|---|
| `new` | `fn new(cb: impl FnMut(u64) + Send + 'static) -> Self` | Observe-only. The closure receives cumulative bytes copied and cannot cancel. |
| `with_cancel` | `fn with_cancel(cb: impl FnMut(u64) -> bool + Send + 'static) -> Self` | The closure receives cumulative bytes copied; returning `false` requests cancellation. |

When the `with_cancel` closure returns `false`, staging aborts and the open returns
`ArchiveError::Cancelled { operation: "sfx_staging" }`. The partial temporary file is dropped
automatically. The staged payload is separately bounded by a ceiling. `open_with_sfx_progress`
takes no limits argument and stages under the default `DEFAULT_MAX_SFX_PAYLOAD_SIZE` (16 GiB);
`Archive::open_with_sfx_progress_and_limits` uses the caller's
`ExtractionLimits::max_sfx_payload_size()` instead. The ceiling is checked against the payload's
size before the first byte is copied, so an over-cap payload fails without the callback firing.

## `Password`

Defined in `src/password.rs`. A newtype over a `secstr::SecStr`, which is an implementation detail
that never appears in a public signature. Derives `Clone`, `PartialEq`, `Eq`.

| Item | Signature | Notes |
|---|---|---|
| `new` | `fn new(password: impl Into<String>) -> Self` | The only constructor. |
| `as_str` | `fn as_str(&self) -> &str` | Infallible: UTF-8 validity holds by construction. |

`From<String>`, `From<&str>`, and `From<&String>` are all implemented and all route through
`new`.

Because construction accepts only `String` or `&str`, the stored bytes are always valid UTF-8 —
which is what every wrapped backend expects. The bytes are zeroed when the `Password` is dropped.
`Debug` prints `Password(***)` and `Display` prints `***`; neither ever prints the plaintext.

## See also

- [Format support matrix](../../../reference/user/en/format-support-matrix.md) — which formats
  accept which operation.
- [Errors and warnings](../../../reference/user/en/errors-and-warnings.md) — `OperationBlocked`,
  `Unsupported`, `Cancelled`, and the warning list.
- [Public API surface](../../../reference/user/en/public-api-surface.md) — the export path of each
  type on this page.
- [How to extract an untrusted archive safely](../../../how-to/user/en/extract-untrusted-archives-safely.md)
  — applying `ExtractionLimits`.
- [How to report progress and cancel an operation](../../../how-to/user/en/report-progress-and-cancel.md)
  — applying `ProgressCallback` and `RateLimiter`.
