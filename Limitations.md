# Known Limitations

This document lists the important caveats for the current development checkout of `unified-archive`.
It includes unreleased changes after the `v0.4.0` tag; the unchanged `0.4.0` package version does not
identify the tag's behavior. For that release's caveats, use `git show v0.4.0:Limitations.md`.

It is intentionally public-facing: the goal is to help users decide whether a workflow is supported, partially supported, or unsupported.

For the task-oriented guide, see [docs/USER_MANUAL.md](./docs/USER_MANUAL.md).

## 1. Encrypted archive creation is not supported by `Archive::create`

`Archive::create()` rejects `CompressionOptions.password` for every format in the current checkout.

That means:

- ZIP creation with a password is rejected
- 7z creation with a password is rejected
- TAR-family creation with a password is rejected

The library **does** support encrypted archive reading through `Archive::open_encrypted()` for:

- RAR / RAR5
- ZIP
- 7z

### Optional exception: external RAR creation

There is an optional Windows-only helper behind the `external-rar-create` feature:

- module: `unified_archive::external`
- type: `external::RarCreator`
- dependency: licensed WinRAR / `rar.exe`

This is not part of the `Archive::create()` facade and should be treated as a separate integration.

## 2. Modification is rewrite-based and limited to ZIP / 7z

`Archive::modify()` and `Archive::modify_with_options()` are supported only for:

- ZIP
- 7z

Modification is implemented by recreating the archive and swapping the result into place. It is not an in-place editor.

Current preservation behavior (checked against the replay and writer helpers on 2026-10-19):

| Item | What survives a rewrite |
|---|---|
| Retained regular files | Payload and entry path; with `preserve_metadata` enabled (the default), modification/access/creation times and Unix permissions where the source listing and writer support them |
| Retained directories | Directory entries; with preservation enabled, modification time and Unix permissions. Directory access/creation times are not replayed. ZIP directory times have DOS range and two-second precision, and ZIP directory permissions are applied on Unix |
| ZIP archive comment | Raw archive-level comment bytes, including when metadata preservation is disabled |
| Retained ZIP compression method | The source method is passed to the writer when preservation is enabled; Stored/Deflated round trips are supported. Disabling preservation uses the recreation settings instead; original compressed bytes and compression level are not preserved |
| Other entry metadata | Per-entry comments, arbitrary source extra fields, ownership, ACLs and xattrs are not copied wholesale; the writers regenerate their supported metadata fields |
| Backup | Optional copy before commit via `modify_with_options()`; the archive-file metadata limits below also apply to that copy |

Disabling metadata preservation uses writer defaults for retained files and directories.
New or replaced entries use their addition source and creation options, rather than inheriting
the removed entry's metadata.

Current caveats:

- modification of an encrypted archive is refused up front: after the capability check, `Archive::modify` probes the source and returns `OperationBlocked` labelled `modify` with the reason "Encrypted archives cannot be modified (password-aware modification not yet supported)". Encryption-shaped open/listing failures (header-encrypted formats) are remapped to the same error, so an encrypted archive can never reach `commit_changes` and lose its encryption
- the rewrite drops symlink, hardlink, and other special entries entirely — they are not re-emitted into the replacement archive, so a commit is lossy for archives containing them. The dry-run namespace gate models the same drop, so a dropped link's path does not block an added entry at that path (`rewrite_drops_entry_type` in `src/modification.rs`)
- ZIP64 boundary cases are not covered by dedicated large-fixture tests. **This is an accepted permanent caveat as of 2026-09-03 (owner ruling), not a gap awaiting work.** The ZIP64 write path exists and is exercised by ordinary tests; what is untested is the behaviour at the 4 GiB boundary itself, which needs multi-GiB fixtures that are slow to produce, awkward to keep in a test suite, and too large to commit. If you are writing archives that cross that boundary, verify them against an independent tool before relying on them
- there is no crash-recovery journal; the operation is temporary-file + atomic-rename based
- because commit installs a **new inode** via atomic rename, only the original archive's Unix **mode bits** are preserved (copied onto the replacement to prevent access-widening). Ownership (uid/gid), POSIX ACLs, extended attributes / security labels (xattrs, SELinux), and the archive file's own timestamps are **not** carried across the replace — the new file has fresh ownership/xattrs and the rewrite's timestamps. Re-apply these yourself after commit if your workflow depends on them. A backup created with `with_backup` follows the same contract: it inherits the original's mode bits but not its ownership/ACLs/xattrs/timestamps.

RAR, the TAR family, the standalone compressed formats, and ISO are **not modifiable**. (The TAR family *can* be created — this sentence is about modification only.)

## 3. Split-volume support varies by format

Split archives are **not** uniformly supported across formats.

Supported end-to-end:

- **RAR / RAR5 multi-part archives.** Open the first volume: the split file lists as one logical entry and every
  read route reaches it, with UnRAR following the continuation volumes itself
  (`multipart_read: Support::Full`). `detect_multipart()` and `volume_set_report()` enumerate a set's volumes by
  name; `ReadArchive::consumed_volumes()` reports the volumes UnRAR actually opened, which leaves out a stray volume
  past the set's real end.
  Two properties are worth knowing: the entry's `crc32` is `None`, because each volume carries a checksum over its
  own fragment rather than over the file; and a missing volume can fail listing or a later read operation with
  `ArchiveError::MissingVolume`, naming the volume UnRAR asked for when the request carried a readable name, and
  `parse_volume_set` as the way to find any other gap in the set. A multi-volume RAR SFX can follow its volumes only
  when it is read in place (an executable extension); a staged copy reports `Unsupported`.
