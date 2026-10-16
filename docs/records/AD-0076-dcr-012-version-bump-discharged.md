---
type: ADR
title: "AD 0076: the 0.4.0 bump DCR-012 prescribed was performed and tagged"
description: "Accepted (2026-10-16) — the focused record that carries DCR-012's next correction, since DCR-012 is pinned over the amendment cap; its ruling is untouched. The 0.3.1 → 0.4.0 bump DCR-012 prescribed was performed on 2026-08-17 under the owner ruling its own third amendment records, and v0.4.0 was tagged on 2026-08-20. DCR-012's frontmatter description still says that bump stays deferred; it summarises the record only through its pass-3 amendment, so this record is the current statement."
tags: [decision, ADR-0076, DCR-012, ADR-0047, ADR-0069, project-control, versioning]
status: active
---

# AD 0076: the 0.4.0 bump DCR-012 prescribed was performed and tagged

## Status

Accepted (2026-10-16). A focused record written under the amendment cap in
`docs/records/README.md`: DCR-012 is 685 lines with four `## Amendment` sections and is pinned
shrink-only in `scripts/doc-hygiene.sh`, so its next correction cannot be appended to it. DCR-012 is
not superseded — its ruling, the ordinal-free content-multiset digest encoding, stands — and its
`index.yaml` `status:` stays `active`.

Nothing about the crate is decided here. The deciding acts are the owner's 2026-08-17 version
ruling, which DCR-012 already records, and the 2026-08-20 tag (ticgit `804b6c30`). What this record
settles is which statement about them a reader should trust.

## The stale statement

DCR-012's frontmatter `description:` summarises the record through its pass-3 amendment and closes:

> only the prescribed 0.3.1 to 0.4.0 bump stays deferred to the owner.

That was the record's position at pass 3, and the body said the same: the pass-2 amendment's
section 4 is headed "The prescribed 0.3.1 → 0.4.0 bump has NOT been performed", and the pass-3
amendment says section 4 "stands unchanged and remains **OPEN**". Two later amendments, both headed
2026-08-17, never reached the description:

- **The owner's version ruling.** The amendment headed "owner ruled the version — bumped to 0.4.0"
  records the test the owner set — 0.3.2 for no interface change, 0.4.0 for a breaking one — and how
  it was applied. No `pub` item was added, removed or altered, but behaviour changed on types
  callers already hold: `ArchiveEntry::crc32` and `ArchiveEntry::permissions` report differently,
  and the digest methods return different values for duplicate-path archives. So `Cargo.toml` went
  to 0.4.0, and the changelog section was stamped `## [0.4.0] - 2026-08-17`.
- **Known Risk 4 discharged** (ticgit `26c1a983`). The AdvancedDeduplicator cross-repo check was
  performed, read-only, and found that nothing stored there was invalidated.

## What is the case on 2026-10-16

- `Cargo.toml` reads `version = "0.4.0"`. It is deliberately not moved further: the changelog's
  `[Unreleased]` section says the next release will be 0.5.0, and that `Cargo.toml` is left at
  0.4.0 rather than bumped ahead of that tag.
- `CHANGELOG.md` carries `## [0.4.0] - 2026-08-17`. Its `### Breaking` list opens with the
  content-multiset digest's changed value on duplicate-path archives, citing DCR-012 — the BREAKING
  entry DCR-012's "Observable Behaviour Change" section prescribed.
- `v0.4.0` is an annotated tag on `2c7f349`, tagged 2026-08-20. Ticket `804b6c30`, "0.4.0 is
  stamped in Cargo.toml and CHANGELOG.md but carries no tag", closed on it. No version of this crate
  has been published to a public registry, as the changelog's release-status block says.
- The rustdoc heading pass 2 quoted as naming a version that did not exist, on
  `content_digest_element` in `src/inspection.rs`, now reads "Encoding change in 0.4.0 (DCR-012)",
  and the same words head a section of `Archive::calculate_content_multiset_digest_and_size`'s
  documentation in `src/archive/facade.rs`. Both name a tagged version.

So the version-handling prescription in DCR-012's "Observable Behaviour Change" section is
discharged on both halves — the minor bump and the BREAKING changelog entry. The version-ruling
amendment's closing "No tag was created" was true when written and stopped being true when the tag
was made on 2026-08-20.

## Decision

