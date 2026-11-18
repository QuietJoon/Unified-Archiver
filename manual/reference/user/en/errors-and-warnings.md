---
type: Reference
title: Errors and warnings
description: Every ArchiveError variant, its fields, its Display text and what raises it, plus the Operation labels, ArchiveWarning variants, and ResultWithWarnings.
tags: [api, archive, extraction, security]
audience: user
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-16T18:53:21Z
sources:
  - { id: error-module, resource: src/error.rs }
  - { id: extraction, resource: src/extraction.rs }
  - { id: security, resource: src/security.rs }
  - { id: options, resource: src/options.rs }
  - { id: creation, resource: src/creation.rs }
  - { id: inspection, resource: src/inspection.rs }
  - { id: backend-trait, resource: src/backend.rs }
  - { id: zip-backend, resource: src/ffi/zip_wrapper.rs }
  - { id: sevenz-backend, resource: src/ffi/sevenz_wrapper.rs }
synced_hash: 46ef41fe34385cd3324954646d0bf7bf3a8c59fe097ff0169a4804c8e7c024fb
---

# Errors and warnings

Everything on this page lives in `src/error.rs` unless stated otherwise. The error surface
is `ArchiveError` (the single failure type), `ArchiveWarning` (a non-fatal condition), and
`ResultWithWarnings<T>` (a success value carrying warnings), plus the supporting enums
`Operation`, `UnsupportedEntryKind`, and `EntrySkipReason`.

## `Result` alias

```rust
pub type Result<T> = std::result::Result<T, ArchiveError>;
```

Re-exported at the crate root, so `unified_archive::Result<T>` and
`unified_archive::error::Result<T>` are the same alias. Every fallible function in the
public API returns it.

## `ArchiveError`

`#[derive(Debug)]` and `#[non_exhaustive]`. It implements `std::fmt::Display` and
`std::error::Error`. It does **not** implement `Clone`, `PartialEq`, `Copy`, or
`serde::Serialize`, and there is no `impl From<std::io::Error> for ArchiveError`, so `?` does
not convert an `io::Error` into an `ArchiveError`. The only `From` impl in `src/error.rs` is
`impl From<Operation> for String`. `ArchiveError::io` is the constructor that wraps an
`io::Error`.

Because the enum is `#[non_exhaustive]`, a `match` over it in downstream code requires a
wildcard arm.

The variants, in declaration order:

| Variant | Fields |
|---|---|
| `Io` | `operation: String`, `path: PathBuf`, `source: std::io::Error` |
| `Format` | `format: Option<ArchiveFormat>`, `message: String` |
| `Corruption` | `path: String`, `details: String` |
| `IntegrityScanAborted` | `path: String`, `entry: String`, `reason: String`, `failed_before_abort: Vec<String>` |
| `Password` | `message: String` |
| `Unsupported` | `operation: String`, `format: ArchiveFormat`, `details: Option<String>` |
| `CodecUnavailable` | `codec: String`, `format: ArchiveFormat`, `install_instructions: String` |
| `WriteModeOnly` | `operation: String` |
| `ReadOnlyBackend` | `operation: String` |
| `NotImplemented` | `operation: String`, `reason: String` |
| `OperationBlocked` | `operation: String`, `reason: String` |
| `InvalidPath` | `path: String`, `reason: String` |
| `Cancelled` | `operation: &'static str` |
| `MissingVolume` | `archive: PathBuf`, `volume: Option<PathBuf>`, `reason: String` |

Where a `Display` text below interpolates a format, it does so with `{:?}` — the `Debug`
name of the `ArchiveFormat` variant (`Zip`, `Rar5`, `SevenZip`, `TarGzip`, `TarXz`, …), not
a file extension.

### `Io`

```text
I/O error during {operation}: {path} ({source})
```

`path` is rendered with `Path::display()`. `operation` is a free-form string chosen by the
call site. Most sites pass a short verb — `"open"`, `"read"`, `"write"`, `"copy"`, `"flush"`
and similar — but some pass one of the `Operation` labels below instead, for example
`"add_file_from_path_as"` or `"add_directory_recursive"` when the source path cannot be
read, `"create"` from both writers when the final sync fails (and from the ZIP writer when
it cannot create its output file), `"commit_changes"` from the modify rewrite, and
`"extract_to_stream"` from the libarchive stream reader. The same failure can carry
different strings on different backends (the libarchive writer reports a failed
output-file creation as `"write_open"`), and the
UnRAR backend's `"create"` is a verb that happens to equal a label. Do not use the string
to tell a verb from a label.

Raised wherever a filesystem or descriptor call fails: opening or reading the archive
during format detection (`ArchiveFormat::detect` in `src/format.rs`), creating destination
directories and writing entry data during extraction, copying an embedded SFX payload to
its staging file (`src/archive.rs`), and every backend read/write path.

This is the only variant that carries a `source`.

### `Format`

```text
{format:?} format error: {message}
```

when `format` is `Some`, and

```text
Archive format error: {message}
```

when it is `None`.

Raised when a file cannot be identified as an archive at all — `ArchiveFormat::detect`
returns `Format { format: None, message: "Unknown archive format" }` when neither the magic
bytes nor an extension fallback match — and when a backend rejects a header or container
structure it did manage to identify.

