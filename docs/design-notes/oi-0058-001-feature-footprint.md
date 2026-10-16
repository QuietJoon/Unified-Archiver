---
type: Design Note
title: "OI-0058-001 — Feature-first footprint split & facade crates: cons / pros"
description: "Status: Stage 1 landed 2026-09-07, after the v0.4.0 tag, and is unreleased; Stage 2 (facade crates) parked."
tags: [design-note, ADR-0058, OI-0058-001]
timestamp: 2026-04-29T00:00:00Z
status: active
---

# OI-0058-001 — Feature-first footprint split & facade crates: cons / pros

**Status:** partly superseded. Stage 1 (the feature split sketched below) landed 2026-09-07 — see AD-0058's 2026-09-07 amendments. No release carries it yet: `v0.4.0` was tagged on 2026-08-20, before it landed. Only Stage 2 (facade crates) is still parked, by the 2026-09-02 owner ruling. The pros/cons below are kept as the pre-implementation record.

## Problem (one sentence)
Before AD-0058 Stage 1, read-only consumers of the crate paid the full dependency cost (libarchive, RAR, the sevenz reader, modify, SFX, …) because operation families and backend formats were not feature-gated. Resolved 2026-09-07: `read` + `zip-read` (the `read-minimal` profile) measured 577,784 bytes stripped against 1,897,112 for `full`, in AD-0058's "Stage 1 complete" amendment. The crate counts once quoted beside those sizes were withdrawn by its 2026-09-09 amendment as not reproducible under any single stated method; that amendment names `cargo tree --edges normal` as the measure future footprint claims in that record should use (34 unique crate names for `read,zip-read`).

## Sketch of the chosen plan (per AD 0058)
Stage 1 — feature flags only, single crate:
- functional: `read`, `integrity`, `create`, `modify`, `full`
- format/backend: `zip-read`, `zip-write`, `zip-crypto`, `sevenzip`, `rar-support`, `libarchive`, `sfx` (as shipped; AD-0058's table wrote this one `rar`)

Stage 2 — facade crates: `unified-archive-core`, `unified-archive-read`, `unified-archive` (full).

## Pros
- Read-only path drops sevenz writer, RAR FFI, libarchive C library, full mmap-cache stack — measurable binary-size + build-time cut for the common consumer profile.
- Build-time native-dep elimination: a `read`-only build needs no C toolchain at all when `libarchive` and `rar-support` are off.
- Forces a long-lived multi-profile test matrix in CI, floored at `--features read,zip-read` — not a no-features build, which `lib.rs` rejects with `compile_error!`. As shipped: six profile lanes plus five per-feature isolation lanes in `scripts/release-gate.sh`. Bugs that hide behind `--all-features` (still the `test-all-features` lane) get caught.
- Aligns the crate with the rust-ecosystem norm (`tokio`, `serde`, `reqwest`) where consumers opt in to surface area.

## Cons
- Feature-gating spreads `#[cfg(feature = "...")]` across every module; the crate has historically used per-backend match arms in extraction.rs / inspection.rs / etc. — every match becomes a `match … #[cfg(feature)]` ladder. Maintenance load is real.
- The trait-based dispatch (`ReadBackend`) helps with the read side but not with the write/modify side, where the enum dispatch is still per-variant. Footprint split gates whole variants behind features — so the enum becomes feature-conditional, which is awkward for downstream pattern-matching.
- D2 (Archive god-object split) needs to land first or feature gating fights with mode discrimination — a `v2-api`+feature-gates combinatorial explosion in CI.
- Facade crates require a release coordination story (semver across three crates moving in lockstep). The current single-crate workflow is simpler.

## Sequencing (when this work is woken up)
1. Land D2 (Phase 8 of the deferred-OI-closure plan) so each mode lives in its own type and the feature gates only need to choose `pub use ReadArchive` vs `pub use ReadArchive + WriteArchive + ModifyArchive`.
2. Stage 1 functional features: 1 day per feature for the gating boilerplate + CI matrix.
3. Stage 1 format features: 0.5–1 day per backend (mostly cfg-gating the backend module + match arms).
4. Measure (`cargo bloat`, `cargo build --timings`) before flipping default features.
5. Stage 2 facade crates: 1 week of release-coord setup, mostly in CI/docs.

Total effort estimate: 2–3 weeks for Stage 1, ~1 week for Stage 2.

## Why this isn't an ADR
AD 0058 already captured the policy. This design note records the cons/pros so the next planning round doesn't have to re-derive them. The actual decision (start now vs. wait until D2 lands) is the user's call.