- **7z numeric split volumes (`.001`, `.002`, ...)** — supported for reading since 2026-09-05. Open the first part and the set lists and extracts as one archive. Only the volumes the start header's declared end reaches are opened — a stray trailing volume is never read, and `ReadArchive::consumed_volumes()` reports the volumes that were — and a set whose volumes run out before that end is refused as `ArchiveError::MissingVolume`, naming the missing volume. A set whose start header declares no usable end (zeroed, or failing its CRC) is refused rather than joined by name.

Not supported:

- ZIP split volumes (`.z01`, `.z02`, ...) — name-level detection only; `detect_multipart` enumerates sibling file
  names and never opens a volume.
- Creating split archives, for any format.

## 4. Streaming is not uniformly bounded-memory

`extract_to_stream()` is available for all supported read formats, but its memory behavior depends on backend.

Bounded-memory streaming:

- TAR family (including TAR.GZ / TAR.BZ2 / TAR.XZ / TAR.ZST / TAR.LZ4 / TAR.LZMA)
- standalone `.gz` / `.bz2` / `.xz` / `.zst` / `.lz4` / `.lzma`
- ISO

Buffered-before-streaming:

- ZIP
- 7z
- RAR / RAR5

So the API surface is unified, but the memory profile is not.

The buffer is, however, bounded by what the caller asked for: the backend receives
`min(StreamBound, max_file_size, max_total_size)` as its materialization budget, so an entry whose
declared size exceeds that budget is refused before it is buffered rather than after. A practical
consequence: `StreamBound::Cap(n)` below an entry's declared size fails at the extract call on the
buffered backends, while the incremental libarchive path serves a prefix up to `n`. To read a window
of a larger entry portably, wrap a `StreamBound::DeclaredSize` stream in `Read::take`.

## 5. Standalone `.gz` / `.bz2` / `.xz` / `.zst` / `.lz4` / `.lzma` are read-only

Standalone compressed files are supported for:

- open / inspect
- extraction

They are **not** supported for:

- creation
- modification

If you need compressed archive creation, use:

- `.tar.gz`
- `.tar.bz2`
- `.tar.xz`
- `.tar.zst`
- `.tar.lz4`
- `.tar.lzma`

## 6. Recorded platform verification is macOS-only

The codebase includes Linux and Windows support paths. The four platform verification records in
[`docs/verification/`](./docs/verification/) are macOS runs dated 2026-09-03 against post-tag revisions
(`32b19be` plus local changes, `7120dee`, `905628d`, and `f89c938`). Those runs do not establish verification
of the `v0.4.0` tag or every later development checkout. Under AD-0070 this project's "CI" is recorded
per-platform verification rather than a hosted service, and a platform counts as covered only once a
run on it has been recorded.

No Linux or Windows record exists, so treat both as unverified. Windows verification is on hold and owner-invoked;
the Linux cross-check lane is parked pre-v2.

## 7. Some operations use temporary files intentionally

Current examples:

- `open_at_offset()` / `open_sfx()` read the embedded payload **in place** for ZIP, RAR (with `rar-support`) and 7z
  when the outer file has an executable extension and the payload magic matches at the offset — no copy, no temp
  space (DCR-015). libarchive-backed payloads (TAR family, ISO), and any open that declines those gates, still stage
  a copy into a tempfile bounded by `ExtractionLimits::max_sfx_payload_size`. Call `Archive::payload_access()` to
  learn which path a handle took.
- UnRAR-backed `extract_to_memory()` stages data through a temporary extraction path

This describes the current development checkout.

## 8. Encrypted-header RAR requires the password up front

RAR archives created with encrypted headers (`-hp`) cannot be listed without the password.

This is a format/backend constraint rather than a UI choice.

Use `Archive::open_encrypted()` immediately for those archives.

## 9. CRC32 behavior varies by backend

The library exposes a unified integrity API, but the exact verification mechanism differs by backend:

- some backends expose stored CRC32 directly
- some compute or validate checksums during reads
- some validations are effectively read/test passes rather than stored-CRC comparisons

For most users this is fine, but if you need backend-specific integrity semantics, consult the [API Reference](./docs/API_REFERENCE.md) and architecture notes.

## 10. Public API vs optional advanced modules

The primary public workflow uses the typed mode-specific handles from `unified_archive::v2`:

- `ReadArchive`
- `WriteArchive`
- `ModifyArchive`

They are gated by `v2-api`, which is on by default since 2026-09-03. Supporting types include:

- `ExtractionOptions`
- `CompressionOptions`
- `ModificationOptions`
- `StreamingExtractor`

The legacy `Archive` facade remains available, but most of its methods are deprecated in favor of
the typed handles. The three openers accepting custom `ExtractionLimits`, `payload_access()`, and
`commit_changes_with_warnings()` remain undeprecated because they have no typed-handle equivalent.

The `ffi` module and the optional `external` module expose lower-level or platform-specific integration points. They are useful, but they are not the primary public API for general library use.