### `Corruption`

```text
Corruption detected in '{path}': {details}
```

Raised on CRC32 verification failure, where `details` reads
`CRC32 mismatch: expected {expected:08X}, got {actual:08X}` (see
`security::verify_crc32_value` in `src/security.rs`), and on decode failures inside an entry
reported by the ZIP, libarchive, UnRAR, and 7z backends. One exception: on a 7z entry that
is encrypted while the handle carries a password, the 7z backend reports a failed decode as
`Password` instead, because 7z AES cannot tell a wrong key from damaged ciphertext (see the
rustdoc on `ArchiveError::Password`).

It is also raised on the write side when a source hands a writer a different number of
bytes than it declared. `ArchiveError::declared_length_mismatch` builds that error; its
`details` begin `payload over-produced:` or `payload under-produced:`.

`path` names whichever object was found corrupt — usually the archive-internal entry path, but
several backend sites report the archive's own filesystem path instead (a corrupt stream map or
central directory belongs to the archive, not to any one entry). The wording is deliberately
neutral for that reason; do not parse it to decide which kind of path you were given.

The ZIP and 7z paths reach it through the shared helpers in `src/ffi/common.rs`:
`read_entry_to_memory_bounded` (and its `read_entry_to_memory_capped` wrapper) reports a
decoder that produces more than the declared entry size, `copy_with_optional_crc_bounded`
reports a short decode against an authoritative declared size, and `map_entry_read_error`
translates a decoder-reported checksum failure into `Corruption` with the details
`CRC32 mismatch reported by the entry decoder` rather than into `Io`.

On the 7z backend's extraction and validation routes, every error an entry's decoder raises is
`Corruption`, not only a checksum mismatch — for example lzma-rust2's `dist overflow` and `end reached but not decoder finished`,
and sevenz-rust2's `ChecksumVerificationFailed`. Its `details` begin `the entry decoder failed:`
followed by the decoder's message, and `path` names the entry whose payload failed; on a solid
archive that can be a member decoded only to reach the one you asked for. This holds on every
extraction route (`extract_all`, `extract_by_ids` and the other selective calls,
`extract_file`, `extract_to_memory`, `extract_to_stream`), and `validate_integrity` records a
regular file that fails this way as a failed entry. A failed read of the archive file
underneath the decoder is `Io` instead, even when the decoder has already turned it into an
error of its own: the backend watches every read of the archive file, so it reports the file's
error rather than what the decoder made of it. The v2 member-fingerprint scan does not follow
this rule yet and can still report a decoder failure as `Io`.

CRC32 checking during extraction only happens when `ExtractionOptions::with_verify_crc32(true)`
was set; `v2::ReadArchive::validate_integrity` always checks. See
[How to verify an archive's integrity](../../../how-to/user/en/verify-archive-integrity.md).

### `IntegrityScanAborted`

```text
Integrity scan of '{path}' was abandoned at entry '{entry}' and its results are incomplete: {reason}. {n} entr{y|ies} had already failed; every entry after this point is untested, not passed
```

`{n}` is `failed_before_abort.len()`, and the word is `entry` when it is 1 and `entries`
otherwise.

Raised only by the 7z backend's integrity scan (`SevenZArchive::test_integrity` in
`src/ffi/sevenz_wrapper.rs`), which `validate_integrity` reaches. A scan normally records a
corrupt entry in the returned report and moves on. It gives up instead when the shared
solid-block cursor can no longer be trusted: either the drain that should re-align it after
a corrupt entry fails, or an entry decodes past its declared size. Every verdict after that
point would be read from the wrong offset.

`path` is the archive's filesystem path and `entry` the entry being processed when the scan
stopped. `failed_before_abort` lists the entries already known to have failed, including
`entry` itself. Those verdicts are trustworthy, but the list is complete only up to the
abort point: entries after it are untested, not passed.

### `Password`

```text
Password error: {message}
```

Raised by the ZIP, 7z, RAR, and libarchive read paths when an entry or header is encrypted
and no password was supplied, or the supplied password is rejected. The `message` text is
backend-specific. On an encrypted 7z entry read with a password, it can also mean a damaged
payload (see `Corruption` above).

### `Unsupported`

```text
Operation '{operation}' not supported for {format:?} format: {details}
```

when `details` is `Some`, and

```text
Operation '{operation}' not supported for {format:?} format
```

when it is `None` — no trailing separator is emitted in that case.

Raised when the requested operation has no implementation for the detected format.

### `CodecUnavailable`

```text
{codec} codec not available for {format:?} format. {install_instructions}
```