1. **DCR-012's version-handling prescription is discharged.** Read the pass-2 amendment's section 4,
   and the pass-3 restatement of it, as overtaken by DCR-012's own version-ruling amendment and by
   the facts above. DCR-012's ruling is untouched.
2. **DCR-012's frontmatter `description:` is not edited here.** `docs/records/README.md` keeps a
   record's frontmatter `description:` in step with `index.yaml` where a supersession is recorded,
   and DCR-012 is not superseded. Record content is otherwise immutable, and the amendment cap
   closes the amendment route. DCR-001's 2026-10-09 amendment (`7dcbbc5`) took the same course with
   that change record's lagging `description:`, naming it rather than editing it. A reader who meets
   the deferred-bump clause should read it as the pass-3 summary it is, and look here. Whether it may
   be re-synced in place is left to the owner; see Alternatives considered.
3. **While that description stands, no index gloss is refreshed from it.** `docs/index.md` glosses
   DCR-012 as "Active", a hand-written status gloss, and that is correct; mirroring the description
   would install the deferred-bump clause in the index. That is the reason the 2026-09-20 pass gave
   for withholding the repair (`06424d3`).
4. **AD-0047 carried the same clause, and answers it itself.** Item 5 of its 2026-08-17 pass-2
   amendment — "**Unreleased.** `Cargo.toml` still reads `version = "0.3.1"`" — and its pass-3
   amendment's "Item 5 stands" are overtaken by the same facts. AD-0047 had room for one more
   amendment, so its own 2026-10-16 amendment records the bump and the tag, and it is now at the
   400-line cap. Naming it here means a search of the record store for either id finds this record.

## Consequences

- DCR-012 is unchanged: 685 lines, four amendments, exactly its pin. The `doc-hygiene` lane's R2
  check is not engaged.
- `docs/records/index.yaml` registers this record with `mentions:` back to DCR-012, as the amendment
  cap prescribes. DCR-012's own catalogue entry, its title line in `index.md`, and its
  `docs/index.md` gloss are unchanged.
- Not fixed here: the defect class `06424d3` named. On that commit's reading of the README, a record
  superseded in part by its own amendment owes no `description:` sync, so its summary drifts, and no
  document records the supersession in a structured field. A structured supersession relation would
  be a change to the record store, not a correction of one record.

## Alternatives considered

**Edit DCR-012's frontmatter `description:` in place.** Not taken here. It would add no line and no
amendment, so the cap's counters would not see it, but the README ties a frontmatter sync to a
recorded supersession, and DCR-012 is not superseded. Of the three `description:` changes to an
existing record in `git log -p -- docs/records/`, two summarise an amendment added in the same
commit (`4f521e0`, `6046cbc`). The third, `c419c69` (2026-09-08), refreshed AD-0058's
`description:` and body `Status:` line in place to catch up with amendments committed the day
before, treating both as maintained trust markers. That catch-up predates the cap (`5ec1121`,
2026-09-13) and has not been repeated since: `7dcbbc5` found DCR-001's `description:` lagging and
named it rather than editing it, and the 2026-09-20 pass (`06424d3`) withheld index repairs rather
than copy a lagging description. Whether a pinned record's summary may be re-synced in place is the
owner's question; this record does not answer it.

**Record this as a DCR.** Rejected, for the reason AD-0075 gives: the README describes a DCR as a
delta pointer "paired with an AD amendment", and nothing about the system's design changes here.
AD-0069 and AD-0075 are the precedents: records about how this repository keeps its records, kept
as ADs.

## Verification

Checked 2026-10-16 against the working tree:

- `grep '^version' Cargo.toml` → `version = "0.4.0"`.
- `git cat-file -t v0.4.0` → `tag`; `git rev-list -n 1 v0.4.0` →
  `2c7f3496499e413777b8ef9cfa6d4bb84b6ba23e`; the tagger date is 2026-08-20.
- `grep '^## \[0.4.0\]' CHANGELOG.md` → `## [0.4.0] - 2026-08-17`.
- DCR-012: `grep -c '^## Amendment'` → 4 and `wc -l` → 685, matching its pin in
  `scripts/doc-hygiene.sh`.
- AD-0047: `grep -c '^## Amendment'` → 4 and `wc -l` → 400.
- `git log -p -- docs/records/`, filtered to `^-description:`, lists only `4f521e0`, `6046cbc`
  and `c419c69`.
