---
type: Guide
title: "Stream Checksums and Archive Integrity"
description: "Comprehensive guide to understanding checksums in compression and archive formats."
tags: [reference, ADR-0047]
timestamp: 2026-10-19T00:00:00Z
status: active
---

# Stream Checksums and Archive Integrity

Comprehensive guide to understanding checksums in compression and archive formats.

## Table of Contents

1. [Overview](#overview)
2. [Single-File Compression Formats](#single-file-compression-formats)
3. [Multi-File Archive Formats](#multi-file-archive-formats)
4. [Summary Table](#summary-table)
5. [Implementation](#implementation)
6. [Use Cases](#use-cases)

---

## Overview

There are two categories of checksums in compressed files:

### 1. Per-File CRC32 (Content CRC32)
- **What**: Checksum of each individual file's uncompressed content
- **Purpose**: Verify file integrity after extraction
- **Available in**: ZIP, 7z and RAR entries that carry a CRC32. AE-2 ZIP, 7z entries without the optional CRC, and hashless/BLAKE2-only RAR entries expose no stored CRC32. TAR does not store per-file CRC32.
- **unified-archive**: Accessible via `ArchiveEntry::crc32() -> Option<u32>`

### 2. Stream Check/Checksum (Container Checksum)
- **What**: Checksum or integrity check stored in the compression format's metadata
- **Purpose**: Verify compressed stream integrity
- **Available in**: Single-file compression (GZIP, BZIP2, XZ — XZ commonly uses CRC64 or SHA-256, not just CRC32)
- **unified-archive**: Accessible via `extract_stream_checksum()`

---

## Single-File Compression Formats

These formats compress a single data stream and store the CRC32 in their trailer/footer.

### GZIP (.gz)

**Format**: RFC 1952

**Structure**:
```
[10-byte header] [compressed data] [8-byte trailer]
```

**Trailer (8 bytes)**:
- Bytes 0-3: CRC32 of uncompressed data (little-endian)
- Bytes 4-7: Uncompressed size mod 2^32 (little-endian)

**unified-archive API**:
```rust
let checksum = extract_gzip_stream_crc("file.gz")?;
println!("CRC32: {:08X}", checksum.crc32_value().unwrap());
println!("Size: {} bytes", checksum.uncompressed_size().unwrap());
```

**Key Points**:
- CRC32 is always present
- Covers entire uncompressed payload
- Doesn't change if you modify header metadata (filename, timestamp, comments)
- **Multi-member files** (RFC 1952 members concatenated by `pigz`, `bgzip`, or `cat a.gz b.gz`): only the trailer at the end of the file is read, so the reported CRC32 and size describe the **last member only**, not the whole concatenated payload
- `uncompressed_size` is the trailer `ISIZE` = uncompressed size **mod 2^32** (RFC 1952): exact only for payloads below 4 GiB. A member of 4 GiB or larger reports its size modulo 2^32, not the true size

---

### BZIP2 (.bz2)

**Format**: BZIP2 file format

**Structure**:
```
[4-byte header] [compressed blocks] [end-of-stream marker + CRC32]
```

**End-of-Stream Marker**:
- Magic: `0x177245385090` (6 bytes, BCD of sqrt(pi))
- Stream CRC32: 32 bits (big-endian)

**CRC32 Calculation**:
Stream CRC is computed by combining all block CRCs:
```c
stream_crc = (stream_crc << 1) | (stream_crc >> 31);
stream_crc ^= block_crc;
```

**unified-archive API**:
```rust
let checksum = extract_bzip2_stream_crc("file.bz2")?;
println!("CRC32: {:08X}", checksum.crc32_value().unwrap());
```

**Key Points**:
- CRC32 is always present
- Combines CRCs from all blocks within one BZIP2 stream
- Uses different bit order than GZIP
- The EOS marker is bit-packed (blocks carry no byte-alignment padding), so it usually starts mid-byte; extraction scans the final 1 KiB at every bit offset and keeps the last complete EOS/CRC match
- **Concatenated streams** (for example, `cat a.bz2 b.bz2`): the result covers the **last stream only**, not all streams in the file. It combines that stream's block CRCs; it is not a checksum of the concatenated uncompressed content.

---

### XZ (.xz)

**Format**: XZ file format specification 1.2.1

**Structure**:
```
[12-byte stream header] [blocks] [index] [stream footer]
```

**Check Types** (in Stream Flags byte 7):
- `0x00`: None (no checksum)
- `0x01`: CRC32 (4 bytes)
- `0x04`: CRC64 (8 bytes) - **most common**
- `0x0A`: SHA-256 (32 bytes)

**unified-archive API**:
```rust
let checksum = extract_xz_stream_check("file.xz")?;
match checksum.check_type() {
    CheckType::Crc32 => println!("Uses CRC32"),
    CheckType::Crc64 => println!("Uses CRC64"),
    CheckType::Sha256 => println!("Uses SHA-256"),
    CheckType::None => println!("No checksum"),
    _ => println!("Unknown"),
}
```

**Key Points**:
- Check type is configurable
- Most files use CRC64 (default)
- Actual check value requires parsing entire stream
- Currently we only extract the check type
- **Multi-stream files** (independent XZ streams concatenated, e.g. `cat a.xz b.xz`): only the first Stream Header is read, so the reported check type describes the **first stream only**, not any later streams (which may use a different check type)

---

## Multi-File Archive Formats

These formats contain multiple files and have different checksum structures.

### ZIP (.zip)

**Format**: PKWARE APPNOTE.TXT

**Per-File CRC32**:
- Stored in Local File Header (offset 14-17)
- Stored in Central Directory Header (offset 16-19)
- Covers uncompressed file content
- Little-endian format

**Archive-Level Checksums**:
❌ **No overall archive CRC32**
- ZIP has no single checksum for the entire archive
- Each file has its own CRC32
- Central Directory has CRC32 for its comment field only

**unified-archive**:
```rust
// Per-file CRC32 (available)
let archive = Archive::open("file.zip")?;
for entry in archive.list_files()? {
    println!("{}: CRC32={:08X?}", entry.path(), entry.crc32());
}

// Archive-level CRC32 (not applicable)
// ZIP format doesn't have this concept
```

**Why No Archive CRC32?**
- ZIP is a random-access format
- Files can be added/removed without recompression
- Central Directory can be updated independently
- No single "stream" to checksum

---

### 7z (.7z)

**Format**: 7z Format Specification (7zFormat.txt)

**Per-File CRC32**:
- Stored in Files Header section
- Covers uncompressed file content
- Per-file CRC32 is optional; `entry.crc32()` returns `None` when it is absent

**Packed Stream CRC32**:
✅ **CRC32 for each packed (compressed) stream**
- Stored in PackInfo section
- Verifies compressed data integrity
- Multiple files can share one packed stream (solid compression)

**Header CRC32**:
✅ **CRC32 of archive headers**
- Next Header CRC in signature header
- Calculated from: Next Header Offset + Size + CRC fields
- Verifies archive structure integrity

**unified-archive**:
```rust
// Per-file CRC32 (available)
let archive = Archive::open("file.7z")?;
for entry in archive.list_files()? {
    println!("{}: CRC32={:08X?}", entry.path(), entry.crc32());
}

// Packed stream CRC32 (not yet exposed)
// Would need to parse 7z internal structures
```

**7z Checksum Levels**:
1. **File CRC32**: Each file's uncompressed data
2. **Packed Stream CRC32**: Each compressed stream
3. **Header CRC32**: Archive metadata integrity

---

### RAR / RAR5 (.rar)

**Format**: RAR 5.0 archive format (technote.htm)

**Per-File Checksums**:
- **RAR4**: CRC32 (32-bit) always
- **RAR5**: CRC32, BLAKE2sp-256, or no stored file hash

**File Header Structure**:
- CRC32 stored directly in file header
- BLAKE2 stored in extra area if used
- Covers uncompressed file content

**Recovery Record CRC**:
✅ **Optional recovery record with its own CRC**
- Stores CRC32 of recovery data
- Used for archive repair
- Independent of file CRCs

**Archive-Level Checksum**:
❌ **No overall archive CRC32**
- Like ZIP, RAR has no single archive checksum
- Each file/volume has independent checksums
- Recovery records are optional

**unified-archive**:
```rust
// Per-file CRC32 (available)
let archive = Archive::open("file.rar")?;
for entry in archive.list_files()? {
    // Only entries whose UnRAR header reports RAR_HASH_CRC32 expose a CRC32.
    if let Some(crc) = entry.crc32() {
        println!("{}: CRC32={:08X}", entry.path(), crc);
    }
}

// BLAKE2 hash (RAR5 only, not yet exposed)
// UnRAR already fills RARHeaderDataEx.hash_type and its 32-byte hash buffer.
// The public ArchiveEntry type does not expose that BLAKE2 digest.
```

**RAR5 vs RAR4 Checksums**:
- **RAR4**: Always CRC32
- **RAR5**: The UnRAR header distinguishes CRC32, BLAKE2sp-256 and no hash.
- The wrapper publishes `ArchiveEntry::crc32()` only for `RAR_HASH_CRC32`.
  BLAKE2-only and hashless entries therefore return `None`.
- The SDK already supplies BLAKE2 bytes through `RARHeaderDataEx.hash`;
  exposing them would require a public metadata API, not a new extra-area parser.

---

## Summary Table

| Format | Stream Check | Per-File CRC32 | Archive CRC32 | Notes |
|--------|--------------|----------------|---------------|-------|
| **GZIP** | ✅ CRC32 in trailer | N/A (single stream) | N/A | Last member only; ISIZE is modulo 2³² |
| **BZIP2** | ✅ CRC32 in EOS marker | N/A (single stream) | N/A | Last stream only; combines that stream's block CRCs |
| **XZ** | ⚠️ Check-type detection only | N/A (single file) | N/A | Detects CRC32/CRC64/SHA-256/None; actual check value not extracted |
| **ZIP** | ❌ No concept | ✅ Stored CRC32 when available | ❌ No | AE-2 entries return `None` |
| **7z** | ⚠️ Packed streams (not exposed) | ✅ Optional stored CRC32 | ⚠️ Header CRC (not exposed) | Missing per-file CRC returns `None` |
| **RAR4** | ❌ No | ✅ CRC32 always | ❌ No | Optional recovery CRC |
| **RAR5** | ❌ No | ✅ CRC32 when the header carries one | ❌ No | BLAKE2 is not exposed; BLAKE2-only/hashless entries return `None` |

**Legend**:
- ✅ Available and exposed by the API
- ⚠️ Present in format but not yet exposed by the API
- ❌ Not applicable / not available
- N/A: Not applicable (single-file format)

---

## Implementation

### Current unified-archive Support

#### Stream Checksum Retrieval (Single-File Compression)

```rust
use unified_archive::stream_crc::extract_stream_checksum;

// Auto-detect format
let checksum = extract_stream_checksum("file.gz")?;
if let Some(crc32) = checksum.crc32_value() {
    println!("Stream CRC32: {:08X}", crc32);
}

// Format-specific
let gz = extract_gzip_stream_crc("file.gz")?;
let bz = extract_bzip2_stream_crc("file.bz2")?;
let xz = extract_xz_stream_check("file.xz")?;
```

**Important**: These helpers are stream-checksum utilities that read stored metadata from compression format headers/trailers. They do NOT provide standalone archive-opening support for .gz/.bz2/.xz files, and they do NOT recompute checksums for verification. `extract_stream_checksum` detects the format from magic bytes only — the file extension is never consulted, and files whose magic matches no supported format are rejected regardless of extension.

**Supported Formats**:
- ✅ GZIP - Full CRC32 + size extraction (reads stored metadata from trailer); multi-member files report the last member's trailer only
- ✅ BZIP2 - Reads stored combined CRC32 from the final stream's EOS marker; concatenated streams report only the last stream
- ✅ XZ - Check type detection only (CRC32/CRC64/SHA-256/None); actual check value is not extracted

#### Stored Per-Entry Checksums (All Archives)

Per-entry CRC32 values are read directly from archive metadata — they are stored by the archiving tool at creation time, not recomputed by unified-archive.

```rust
use unified_archive::Archive;

let archive = Archive::open("file.zip")?; // or .7z, .rar, .tar.gz
for entry in archive.list_files()? {
    if let Some(crc32) = entry.crc32() {
        println!("{}: {:08X}", entry.path(), crc32);
    }
}
```

**Supported Formats**:
- ✅ RAR/RAR5 - From UnRAR SDK headers with hash type `RAR_HASH_CRC32`; BLAKE2-only/hashless entries return `None`
- ✅ ZIP - Stored metadata from the `zip` crate backend; AE-2 placeholders return `None`
- ✅ 7z - Stored optional CRC32 from the SevenZ native backend; an absent digest returns `None`
- ❌ TAR and the other libarchive-backed formats - the format stores no
  per-entry CRC32 and the libarchive reader sets `crc32 = None` on every
  entry; `calculate_manifest_digest` recomputes content CRCs for these
  instead (see [Derived Checksums](#derived-checksums))

**Caveat:** AES-encrypted ZIP entries written in AE-2 mode store `0` in the
central-directory CRC32 field by specification, so that field is a placeholder
rather than a content checksum. The question of how those entries should
surface a CRC32 in the listing has been decided and implemented: **they list
`crc32 = None`.** The gate is `crc32_check_exempt` in
`src/ffi/zip_wrapper/aes.rs`, and it is a **three-way** conjunction:

```text
zip_file.encrypted()
    && zip_file.crc32() == 0
    && aes_vendor_version(zip_file) == Some(AE2)
```

The third conjunct reads the vendor version out of the entry's `0x9901`
WinZip-AES extra field (`0x0001` = AE-1, which stores a real CRC32; `0x0002` =
AE-2, which stores none), and it is load-bearing rather than a belt-and-braces
extra. `encrypted() && crc32() == 0` alone is a *superset* of AE-2: it also
sweeps in any encrypted entry whose payload is genuinely **empty** — a legacy
ZipCrypto empty file, or an AE-1 empty file from a writer that does not follow
the `zip` crate's "under 20 bytes ⇒ AE-2" rule. Those carry a real stored
`CRC32(b"") == 0`, which AD 0012 says is a valid checksum and not an absent
one; exempting them would discard a checksum the archive actually carried and
would force a needless decrypt-and-stream during the digest walk. With the
vendor-version conjunct they keep `Some(0)`, as does any plaintext empty file.
`test_zip_wrapper_encrypted_empty_file_without_aes_field_keeps_crc32` in
`src/ffi/zip_wrapper/tests.rs` exists solely to pin that seam.

Extraction likewise skips the CRC comparison for exempt entries and relies on
the AES authentication tag instead. There is no placeholder in the listing to
compare against, so nothing built on `entry.crc32()` can silently treat AE-2
entries as matching.

One residual is stated rather than hidden: an AE-2 entry whose central record
omits the `0x9901` field is not recognised by the gate. Such an entry is
unreadable anyway — the `zip` crate rejects "AES encryption without AES extra
data field" while parsing the central directory — so it never reaches a CRC
comparison.

The cost of that correctness is a **password precondition on the digest
surface**. Because AE-2 entries expose no stored CRC32,
`calculate_content_multiset_digest_and_size` (and its
`calculate_manifest_digest` / `calculate_manifest_summary` shims) falls through
to streaming the entry's payload, which means decrypting it. Listing an
encrypted ZIP still needs no password — only reading entry data does — so a
digest call on a password-protected ZIP opened without a usable password
**fails** where it previously returned a digest computed over the placeholder.
Open such archives with `Archive::open_encrypted()`. The refusal arrives as
`ArchiveError::Password` — ticgit `9bdf2c` realigned the ZIP missing-credential
case with the RAR (`ERAR_MISSING_PASSWORD`) and 7z (`PasswordRequired`)
backends, so a missing password is variant-distinguishable on every backend and
can be matched on directly.

#### Derived Checksums

These shipped methods are available with the default `integrity` feature
on `v2::ReadArchive` and the legacy `Archive` facade. Archive CRC uses
stored per-entry checksums; manifest digest recomputes missing CRC32 values
from payloads. Neither derived value is stored in the archive.

**Archive CRC** (`calculate_archive_crc`):
```rust
let crc = archive.calculate_archive_crc()?;
println!("Archive CRC: {:08X}", crc);
```
Wrapping sum of available per-file CRC32 values. Matches 7-Zip's "Archive CRC" display. Different CRC32 multisets can have the same sum.

**Manifest Digest** (`calculate_manifest_digest`):
```rust
let digest = archive.calculate_manifest_digest()?;
println!("Manifest digest: {}", digest); // e.g. "a1b2c3d4"
```
Sorts the per-file CRC32 hex strings, joins them with `,`, and CRC32-hashes
the result. Stored CRC32 values are reused; missing ones are computed from
decoded payloads. The private `ArchiveState::resolve_crc32_single_pass`
uses a backend traversal where available, with
`ArchiveState::entry_crc32_for_digest` as the per-entry fallback. Payload
errors propagate. Sorting retains each CRC32 and its multiplicity before
the final hash; the resulting 32-bit digest can still collide.

**Comparison:**

| Property | Archive CRC | Manifest Digest |
|----------|-------------|-----------------|
| Algorithm | Wrapping sum | Sort + join + CRC32 hash |
| Output | `u32` | 8-char hex string |
| Collision limits | Different CRC32 multisets can share a sum | Final 32-bit hash can collide; not cryptographic |
| Use case | Quick comparison, 7-Zip compatibility | Archive comparison and deduplication (unique-path archives; see the caveats below) |
| Empty archive | `0` | `""` (empty string) |

Both properties are qualified rather than absolute:

- **Order-independence** holds unconditionally, duplicate paths included (DCR-012). Archives may legitimately repeat a path (TAR append/update, shadowed ZIP/7z central-directory entries), and every entry — first occurrence or fifth — contributes the same bare `{crc32:08x}` element for its own payload; multiplicity is carried by that element appearing once per occurrence in the sorted multiset. An earlier encoding appended a per-path occurrence ordinal (`<crc32-hex>#<n>`) from the second occurrence onward, which made duplicate-path digests depend on the relative listing order of the same-path occurrences; that ordinal was removed, so **digests stored under it do not match current ones for duplicate-path archives and must be recomputed**. Unique-path archives digest exactly as before. See the rustdoc on `Archive::calculate_content_multiset_digest_and_size` (`src/archive/facade.rs`), of which `calculate_manifest_digest` is a thin shim.
- **Format-independence:** `calculate_archive_crc` agrees across formats
  only when their listings expose the same complete set of content CRC32
  values. It skips `None`: AE-2 ZIP entries, 7z entries lacking optional
  CRC32, BLAKE2-only/hashless RAR entries, and libarchive-backed entries.
  It can therefore return a partial sum. Zero can mean an empty archive,
  no available CRC32 values, or a genuine wrapping sum of zero.
  Manifest digest fills missing CRC32 values by decoding the corresponding
  payloads, including decrypting AE-2 entries with the supplied password.
  Both summaries remain CRC32-based and can collide; matching digests are
  not a cryptographic proof of identical content.

On libarchive-backed formats such as TAR, the digest reads all file payloads
in one traversal through `LibarchiveArchive::visit_payloads_by_listing_id`.
The caller is the private `ArchiveState::resolve_crc32_single_pass` in
`src/inspection.rs`; a compressed TAR is therefore decompressed once.
The per-entry resolver remains the fallback for a backend without that walk.

Only entries missing stored CRC32 require payload reads. The digest methods
do not report progress. For a cheap metadata-only sum,
`calculate_archive_crc` avoids decoding but leaves missing CRCs unresolved.

#### Individual Member Fingerprints

With `v2-api`, `ReadArchive::resolve_member_fingerprints` returns CRC32
and measured size by listing ID. Its default selects CRC-less regular files;
explicit IDs can also recompute stored checksums. It supports limits,
progress/cancellation and partial reports in one payload traversal. Check
`report.is_success()`, member errors, `pass_error()` and `unvisited_ids()`;
an `Ok(report)` can be incomplete. See the
[API reference](API_REFERENCE.md#member-fingerprints) for the selection,
resource limits and report contract.

### Future Enhancements

Potential public metadata additions:

1. **7z packed-stream CRC:** expose stored compressed-stream checksums.
2. **7z header CRC:** expose the stored header checksum separately.
3. **RAR5 BLAKE2:** expose the digest already received from the UnRAR SDK.
4. **XZ full check:** parse blocks to retrieve actual CRC32/CRC64 values.

---

## Use Cases

### When to Use Stream Checksums

**Good for**:
- Metadata inspection and checksum retrieval from GZIP/BZIP2/XZ files without decompression
- Quick sanity check of compressed files (comparing stored checksums against known values)
- Detecting transmission errors (by comparing stored checksum with a previously recorded value)
- Comparing compressed file versions

**Warning**: Reading a stored checksum does NOT verify data integrity on its own. True verification requires recomputing the checksum over the actual data and comparing it against the stored value.

**Example**:
```rust
// Retrieve stored checksum for comparison (does not recompute)
let crc = extract_gzip_stream_crc("backup.sql.gz")?;
println!("Stored CRC32: {:08X}", crc.crc32_value().unwrap());
// Compare with a previously recorded known value
assert_eq!(crc.crc32_value().unwrap(), 0x9A0D2606);
```

### When to Use Per-File CRC32

**Good for**:
- Verifying individual files in archives
- Detecting corrupted files after extraction
- Comparing file versions across archives
- Building file checksums database

**Example**:
```rust
// Verify all files in archive have valid CRC32
let archive = Archive::open("backup.zip")?;
let report = archive.validate_integrity()?;
if report.is_clean() {
    println!("All {} files verified", report.validated());
}
```

### When to Use Manifest Digest

**Good for**:
- Deduplicating archives across different formats (ZIP vs 7z vs RAR with same files)
- Content-identity matching regardless of compression method or entry order
- Building a content-addressable archive index

**Example**:
```rust
let zip = Archive::open("backup.zip")?;
let sevenz = Archive::open("backup.7z")?;

let d1 = zip.calculate_manifest_digest()?;
let d2 = sevenz.calculate_manifest_digest()?;

if d1 == d2 {
    println!("Content digests match (CRC32-based; collisions are possible)");
}
```

---

## Technical Details

### CRC32 Algorithm Variants

**Standard**: CRC-32/ISO-HDLC
- Polynomial: `0x04C11DB7`
- Width: 32 bits
- Used by: GZIP, ZIP, 7z, RAR

**BZIP2 Variant**: CRC-32/BZIP2
- Same polynomial: `0x04C11DB7`
- Different reflection: No input/output reflection
- GZIP uses reflection, BZIP2 doesn't

**XZ CRC64**: CRC-64/XZ
- Polynomial: ECMA-182
- Width: 64 bits
- Most common in XZ files

### Endianness

- **GZIP**: Little-endian
- **BZIP2**: Big-endian
- **ZIP**: Little-endian
- **7z**: Little-endian (usually)
- **RAR**: Little-endian

---

## References

- [RFC 1952](https://www.rfc-editor.org/rfc/rfc1952.html) - GZIP File Format Specification
- [BZIP2 Format](http://www.bzip.org/) - BZIP2 Official Documentation
- [XZ Format](https://tukaani.org/xz/xz-file-format.txt) - XZ File Format 1.2.1
- [PKWARE APPNOTE.TXT](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT) - ZIP Format Specification
- [7z Format](https://www.7-zip.org/7z.html) - Official 7-Zip Archive Format Specification
- [RAR5 Format](https://www.rarlab.com/technote.htm) - RAR 5.0 Archive Format

---

**Last Updated**: 2026-10-19
**Version**: 0.4.0