Raised on the write side. When creating a `TarGzip`, `TarBzip2`, `TarXz`, `TarZst`,
`TarLz4`, or `TarLzma` archive, the libarchive writer registers the `gzip`, `bzip2`, `xz`,
`zstd`, `lz4`, or `lzma` compression filter; if the registration does not return
`ARCHIVE_OK`, either because libarchive refuses it or because it falls back to an external
program and warns (as a libarchive built without libzstd does),
`codec_unavailable_with_detail` in `src/ffi/libarchive_wrapper/writer.rs` returns this
variant with `codec` set to that filter name. `install_instructions` is the text from the
codec mapping under [Convenience constructors](#convenience-constructors), with
libarchive's own message appended when it is not blank:
`{instructions} (libarchive reported: {detail})`.

On Windows with the non-default `external-rar-create` feature, a missing RAR command-line
tool also maps to `CodecUnavailable`, through `impl From<RarCliError> for ArchiveError` in
`src/external/rar.rs`.

One read path constructs it: the 7z backend, when a block uses a coder its built-in
sevenz-rust2 decoder does not have. This build has no Deflate, Deflate64, zstd, Brotli or LZ4
decoder, and sevenz-rust2 also refuses some coder chains it cannot assemble. Such an archive
opens and lists normally, because the table of contents names the method without needing it;
every route that decodes a payload — `extract_all`, `extract_by_ids` and the other selective
calls, `extract_file`, `extract_to_memory`, `extract_to_stream`, and `validate_integrity` —
then fails with `CodecUnavailable`. `codec` is sevenz-rust2's name for what is missing (for a
Deflate archive, `DEFLATE`), `format` is `SevenZip`, and `install_instructions` explains that
no system package adds a method to the built-in decoder and suggests 7-Zip or re-creating the
archive with a method this build reads; it does not come from the codec mapping below. The
same error is raised when the archive's header itself is packed with such a method. A damaged
header still fails as `Format`.

The other backends construct it on no read path: a decoder that is missing at extraction time
surfaces as the backend's ordinary read error.

### `WriteModeOnly`

```text
Operation '{operation}' cannot be performed: archive is in write mode
```

Raised when a read-side call is made on a write-mode handle: an `Archive` returned by the
deprecated `Archive::create` or one of its typed `create_*` constructors. `v2::WriteArchive`
has no listing or extraction methods, so the v2 API never makes these calls on a write
handle.

The mode gate `dispatch_read_archive` (`src/backend.rs`) refuses a write-mode handle with
the label of the first gated call the entry point makes, and that label is often not the
entry point's own name. A call that lists the archive before doing its own work fails at
that listing step, with `operation == "list_files"` under default options. Among those
calls are `extract_all`, `extract_some`, `extract_filtered`, `extract_files` and
`extract_by_ids` with a non-empty selection, `extract_file`, `validate_integrity`,
`find_entry`, `check_symlinks`, and the digest calls; the `ArchiveBackend::Write(_)` arm in
`ArchiveState::extract_file` (`src/extraction.rs`), which would answer `"extract_file"`, is
therefore not reached first. With `with_verify_crc32(true)` on a libarchive-backed handle,
the extraction calls return `Unsupported` before they list. `extract_to_memory` and
`extract_to_stream` skip the listing on a write-mode handle and report their own labels.
`Archive::has_recovery_record`, `Archive::recovery_percentage`, `Archive::is_solid`, and
`Archive::detect_multipart` check the mode themselves and use their method names as the
label; `Archive::volume_set_report` and `Archive::multipart_layout` go through the same
check and also report `"detect_multipart"`. Do not match on `operation` to identify the
call.

### `ReadOnlyBackend`

```text
Operation '{operation}' cannot be performed: backend is read-only
```

Raised when a write-side call is made on a handle that has no writer: the `as_write` and
`require_write_mode` gates in `src/creation.rs` reject the creation calls
(`add_file_from_data`, `add_file_from_path`, `add_file_from_path_as`, `add_directory`, and
`add_directory_recursive`) on a read- or modify-mode `Archive`. Only `v2::WriteArchive`
exposes those calls in the v2 API, and it is always in write mode, so the v2 API never fails
this check.

The shared `finalize_write_backend` helper in `src/archive.rs` also has `ReadOnlyBackend`
arms, one for each read backend (libarchive, UnRAR, 7z, and the ZIP reader), plus a
`Write(_)` catch-all compiled only into a build with neither the `zip-write` nor the
`libarchive` feature. None of them is reachable from the public API: `finish` invokes the
helper only in write mode, and write mode is entered only through the `create` constructors
(`Archive::create`, `v2::WriteArchive::create`, and the typed `create_*` variants), which
build a ZIP-writer or libarchive backend. `finish` on a read-mode handle returns `Ok(())`.

### `NotImplemented`

```text
Operation '{operation}' is not yet implemented: {reason}
```

The raisers are default implementations on the internal `ReadBackend` trait
(`src/backend.rs`), all labelled with the operation `extract_to_stream`. Each `reason` ends
with the backend's type name:

| Default method | `reason` | Overridden by |
|---|---|---|
| `extract_to_stream_by_listing_id` | `id-based streaming is not implemented for backend {type name}` | ZIP, 7z, libarchive |
| `stream_payload_to_sink_by_listing_id` | `sink-based payload streaming is not implemented for backend {type name}` | ZIP, 7z, libarchive, UnRAR |
| `visit_payloads_by_listing_id` | `single-traversal payload resolution is not implemented for backend {type name}` | libarchive |

