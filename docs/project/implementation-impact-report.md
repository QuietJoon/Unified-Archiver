---
type: Impact Report
title: "Implementation Impact Report"
description: "Related DCR(s): none (this is the initial impact report for the retroactive baseline)"
tags: [project-control, ADR-0040, ADR-0021, ADR-0019, ADR-0018, DCR-001, OI-0057-003]
timestamp: 2026-04-13T00:00:00Z
status: active
---

# Implementation Impact Report

- **Report ID:** IIR-001
- **Date:** 2026-04-13
- **Related DCR(s):** none (this is the initial impact report for the retroactive baseline)
- **Prepared by:** Documentation reconciliation pass

## Baseline comparison

- **Previous synced baseline ID:** (none — initial retroactive baseline)
- **New active baseline ID:** BL-001-retroactive
- **Previous stub manifest version:** (none)
- **New stub manifest version:** 1

## Context

The project was implemented before the design-first-architecture skill was applied. All design artifacts (Phases 0–5) were created retroactively to describe the as-built system. As a result, `phase-state.yaml` records:

- `design.status: approved_with_acknowledged_drift`
- ~~`implementation.sync_status: synced_with_documentation_drift`~~ — **Corrected 2026-10-09
  (ticgit `ff64c3bf`):** the key reads `sync_status: synced`, and has read `synced` in every
  revision of `phase-state.yaml`, including the one current when this report was written.
  `synced_with_documentation_drift` is not a value the key admits — the enumeration is
  `not_started | synced | partial | blocked` — so this was a misquotation when written, not
  later drift.
- `implementation.status: complete_with_gaps`

This report enumerates the gaps between the approved baseline and the current implementation/documentation so that future work has a structured ledger to close against.

## Slice impact

### Blocked slices

None. The implementation is complete for all in-scope MVP scenarios. No slice is blocked by this report.

### Allowed parallel slices

All slices are allowed in parallel — the implementation is complete. Reconciliation work listed below can proceed independently per area without cross-slice risk.

## Known implementation gaps (tracked as DEFERRED in stub manifest)

These gaps are explicitly out of MVP scope. They are architecturally present but not functionally complete. See `docs/project/stub-manifest.md` for manifest rows and `docs/project/open-issues.md` for issue references.

