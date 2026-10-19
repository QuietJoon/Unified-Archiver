---
type: Design Baseline
title: "Design Baseline"
description: "Baseline ID: BL-001-retroactive"
tags: [project-control, ADR-0019, ADR-0018, ADR-0027, ADR-0016, ADR-0040, ADR-0021, ADR-0020, OI-0065-002, OI-0057-003]
timestamp: 2026-04-10T00:00:00Z
status: active
---

# Design Baseline

## Baseline Metadata

- **Baseline ID:** BL-001-retroactive
- **Date:** 2026-04-10
- **Status:** approved
- **Replaces:** (none — initial baseline)
- **Stub manifest version:** 1

## Scope

### In-Scope
- Archive inspection across all supported formats (ZIP, 7z, RAR, RAR5, TAR variants including `.tar.gz`/`.tar.bz2`/`.tar.xz`/`.tar.zst`/`.tar.lz4`/`.tar.lzma`, standalone GZIP/BZIP2/XZ/ZST/LZ4/LZMA read-only via libarchive `format_raw` per MADR-0019, ISO). Standalone compressed-stream *creation* remains out of scope per AD 0018. TAR.ZST/TAR.LZ4/TAR.LZMA creation is **no longer deferred** — `ArchiveFormat::can_create` accepts all three (corrected 2026-08-07; the v0.4 deferral this line used to state was overtaken), subject to the libarchive build carrying the matching write filter. Produce compressed archives via `.tar.gz`/`.tar.bz2`/`.tar.xz`.
- Archive extraction with progress, passwords, parallel execution, CRC verification
- Archive creation (ZIP, 7z, TAR variants) with compression levels. Creation-time encryption is **rejected for every format** per MADR-0027: `Archive::create` with `password: Some(_)` returns `ArchiveError::OperationBlocked`. Encrypted *reads* remain supported via `Archive::open_encrypted()`.
- Archive modification (add, remove, replace entries) via copy-on-write. OI-0065-002 resolved: `commit_changes()` preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries (where the backend supports the timestamp), and caller-supplied compression settings when `ModificationOptions.preserve_metadata` / `.compression` are set. With preservation enabled, retained directories keep modification time and Unix permissions subject to source/writer support. DEF-005 closed under the 2026-09-03 owner ruling; its accepted caveats remain listed in `Limitations.md` §2.
- SFX detection (PE, ELF, Mach-O, ScriptInterpreter per AD 0016) with 3-stage pipeline