No public API surfaces the variant, and no caller ever observes it: every call site catches
it and takes a slower route instead (the by-path fallbacks refuse a duplicate path with
`OperationBlocked` rather than alias it). The content-multiset digest walk in
`src/inspection.rs` (behind `calculate_content_multiset_digest_and_size`,
`calculate_manifest_digest`, and `calculate_manifest_summary`) reads a `NotImplemented` from
`visit_payloads_by_listing_id` as "this backend has no one-pass walk" and resolves entry by
entry instead. The per-entry resolver reads one from `stream_payload_to_sink_by_listing_id`
as "use the reader route" and one from `extract_to_stream_by_listing_id` as "fall back to
the by-path stream". The modify rewrite (`retained_stream` in `src/modification.rs`) reads
one from `extract_to_stream_by_listing_id` the same way. Either way the caller receives a
result or some other error.

Only the first of those fallbacks is taken with the shipped backends. Only libarchive
overrides `visit_payloads_by_listing_id`, so the CRC-less entries of the other backends (ZIP
AE-2 AES entries, 7z entries stored without the optional `kCRC` digest, and RAR entries
hashed with BLAKE2 or split across volumes) are resolved one by one, through the sink route.
Every backend implements the sink route, which the per-entry resolver tries first, and the
modify rewrite reads its source through libarchive, which implements the id-addressed stream,
so the other fallbacks are dormant. They exist so a future backend that wires up none of
these methods gets a defined answer instead of a silently wrong one.

### `OperationBlocked`

```text
Operation '{operation}' cannot be performed: {reason}
```

The catch-all for policy refusals. There is no typed sub-kind — the distinction lives in
the `reason` string. Raised by, among others:

- `CompressionOptions::validate_for_format` (`src/options.rs`) and therefore
  `Archive::create`: a format for which `ArchiveFormat::can_create` is false
  (`format {:?} is not supported for creation via Archive::create`), a non-`None`
  `password` (`encrypted creation for {:?} is not supported (MADR-0027); password must be
  None`), and a non-`None` `split_size`
  (`split_size is not supported by any backend yet (DEF-002); leave it None`).
- Every `ExtractionLimits` gate in `src/security.rs`: total size, single-file size,
  compression ratio, entry count, and unsafe entry names. The last gate is off by default
  and binds only when `ExtractionLimitsBuilder::reject_unsafe_paths(true)` was set; it then
  refuses an entry name with a `..` segment, a `.` segment, or an absolute prefix before
  anything is written, with operation `"extract"` and the reason
  `unsafe path components in entry '{entry_path}': {detail} (ExtractionLimits::reject_unsafe_paths is set)`.
  Without the flag such names are repaired instead (see `InvalidPath` below).
  `ExtractionLimits::max_sfx_payload_size` is enforced elsewhere, during SFX staging in
  `src/archive.rs`, and raises `Format` rather than `OperationBlocked`.
- Symbolic and hard links reached by single-entry extraction, via the shared
  `link_extract_blocked` helper, whose reason reads
  `Entry '{path}' is a symbolic link; refusing to materialize per FR-022 link-skip policy`
  (or `hard link`).
- Out-of-range entry IDs, formatted by `invalid_id_reason`:
  `Invalid ID {id}: archive has {n} entries (valid IDs: 0-{n-1})`, or
  `Invalid ID {id}: archive has 0 entries; no valid IDs` for an empty archive.
- Write-mode namespace conflicts (duplicate paths, file-versus-directory clashes) and
  further `add_*` calls on a write handle that a previous failure poisoned.
- `CompressionRatio::new` and `CompressionRatio::whole` when an operand is zero.

The limit reasons are described alongside the limits themselves in
[Options and defaults](options-and-defaults.md) and
[The extraction safety model](../../../explanation/user/en/extraction-safety-model.md).

### `InvalidPath`

```text
Invalid path '{path}': {reason}
```

Raised mostly by the path policy in `src/security.rs`, on both sides of an archive.

On extraction, entry names are repaired rather than refused by default: the sanitizer
(`sanitize_entry_path` and its per-entry form `sanitize_entry_path_with_base_policy`) strips
traversal, root, and `.` components, so `../../etc/passwd` extracts as `etc/passwd`. It
raises `InvalidPath` only for a name containing NUL (`"entry path must not contain NUL"`),
a name made only of traversal components (`"Path contains only traversal components"`), an
existing ancestor that resolves outside the destination, for example through a symlink
(`"Path traversal attempt detected"`, also raised when the re-check after creating parent
directories fails), and an entry whose output path already exists as a symlink
(`"Destination path is a symlink"`). With `reject_unsafe_paths` set, a traversal, absolute,
or `.` name is refused earlier as `OperationBlocked` (see above), not as `InvalidPath`.

On creation and modification, `validate_archive_internal_path` rejects an archive-internal
name that is empty, contains NUL, is absolute, or has an empty, `.`, or `..` segment, and,
under the default `ArchivePathPolicy::Portable`, a name only one host can represent. Its
reason begins `archive-internal path`. `security::validate_archive_internal_path_as` runs
the same check against an explicit policy.

Creation also raises it for a source filesystem path, mostly from `src/creation.rs`: for
example a source that is not a regular file, a directory root that is a symlink or not a
directory, a path with no file name, or a source name that is not valid UTF-8. The
libarchive backend also refuses a filesystem path that contains a NUL byte, with the reason
`"Contains null byte"`.

