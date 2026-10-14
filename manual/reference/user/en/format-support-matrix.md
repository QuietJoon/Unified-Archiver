---
type: Reference
title: Format support matrix
description: Complete per-format capability table, extension and backend mapping, and detection rules as ArchiveFormat defines them.
tags: [formats, archive, api]
audience: user
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-05T14:29:24Z
sources:
  - { id: format, resource: src/format.rs }
  - { id: archive, resource: src/archive.rs }
  - { id: creation, resource: src/creation.rs }
  - { id: extraction, resource: src/extraction.rs }
  - { id: inspection, resource: src/inspection.rs }
  - { id: libarchive-writer, resource: src/ffi/libarchive_wrapper/writer.rs }
synced_hash: 372a70862fd93542b39115451c44d057f18a17c1193b07aab11231a9b087510c
---

# Format support matrix

This page describes `ArchiveFormat` as defined in `src/format.rs`, the capability values it
reports, the extension and backend mapping for each variant, and the detection rules that turn a
file into a variant. Values are read from the code, not from `README.md` or the crate-level
documentation in `src/lib.rs`.

## Vocabulary

### `Support`

`unified_archive::Support` is the per-capability grade. It is `#[non_exhaustive]` and derives
`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`. Four variants exist today:

| Variant | Meaning as documented in `src/format.rs` |
|---|---|
| `Support::Full` | Fully supported and tested. |
| `Support::Partial` | Partially supported (for example, read works but write does not). |
| `Support::None` | Not supported. |
| `Support::BehindFeature { feature }` | Supported by the crate, but compiled out of *this* build; `feature` names the Cargo feature that enables it. Added with the AD-0058 Stage 1 split. |

`Support::is_available()` is `true` for `Full` and `Partial`, `false` for `None` and
`BehindFeature`. Note that `ArchiveFormat::capabilities()` never returns `BehindFeature` —
it describes the *format* and is build-independent by design (R0001-0063). The build-aware
accessor is `ArchiveFormat::availability()`.

Because the enum is `#[non_exhaustive]`, a downstream `match` on it must carry a wildcard arm.

### `FormatCapabilities`

`unified_archive::FormatCapabilities` is the record returned by `ArchiveFormat::capabilities`.
It is `#[non_exhaustive]` and derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`. Every field is
a `Support`:

| Field | Describes |
|---|---|
| `encryption_read` | Reading or decrypting an encrypted archive of this format. |
| `encryption_write` | Producing an encrypted archive of this format. |
| `multipart_read` | Reading a multipart (split, multi-volume) archive of this format. |
| `multipart_write` | Creating a multipart archive of this format. |
| `modification` | Adding, removing, or replacing entries in an existing archive. |
| `compression_read` | Decompression support. |
| `compression_write` | Compression support on the create side. |

`FormatCapabilities::compression()` collapses the read/write split into a single `Support`:
`Full` if either side is `Full`, otherwise `Partial` if either side is `Partial`, otherwise
`None`.

### Boolean predicates on `ArchiveFormat`

Each predicate is defined in terms of the capability record. All of them return `bool`.

| Method | Definition |
|---|---|
| `supports_compression()` | `capabilities().compression() != Support::None` |
| `supports_compression_read()` | `capabilities().compression_read != Support::None` |
| `supports_compression_write()` | `capabilities().compression_write != Support::None` |
| `supports_encryption_read()` | `capabilities().encryption_read != Support::None` |
| `supports_encryption_write()` | `capabilities().encryption_write != Support::None` |
| `supports_encryption()` | `supports_encryption_read() \|\| supports_encryption_write()` |
| `supports_multipart_read()` | `capabilities().multipart_read != Support::None` |
| `supports_multipart_write()` | `capabilities().multipart_write != Support::None` |
| `supports_multipart()` | `supports_multipart_read() \|\| supports_multipart_write()` |
| `can_modify()` | `capabilities().modification != Support::None` |
| `can_create()` | A fixed variant list; see the table below. |

The boolean forms collapse `Full` and `Partial` into the same `true`. `can_create` is not derived
from `FormatCapabilities`: it is an explicit `matches!` list, and
`CompressionOptions::validate_for_format`, which every creation call runs first, refuses any
variant outside it with `ArchiveError::OperationBlocked`.

## Capability matrix

One row per `ArchiveFormat` variant, in the order the enum declares them. The enum is
`#[non_exhaustive]`, so this list is complete as of crate version 0.4.0 but is not closed.

