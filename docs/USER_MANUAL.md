---
type: User Manual
title: "unified-archive User Manual"
description: "This manual is the practical guide for using unified-archive v0.4.0."
tags: [reference]
timestamp: 2026-10-19T00:00:00Z
status: active
---

# unified-archive User Manual

This manual is the practical guide for using `unified-archive` `v0.4.0`.

It focuses on what public users need to know:

- how to install the crate
- which formats and workflows are supported
- how to inspect, extract, create, and modify archives
- where the important caveats are

For exact type and method signatures, use the [API Reference](./API_REFERENCE.md).

## 1. What The Library Is

`unified-archive` is a Rust library that gives you one API across multiple archive formats.

Use the [typed handles](./API_REFERENCE.md#typed-handle-api-v2-api-on-by-default)
in `unified_archive::v2`, enabled by the default `v2-api` feature:

| Handle | Workflows |
|---|---|
| `ReadArchive` | Open, inspect, extract, validate and read encrypted or self-extracting archives |
| `WriteArchive` | Create an archive, add entries and finish it |
| `ModifyArchive` | Queue changes to an existing ZIP or 7z archive and commit them |

Most legacy `Archive` methods are deprecated. Five remain available only on
that facade: `open_sfx_with_limits`, `open_at_offset_with_limits`,
`open_with_sfx_progress_and_limits`, `payload_access` and
`commit_changes_with_warnings`. Use it when one of those methods is needed.

The library supports these tasks:

- inspect metadata and entry lists
- extract files or full archives
- validate integrity
- read encrypted archives
- create new archives
- modify ZIP and 7z archives
- detect and open self-extracting archives

## 2. Installation

Add the crate to `Cargo.toml`:

```toml
[dependencies]
unified-archive = "0.4.0"
```

> **Not on crates.io.** No version of this crate has been published to a public registry, so
> the line above will not resolve as written. Until it is published, depend on the crate by
> `path` or `git`.

### Build prerequisites

**macOS**

```bash
brew install libarchive pkg-config
```

**Ubuntu / Debian**

```bash
sudo apt-get update
sudo apt-get install libarchive-dev pkg-config g++
```

**Fedora / RHEL**

```bash
sudo dnf install libarchive-devel pkgconf-pkg-config gcc-c++
```

Additional notes:

- `libarchive` is required for the **default** feature set on macOS and Linux. It sits behind the `libarchive` Cargo feature: a build that omits it (for example `default-features = false, features = ["read", "zip-read"]`) needs no system libarchive and no `pkg-config` probe. Note that `modify` implies `libarchive` (AD-0071), so any build that modifies archives needs it.
- On macOS, `build.rs` first looks for `lib/libarchive.dylib` under
  `/opt/homebrew/opt/libarchive`, then `/usr/local/opt/libarchive`.
  A matching Homebrew keg takes precedence over `PKG_CONFIG_PATH`.
  It uses `pkg-config` only when neither candidate contains the library;
  other Unix builds use `pkg-config` for discovery.
- A C++ compiler is needed for the bundled UnRAR SDK (`rar-support`, enabled
  by default). `build.rs` compiles it through the `cc` crate.
- The examples below use `v2-api`; include that feature when opting out of defaults.
  It enables `modify` and therefore `libarchive`, even for a typed read handle.
  The native-free `read,zip-read` selection uses the legacy `Archive` facade.
- Linux and Windows have no recorded platform verification run; their setup instructions do not establish tested support. See [verification records](./verification/README.md).

## 3. Supported Workflows

### Read / inspect / extract

Supported through `ReadArchive`:

- RAR / RAR5
- ZIP
- 7z
- TAR
- TAR.GZ
- TAR.BZ2
- TAR.XZ
- TAR.ZST / TAR.LZ4 / TAR.LZMA
- standalone GZIP / BZIP2 / XZ / ZST / LZ4 / LZMA
- ISO

### Create archives with `WriteArchive::create`

Supported:

- ZIP
- 7z
- TAR
- TAR.GZ
- TAR.BZ2
- TAR.XZ
- TAR.ZST / TAR.LZ4 / TAR.LZMA — requires a libarchive built with the matching zstd / lz4 / lzma
  **write** filter; stock Homebrew and vcpkg builds normally carry all three. A missing filter fails
  at writer construction rather than silently degrading to an uncompressed TAR.

Not supported through `WriteArchive::create` (read/extract only):

- standalone `.gz` / `.bz2` / `.xz` / `.zst` / `.lz4` / `.lzma`
- ISO (the crate does not offer ISO creation; its exclusion has no recorded rationale — see [the capability matrix](./CAPABILITY_MATRIX.md#reasons-not-established))
- RAR / RAR5 (creation is out of scope; see `external::RarCreator`)

### Modify existing archives

Supported:

- ZIP
- 7z

Not supported:

- RAR / RAR5
- TAR family
- standalone GZIP / BZIP2 / XZ / ZST / LZ4 / LZMA
- ISO

### Read encrypted archives

Supported through `ReadArchive::open_encrypted`:

- RAR / RAR5
- ZIP
- 7z

### Create encrypted archives

Not supported by `WriteArchive::create` in `v0.4.0`.

A creation password set through the deprecated `CompressionOptions::password(...)` setter is rejected with `ArchiveError::OperationBlocked`.

### Optional RAR creation

There is an **optional** Windows-only integration behind the `external-rar-create` feature flag:

- module: `unified_archive::external`
- type: `external::RarCreator`
- requirement: licensed WinRAR / `rar.exe`

This is **not** part of the main `WriteArchive::create` flow and should be treated as a separate, platform-specific escape hatch.

#### Locating `rar.exe`

Discovery is intentionally narrow and runs entirely in-process — no `where.exe` is spawned, because
`where` itself resolves against the current directory first and a planted `where.exe` would have
been executed. `PATH` is walked directly (relative entries skipped, batch shims refused), then the
stock WinRAR directories under `%ProgramFiles%` and `%ProgramFiles(x86)%` are probed. Custom or portable installs are not
auto-detected — add the directory containing `rar.exe` to your `PATH` before
constructing `RarCreator`.

#### Password handling caveat

`RarCreator::set_password` stores the password in [`SecStr`](https://docs.rs/secstr) inside
the calling process, but at archive-creation time it is forwarded to
`rar.exe` as the `-hp{password}` command-line switch. The Windows process
listing therefore shows the password in plaintext for the lifetime of the
worker. `SecStr` cannot mask process argv.

If leaking the password to the local OS process listing is unacceptable for
your environment, prefer the in-process `rar-support` Cargo feature for
read-side workloads, or use a non-CLI archiver. The external-RAR path is
provided for convenience; it is not a confidential channel.

## 4. First Useful Program

```rust
use unified_archive::v2::ReadArchive;
use unified_archive::ArchiveError;

fn main() -> Result<(), ArchiveError> {
    let archive = ReadArchive::open("example.zip")?;

    println!("Format: {:?}", archive.format());
    println!("Entries:");

    for entry in archive.list_files()? {
        println!(
            "  {} (size: {}, crc32: {:08X?})",
            entry.path(),
            entry.size().unwrap_or(0),
            entry.crc32()
        );
    }

    Ok(())
}
```

## 5. Common Tasks

### 5.1 Inspect an archive

```rust
use unified_archive::v2::ReadArchive;

let archive = ReadArchive::open("backup.7z")?;
let entries = archive.list_files()?;

for entry in entries {
    println!("{} {:?}", entry.path(), entry.entry_type());
}
```

Useful inspection methods:

- `format()`
- `list_files()`
- `entry_count()`
- `find_entry()`
- `is_encrypted()`
- `is_solid()`
- `has_recovery_record()`
- `recovery_percentage()`
- `validate_integrity()`

### 5.2 Extract everything

```rust
use unified_archive::v2::ReadArchive;
use unified_archive::ExtractionOptions;

let archive = ReadArchive::open("backup.tar.gz")?;

let options = ExtractionOptions::new("./output")
    .with_preserve_permissions(true)
    .with_preserve_times(true);

// extract_all returns ResultWithWarnings<()> — the call succeeded even if
// warnings (e.g., skipped symlinks or hard-links) are present.
let result = archive.extract_all(options)?;
for warning in result.warnings() {
    eprintln!("warning: {warning}");
}
```

### 5.3 Extract one file

```rust
use unified_archive::v2::ReadArchive;
use unified_archive::ExtractionOptions;

let archive = ReadArchive::open("assets.zip")?;

archive.extract_file(
    "images/logo.png",
    ExtractionOptions::new("./output"),
)?;
```

### 5.4 Extract to memory

```rust
use unified_archive::v2::ReadArchive;

let archive = ReadArchive::open("config.rar")?;
let bytes = archive.extract_to_memory("config.json")?;
let text = String::from_utf8(bytes)?;
```

This is convenient for configs, manifests, and other small files.

### 5.5 Stream a large file

```rust
use unified_archive::v2::ReadArchive;
use std::io::Read;
use unified_archive::StreamBound;

let archive = ReadArchive::open("media.tar")?;
let mut stream = archive.extract_to_stream("large-video.bin", StreamBound::DeclaredSize)?;

let mut buffer = [0u8; 8192];
loop {
    let n = stream.read(&mut buffer)?;
    if n == 0 {
        break;
    }
    // Process chunk
}
```

Important caveat:

- bounded-memory streaming currently applies to **libarchive-backed** formats only, which means the TAR family, ISO, and the standalone compressed formats (`.gz`, `.bz2`, `.xz`, `.zst`, `.lz4`, `.lzma`)
- ZIP, 7z, and RAR still expose the same `Read` interface, but they buffer the full entry before handing it to `StreamingExtractor`
- `StreamBound::DeclaredSize` checks decoded length against a known listing
  size. If no size is declared, it applies only the effective extraction
  ceiling; a short EOF cannot be judged against an absent declaration.
- `StreamBound::Cap(n)` applies a byte ceiling at `n`; it does not promise
  agreement with the header's size. Under `Cap` or `Unbounded`, a
  truncated libarchive entry can end at a clean short EOF.
- Handle failures from both `extract_to_stream(...)?` and `read(...)?`.
  With `DeclaredSize`, ZIP/7z/RAR can report length mismatches from the
  extract call as `ArchiveError::Corruption`. The incremental libarchive
  reader reports under-production as `UnexpectedEof` and over-production
  as `InvalidData` during reads. Avoid loops that discard read errors. A
  caller that stops reading early has not checked the whole payload.

### 5.6 Open an encrypted archive

```rust
use unified_archive::v2::ReadArchive;

let archive = ReadArchive::open_encrypted("secret.zip", "password123")?;
let entries = archive.list_files()?;
println!("{} entries", entries.len());
```

Notes:

- `is_encrypted()` lets you detect password-protected archives
- RAR archives created with encrypted headers (`-hp`) cannot be listed without the password
- this library reads encrypted archives but does not create them through `WriteArchive::create`

### 5.7 Create a new archive

```rust
use unified_archive::v2::WriteArchive;
use unified_archive::{CompressionOptions, WritableFormat};

let options = CompressionOptions::for_writable(WritableFormat::ZIP);
let mut archive = WriteArchive::create("release.zip", options)?;

archive.add_file_from_data("README.txt", b"hello")?;
archive.add_file_from_path("Cargo.toml")?;
archive.finish()?;
```

Good to know:

- the output path must not already exist
- creation-time passwords are rejected in `v0.4.0`
- standalone `.gz` / `.bz2` / `.xz` / `.zst` / `.lz4` / `.lzma` creation is out of scope

### 5.8 Modify an existing ZIP or 7z archive

```rust
use unified_archive::v2::ModifyArchive;

let mut archive = ModifyArchive::open("release.zip")?;
archive.add_entry("notes.txt", b"new file")?;
archive.remove_entry("old.txt")?;
archive.commit_changes()?;
```

If you need backup or metadata-preservation behavior:

```rust
use unified_archive::v2::ModifyArchive;
use unified_archive::ModificationOptions;

let opts = ModificationOptions::default().with_backup("bak");
let mut archive = ModifyArchive::open_with_options("release.zip", opts)?;
archive.replace_entry("notes.txt", b"updated")?;
archive.commit_changes()?;
```

Important caveat:

- modification is **rewrite-based**, not in-place
- With metadata preservation enabled (the default), `ModifyArchive::open_with_options()`
  preserves modified, accessed, and created timestamps plus Unix permissions on
  retained regular files where the source listing and writer support them.
  Retained directories keep modification time and Unix permissions; directory
  access/creation times are not replayed. Disabling preservation uses writer defaults.
- ZIP rewrites preserve the archive comment; retained Stored/Deflated methods
  are preserved when metadata preservation is enabled. See the
  [preservation inventory](../Limitations.md#2-modification-is-rewrite-based-and-limited-to-zip--7z)
  for timestamp and platform limits
- modification of an encrypted archive is refused: `ModifyArchive::open` probes the
  source and returns `OperationBlocked` labelled `modify` with the reason
  "Encrypted archives cannot be modified (password-aware modification not yet
  supported)"
- the rewrite **drops symlink, hardlink, and other special entries entirely** —
  they are not re-emitted into the replacement archive, and the dry-run
  namespace gate models the same drop, so their paths are free for new entries
  (`rewrite_drops_entry_type` in `src/modification.rs`)

### 5.9 Detect and open a self-extracting archive

```rust
use unified_archive::v2::ReadArchive;

let detection = ReadArchive::detect_sfx("installer.exe")?;
if let Some((format, offset, stub)) = detection.payload_coordinates() {
    println!("Stub type: {:?}", stub);
    println!("Payload format: {:?}", format);
    println!("Offset: {}", offset);
}

let embedded = ReadArchive::open_sfx("installer.exe")?;
println!("Embedded entries: {}", embedded.entry_count()?);
```

Related methods:

- `detect_sfx()`
- `open_sfx()`
- `open_at_offset()`
- `extract_stub()`

## 6. Important Caveats In v0.4.0

### Split archives

**RAR / RAR5 and 7z volume sets extract end-to-end. ZIP split volumes do not.**

Open the **first** volume. A split file appears as one logical entry, and every read route reaches
it — `extract_all`, `extract_file`, `extract_to_memory`, `extract_by_ids` — with UnRAR opening the
continuation volumes itself. `ArchiveFormat::Rar`/`Rar5` report `multipart_read: Support::Full`.

Two behaviours to know:

- **The entry's `crc32` is `None`.** Each volume carries a checksum over its own fragment, not over
  the file, so there is no per-file checksum to report. `validate_integrity()` still walks content.
- **A missing volume can fail during listing or a later payload operation.**
  `ArchiveError::MissingVolume` names the requested volume when one path is
  available; its `volume` can be `None`. Use `parse_volume_set` for
  name-level gap detection. After successful listing,
  `ReadArchive::consumed_volumes()` reports the volumes that listing read;
  a leftover volume from an older, longer run is excluded. A successful
  listing does not guarantee that a later payload read can obtain every volume.

ZIP split volumes (`.z01`, `.z02`, …) are name-level detection only — `detect_multipart` enumerates
sibling file names and never opens a volume, and no read route spans segments. A split ZIP is not a
plain byte split (it carries a spanning marker and disk-relative central-directory offsets), so the
concatenation approach that works for 7z does not apply.

7z numeric split volumes (`.001`, `.002`, …) **read as one archive.** Open the first part; the set
lists and extracts as the archive it is. A 7z volume set is a plain byte split — no part carries a
header, a footer, or a volume number — so the members are read as their concatenation.

A 7z set whose volumes run out before the end its start header declares is refused as
`ArchiveError::MissingVolume`, naming the missing volume, before the archive is parsed. That is
deliberate: a byte split has nothing marking a boundary, so a missing middle volume cannot be
noticed while reading — the later parts simply land at the wrong offsets and the archive would
decode as corruption. You would be sent looking for a damaged file instead of a missing one. The
same declared end decides which volumes are read at all: a stray volume past it is never opened.

Creating a split archive is not supported for any format.

### Standalone compressed files

Standalone `.gz`, `.bz2`, `.xz`, `.zst`, `.lz4`, and `.lzma` files can be opened and extracted, but not created or modified.

Use `.tar.gz`, `.tar.bz2`, and `.tar.xz` if you need compressed archive creation.

### Encrypted creation

`WriteArchive::create` does not produce encrypted archives in `v0.4.0`.

That applies even to ZIP.

### Platform coverage

- macOS: verification runs are recorded for the fingerprints named in
  [`docs/verification/`](./verification/README.md).
- Linux: unverified; no recorded run.
- Windows: unverified; no recorded run.

A recorded pass applies to its commit, dirty-tree state, toolchain and host;
it does not certify every later revision.

### Temporary files

Some operations stage data in temporary files:

- `open_at_offset()` / `open_sfx()` read a ZIP, RAR or 7z payload **in place** when the path has an
  executable extension and the bytes at the offset carry that format's signature — nothing is
  copied and no staging ceiling applies (DCR-015; the RAR arm needs `rar-support`). Otherwise —
  the TAR family, ISO, or any open that declines those gates — the payload is staged into a
  temporary file bounded by `ExtractionLimits::max_sfx_payload_size`. `Archive::payload_access()`
  reports which happened
- UnRAR-backed `extract_to_memory()` uses a temporary extraction path internally

That behavior is expected in `v0.4.0`.

## 7. How To Choose The Right Extraction API

Use:

- `list_files()` when you only need metadata
- `extract_all()` when you need files on disk
- `extract_file()` for one disk target
- `extract_to_memory()` for small in-memory content
- `extract_to_stream()` for incremental reads, especially TAR / ISO workloads

## 8. Safety Features

Extraction paths are guarded by:

- path sanitization to prevent path traversal
- overwrite checking
- symlink / hard-link warnings
- extraction limits (`ExtractionLimits`) for zip-bomb resistance

If you need to tune resource limits, pass a built `ExtractionLimits` to the
`.with_limits(...)` setter on `ExtractionOptions`.

## 9. Troubleshooting

### "File does not exist" or other I/O errors

Check:

- the input path exists
- the output directory is writable
- required system packages (`libarchive`, `pkg-config`) are installed — needed only if your build enables the `libarchive` feature (it is in `default`, and `modify` implies it)

### Password errors

Use `ReadArchive::open_encrypted(...)` for encrypted archives.

### Streaming uses more memory than expected

That usually means you are on a buffered backend such as ZIP, 7z, or RAR. For true bounded-memory streaming, prefer TAR-family archives, ISO, or a standalone compressed stream.

### Creation with `password` fails

That is expected in `v0.4.0`. The public creation API does not create encrypted archives.

## 10. Where To Go Next

- [Getting Started](./GETTING_STARTED.md) for quick recipes
- [API Reference](./API_REFERENCE.md) for exact signatures and error behavior
- [Limitations](../Limitations.md) for the full caveat list
- [README](../README.md) for the project overview