It is also raised by `ArchiveEntry::try_file`, `try_dir_at`, `try_symlink_at`, and
`try_hardlink_at` for an empty path (`ArchiveEntry path must not be empty`), and by
`ArchiveEntryBuilder::build` for an entry that contradicts its own `EntryType`, such as a
directory carrying a size or a symlink without a target.

### `Cancelled`

```text
Operation '{operation}' was cancelled by caller
```

`operation` is a `&'static str`, so it can be compared against a literal directly. Raised
when a caller-supplied callback signals cancellation: a `ProgressCallback::on_progress`
returning `ControlFlow::Break(())`, or an `SfxStagingProgress` cancel callback returning
`false`.

The labels emitted are the ones listed in the rustdoc on `ArchiveError::Cancelled`:

- `"sfx_staging"` for SFX payload staging in `src/archive.rs`.
- `"create"` for creation writes.
- `"extract_all"` for the backend extract-all loops. `extract_files`, `extract_by_ids` and
  `extract_some` cancel through those shared loops and therefore also report
  `"extract_all"`.
- `"extract_file"` for single-entry `extract_file`. The per-backend single-entry writers take
  no progress hook, so `extract_file` samples the callback itself, once at 0 before the
  backend writes and once at the entry's declared size after it
  (`notify_extract_file_progress` in `src/extraction.rs`). A `Break` on the first sample
  cancels before the entry's data is written (the destination directory has already been
  created); a `Break` on the second still returns `Cancelled`, although the file is already
  on disk.

The label names the cancellation surface that fired, not the public method the caller
invoked. See
[How to report progress and cancel an operation](../../../how-to/user/en/report-progress-and-cancel.md).

### `MissingVolume`

```text
Volume set of '{archive}' cannot be completed: missing volume `{volume}`. {reason}
```

when `volume` is `Some`, and

```text
Volume set of '{archive}' cannot be completed: {reason}
```

when it is `None`.

Raised when a multi-volume archive needs a volume it cannot have, by the two backends that
read volume sets. The RAR backend (`src/ffi/wrapper.rs`) raises it when UnRAR asks for the
next volume and it cannot be opened — during a listing walk, an integrity test, or an
extraction that installs an extract context (`extract_all`, capped memory and stream
extraction; the single-entry routes that install none report a volume removed after the
listing as `Io`) — and when a listing walk finds UnRAR unable to open the next volume without
asking, which happens when a directory stands at its name. The 7z backend (`src/ffi/sevenz_wrapper.rs`) raises it when a
numbered `.001` set runs out before the end its start header declares, when the start
header itself continues past the volumes present, and when the next volume number is claimed
by more than one file; and, for a start header that declares no usable end, when the name
report finds a gap.

`archive` is the file the handle was opened on. `volume` is the volume that was needed when
one path names it — the name UnRAR asked for, or the path the next 7z volume would have — and
`None` when UnRAR's request carried no readable name, when UnRAR failed without asking, and
when two files claim the next 7z volume number (`reason` names them). See
`v2::ReadArchive::consumed_volumes` for how this relates to the volumes a listing reports.

A part of a bound 7z chain that disappears after the listing is not this variant: that is the
set changing under an open handle, refused as `OperationBlocked` like a replaced part.

## Convenience constructors

All are associated functions on `ArchiveError`. Every string parameter takes
`impl Into<String>`.

| Constructor | Signature | Builds |
|---|---|---|
| `format` | `(format: Option<ArchiveFormat>, message: impl Into<String>)` | `Format` |
| `io` | `(operation: impl Into<String>, path: impl Into<PathBuf>, source: std::io::Error)` | `Io` |
| `corruption` | `(path: impl Into<String>, details: impl Into<String>)` | `Corruption` |
| `declared_length_mismatch` | `(path: impl Into<String>, declared: u64, actual: u64)` | `Corruption` |
| `integrity_scan_aborted` | `(path: impl Into<String>, entry: impl Into<String>, reason: impl Into<String>, failed_before_abort: Vec<String>)` | `IntegrityScanAborted` |
| `password` | `(message: impl Into<String>)` | `Password` |
| `invalid_path` | `(path: impl Into<String>, reason: impl Into<String>)` | `InvalidPath` |
| `unsupported` | `(operation: impl Into<String>, format: ArchiveFormat, details: Option<impl Into<String>>)` | `Unsupported` |
| `codec_unavailable` | `(codec: impl Into<String>, format: ArchiveFormat)` | `CodecUnavailable` |
| `write_mode_only` | `(operation: impl Into<String>)` | `WriteModeOnly` |
| `read_only_backend` | `(operation: impl Into<String>)` | `ReadOnlyBackend` |
| `not_implemented` | `(operation: impl Into<String>, reason: impl Into<String>)` | `NotImplemented` |
| `operation_blocked` | `(operation: impl Into<String>, reason: impl Into<String>)` | `OperationBlocked` |
| `missing_volume` | `(archive: impl Into<PathBuf>, volume: Option<PathBuf>, reason: impl Into<String>)` | `MissingVolume` |

There is no constructor for `Cancelled`; it is built as a struct literal.

Passing `None` to `unsupported` requires a concrete type for the elided `impl Into<String>`,
for example `None::<&str>`.