| DEF ID | Gap | Open Issue | Scenario | Status |
|---|---|---|---|---|
| DEF-001 | `Archive::open_at_offset` — tempfile-backed implementation (payloads ≤ AD 0040 ceiling materialized to temp before opening) | — | SCN-SFX-* open flow | **Closed 2026-04-18** (`open_sfx()` delegates here; remaining caveat is the payload-size ceiling documented in AD 0040). **Superseded 2026-09-01 (DCR-015):** ZIP, RAR and 7z read the payload in place, so the AD 0040 ceiling now binds only the TAR/ISO staging arms. |
| DEF-002 | `CompressionOptions::split_size` is reserved: crate-private with a public read-only accessor and no setter; any internally constructed `Some(_)` is rejected with `OperationBlocked` before a writer is reached (clarified 2026-10-19) | — | SCN-CRE-* split creation | Open |
| DEF-003 | Passwords stored in `Option<String>`; no SecStr | OI-0057-003 | All password scenarios | **Closed 2026-04-17** (password fields migrated to `Option<SecStr>`) |
| DEF-004 | ZIP, 7z and RAR still buffer then wrap in `Cursor` for `extract_to_stream`; every backend delivers payloads incrementally through `stream_payload_to_sink_by_listing_id` | — | SCN-EXT-* streaming | ~~Open~~ — **Closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`)**: the caller-supplied sink route meets the revised criterion; the pull API's buffering is a documented cost, not an open deferral. |
| DEF-005 | ZIP `commit_changes()` edge cases | — | SCN-MOD-* | ~~Open~~ (some ZIP-specific scenarios remain; OI-025-001/OI-025-002 resolved 2026-04-14) — **Closed 2026-09-03 (owner ruling):** the three remaining caveats are decided rather than pending — ZIP64 above 4 GiB accepted as a permanent caveat, encrypted-ZIP re-encryption rejected, crash-recovery journaling settled by the tempfile + atomic-rename design — so the remainder is a standing caveat list against the libarchive rewriter (AD-0071), not open work. See `docs/project/stub-manifest.md` and `Limitations.md` §2. |
| DEF-006 | `CompressionOptions::progress` not consumed | OI-025-003 | SCN-CRE-04 | **Closed 2026-04-13** (DCR-001 Phase B.1, AD 0021) |
| DEF-007 | `StubType::Unknown` scanning deferred | OI-027-001 | SCN-SFX-08 | **Closed 2026-04-13** (DCR-001 Phase A.1) — **superseded 2026-08-16 (R0070-0076):** unknown stubs are now rejected at Stage 1 rather than proceeding to the signature scan; see SCN-SFX-08 in `docs/architecture/scenario-matrix.md`. |
| DEF-008 | `ModificationOptions` fields not consumed | OI-025-003 | SCN-MOD-* | **Closed 2026-04-14** (DCR-001 Phases B.2 + C): all fields honored including `preserve_metadata` and `compression` |

Additional acknowledged implementation concerns:

- ~~**Concurrent RAR test flakiness**: UnRAR global state can cause concurrent test failures.~~ **Resolved 2026-04-13** (DCR-001 Phase A.2, AD 0019): `UNRAR_LOCK` process-wide mutex serializes all UnRAR FFI calls.
- **Standalone compression formats** (per AD 0018): `ArchiveFormat::Gzip`, `Bzip2`, `Xz` enum variants exist. Standalone compressed files (.gz/.bz2/.xz) are now supported via libarchive `format_raw` (OI-026-003 resolved); TAR compound formats continue to work natively.

## Known documentation gaps

These items are tracked independently of the implementation gaps and represent drift between written specifications/docs and the as-built code. They do not block implementation but should be reconciled in a future documentation pass.

| Area | Gap | Location | Status |
|---|---|---|---|
| Contract coverage | `calculate_archive_crc()`, `calculate_manifest_digest()`, and `calculate_manifest_summary()` public APIs are not referenced by any contract document. | `specs/001-unified-archive/contracts/inspection.md` | **Closed 2026-04-13** — "Archive-level integrity" section added with algorithm, determinism guarantees, and method-selection table. Cross-referenced from `docs/architecture/rough-schema.md`. |
| Contract coverage | `Archive::modify_with_options(path, opts)` and `ModificationOptions` field semantics not documented. | `specs/001-unified-archive/contracts/archive.md` | **Closed 2026-04-13** (DCR-001 Phase B.2) — new contract section + `ModificationOptions` honored-fields table. |
| Contract coverage | RAR thread-safety wording reflected the pre-mutex behavior ("caller must serialize"). | `specs/001-unified-archive/contracts/archive.md` | **Closed 2026-04-13** (DCR-001 Phase A.2) — wording updated to reflect process-wide `UNRAR_LOCK`. |
| Contract drift | Contract files have drifted from the implemented API in several places; reconciled partially during Review 041/042 review rounds but not exhaustively audited. | `specs/001-unified-archive/contracts/*.md` | Open |
| Architecture docs | Multiple architecture docs (scenario-matrix, verification-matrix, walkthroughs) contained stale status and assignments; partially reconciled during Reviews 041/042. | `docs/architecture/*.md` | Open |
| Baseline checklist | `design-baseline.md` "Handoff Readiness Checklist" still has the "phase-state synchronized" box unchecked pending full doc reconciliation. | `docs/project/design-baseline.md` | **Closed 2026-04-13** — checkbox ticked after archive-level integrity contract gap closed. |
| Decision records | New architectural decisions taken during in-flight remediation (UNRAR mutex, additive `modify_with_options`, per-entry creation progress) lacked ADRs. | `docs/records/` | **Closed 2026-04-13** (DCR-001) — ADRs 0019, 0020, 0021 added; index updated. |
| Project state | `phase-state.yaml`, `status.md`, and IIR-001 listed Phase A/B gaps as open after they had been resolved in code. | `docs/project/` | **Closed 2026-04-13** (DCR-001) — phase-state and status refreshed; IIR-001 closures recorded inline. |

## Required rewind

- **Earliest affected implementation phase:** None. No rewind required; implementation is complete.
- **Verification to rerun:** None required by this report. Existing test suite (`cargo test`, 867+ tests) passes against current code; partial/uncovered scenario status is already documented in `docs/architecture/verification-matrix.md`.
- **Docs to resync:** Items listed under "Known documentation gaps" above. These are tracked as ongoing reconciliation work, not as blocking rewinds.

## Immediate actions

| Item | Owner | Status |
|---|---|---|
| Close out scenario/contract drift for `calculate_archive_crc()` / `calculate_manifest_digest()` / `calculate_manifest_summary()` by adding them to `inspection.md` | Documentation maintainer | **Closed 2026-04-13** |
| Complete handoff checklist item "phase-state synchronized to this baseline" once contract drift is reconciled | Documentation maintainer | **Closed 2026-04-13** |
| Resolve OI-027-001 (unknown-stub SFX scanning) | Implementation slice owner | **Closed 2026-04-13** (DCR-001 Phase A.1) — **superseded 2026-08-16 (R0070-0076):** unknown stubs are now rejected at Stage 1 rather than proceeding to the signature scan; see SCN-SFX-08 in `docs/architecture/scenario-matrix.md`. |
| Resolve RAR concurrent-call stabilization | Implementation slice owner | **Closed 2026-04-13** (DCR-001 Phase A.2, AD 0019) |
| Resolve OI-025-003 (`CompressionOptions.progress` + `ModificationOptions` dead API) | Implementation slice owner | **Closed 2026-04-13** (DCR-001 Phases B.1 + B.2, ADs 0020 + 0021) |
| Resolve OI-025-001 / OI-025-002 (modification metadata/settings preservation) | Implementation slice owner | **Closed 2026-04-14** (DCR-001 Phase C): `commit_changes()` preserves modification time and Unix permissions, and honors compression overrides |
| Decide whether to promote any DEF entry into a subsequent MVP scope (requires new design change record if so) | Project lead | Open |

## Notes

- This report is the initial impact report for the retroactive baseline. ~~Subsequent reports should be filed when design changes are made (new DCRs), when implementation slices are rewound, or when new drift is discovered that affects the synced baseline version.~~
- ~~When a future design change record is opened, bump `phase-state.yaml` → `implementation.active_impact_report` to point at the new report ID.~~
- **Both clauses above are retired by AD-0075 (owner decision, 2026-10-09, ticgit `87391a80`).**
  Opening a change record does not oblige a new numbered report, and the fourteen reports not
  filed since 2026-04-13 are not a debt — the rule's trigger is a *future* change record, and
  DCR-001 carries this report's own date. `implementation.active_impact_report` names **this** report as
  the single standing one; it is not a cursor into a series and does not move when a change record
  opens or closes. Design-change effect on implementation is recorded in the change record that
  caused it, which is where DCR-001 through DCR-015 already put it.
- **This report is still live, and the methodology's own step is untouched:** once implementation
  has started, a change record's author updates *this* file, in place. What AD-0075 removed is the
  instruction layered on top — file a further numbered report, move a pointer key to it. An update
  with nothing to record is not an update, and none has been owed yet: the three answers above
  read "None", "All slices are allowed in parallel" and "None. No rewind required", and
  `phase-state.yaml`'s `blocked_slices`, `allowed_parallel_slices` and `rewind_required_to_phase`
  have not moved since 2026-04-13. If implementation reopens, this is the file that records it.
- One correction carried with that decision: DCR-001's Required actions list ticks a box promising
  a successor report once Phase C landed. Phase C landed on 2026-04-14 and the report was never
  filed. DCR-001 carries a dated amendment saying so, and that the box is discharged rather than
  satisfied.
