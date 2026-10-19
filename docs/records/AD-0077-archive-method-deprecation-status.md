---
type: ADR
title: "AD 0077: Archive method deprecations have landed; removal remains gated"
description: "Corrects AD-0053's final migration-status clause: 65 Archive methods are deprecated for 0.5.0, while the type itself is not. Five missing v2 counterparts and release sequencing still prevent removal."
tags: [decision, ADR-0077, ADR-0053, project-control, api]
status: active
---

# AD 0077: Archive method deprecations have landed; removal remains gated

## Status

Recorded 2026-10-19 under ticgit `d0c6d813`. This corrects implementation status,
without choosing an API or a removal release. AD-0053 is 512 lines and pinned
shrink-only; the amendment-cap rule in `docs/records/README.md` requires this
focused record. AD-0053 and its decision-lifecycle status remain unchanged.

## Correction

AD-0053's final amendment, under **What remains of the migration**, says that
`Archive` carries no `#[deprecated]` yet and uses that as the reason not to remove
the facade. The amendment landed in `015ad6c` on 2026-09-10 at 21:48:36 +09:00.
Its descendant `a4c51db`, at 22:48:39 the same day, added per-method deprecations.

The distinction matters: `pub struct Archive` still has no type-level deprecation,
but 65 of its 70 public methods carry `#[deprecated(since = "0.5.0", ...)]` with
their v2 replacements. The literal claim about the type is true; the operative
claim that the deprecation work remains undone is false.

These attributes are implemented for the unreleased 0.5.0 window. `Cargo.toml`
still says 0.4.0, so their presence does not establish that a deprecation release
has shipped. The requirement to deprecate and remove in different releases still
applies; this correction does not authorize removal in 0.5.0.

## Remaining migration work

Five methods still have no v2 counterpart: `open_sfx_with_limits`,
`open_at_offset_with_limits`, `open_with_sfx_progress_and_limits`, `payload_access`,
and `commit_changes_with_warnings`. Ticket `7dd69d12-b8f8-49bf-bb89-aa8a5457780c`
owns the choice to add equivalents or deliberately retire those capabilities.
The facade must remain until that choice is resolved and the separate-release
sequencing condition is met. Step 4's conclusion survives; its old explanation
does not describe the current tree.

## Evidence

- `src/archive/facade.rs`: the deprecation overview, 65 attributes for 0.5.0,
  the unannotated `Archive` declaration, and the five named gaps.
- `015ad6c` and `a4c51db`: the record amendment followed by the method deprecations;
  `git merge-base --is-ancestor 015ad6c a4c51db` succeeds.
- `Cargo.toml` and `CHANGELOG.md`: current package version 0.4.0 and the
  unreleased 0.5.0 window.
- [AD-0053](AD-0053-r0068-group-d-architectural-pass-design-baseline.md): the
  governing migration baseline and its separate-release constraint.