`codec_unavailable` fills `install_instructions` itself, from the codec name and the
`target_os` the crate was compiled for. The public associated function
`ArchiveError::codec_install_instructions(codec: &str) -> String` returns the same text
without building an error. The codec name is matched without regard to ASCII case, so the
lower-case `xz`, `bzip2`, and `lzma` that the libarchive writer passes reach their rows,
while `gzip`, `zstd`, and `lz4` have no row and take the fallback. The mapping is exhaustive
as follows.

| `codec` | `macos` | `linux` | `windows` |
|---|---|---|---|
| `LZMA`, `LZMA2` | `Install p7zip: brew install p7zip` | `Install p7zip: sudo apt-get install p7zip-full (Debian/Ubuntu) or sudo yum install p7zip (RHEL/CentOS)` | `Install 7-Zip from https://www.7-zip.org/` |
| `BZIP2` | `Install bzip2: brew install bzip2` | `Install bzip2: sudo apt-get install bzip2 (Debian/Ubuntu) or sudo yum install bzip2 (RHEL/CentOS)` | `Install bzip2 from http://gnuwin32.sourceforge.net/packages/bzip2.htm` |
| `XZ` | `Install xz: brew install xz` | `Install xz: sudo apt-get install xz-utils (Debian/Ubuntu) or sudo yum install xz (RHEL/CentOS)` | `Install XZ Utils from https://tukaani.org/xz/` |

`RAR` and `RAR5` produce one platform-independent text:
`RAR/RAR5 support requires UnRAR library (already linked via FFI). If extraction fails, ensure UnRAR SDK is properly compiled.`

Any other codec name falls through to
`Install {codec} codec for your platform. See libarchive documentation: https://libarchive.org/`,
with the codec name in the caller's original spelling. On a target that is not macOS,
Linux, or Windows the platform is `"unknown"`, so every codec name other than `RAR` and
`RAR5` reaches that fallback.

## `std::error::Error::source`

```rust
fn source(&self) -> Option<&(dyn std::error::Error + 'static)>
```

Returns `Some(source)` for `Io` and `None` for every other variant. `Io` also exposes its
`source` field directly, so the underlying `io::ErrorKind` is reachable without downcasting.
The variant's shape:

```rust
use unified_archive::ArchiveError;

match archive_result {
    Err(ArchiveError::Io { source, path, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
        eprintln!("missing: {}", path.display());
    }
    Err(other) => eprintln!("{other}"),
    Ok(_) => {}
}
```

## `Operation`

```rust
pub enum Operation { /* … */ }
```

`#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]` and `#[non_exhaustive]`. It carries
the stable labels that most call sites put in the `operation` field of `Unsupported`,
`OperationBlocked`, `WriteModeOnly`, `ReadOnlyBackend`, `NotImplemented`, `Cancelled`, and
some `Io` sites. Not every site uses one: some pass their own string, such as
`"sfx_staging"` or `"has_recovery_record"`.

It implements `Display` (writing the label) and `From<Operation> for String`, so it can be
passed straight to any constructor above. The raw `as_str` accessor is crate-private:
outside the crate, use `Display` or `to_string()`.

The variants and their labels (the authoritative list is `Operation::as_str` in
`src/error.rs`), grouped by the operation family they name. The Names column follows the
`Operation` rustdoc and names the deprecated `Archive` methods; the `v2` handles' methods of
the same names use the same labels:

**Extraction**

| Variant | Label | Names |
|---|---|---|
| `Extract` | `extract` | shared per-entry safety checks, before a specific extract path is identified |
| `ExtractAll` | `extract_all` | `Archive::extract_all` |
| `ExtractFile` | `extract_file` | `Archive::extract_file` |
| `ExtractToMemory` | `extract_to_memory` | `Archive::extract_to_memory`, `extract_to_memory_with_options` |
| `ExtractToStream` | `extract_to_stream` | `Archive::extract_to_stream`, `extract_to_stream_with_options` |
| `ExtractFiles` | `extract_files` | `Archive::extract_files` |
| `ExtractByIds` | `extract_by_ids` | `Archive::extract_by_ids` |
| `ExtractSome` | `extract_some` | `Archive::extract_some`, `extract_filtered` |

**Inspection**

| Variant | Label | Names |
|---|---|---|
| `ListFiles` | `list_files` | `Archive::list_files` |
| `ListFilesForLimits` | `list_files_for_limits` | `Archive::list_files_for_limits` |
| `ValidateIntegrity` | `validate_integrity` | `Archive::validate_integrity` |

**Modification**

| Variant | Label | Names |
|---|---|---|
| `Modify` | `modify` | `Archive::modify`, `modify_with_options` |
| `AddEntry` | `add_entry` | `Archive::add_entry` |
| `RemoveEntry` | `remove_entry` | `Archive::remove_entry`, `remove_entry_by_id`, `replace_entry` |
| `CommitChanges` | `commit_changes` | `Archive::commit_changes` |
| `PendingOperations` | `pending_operations` | `Archive::pending_operations` |
| `ClearOperations` | `clear_operations` | `Archive::clear_operations` |
| `AddDirectoryEntry` | `add_directory_entry` | `Archive::add_directory_entry` |

**Creation**