*Open / inspect* and *Extract* record whether opening (`v2::ReadArchive::open`, or the deprecated
`Archive::open`) routes the variant to a backend and whether that backend serves extraction. The
name in parentheses is the Cargo feature that compiles that backend in. All of them are in
`default`; in a build without one, opening the variant returns `ArchiveError::Unsupported` with a
reason naming the feature, and `ArchiveFormat::availability()` reports
`Support::BehindFeature { feature }` for it. `unified_archive::v2` exists only with the `v2-api`
feature, which pulls in `modify` and through it `libarchive`, so a build without `libarchive` has
no `v2` module and opens through the deprecated `Archive::open`. *Create* is
`ArchiveFormat::can_create`, which does not depend on the build; the features creation needs are
listed under *Per-format notes*. The remaining columns are the `Support` values in
`ArchiveFormat::capabilities`.

| Variant | Open / inspect | Extract | Create | `modification` | `encryption_read` | `encryption_write` | `multipart_read` | `multipart_write` | `compression_read` | `compression_write` |
|---|---|---|---|---|---|---|---|---|---|---|
| `SevenZip` | yes (`sevenzip`) | yes (`sevenzip`) | yes | `Partial` | `Full` | `None` | `Full` | `None` | `Full` | `Full` |
| `Zip` | yes (`zip-read`) | yes (`zip-read`) | yes | `Partial` | `Full` | `None` | `Partial` | `None` | `Full` | `Full` |
| `Rar` | yes (`rar-support`) | yes (`rar-support`) | no | `None` | `Full` | `None` | `Full` | `None` | `Full` | `None` |
| `Rar5` | yes (`rar-support`) | yes (`rar-support`) | no | `None` | `Full` | `None` | `Full` | `None` | `Full` | `None` |
| `Tar` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `None` | `None` |
| `TarGzip` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `TarBzip2` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `TarXz` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `TarZst` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `TarLz4` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `TarLzma` | yes (`libarchive`) | yes (`libarchive`) | yes | `None` | `None` | `None` | `None` | `None` | `Full` | `Full` |
| `Gzip` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Bzip2` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Xz` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Zst` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Lz4` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Lzma` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `Full` | `None` |
| `Iso` | yes (`libarchive`) | yes (`libarchive`) | no | `None` | `None` | `None` | `None` | `None` | `None` | `None` |

`Tar` and `Iso` report `compression_read: None` and `compression_write: None` because neither
container applies a compression filter; both are still fully readable.

`encryption_write` is `None` for every variant. Creation (`v2::WriteArchive::create`, or the
deprecated `Archive::create`) rejects any `CompressionOptions` that carries a password, for every
format, with `ArchiveError::OperationBlocked`. The only public way to attach one is the
`CompressionOptions::password` setter, which is deprecated for that reason.

`multipart_write` is `None` for every variant, and split-volume creation cannot be requested at
all. `CompressionOptions` keeps its split size in a crate-private field with a public read
accessor, `CompressionOptions::split_size()`, and no setter, so options built outside the crate
always carry `None`. Inside the crate, creation rejects `Some(_)` for every format with
`ArchiveError::OperationBlocked`.

## Extensions, canonical suffix, and backend

`ArchiveFormat::extensions()` returns the recognised extension strings **without** a leading dot.
`ArchiveFormat::suffix()` returns the canonical staging suffix **with** a leading dot; it is
crate-internal (`pub(crate)`) and is used when a self-extracting archive's payload is staged to a
temporary file, so the staged file still routes through the same filter chain.

| Variant | `extensions()` | `suffix()` | Read backend | Create backend |
|---|---|---|---|---|
| `SevenZip` | `7z` | `.7z` | `sevenz-rust2` | libarchive (`7zip` writer) |
| `Zip` | `zip` | `.zip` | `zip` crate | `zip` crate |
| `Rar` | `rar` | `.rar` | UnRAR | none via the facade |
| `Rar5` | `rar` | `.rar` | UnRAR | none via the facade |
| `Tar` | `tar` | `.tar` | libarchive | libarchive (`pax_restricted`) |
| `TarGzip` | `tar.gz`, `tgz` | `.tar.gz` | libarchive | libarchive (`pax_restricted` + gzip filter) |
| `TarBzip2` | `tar.bz2`, `tbz2`, `tb2` | `.tar.bz2` | libarchive | libarchive (`pax_restricted` + bzip2 filter) |
| `TarXz` | `tar.xz`, `txz` | `.tar.xz` | libarchive | libarchive (`pax_restricted` + xz filter) |
| `TarZst` | `tar.zst`, `tzst` | `.tar.zst` | libarchive | libarchive (`pax_restricted` + zstd filter) |
| `TarLz4` | `tar.lz4` | `.tar.lz4` | libarchive | libarchive (`pax_restricted` + lz4 filter) |
| `TarLzma` | `tar.lzma`, `tlz` | `.tar.lzma` | libarchive | libarchive (`pax_restricted` + lzma filter) |
| `Gzip` | `gz` | `.gz` | libarchive | none |
| `Bzip2` | `bz2` | `.bz2` | libarchive | none |
| `Xz` | `xz` | `.xz` | libarchive | none |
| `Zst` | `zst` | `.zst` | libarchive | none |
| `Lz4` | `lz4` | `.lz4` | libarchive | none |
| `Lzma` | `lzma` | `.lzma` | libarchive | none |
| `Iso` | `iso` | `.iso` | libarchive | none |

Read-side routing lives in the crate-private `ArchiveState::open_as_format` in `src/archive.rs`,
which `v2::ReadArchive::open` and the deprecated `Archive::open` reach after detection:
`Rar`/`Rar5` go to UnRAR, `Zip` to the `zip` crate, `SevenZip` to `sevenz-rust2`, and every
remaining variant to libarchive. `ArchiveState::open_encrypted` repeats that mapping for
`Rar`/`Rar5`, `Zip`, and `SevenZip` and refuses every other variant with
`ArchiveError::Unsupported`. Create-side routing lives in `ArchiveState::create_with_privacy` in
`src/creation.rs`, which `v2::WriteArchive::create` and the deprecated `Archive::create` both
reach: `Zip` goes to the `zip`-crate writer, and every other creatable format to the libarchive
writer — including `SevenZip`, whose read and write backends therefore differ.

Modification opens its read side through libarchive for both `Zip` and `SevenZip`, after an
encryption probe that opens the archive through the read routing above; `Rar`/`Rar5` are rejected
before either.

The background to this split is in
[One API over many backends](../../../explanation/user/en/one-api-many-backends.md).

## Per-format notes

Only caveats that the code enforces are listed here.

**Every backend is behind a Cargo feature.** All of them are on by default. In a build without a
backend's feature, an operation that needs that backend returns `ArchiveError::Unsupported` with a
reason naming the feature:

- Opening, inspecting, and extracting: `zip-read` for `Zip`, `sevenzip` for `SevenZip`,
  `rar-support` for `Rar`/`Rar5`, and `libarchive` for every other variant.
  `v2::ReadArchive::open_encrypted` applies the same gates to the formats it accepts. Decrypting
  a WinZip-AES-encrypted `Zip` entry also needs `zip-crypto`; without it, extracting such an
  entry returns `ArchiveError::Unsupported` naming that feature.
- Creating: `zip-write` for `Zip`, and `libarchive` for every other creatable format, `SevenZip`
  included. The creation methods themselves exist only with the `create` feature.
- Modifying: the modification methods themselves exist only with the `modify` feature, which also
  turns on `libarchive`. Modification's encryption probe opens the archive through the read
  routing, and the replacement is written through the create routing, so it also needs that
  format's open and create features: `zip-read` and `zip-write` for `Zip`, and `sevenzip` for
  `SevenZip`, whose create feature is `libarchive`.

The capability table is unconditional: `ArchiveFormat::capabilities()` reports the same values
whether or not a backend is compiled in. `ArchiveFormat::availability()` is the build-aware
answer for opening.

**`Rar` / `Rar5` cannot be created through the facade.** `can_create` is `false` and
`compression_write` is `None`. A separate creator, `unified_archive::external::RarCreator`, is
compiled only under `all(target_os = "windows", feature = "external-rar-create")`. It shells out
to a licensed WinRAR `rar.exe` and is not reachable through `Archive`.

**`Rar` and `Rar5` share the `rar` extension.** Extension-derived guessing therefore cannot tell
them apart, and `format_from_extension` returns `None` for `.rar` rather than choosing. Only
magic-byte detection distinguishes the two.

**`Zip` `multipart_read` is `Partial`.** `v2::ReadArchive::detect_multipart` and
`v2::ReadArchive::multipart_layout` (and their deprecated `Archive` forwarders) enumerate sibling
volumes (`.zip` plus `.zNN`) for formats whose `supports_multipart()` is true, so a split ZIP set
is *reported*. Extraction across those volumes is not implemented end to end. `Rar`/`Rar5` are
`Full`: their volume sets read through.

**`SevenZip` `multipart_read` is `Full`.** A split 7z set is a plain byte split (`.7z.001`,
`.7z.002`, …). Opened at its `.001` volume, the 7z backend reads the ordered volumes as one
source. Opening does not check the set; the first operation that reads the archive, such as
listing or extraction, does. A set with a gap or a duplicate in its numbering (for example
`.001`, `.002`, `.004`) is refused there with `ArchiveError::OperationBlocked`, whose message
names the defect, instead of being read as a corrupt archive. Completeness is judged from the file
names alone, so a set missing its last volumes looks like a shorter complete set: it is read, and
fails as a truncated archive would.

**`Zip` and `SevenZip` `modification` is `Partial`, not `Full`.** Modification is a
copy-on-write rewrite: entries are copied into a fresh archive, so symlinks, hard links, and
special entries are dropped and metadata and layout are normalised. For `SevenZip` the rewrite
also drops solid/block layout, encryption, and several 7z-specific metadata fields. See
[Why modification rewrites the archive](../../../explanation/developer/en/modification-is-a-rewrite.md).

**`TarZst`, `TarLz4`, and `TarLzma` creation depends on the linked libarchive.** The writer calls
`archive_write_add_filter_zstd`, `archive_write_add_filter_lz4`, or
`archive_write_add_filter_lzma`. A libarchive built without the matching codec library registers
the filter as an external-program fallback and returns a warning status, which the writer
converts into `ArchiveError::CodecUnavailable` at writer construction rather than shelling out to
an external compressor. The error's `codec` field names the codec (`zstd`, `lz4`, or `lzma`), and
`install_instructions` carries the hint from `ArchiveError::codec_install_instructions`
(platform-specific for `lzma`; a generic pointer to the libarchive documentation for `zstd` and
`lz4`), followed by libarchive's own message when it gave one. A failed gzip, bzip2, or xz filter
registration for the other `Tar*` formats is reported the same way. Reading those formats needs
only the corresponding read filter.

**`TarZst` treats `CompressionLevel::Store` as level 1.** zstd has no "no compression" level, so
the libarchive writer sends `1` instead of `0` for that format. The other compressed formats it
creates (the remaining `Tar*` formats and `SevenZip`) receive the level mapping unchanged, and
plain `Tar` takes no level.

**Standalone compressed streams are read-only.** `Gzip`, `Bzip2`, `Xz`, `Zst`, `Lz4`, and `Lzma`
report `compression_read: Full` and `compression_write: None`, and `can_create` is `false`.
Creating single-file compressed streams is out of scope; those codecs are producible only through
the `Tar*` compound formats.

**`Iso` is read-only.** `can_create` is `false`, and the reason is not recorded. The linked
libarchive declares and exports an ISO 9660 writer, `archive_write_set_format_iso9660`, but the
crate never binds it, and no decision record says whether ISO writing is out of scope or merely
unbuilt. See `docs/CAPABILITY_MATRIX.md`, *Reasons not established*.

**`verify_crc32` is refused for libarchive-backed formats.** Extracting with options built by
`ExtractionOptions::with_verify_crc32(true)` from a handle whose backend is libarchive — the
`Tar*` family, the standalone compressed streams, and `Iso` — returns `ArchiveError::Unsupported`,
because libarchive does not surface a per-entry CRC32. Per-backend detail is in
[Options and defaults](../../../reference/user/en/options-and-defaults.md).

## Detection

### `ArchiveFormat::detect(path)`

Content first, extension second.

1. The file is opened and one buffer is read. The buffer is 512 bytes, widened to 33 KiB when the
   path's lowercased extension is `iso`, `bin`, `img`, or `cd` — the ISO Primary Volume
   Descriptor sits at byte offset 32769, past the 512-byte window.
2. If fewer than 4 bytes were read, no content signal exists at all. `format_from_extension` is
   consulted and its answer is returned if it has one, without the `is_extension_fallback` gate
   described below. Otherwise the call fails with a format error reading
   `File too small to detect format`.
3. `detect_from_bytes` runs on the bytes that were read. On success the result is passed through
   compound-tar promotion (below) and returned.
4. If `detect_from_bytes` found nothing, `format_from_extension` is consulted, and its answer is
   accepted **only** when `is_extension_fallback()` is true for it.
5. Otherwise the call fails with a format error reading `Unknown archive format`.

Because content wins, a RAR file renamed `.zip` opens as RAR, and a corrupt `foo.zip` still fails
detection rather than being trusted on its extension.

Opening (`v2::ReadArchive::open`, or the deprecated `Archive::open`) adds one further step of its
own in builds with the `sfx` Cargo feature, which is on by default: when `detect` fails and the
path's extension is `exe`, `com`, `scr`, `app`, `run`, `sh`, or `bash`, it routes to the
self-extracting-archive path.
See [How SFX detection decides](../../../explanation/developer/en/sfx-detection-pipeline.md).

### `ArchiveFormat::detect_from_bytes(magic)`

Takes raw bytes and uses no extension information. Fewer than 4 bytes returns a format error
reading `Buffer too small to detect format`. Probes run in this order, and the first match wins:

| Order | Variant | Gate |
|---|---|---|
| 1 | `Rar5` | Prefix `Rar!\x1A\x07\x01\x00`. |
| 2 | `Rar` | Prefix `Rar!\x1A\x07\x00`. |
| 3 | `Zip` | Prefix `PK\x03\x04`, or an end-of-central-directory record that only an empty, single-disk archive could have at offset 0: prefix `PK\x05\x06`, at least 22 bytes present (the full fixed record), both disk numbers 0, both entry counts 0, and the central-directory size and offset 0. The trailing comment length is not checked. The data-descriptor signature `PK\x07\x08` is excluded. |
| 4 | `SevenZip` | Prefix `7z\xBC\xAF\x27\x1C`. |
| 5 | `Gzip` | At least 10 bytes, bytes 0 and 1 are `0x1F 0x8B`, byte 2 is `0x08` (deflate), and the reserved flag bits (`0xE0`) of byte 3 are clear. |
| 6 | `Bzip2` | Prefix `BZh` followed by a block-size digit `1`–`9`. |
| 7 | `Xz` | Prefix `FD 37 7A 58 5A 00`. |
| 8 | `Zst` | Frame magic `28 B5 2F FD`, at offset 0 or after leading skippable frames (magic `50 2A 4D 18` through `5F 2A 4D 18`), each skipped by its stored length. The number of skippable frames walked is capped by the private constant `MAX_LEADING_SKIPPABLE_FRAMES` in `src/format.rs`, and the frame magic must lie inside the supplied buffer; through `detect` that is normally the 512-byte window, so a long skippable payload hides the frame. |
| 9 | `Lz4` | Prefix `04 22 4D 18` (modern frame) or `02 21 4C 18` (legacy frame). |
| 10 | `Tar` | At least 512 bytes, `ustar` at offset 257, and the stored header checksum at offsets 148–155 matches the sum computed with that field taken as spaces. Both the unsigned and the historic signed byte-sum variants are accepted. |
| 11 | `Tar` | Pre-POSIX V7 fallback, tried only after the `ustar` probe fails: at least 512 bytes, `ustar` **absent**, the same header checksum valid, a non-empty name field, octal size and mtime fields, and a link flag of NUL, `0`, `1`, or `2`. |
| 12 | `Iso` | At least 32775 bytes, byte 32768 is `0x01`, bytes 32769–32773 are `CD001`, and byte 32774 is `0x01`. |

No match returns a format error reading `Unknown archive format from magic bytes`.

Two consequences follow from the buffer sizes. `Iso` is returned only when the caller supplies at
least 32775 bytes, which `detect`'s widened window and the self-extracting-archive scan buffer do
but the 512-byte default does not: an ISO named `mystery.dat` is not detected from file. And
`Lzma` has no probe at all — raw LZMA has no stable short magic marker — so it is never returned
by `detect_from_bytes`.

### `format_from_extension(path)`

A public, diagnostic-only helper. It returns `Some(format)` when the path's name maps cleanly to
one variant and `None` otherwise. Compound suffixes are checked before the single extension:

| Name ends with | Result |
|---|---|
| `.tar.gz`, `.tgz` | `TarGzip` |
| `.tar.bz2`, `.tbz2`, `.tb2` | `TarBzip2` |
| `.tar.xz`, `.txz` | `TarXz` |
| `.tar.zst`, `.tzst` | `TarZst` |
| `.tar.lz4` | `TarLz4` |
| `.tar.lzma`, `.tlz` | `TarLzma` |

Then, by lowercased extension: `zip` maps to `Zip`, `7z` to `SevenZip`, `tar` to `Tar`, `gz` to
`Gzip`, `bz2` to `Bzip2`, `xz` to `Xz`, `zst` to `Zst`, `lz4` to `Lz4`, `lzma` to `Lzma`, `iso` to
`Iso`. Everything else returns `None`, including two deliberate cases: `rar`, because the
extension cannot distinguish `Rar` from `Rar5`; and `bin`, `img`, `cd`, which widen `detect`'s
read window but do not claim ISO content.

`v2::ReadArchive::extension_format()` (and the deprecated `Archive::extension_format()`) is this
function applied to the open archive's path. Comparing it with `v2::ReadArchive::format()` is how
an extension/content mismatch is observed.

### `is_extension_fallback()`

The crate-internal predicate that gates step 4 of `detect`. It is true for exactly four variants,
those whose authoritative detection signal *is* the extension:

- `Tar` — no consistent magic across dialects.
- `Iso` — the Primary Volume Descriptor lies past the default read window.
- `Lzma` — no stable short magic marker.
- `TarLzma` — same reason.

Every other variant must pass magic-byte detection on its own. The wider map in
`format_from_extension` is therefore not the fallback set: it is a superset used for diagnostics.

### Compound-tar promotion

`detect_from_bytes` sees only the outer codec frame, so a `.tar.gz` reports as `Gzip`. After a
successful content detection, `detect` promotes the bare codec to its compound-tar variant when
the filename agrees:

| Detected | Filename ends with | Promoted to |
|---|---|---|
| `Gzip` | `.tar.gz`, `.tgz` | `TarGzip` |
| `Bzip2` | `.tar.bz2`, `.tbz2`, `.tb2` | `TarBzip2` |
| `Xz` | `.tar.xz`, `.txz` | `TarXz` |
| `Zst` | `.tar.zst`, `.tzst` | `TarZst` |
| `Lz4` | `.tar.lz4` | `TarLz4` |

Every other detected variant passes through unchanged, and a path with no filename passes through
unchanged. There is no `Lzma` row: `detect_from_bytes` never returns `Lzma`, so the helper has no
arm for it, and the `.tar.lzma` and `.tlz` names reach `TarLzma` through the extension-fallback
step instead. The same helper is reused by the modification path's format detection.

The distinction matters for behaviour, not just naming: a compound variant carries
`compression_read: Full` and is creatable, while the bare codec variant it was promoted from is
read-only.

## See also

- [Options and defaults](../../../reference/user/en/options-and-defaults.md) — every option field,
  its type, and its default.
- [Errors and warnings](../../../reference/user/en/errors-and-warnings.md) — the error variants
  named on this page.
- [Public API surface](../../../reference/user/en/public-api-surface.md) — where these types are
  exported from.
- [Cargo features and MSRV](../../../reference/developer/en/cargo-features.md) — `rar-support`,
  `external-rar-create`, `v2-api`.
