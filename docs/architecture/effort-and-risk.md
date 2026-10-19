---
type: Effort and Risk
title: "Effort and Risk"
description: "Dependency-ordered implementation slices with risk notes."
tags: [architecture, ADR-0004, ADR-0005, ADR-0021, ADR-0027, ADR-0020, ADR-0040, OI-0065-002, OI-0057-003]
timestamp: 2026-05-04T00:00:00Z
status: active
---

# Effort and Risk

Dependency-ordered implementation slices with risk notes. Retrospective — all slices landed with tracked gaps; risk notes reflect actual outcomes.

## Implementation Slices (Dependency Order)

### Slice 1: Foundation (Phase 1-2)
**Dependencies:** None
**Scope:** Format detection, error types, entry types, FFI bindings for UnRAR + libarchive, build.rs
**Status:** Complete
**Risk notes:**
- UnRAR static linking required platform-conditional `wchar_t` handling (macOS UTF-32 vs Windows UTF-16)
- libarchive linking via `pkg-config` required system-level library installation
- UnRAR `wchar_t` width differs by platform (UTF-16 on Windows, UTF-32 elsewhere); handled by the `RarWchar` alias in `src/ffi/unrar.rs` with compile-time layout locks (IG-020-003, reopened and fixed in Review 0080). Linux remains *unverified* for want of a recorded run, not for want of a fix.

### Slice 2: Inspection (Phase 3)
**Dependencies:** Slice 1
**Scope:** `list_files`, `find_entry`, `validate_integrity`, entry caching, multi-part detection, symlink warnings, solid/recovery detection
**Status:** Complete
**Risk notes:**
- UnRAR sequential iterator exhaustion required entry caching (OnceCell) — AD 0004
- CRC32 for libarchive-backed formats required on-the-fly computation (no header access)
- Multi-part RAR is handled by UnRAR. Numeric 7z sets read through `VolumeChain`;
  `tests/sevenz_multivolume_test.rs` covers byte-for-byte extraction against an
  unsplit archive, integrity and incomplete-set refusals. Split ZIP has filename
  detection only; extraction across its parts is not implemented.

### Slice 3: Extraction (Phase 4)
**Dependencies:** Slice 2
**Scope:** `extract_all`, `extract_file`, `extract_to_memory`, `extract_filtered`, `extract_to_stream`, parallel extraction, progress callbacks, password handling, CRC verification
**Status:** Complete
**Risk notes:**
- Internal parallel extraction was never adopted (AD 0005, as amended, and superseded in part by AD 0029): `rayon` is not a dependency and selective extraction is a single traversal, so the per-entry reopen this row warned about no longer exists
- `extract_to_memory` uses temp files for UnRAR backend; libarchive reads directly into buffer — IG-011-004. ZipReader provides buffered decryption for encrypted ZIP entries.
- Non-libarchive streaming wraps buffer in Cursor (ZipReader, SevenZ, UnRAR); libarchive backends truly stream — IG-004-01
- Rate-limited progress callbacks prevent UI flooding at ~60 Hz

### Slice 4: Creation (Phase 5)
**Dependencies:** Slice 1
**Scope:** `Archive::create`, `add_file_from_path`, `add_file_from_data`, `add_directory_recursive`, `finish`, compression levels, ZIP password encryption
**Status:** Complete with tracked gaps (RAR creation via external CLI deferred)
**Risk notes:**
- libarchive write API integration required careful resource management (archive_write_close + free)
- Creation backends: libarchive for TAR variants and 7z; ZipWriter (Rust `zip` crate) for ZIP
- RAR creation via external WinRAR CLI deferred — Windows-only, requires licensed WinRAR, behind `external-rar-create` feature flag
- `split_size` is a private reserved field with a read-only accessor and no setter.
  Public construction leaves it `None`; validation rejects any internally
  constructed `Some(_)` before opening a writer. Split creation remains deferred.
- Both ZIP and libarchive invoke creation progress during payload writes in
  64 KiB chunks, reporting cumulative bytes and `total=None`; empty entries
  still notify. OI-025-003 resolved callback wiring. SCN-CRE-04's
  [release measurement](../implementation/creation-memory-measurement.md) found
  flat single-file RSS but memory growth with recursive entry count; ticket
  `4ef67d2e` tracks the remedy decision.
- Creation encryption is blocked for every format per MADR-0027: `Archive::create` with `password: Some(_)` returns `ArchiveError::OperationBlocked`. Encrypted *reads* remain supported via `Archive::open_encrypted()`.

### Slice 5: Modification (Phase 6)
**Dependencies:** Slice 3 + Slice 4
**Scope:** `Archive::modify`, `add_entry`, `remove_entry`, `replace_entry`, `commit_changes`, copy-on-write rewrite, atomic rename
**Status:** Functional with lossy-rewrite caveats (`commit_changes()` is implemented)
**Risk notes:**
- `commit_changes()` performs a full copy-on-write rewrite: libarchive reads the source side while the write side is the format-specific creation backend (`ZipWriter` for ZIP; libarchive for the rest). The result is atomic-renamed over the original. This is a public `Archive` workflow, not a libarchive-internal detail.
- Copy-on-write rewrite requires full archive read + write — significant temp disk usage for large archives
- ZIP modification using libarchive on the read side is unreliable — some test scenarios ignore-gated
- Platform-specific atomic rename: `std::fs::rename` on Unix vs a single `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH` on Windows — there is no retry loop, so a transient sharing violation surfaces to the caller
- Backup creation during modification: `create_backup` and `backup_suffix` are honored via `modify_with_options()` (AD 0020); `preserve_metadata` preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries (OI-0065-002 resolved); `ModificationOptions::compression` overrides archive recreation settings (OI-025-001 resolved 2026-04-14)

