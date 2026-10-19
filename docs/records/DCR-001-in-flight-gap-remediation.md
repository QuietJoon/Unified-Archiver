---
type: DCR
title: "Design Change Record"
description: "Approved."
tags: [change, DCR-001]
timestamp: 2026-04-13T00:00:00Z
status: active
---

# Design Change Record

- **DCR ID:** DCR-001
- **Date:** 2026-04-13
- **Title:** In-flight gap remediation (OI-025-003 progress wiring, OI-026-004 RAR concurrency, OI-027-001 unknown-stub SFX, OI-025-003 ModificationOptions wiring)
- **Status:** approved

## Trigger

- **User request:** "Resolve In-flight gaps at first, and Documentation drift" (2026-04-13).
- **Evidence:** `phase-state.yaml` recorded `implementation.status: complete_with_gaps` against BL-001-retroactive with five tracked open issues (OI-025-001/002/003, OI-026-004, OI-027-001) and one documentation-drift item (missing contracts for `calculate_archive_crc`/`calculate_manifest_digest`).

## Change summary

Closed the documentation-drift item and four of the five in-flight gap categories through the staged remediation plan captured with this DCR:

- **Phase A.1 — OI-027-001:** Unknown-stub SFX scanning. `StubType::detect()` now returns `Ok(StubType::Unknown)` for unrecognized executables; `detect_sfx()` continues to the signature scan instead of bailing at Stage 1.
- **Phase A.2 — OI-026-004:** RAR concurrent-call serialization. Added a process-wide `Mutex<()>` (`UNRAR_LOCK`) in `src/ffi/wrapper.rs`, scoped per `unsafe` block to avoid re-entrant deadlocks. Validated by `tests/integration/concurrency.rs::test_concurrent_rar_open_and_list` (8 threads × 20 iterations).
- **Phase A.3 — Documentation drift:** Added "Archive-level integrity" section to `specs/001-unified-archive/contracts/inspection.md` covering `calculate_archive_crc`, `calculate_manifest_digest`, `calculate_manifest_summary`. Cross-referenced from `docs/architecture/rough-schema.md`. Ticked the previously-open "phase-state synchronized" item in `design-baseline.md`.
- **Phase B.1 — OI-025-003 (creation progress):** Wired `CompressionOptions.progress` into both ZIP and libarchive creation backends. Per-entry granularity (matching extraction). `ControlFlow::Break` surfaces as `ArchiveError::format(_, "Creation cancelled by user")`. Verified by `tests/creation_progress_test.rs`.
- **Phase B.2 — OI-025-003 (modification options):** Added `Archive::modify_with_options(path, opts)` as an additive public method; existing `Archive::modify(path)` unchanged. `commit_changes()` now honors `ModificationOptions::create_backup` + `backup_suffix` (writes a sidecar copy before atomic rename). Verified by `tests/modification_options_test.rs` (4/4 passing).

OI-025-001 (compression-setting preservation) and OI-025-002 (per-entry metadata preservation) were resolved on 2026-04-14: `ModificationOptions.compression` overrides archive recreation settings; `commit_changes()` preserves timestamps and permissions via `add_file_from_data_with_metadata()`. Phase C is now complete.

## Classification

- **Type:** Correction (in-flight gap remediation against an approved retroactive baseline) + contract correction + additive API extension.
- **Earliest affected design phase:** 2 (Ownership, Persistence, Files, and Contracts) — the additive `modify_with_options` API and the `inspection.md` integrity section update.
- **Earliest affected implementation phase:** Existing implementation (Phase 6 in `phase-state.yaml`) — non-breaking changes only.
- **ADRs required:** Yes — three new ADRs:
  - `AD-0019-unrar-process-wide-mutex.md`
  - `AD-0020-additive-modification-options-extension.md`
  - `AD-0021-per-entry-creation-progress.md`

## Impacted artifacts