| Variant | Label | Names |
|---|---|---|
| `AddFileFromData` | `add_file_from_data` | `Archive::add_file_from_data` |
| `AddFileFromPathAs` | `add_file_from_path_as` | `Archive::add_file_from_path_as` |
| `AddDirectory` | `add_directory` | `Archive::add_directory` |
| `AddDirectoryRecursive` | `add_directory_recursive` | `Archive::add_directory_recursive` |
| `Create` | `create` | `Archive::create` |

**Lifecycle**

| Variant | Label | Names |
|---|---|---|
| `Finish` | `finish` | `Archive::finish`, `Archive::close` |

Because the enum is `#[non_exhaustive]`, matching on it downstream needs a wildcard arm.

## `error::ops` constants

The `ops` module is declared `pub(crate) mod ops`, so these constants are **not** reachable
from outside the crate. They exist as `const` views over `Operation::as_str` for the
migration window; the public form of the same information is the `Operation` enum above.
The set is exactly one constant per `Operation` variant, with the same label:

- Extraction: `EXTRACT`, `EXTRACT_ALL`, `EXTRACT_FILE`, `EXTRACT_TO_MEMORY`,
  `EXTRACT_TO_STREAM`, `EXTRACT_FILES`, `EXTRACT_BY_IDS`, `EXTRACT_SOME`
- Inspection: `LIST_FILES`, `LIST_FILES_FOR_LIMITS`, `VALIDATE_INTEGRITY`
- Modification: `MODIFY`, `ADD_ENTRY`, `REMOVE_ENTRY`, `COMMIT_CHANGES`,
  `PENDING_OPERATIONS`, `CLEAR_OPERATIONS`, `ADD_DIRECTORY_ENTRY`
- Creation: `ADD_FILE_FROM_DATA`, `ADD_FILE_FROM_PATH_AS`, `ADD_DIRECTORY`,
  `ADD_DIRECTORY_RECURSIVE`, `CREATE`
- Lifecycle: `FINISH`

The labels are what appear inside `Display` text and inside the `operation` field. Because
the `ops` module is `pub(crate)`, the string produced by `Operation` is the only form of
those labels reachable from outside the crate.

## `ArchiveWarning`

```rust
pub enum ArchiveWarning { /* … */ }
```

`#[derive(Debug, Clone, PartialEq, Eq)]` and `#[non_exhaustive]`. It implements `Display`.
Warnings are non-fatal: the operation continues and completes.

### `SkippedSymlink`

Fields: `path: String`, `target: Option<String>`.

```text
Skipped symbolic link '{path}' -> '{target}' (FR-022: cross-platform symlink support not reliable)
```

when `target` is `Some`, and

```text
Skipped symbolic link '{path}' (FR-022: cross-platform symlink support not reliable)
```

when it is `None`.

Emitted by the libarchive, ZIP, 7z, and UnRAR extraction paths when a symlink entry is
reached, and by `check_symlinks` (on `v2::ReadArchive`) when it inspects a listing.

### `SkippedHardLink`

Field: `path: String`.

```text
Skipped hard link '{path}' (FR-022: limited cross-platform support)
```

Emitted by the libarchive and UnRAR extraction paths, and by `check_symlinks`.

### `OutputPathCaseCollision`

Fields: `first: String` (the entry that first claimed the output path), `second: String`
(the later entry that collides).

```text
Entries '{first}' and '{second}' differ only by case and merge on case-insensitive destination filesystems (R0079-0036)
```

Emitted by the extraction preflight in `src/extraction.rs`, which folds each resolved
output path with Unicode lowercasing and compares. The comparison does not detect
Unicode normalization-form collisions (NFC versus NFD). It is a warning rather than an
error because the destination filesystem's case sensitivity cannot be determined portably.

### `SkippedUnsupportedEntry`

Fields: `path: String`, `kind: UnsupportedEntryKind`, `reason: EntrySkipReason`.

```text
Skipped {kind} entry '{path}': only regular files and directories are materialized (DCR-010)
```

when `reason` is `EntrySkipReason::UnsupportedKindOnExtract`, and

```text
Dropped {kind} entry '{path}' while rewriting the archive: the writer cannot re-emit this entry kind
```

when it is `EntrySkipReason::DroppedDuringModify`. `{kind}` is the `Display` text of the
`UnsupportedEntryKind`.

Emitted by the libarchive, ZIP, and 7z bulk extraction loops for selected FIFO, socket,
and device entries, and for an unsupported kind they cannot classify further (as `Other`).
Links keep their own warnings above. Selection calls report a special entry only when it
was selected. Missing Unix mode bits do not by themselves classify a 7z entry as special
or produce this warning; its directory and reparse-point flags still apply.
Also emitted by the modify rewrite, which can re-emit only regular files and directories,
for each link or other non-regular entry it drops from the rewritten archive. Those rewrite
warnings reach the caller only through `Archive::commit_changes_with_warnings`, which is not
deprecated because the v2 handle has no warning-returning commit. Reaching it requires an
`Archive` opened with the deprecated `Archive::modify` or `Archive::modify_with_options`.
`commit_changes`, on `Archive` and on `v2::ModifyArchive`, discards them.

`ArchiveWarning::skipped_unsupported_entry(path, kind)` and
`ArchiveWarning::dropped_unsupported_entry(path, kind)` build the two shapes. Both take
`path: impl Into<String>` and `kind: UnsupportedEntryKind`.