### Out-of-Scope
- ISO creation, true in-place `open_at_offset` *for the staging backends*, split creation, incremental pull readers for ZIP/7z/RAR, *write/modify* backend trait abstraction, interactive prompts, Windows/Linux production support. (SecStr migration completed 2026-04-17 per OI-0057-003; `open_at_offset` itself closed 2026-04-18 per DEF-001.)
  - **Streaming narrowed 2026-10-19:** DEF-004 closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`) with `stream_payload_to_sink_by_listing_id` on every backend. `extract_to_stream` still buffers into a `Cursor` on ZIP, 7z and RAR; this remaining pull API cost is not an open DEF-004 item.
  - **Narrowed 2026-10-09.** Two of these exclusions had partly shipped and the line above still read them as flat. *In-place `open_at_offset`:* ZIP landed 2026-08-21 (ticket `1ddc37ec`), RAR and 7z landed 2026-09-01 (ticket `5858e17b`) — a payload behind an SFX stub is opened where it lies, with no tempfile copy and no AD 0040 ceiling. libarchive-backed payloads still stage, and DCR-015's 2026-09-05 amendment rules that the answer rather than a pending item. *Backend trait abstraction:* `src/backend.rs` ships the crate-internal `ReadBackend` trait with four implementations (v0.2.0, R0070-0001 / R0070-0002); `WriteBackend` and `ModifyBackend` traits remain deferred per AD 0053, and `src/creation.rs`'s `WriteBackend` is a local enum, not that trait. Both exclusions survive in the narrowed form; neither survives as first written.

## Mandatory Scenarios

| ID | Name | Core Verification? | Critical Negative Path? |
|---|---|---|---|
| SCN-INS-01 | Inspect archive contents (unified API) | Yes | No |
| SCN-INS-02 | Inspect password-protected metadata | Yes | Yes |
| SCN-INS-03 | Validate integrity via CRC32 | Yes | Yes |
| SCN-INS-04 | Inspect multi-part archive | No | No |
| SCN-INS-05 | Filter large archive listings | No | No |
| SCN-EXT-01 | Extract all files (unified API) | Yes | No |
| SCN-EXT-02 | Extract password-protected archive | Yes | Yes |
| SCN-EXT-03 | Extract multi-layer compressed | Yes | No |
| SCN-EXT-04 | Handle corrupted archive | Yes | Yes |
| SCN-EXT-05 | Monitor extraction progress | No | No |
| SCN-CRE-01 | Create archive in multiple formats | Yes | No |
| SCN-CRE-02 | Create with max compression | No | No |
| SCN-CRE-03 | Create password-protected archive (rejected per MADR-0027 — `OperationBlocked` for every format; encrypted *reading* stays supported via `open_encrypted()`) | No | No |
| SCN-CRE-04 | Create from large dataset with progress | No (RESOLVED -- OI-025-003: per-entry progress with `total=None`, AD 0021) | No |
| SCN-CRE-05 | Create with compression level control | No | No |
| SCN-MOD-01 | Add files to existing archive | Yes | No |
| SCN-MOD-02 | Remove entries from archive | Yes | No |
| SCN-MOD-03 | Replace file in archive | No | No |
| SCN-MOD-04 | Modify large archive efficiently | No | No |
| SCN-SFX-01 | Detect Windows PE SFX (ZIP) | Yes | No |
| SCN-SFX-02 | Detect WinRAR SFX | Yes | No |
| SCN-SFX-03 | Detect 7-Zip SFX | Yes | No |
| SCN-SFX-04 | Detect Linux ELF SFX | Yes | No |
| SCN-SFX-05 | Detect ScriptInterpreter SFX (per AD 0016) | Yes | No |
| SCN-SFX-06 | Reject standard archive (not SFX) | Yes | No |
| SCN-SFX-07 | Reject non-archive executable | Yes | No |
| SCN-SFX-08 | Reject SFX with unknown stub | Yes | No |

> SCN-SFX-08 was recorded here as `No (RESOLVED -- OI-027-001: unknown stubs proceed to
> signature scanning)`. R0070-0076 superseded that outcome: an `Unknown` stub is rejected
> at Stage 1, before the Stage-2 signature scan. The scenario is now the rejection path and
> is core-verified; see `docs/architecture/scenario-matrix.md` and
> `docs/records/AD-0060-r0070-broad-modular-triage-closure.md`.

## System Shape

- **Type:** Single library crate (layered modular monolith with backend strategy/facade)
- **Key binaries/processes:** None — library only
- **Communication style:** Direct Rust function calls

## Ownership and Source of Truth

- **Module map:** `docs/implementation/module-map.md`
- **Rough schema:** `docs/architecture/rough-schema.md`
- **Persistence and files:** `docs/architecture/persistence-and-files.md`
- **Source-of-truth table:** N/A (single-crate library, no shared data between processes)

## Contracts and Boundaries

### Contract Inventory
| Location | Content |
|---|---|
| `specs/001-unified-archive/contracts/archive.md` | Archive lifecycle and core operations (includes creation) |
| `specs/001-unified-archive/contracts/inspection.md` | Inspection operations |
| `specs/001-unified-archive/contracts/extraction.md` | Extraction operations |
| `specs/001-unified-archive/contracts/progress.md` | Progress callback contract |
| `specs/001-unified-archive/contracts/streaming.md` | Streaming extraction contract |
| `specs/001-unified-archive/contracts/errors.md` | Error handling contract |

> **Note:** Public APIs `calculate_archive_crc()` and `calculate_manifest_digest()` are not covered by any contract document. These should be added to the inspection or archive contract, or documented as uncovered utility functions.

### Internal Interface Inventory
| Interface | Location | Purpose |
|---|---|---|
| `ArchiveBackend` enum dispatch | `src/archive.rs` | Route operations to correct backend |
| Safe wrapper layer | `src/ffi/*_wrapper.rs` | Isolate unsafe FFI behind safe Rust API |
| Security preflight | `src/security.rs` | Path sanitization and extraction limits |

## Placeholder Policy

- **STUB entries expected:** 0 (implementation complete for in-scope scenarios; ~~SCN-CRE-04 and SCN-SFX-08 are deferred~~)
  - **Corrected 2026-10-09.** Neither scenario is deferred. SCN-CRE-04 was resolved by OI-025-003 — per-entry creation progress with `total=None` (AD 0021) — and SCN-SFX-08 by OI-027-001, whose outcome R0070-0076 then superseded with Stage-1 rejection of an `Unknown` stub. Both are recorded that way under **Why DEFERRED exists** below, the Mandatory Scenarios table core-verifies SCN-SFX-08, and `docs/project/stub-manifest.md`'s DEF-006 and DEF-007 rows are both closed (2026-04-13).
- **DEFERRED entries allowed:** 8 (see `docs/project/stub-manifest.md`)
- **Why DEFERRED exists:** These features are explicitly out of MVP scope. Item-by-item status:
  - `open_at_offset` -- RESOLVED 2026-04-18 (DEF-001): `Archive::open_at_offset()` ships a tempfile-backed implementation (16 GiB payload ceiling per AD 0040). ~~A backend-native in-place offset-aware opening path that avoids the tempfile copy is still a future item.~~ — **Superseded 2026-09-01 (DCR-015):** that path shipped for ZIP (2026-08-21), RAR and 7z (2026-09-01), which open in place with no copy and no AD 0040 ceiling. Only libarchive-backed payloads still stage, and per DCR-015's 2026-09-05 amendment that is the decision, not a future item.
  - `split_size` -- split archive creation not yet implemented; field exists but no writer honors it.
  - SecStr migration -- RESOLVED 2026-04-17 (OI-0057-003): password fields are `Option<SecStr>` across `ExtractionOptions`, `CompressionOptions`, and the UnRAR/WinRAR wrappers.
  - True streaming -- **DEF-004 closed 2026-09-05** (AD-0035 amendment): every backend delivers payload bytes to a caller-supplied sink without a full-entry buffer or tempfile, satisfying the revised criterion. The non-libarchive pull API still buffers and wraps in `Cursor`; that is its documented cost, not an open deferral.
  - ZIP modification reliability -- OI-025-001/OI-025-002 resolved 2026-04-14 (metadata and compression settings preserved via `ModificationOptions`); DEF-005's residual caveats were accepted on 2026-09-03 (see `Limitations.md` §2).
  - Creation progress callbacks (OI-025-003) -- RESOLVED: per-entry progress invoked with `total=None` (AD 0021).
  - Unknown-stub SFX scanning (OI-027-001) -- RESOLVED, then **superseded 2026-08-16 (R0070-0076):** unknown stubs are rejected at Stage 1 rather than proceeding to the signature scan. See SCN-SFX-08 in `docs/architecture/scenario-matrix.md`.
  - `ModificationOptions` -- all fields honored: `create_backup`/`backup_suffix` via `modify_with_options()` (AD 0020); `preserve_metadata` preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries via metadata-aware add helpers (OI-0065-002 resolved); with preservation enabled, retained directories keep modification time and Unix permissions subject to source/writer support; directory access/creation times are not replayed. `compression` overrides recreation settings (OI-025-001 resolved 2026-04-14).

## Handoff Readiness Checklist

- [x] Structural skeleton compiles and tests pass (`cargo test`)
- [x] Local smoke path runs (full test suite, 867+ tests)
- [x] Examples exist (`examples/` -- 8 examples)
- [x] Benchmarks exist (`benches/` -- 4 registered benchmark suites, checked 2026-10-19)
- [x] API documentation available (`cargo doc --open`)
- [x] Contract documents exist (6 files at `specs/001-unified-archive/contracts/`: archive, inspection, extraction, progress, streaming, errors). Archive-level integrity coverage added 2026-04-13 (`calculate_archive_crc`, `calculate_manifest_digest`, `calculate_manifest_summary`); other content reconciled in IIR-001.
- [x] Stub manifest complete (**Updated 2026-10-19:** 8 entries documented; 7 closed — DEF-001 and DEF-003 through DEF-008 — with only DEF-002 open)
- [x] Implementation slice checklists cover all mandatory scenarios
- [x] Phase-state and status synchronized to this baseline (synced 2026-04-13 — see IIR-001 closure notes)

## Linked Design Change Records

~~None (initial baseline).~~ — **Corrected 2026-10-09.** This is no longer the initial baseline, and
the section was never re-linked after the records store moved to `docs/records/`.
`docs/project/phase-state.yaml`'s `design.closed_change_records` lists fifteen closed records
(DCR-001 through DCR-015) and is the catalogue; this list is the subset that reaches *this
document's own text*:

- **DCR-015** (landed 2026-09-01, amended 2026-09-05) — in-place offset opens for ZIP, RAR and 7z,
  with libarchive-backed payloads staging by decision. It is why the in-place `open_at_offset`
  exclusion in `### Out-of-Scope` is narrowed rather than flat, and why the DEFERRED item note no
  longer calls that path a future item.