### Slice 6: SFX Detection (Phase 7)
**Dependencies:** Slice 1
**Scope:** `detect_sfx`, `open_sfx`, `extract_stub`, stub type detection (PE/ELF/Mach-O/Script), signature scanning, 3-stage pipeline
**Status:** Shipped: detection complete; `Archive::open_at_offset()` opens ZIP, RAR and 7z payloads **in place** (DCR-015 — ZIP and RAR relocate themselves, 7z is reached through a `PayloadWindow`). The tempfile slice with the 16 GiB ceiling (AD 0040) is now the fallback, used for libarchive-backed payloads and any input the in-place gates decline. Remaining caveats: limited real-world corpus coverage.
**Risk notes:**
- 1MB scan limit is a design trade-off: covers known synthetic SFX stubs but misses custom stubs >1MB. Coverage validated against synthetic fixtures only (no real-world corpus); SFX tests are synthetic-suite-only evidence.
- `open_at_offset` pays the payload-copy cost only when staging is required: libarchive-backed payloads and inputs declined by the in-place gates. That fallback uses the 16 GiB default ceiling, or caller limits where the entrypoint accepts them. ZIP, RAR and 7z already have in-place routes (DCR-015; IG-005-01 is archived).
- False positive rate controlled by validation stage after signature match; zero false positives observed in synthetic test suite only. Real-world false-positive rate unknown pending real-sample corpus.

## Known Technical Debt (from architecture investigation)

| Item | Impact | Suggested Resolution |
|---|---|---|
| `extract_to_stream` buffers entries on ZIP, 7z and RAR | Pull API memory use scales with the permitted entry size | Documented cost: DEF-004 closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`) with `stream_payload_to_sink_by_listing_id` on every backend; the caller-supplied sink route requires no whole-entry buffer or tempfile. Owned incremental pull readers are not its exit criterion. |
| UnRAR handle lifecycle causes reopen-heavy flows | Additional I/O overhead | Introduce internal handle manager/pool |
| libarchive-backed `open_at_offset` stages a tempfile copy | Copy cost scales with payload size, within the staging ceiling; ZIP, RAR and 7z already have in-place routes | Accepted staging behavior (DCR-015 amendment 2026-09-05); no pending libarchive offset-opening work |
| Modify-mode comment/xattr propagation | Comments and extended attributes still not carried through modify-mode commits on non-ZIP backends | Extend `commit_changes()` metadata pass to comments/xattrs |
| ~~ZIP modification partially reliable~~ | ~~Some scenarios ignore-gated~~ | **Ruled** (AD 0071, owner ruling 2026-09-02): modify mode reads ZIP through libarchive permanently and the ZIP-native pipeline is not coming, so this is an accepted asymmetry rather than debt. DEF-005's caveats (ZIP64 above 4 GiB, encrypted-ZIP re-encryption, crash-recovery journaling) stand as a caveat list against the pipeline that is staying. |
| ZIP listing optimization claim discharged | `ZipArchive::list_files_budgeted` reads CRC32 from central-directory metadata and memoises its listing; no payload hashing occurs | No new metadata-only method is needed. `ZipReader` is a backend enum variant, not a type with `list_files_for_limits`. |
| ~~Secure password handling not integrated~~ | ~~Passwords stored as `Option<String>` on heap; secstr crate imported but not wired into password fields~~ | **Resolved** (OI-0057-003, 2026-04-17): options and UnRAR/WinRAR wrappers store `Option<Password>`. The crate's `Password` newtype owns a `SecStr`, zeroizes on drop and redacts diagnostics; `SecStr` is an implementation detail. |
| Split archive creation | No writer implements it; the API exposes only the reserved value's getter | DEF-002 remains deferred. The private field has no setter, and `Some(_)` is actively rejected; narrowing the public options surface is already done. |
| Creation progress callbacks (OI-025-003 resolved) | Chunked cumulative-byte progress during creation with `total=None` (AD 0021) | Wiring resolved; [memory measurements](../implementation/creation-memory-measurement.md) found recursive entry-count growth, tracked by ticket `4ef67d2e` |
| `ModificationOptions` wired (AD 0020) | `create_backup`/`backup_suffix` honored; `preserve_metadata` preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries (OI-0065-002 resolved). With preservation enabled, retained directories keep modification time and Unix permissions subject to source/writer support; ZIP archive-level comments are preserved. Directory access/creation times, per-entry comments and arbitrary xattrs are not replayed. | See `Limitations.md` §2 for the current preservation inventory and accepted caveats |
