---
type: Status
title: "Project Status"
description: "Design baseline ID: BL-001-retroactive"
tags: [project-control, ADR-0019, ADR-0021, ADR-0020, ADR-0040, DCR-001, OI-0057-003]
timestamp: 2026-04-30T00:00:00Z
status: active
---

# Project Status

## Active Baseline
- Design baseline ID: BL-001-retroactive
- Baseline status: approved
- Stub manifest version: 1

## Design Track
- Current phase: 5 (Design Validation and Handoff)
- Highest completed phase: 5
- Open change records: none
- Closed change records: ~~DCR-001 (in-flight gap remediation, 2026-04-13)~~ — **Corrected 2026-10-09:** DCR-001 through DCR-015, per `docs/project/phase-state.yaml`'s `design.closed_change_records`, which is the source of truth for this field; this mirror lagged it. DCR-002 through DCR-015 carry no body `Status:` line, so their closure is unverifiable from the records rather than contradicted by them — see `docs/records/AD-0075-change-records-carry-their-own-impact.md`.
- Rewind required to phase: n/a
- Summary: All design-first-architecture artifacts created retroactively. Phases 0–3 and 5 structurally complete; Phase 4 (skeleton generation) retroactively satisfied by existing implementation. ADRs 0019–0021 added under DCR-001 to record the architectural decisions taken during in-flight gap remediation (UnRAR mutex; additive `modify_with_options`; per-entry creation progress).

## Implementation Track
- Current phase: 6 (complete with diminishing gaps)
- Highest completed phase: 6
- Synced baseline ID: BL-001-retroactive
- Sync status: synced
- Blocked slices: none
- Allowed parallel slices: none listed (`allowed_parallel_slices: []` in `phase-state.yaml`; no open change records)
- Summary: All five user stories implemented. DCR-001 closed Phases A+B on 2026-04-13:
  - **OI-027-001 RESOLVED** (Phase A.1): unknown-stub SFX scanning proceeded to the signature scan instead of bailing at Stage 1. SCN-SFX-08 → Covered. **Superseded 2026-08-16 (R0070-0076):** the decision was reversed — an `Unknown` stub is now rejected at Stage 1 and `detect_sfx` returns `not_sfx()` before the scan. SCN-SFX-08 is now the *rejection* scenario and remains Covered; see `docs/architecture/scenario-matrix.md` and `docs/records/AD-0060-r0070-broad-modular-triage-closure.md`.
  - **RAR concurrency serialization RESOLVED** (Phase A.2): UnRAR FFI calls serialized behind a process-wide `UNRAR_LOCK` mutex (AD 0019). Concurrent RAR access from caller threads is now safe.
  - **Documentation drift CLOSED** (Phase A.3): archive-level integrity contract section added to `inspection.md`; rough-schema cross-reference added; design-baseline phase-state checkbox ticked.
  - **OI-025-003 RESOLVED** (Phases B.1 + B.2): `CompressionOptions.progress` wired through both creation backends per-entry (AD 0021). `ModificationOptions::create_backup` + `backup_suffix` honored via new `Archive::modify_with_options(path, opts)` (AD 0020).
  - **OI-025-001 RESOLVED** (2026-04-14): `ModificationOptions.compression` overrides archive recreation settings; `commit_changes()` uses caller-supplied compression level and password.
  - **OI-025-002 RESOLVED** (2026-04-14): `commit_changes()` preserves modification time and Unix permissions via `add_file_from_data_with_metadata()` on both ZipWriter and LibarchiveArchive backends. `preserve_metadata` flag is now functional.
  - **DEF-006 Closed**, **DEF-007 Closed**, **DEF-008 Closed** (2026-04-14) in stub manifest.

  Remaining tracked gaps:
  - DEF-002 (split creation), ~~DEF-004 (true streaming for non-libarchive backends)~~, ~~DEF-005 (some ZIP modify edge cases)~~ — out-of-MVP-scope and tracked as DEFERRED. **DEF-004 closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`):** every backend delivers payloads to a caller-supplied sink through `stream_payload_to_sink_by_listing_id`; `extract_to_stream` still buffers into a `Cursor` on ZIP, 7z and RAR as its documented pull API cost. **DEF-005 struck 2026-09-03 (owner ruling):** its three remaining caveats are decided rather than pending — ZIP64 above 4 GiB is an accepted permanent caveat, encrypted-ZIP re-encryption is rejected, and crash-recovery journaling is settled by the tempfile + atomic-rename design — so the remainder is a standing caveat list against the libarchive rewriter (AD-0071) rather than out-of-scope work; see `docs/project/stub-manifest.md` and `Limitations.md` §2. DEF-001 (`open_at_offset`) closed 2026-04-18 (tempfile-backed implementation; see AD 0040) — **superseded 2026-09-01 (DCR-015):** ZIP, RAR and 7z now read the payload in place; only the TAR/ISO arms stage a copy. DEF-003 (SecStr migration) closed 2026-04-17 (OI-0057-003).

## Immediate Next Actions
- No critical Phase C gaps remain. Current follow-up work is tracked in TicGit and [`docs/backlog.md`](../backlog.md); release scope and version planning follow `CHANGELOG.md`'s Unreleased section.

## Supporting Artifacts
- Local run / bootstrap notes: `docs/architecture/bootstrap-config.md`
- Active impact report: `docs/project/implementation-impact-report.md` (IIR-001) — drift items closed; in-flight gap rows now reflect Phase A+B closures.
- Design change records: ~~`docs/records/DCR-001-in-flight-gap-remediation.md`~~ — **Corrected 2026-10-09:** `docs/records/`, catalogued in `docs/records/index.yaml`; DCR-001 is the first of fifteen, not the only one.
- New ADRs: `docs/records/AD-0019-unrar-process-wide-mutex.md`, `docs/records/AD-0020-additive-modification-options-extension.md`, `docs/records/AD-0021-per-entry-creation-progress.md`
- Source-of-truth table: N/A (single-crate library; the design-first-architecture skill marks this artifact "multi-binary only").