### `BackendAdvisory`

Fields: `backend: &'static str`, `operation: String`, `message: String`.

```text
{backend} reported a recoverable condition during {operation}: {message}
```

Emitted only by the libarchive backend (`backend` is `"libarchive"`) when libarchive returns
`ARCHIVE_WARN`, which means it recovered from a condition and carried on. `message` is
libarchive's own text, verbatim and unparsed: show it, do not match on it. `operation` is
spelled the way `ArchiveError` spells its `operation` fields, for example `"extract_all"`.
Calls with no warning list of their own record their advisories on the handle: opening or
listing the archive, `extract_file`, `extract_to_memory`, `extract_to_stream`,
`validate_integrity`, and the content digest calls. A
successful bulk extraction (`extract_all` and the selection-based calls that share its
extract loop) returns the advisories raised by its own loop and also drains every advisory
already waiting on the handle into its warning list. When the extraction options carry a
password, the extraction runs on a reopened handle, so the caller's handle keeps its own
advisories. Advisories left on the handle are otherwise collected by
`take_backend_warnings` (on `v2::ReadArchive`), which empties the buffer. The ZIP, 7z, and
UnRAR backends never produce this variant.

### `UnsupportedEntryKind` and `EntrySkipReason`

Both live in `unified_archive::error` and are not re-exported at the crate root. Both are
`#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]` and `#[non_exhaustive]`, and both
implement `Display`.

| `UnsupportedEntryKind` variant | `Display` |
|---|---|
| `Symlink` | `symbolic link` |
| `HardLink` | `hard link` |
| `Fifo` | `FIFO` |
| `Socket` | `socket` |
| `CharacterDevice` | `character device` |
| `BlockDevice` | `block device` |
| `Other` | `unsupported-kind` |

`Symlink` and `HardLink` come only from the modify rewrite; extraction reports links through
`SkippedSymlink` and `SkippedHardLink`. The associated function
`UnsupportedEntryKind::from_unix_mode(mode: u32) -> Option<Self>` classifies a raw Unix mode
word, returning `None` for a regular file, a directory, or a mode with no file-type bits
set.

| `EntrySkipReason` variant | `Display` |
|---|---|
| `UnsupportedKindOnExtract` | `skipped during extraction` |
| `DroppedDuringModify` | `dropped during modify` |

## `ResultWithWarnings<T>`

```rust
pub struct ResultWithWarnings<T> {
    pub(crate) value: T,
    pub(crate) warnings: Vec<ArchiveWarning>,
}
```

`#[derive(Debug)]` and `#[non_exhaustive]` — no `Clone`, no `PartialEq`. Both fields are
`pub(crate)`, so code outside the crate cannot name them or build the struct with a
literal: it reads the result through the accessors below, and `ok` and `with_warnings` are
the constructors.

| Method | Signature | Behaviour |
|---|---|---|
| `ok` | `fn ok(value: T) -> Self` | wraps `value` with an empty warning list |
| `with_warnings` | `fn with_warnings(value: T, warnings: Vec<ArchiveWarning>) -> Self` | wraps `value` with the given warnings |
| `add_warning` | `fn add_warning(&mut self, warning: ArchiveWarning)` | pushes one warning onto the list |
| `value` | `fn value(&self) -> &T` | borrows the result |
| `warnings` | `fn warnings(&self) -> &[ArchiveWarning]` | borrows the warning list |
| `has_warnings` | `fn has_warnings(&self) -> bool` | `true` when at least one warning was emitted |
| `into_value` | `fn into_value(self) -> T` | returns the result and drops the warnings |
| `into_parts` | `fn into_parts(self) -> (T, Vec<ArchiveWarning>)` | returns the result and the warnings |

Returned as `Result<ResultWithWarnings<()>>` by the bulk extraction calls `extract_all`,
`extract_some`, `extract_filtered`, `extract_files`, and `extract_by_ids` (on
`v2::ReadArchive`, and on their deprecated `Archive` forwarders), and by
`Archive::commit_changes_with_warnings`. The other extraction entry points return
`Result<()>`, `Result<Vec<u8>>`, or `Result<StreamingExtractor>` and carry no warning list;
on a libarchive-backed archive, `take_backend_warnings` returns the `BackendAdvisory`
warnings they left on the handle, unless a later bulk extraction has already returned them
in its own list — see
[How to pick the right extraction call](../../../how-to/user/en/choose-an-extraction-api.md).

The libarchive, ZIP, and 7z backends report selected FIFO, socket, and device entries
(listed as `EntryType::Other`) as `SkippedUnsupportedEntry`. Unselected entries do not
produce skip warnings. A non-empty list does not by itself mean data was lost:
`SkippedSymlink`, `SkippedHardLink`, and
`SkippedUnsupportedEntry` name entries that were not materialised (or, from a modify
commit, were dropped from the rewritten archive); `OutputPathCaseCollision` names two
entries that merge on a case-insensitive destination; and `BackendAdvisory` reports a
condition the backend recovered from, with extraction continuing. With `archive` a `v2::ReadArchive`:

```rust
let result = archive.extract_all(options)?;
for warning in result.warnings() {
    eprintln!("warning: {warning}");
}
```
