---
type: Skeleton Plan
title: "Structural Skeleton Plan (Retrospective)"
description: "This is a retrospective record."
tags: [project-control, ADR-0021, ADR-0020, ADR-0040, OI-0065-002]
timestamp: 2026-05-04T00:00:00Z
status: active
---

# Structural Skeleton Plan (Retrospective)

> This is a retrospective record. The structural skeleton is the working implementation itself.

- **Governing baseline ID:** BL-001-retroactive
- **Stub manifest version:** 1

## Repo / Workspace Layout

- **Repo layout:** Single crate at repository root
- **Packages / workspace members:** `unified-archive` (library crate, no workspace)
- **Binaries / processes:** None (library only)
- **Shared package directories:** N/A (single crate)
- **Contract / codegen output:** `specs/001-unified-archive/contracts/` (6 prose contract files)

See `docs/implementation/workspace-topology.md` for full directory tree.

## Generation Order (As Implemented)

The actual implementation followed this dependency order:

1. **Domain types:** `src/entry.rs`, `src/error.rs`, `src/format.rs` (ArchiveEntry, ArchiveError, ArchiveFormat)
2. **Native bindings:** `src/ffi/unrar.rs`, `src/ffi/libarchive.rs`, `build.rs`
3. **Safe wrappers:** `src/ffi/wrapper.rs`, `src/ffi/libarchive_wrapper.rs`
4. **Core facade:** `src/archive.rs` (Archive, ArchiveBackend, format detection, backend routing)
5. **Policy objects:** `src/options.rs`, `src/security.rs` (ExtractionOptions, CompressionOptions, ExtractionLimits)
6. **Operations:** `src/inspection.rs` -> `src/extraction.rs` -> `src/creation.rs` -> `src/modification.rs`
7. **Additional backends:** `src/ffi/piz_wrapper.rs`, `src/ffi/sevenz_wrapper.rs`, `src/ffi/zip_wrapper.rs`, `src/ffi/zip_writer.rs`
8. **SFX pipeline:** `src/sfx/detection.rs`, `src/sfx/signatures.rs`, `src/sfx/stub_types.rs`
9. **Streaming:** `src/streaming.rs`, `src/stream_crc.rs`
10. **Examples and tests:** `examples/`, `tests/`, `benches/`

## Local Execution Plan

- **Local run command:** `cargo test`
- **Smoke path:** Full test suite (867+ tests across unit, contract, and integration suites)
- **Backing services needed:** None (library crate; tests use archive fixtures)
- **Compose / equivalent:** Not needed

Additional local commands:
- `cargo clippy` — lint checks
- `cargo run --example inspect_archive -- <path>` — inspect any archive
- `cargo bench` — performance benchmarks

## Marker Plan

- **STUB markers:** None. Neither SCN-CRE-04 nor SCN-SFX-08 is deferred.
  Creation progress wiring was resolved by OI-025-003. SCN-CRE-04's
  [memory measurement](../implementation/creation-memory-measurement.md) found
  recursive ZIP/TAR memory growth with entry count; the general memory criterion
  remains unmet (ticket `4ef67d2e`) and is not core-verified. SCN-SFX-08 is shipped
  and core-verified as Stage-1 rejection of unknown stubs.
- **Deferral history:** the eight markers in `docs/project/stub-manifest.md`
  include closed and accepted work; they are not eight active deferrals:
  - `open_at_offset` — SFX offset-based opening shipped; conditional staging remains an accepted behavior.
  - `split_size` — Multi-part archive creation
  - Secure password storage — DEF-003 closed 2026-04-17; the current `Password` newtype owns `SecStr`.
  - True streaming extraction — **DEF-004 closed 2026-09-05** (AD-0035 amendment, `1f1cdd7`): every backend streams payloads to a caller-supplied sink via `stream_payload_to_sink_by_listing_id`; ZIP/7z/RAR still buffer for the separate `extract_to_stream` pull API.
  - ZIP modification reliability
  - Creation progress callbacks (OI-025-003) — RESOLVED: cumulative bytes reported during entries in 64 KiB chunks with `total=None` (AD 0021); this does not establish the large-data memory criterion.
  - Unknown-stub SFX scanning (OI-027-001) — RESOLVED, then **superseded 2026-08-16 (R0070-0076):** unknown stubs are rejected at Stage 1 rather than proceeding to the signature scan. See SCN-SFX-08 in `docs/architecture/scenario-matrix.md`.
  - `ModificationOptions` (AD 0020) — all fields honored: `create_backup`/`backup_suffix`, `preserve_metadata` (modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries — OI-0065-002 resolved; retained directories keep modification time and Unix permissions when preservation is enabled, subject to source/writer support; directory access/creation times are not replayed), `compression` override
- **Current scope and caveats:**
  - `open_at_offset` first tries eligible ZIP, RAR and 7z payloads in place behind
    executable filenames, subject to signature/offset checks. Libarchive-backed
    payloads and declined inputs stage a temporary copy under the AD 0040 ceiling.
    `open_sfx()` uses the same routing. The ceiling bounds only a copy, and
    `payload_access()` reports the selected route.
  - DEF-004 is closed as above; `extract_to_stream` buffering on ZIP/7z/RAR is a
    documented pull API cost. Split creation (DEF-002) remains deferred, but its
    option is visible through the public read-only `CompressionOptions::split_size()`
    accessor: the field is crate-private, has no setter, and any internally
    constructed `Some(_)` is rejected with `OperationBlocked`. Secure password
    storage is implemented, not a hidden deferral.

## Risks and Mitigations

| Risk | Mitigation |
|---|---|
| UnRAR wchar_t mismatch on Linux | Primary target is macOS; Linux testing deferred (IG-020-003) |
| ZIP modification unreliable via libarchive | Some test scenarios ignore-gated; planned fix: use zip-crate-native pipeline. `ModificationOptions` fully honored: backup, metadata preservation (OI-025-001/002 resolved), and compression override all functional via `modify_with_options()` (AD 0020) |
| extract-to-memory uses temp files for UnRAR | Libarchive reads directly into buffer; UnRAR uses temp files via FFI callbacks |
| Native backends buffer full entries in memory | ZipReader (since DCR-009 the one ZIP reader, for encrypted and unencrypted archives) and SevenZ decode the whole entry into memory (not temp files), then wrap the buffer in a Cursor; distinct from UnRAR's temp-file approach. A caller's byte cap is checked against the entry's declared size before the buffer is filled |
| Non-libarchive streaming wraps buffer in Cursor | Libarchive backends truly stream; ZipReader and SevenZ (decoded in memory) and UnRAR (staged to a temp file, then read back into memory) hold the whole entry, then wrap it in a Cursor. That is the documented cost of the `extract_to_stream` pull API; the DEF-004 sink route streams on every backend |