| File / Document | Why impacted |
|---|---|
| `src/sfx/stub_types.rs`, `src/sfx/detection.rs` | Phase A.1 — unknown-stub continuation |
| `src/ffi/wrapper.rs` | Phase A.2 — `UNRAR_LOCK` mutex |
| `src/creation.rs`, `src/ffi/zip_writer.rs`, `src/ffi/libarchive_wrapper.rs` | Phase B.1 — progress callback wiring |
| `src/archive.rs`, `src/modification.rs` | Phase B.2 — `modify_with_options`, backup-on-commit |
| `tests/creation_progress_test.rs`, `tests/modification_options_test.rs` | New regression suites |
| `tests/integration/concurrency.rs` | New `test_concurrent_rar_open_and_list` |
| `specs/001-unified-archive/contracts/inspection.md` | Phase A.3 — archive-level integrity section |
| `specs/001-unified-archive/contracts/archive.md` | Phase B.2 — document `modify_with_options` and `ModificationOptions` |
| `docs/architecture/rough-schema.md` | Cross-reference to integrity contract |
| `docs/architecture/verification-matrix.md` | SCN-CRE-04, SCN-SFX-08, RAR concurrency rows updated |
| `docs/records/0019-…/0020-…/0021-…` | New ADRs |
| `docs/records/README.md` | Index entries for ADRs 0019–0021 |
| `docs/project/stub-manifest.md` | DEF-006 → Closed; DEF-007 → Closed; DEF-008 → Closed (2026-04-14) |
| `docs/project/implementation-impact-report.md` | Drift rows closed; in-flight items moved to "Closed" |
| `docs/project/design-baseline.md` | Phase-state checkbox ticked |
| `docs/project/phase-state.yaml` | `implementation.notes` reflects closed gaps |
| `docs/project/status.md` | Refreshed to current state |
| `docs/project/open-issues.md` | OI-026-004 and OI-027-001 → RESOLVED; OI-025-003 → RESOLVED (2026-04-13) for wiring portion; OI-025-001/OI-025-002 → RESOLVED (2026-04-14) — `preserve_metadata` preserves timestamps and Unix permissions and `compression` overrides recreation settings. |

## Impacted slices

- **Blocked slices:** None.
- **Allowed parallel slices:** All. Implementation work continues against the approved baseline; this DCR records correction-only changes that are individually mergeable and non-breaking for downstream callers.
- **Re-sync required?** No. Existing implementation phase advances against the same baseline; phase-state remains BL-001-retroactive with reduced-gap notes.

## Required actions

- [x] Update `phase-state.yaml` (close gaps in `implementation.notes`; record DCR-001 in `design.open_change_records` while open, then clear on closure)
- [x] Update `status.md` to reflect resolved gaps
- [x] Regenerate downstream docs that referenced the closed gaps (verification-matrix, stub-manifest, IIR-001)
- [x] Create ADRs 0019–0021
- [x] Update `implementation-impact-report.md` (Closed rows for the addressed items; new IIR-002 if Phase C lands)

## Resolution

- **Decision:** Approved. All phases (A, B, C) of the remediation plan are merged.
- **Approval:** User-approved on 2026-04-13 (plan cuddly-wibbling-gray).
- **Closed date:** 2026-04-13 (Phases A + B); 2026-04-14 (Phase C — OI-025-001/002 resolved).

## Amendment (2026-10-09, ticgit `d81bc2ef` — the closure is recorded here, not rewritten above)

**DCR-001 is closed.** The `design-first-architecture` skill's change-control reference gives
closing a DCR four steps: flip the body `Status:` to `closed` and fill its `Closed date:`, remove
the id from `design.open_change_records`, reset `design.rewind_required_to_phase` to `null`, and
drop the slices it named from `implementation.blocked_slices`. Three were carried out —
`docs/project/phase-state.yaml` lists DCR-001 under `design.closed_change_records` with
`open_change_records: []` and `rewind_required_to_phase: null`, and the Impacted slices section
above already reads "**Blocked slices:** None." Only the `Status:` flip was missed, and the
Resolution section above carries its evidence: "**Decision:** Approved. All phases (A, B, C) of
the remediation plan are merged." beside "**Closed date:** 2026-04-13 (Phases A + B); 2026-04-14
(Phase C — OI-025-001/002 resolved)." A filled closed date next to `Status: approved` is
self-contradictory inside one record.

**The `Status:` line above is deliberately not edited, and a second surface also lags.** Record
bodies in this store are content-immutable, so the correction is this section rather than a rewrite
of the token. A reader who greps that line finds `approved`; so does this record's frontmatter
`description:`, which reads "Approved." Both are lagging tokens and this amendment is the later
statement. `index.yaml`'s `status:` answers a different question — the decision lifecycle rather
than the change record's open/closed state — and is left as found.

**Scope.** This settles DCR-001 only. DCR-002 through DCR-015 carry no body `Status:` line at all,
so their listing under `closed_change_records` is unverifiable from the records rather than
contradicted by them. That is an evidentiary gap, and not this amendment's subject.

## Amendment (2026-10-09, AD-0075 — the IIR-002 box named a report that is no longer owed)

The Required actions list above carries a ticked box: "Update `implementation-impact-report.md`
(Closed rows for the addressed items; new IIR-002 if Phase C lands)". Its two halves came apart.
The first was performed — IIR-001 records this record's closures inline, in its own table. The
second was not: Phase C landed on 2026-04-14, the condition fired, and no successor report was ever
filed.

Under AD-0075 no successor report is owed. Opening a change record no longer obliges a numbered
impact report; design-change effect is recorded in the change record that caused it, and
`phase-state.yaml`'s `implementation.active_impact_report` names the single standing report rather
than pointing into a series. So the unfiled report is not a debt, and the box is accurate on the
half that was performed and void on the half that is no longer required.

The box itself is not edited — bodies in this store are content-immutable — so a reader who meets
it should take it as discharged by AD-0075 rather than as evidence that a second report exists.

## Amendment (2026-10-09, ticgit `3cb93b88` — the open-issues row's register, and the missing OI-0026-004 entry)

The Impacted artifacts row keyed `docs/project/open-issues.md` names five status flips:
"OI-026-004 and OI-027-001 → RESOLVED; OI-025-003 → RESOLVED (2026-04-13) for wiring portion;
OI-025-001/OI-025-002 → RESOLVED (2026-04-14) …". That file has never held any of the five ids,
and neither has `docs/project/open-issues-archive.md` — both spellings, `OI-026-004` and
`OI-0026-004`, return nothing from either. The flips happened; the row points at the wrong
successor file, and one of the five has no entry left anywhere.

**The path is a migration artifact.** The row named `reviews/Open_Issues.md` when it was written,
and still did at v0.1.1; a later path migration rewrote it to the live register. But
`reviews/Open_Issues.md`'s resolved entries never went to the live register — they went to
`docs/project/open-issues-resolved.md`, which says so in its own preamble: "Resolved entries moved
from `Open_Issues.md` on 2026-04-16 during ledger cleanup." Four of the five are there, condensed
one line per entry: `OI-0025-001`, `OI-0025-002`, `OI-0025-003` and `OI-0027-001`. Read the row's
register as `docs/project/open-issues-resolved.md`.

**`OI-0026-004` is the fifth, and it is in none of the three registers.** It is a hole in an
otherwise contiguous run — the same batch carries `OI-0026-001`, `-002`, `-003`, `-005` and
`-006` — and it reads as an entry lost at the 2026-04-16 cleanup rather than one never opened: the
row above flips its status, which presupposes an entry, and the Trigger section counts it among
"five tracked open issues". Nothing is reconstructed here, and nothing can be: Review 0026 is not
in the cold archive, so the `- **Source:**` provenance line that every entry in that batch carries
cannot be written for this one without inventing it.

**The resolution itself is intact, and that is what the id's citations resolve to.** Phase A.2
above records it, `AD-0019-unrar-process-wide-mutex.md` is its record and is `active` in
`index.yaml`, `UNRAR_LOCK` is in `src/ffi/wrapper.rs`, and
`tests/integration/concurrency.rs::test_concurrent_rar_open_and_list` still guards it. Two places
still cite the id as a tracker — `index.yaml` lists it under both AD-0019 and AD-0031, and AD-0031
names "OI-0026-004 (RAR)" among the canonical trackers whose existence made cross-document caveat
deduplication unnecessary. Both are sound as pointers to this record and to AD-0019, and AD-0031's
ruling does not turn on there being a register row; neither is edited.

## Amendment (2026-10-19, ticgit `4ad2c177` / `e9fe0f07` — migrated record and index paths)

Two adjacent Impacted artifacts rows above retain incomplete paths from the 2026-07-23
consolidation. Read `docs/records/0019-…/0020-…/0021-…` as these three records, already named
unambiguously in this DCR's Classification section:

- [`AD-0019-unrar-process-wide-mutex.md`](AD-0019-unrar-process-wide-mutex.md)
- [`AD-0020-additive-modification-options-extension.md`](AD-0020-additive-modification-options-extension.md)
- [`AD-0021-per-entry-creation-progress.md`](AD-0021-per-entry-creation-progress.md)

`redirects.yaml` maps their former `docs/architecture/decisions/0019-…`, `0020-…` and
`0021-…` filenames to these `AD-` records. The similarly numbered `MADR-` records came from
`docs/decisions/` and are different decisions.

The next row's `docs/records/README.md` means the per-record catalogue, which now lives in
[`index.yaml`](index.yaml) (authoritative machine-readable entries) and [`index.md`](index.md)
(human-readable entries). Both contain AD-0019, AD-0020 and AD-0021; `README.md` explains the
store's conventions and points to those indexes. These are path corrections, not unfinished
re-sync work. The original table and earlier amendments remain unchanged.
