# Decision records

Single, unified store for all project decision records, consolidated 2026-07-23 from four
previously-separate stores (`docs/architecture/decisions/`, `docs/decisions/`,
`docs/project/design-change-records/`, and the `reviews/` DD-/IG- logs) whose numbering collided.

## Types & prefixes

- **AD-NNNN** — architecture decisions.
- **MADR-NNNN** — review-gate decisions, formerly `docs/decisions/`.
  The `MADR-` prefix resolves the old collision where e.g. `0013` named both an AD and a gate decision.
- **DCR-NNN** — design change records, delta pointers paired with an AD amendment.
- **DD-NNN-NNN** — legacy *accepted* review decisions (24), read-only.
- **IG-NNN-NNN** — legacy *rejected* findings with their rejection reasoning (24), read-only.

## Legacy DD-/IG- series

The DD-/IG- entries came from two prepend-ordered `reviews/` logs (`Decisions.md`,
`Ignores.md`) that were retired as a write-path on 2026-07-23, parked under `legacy/`, and
**split into one record file per entry on 2026-08-04** so every `index.yaml` id addresses a
real file. Bodies were preserved verbatim; only heading depth changed.

Read-only means read-only: do not open new DD-/IG- entries. New review dispositions are
AD-/MADR-/DCR- records. The original inclusion criteria are retained here because they still
describe what the two series contain, and because DD entries take precedence over IG entries
where the two conflict:

- **DD (accepted)** — recorded only for decisions that were high-impact (architectural,
  security, or breaking), non-obvious or disputed, or genuine trade-offs between viable
  alternatives.
- **IG (rejected)** — recorded only for rejections that were high-impact (issues that could
  seem critical but were rejected), non-obvious or disputed, or likely to recur. Rejections
  are generally more valuable to document than acceptances: they prevent re-litigation and
  explain why "obvious" fixes were skipped. Do not treat an IG record as settled forever —
  `IG-020-003` was formally reopened and fixed once its premise (no Linux support) expired.

## How to use

- [`index.yaml`](index.yaml) is the authoritative machine-readable catalogue (id, type, status,
  title, related review/OI ids, cross-record mentions). Reviewer tools should consult it first.
- [`redirects.yaml`](redirects.yaml) maps every old path to its new file for historical references;
  its `legacy_log_split:` section resolves DD-/IG- ids cited against the retired logs.
- Records are **content-immutable**: changes are appended as dated `## Amendment` sections; only
  IDs/paths were changed by the 2026-07-23 migration and the 2026-08-04 DD-/IG- split.
- **An unpinned record must stay below five `## Amendment` sections and at or below 400 lines.**
  The gate fails at the fifth amendment, not the sixth. Before adding a fifth amendment or
  exceeding 400 lines, write a new focused record, registered in `index.yaml` with a `mentions:` link back
  to the parent. The parent is not rewritten, not split, not deprecated, and its `index.yaml`
  `status:` does not change — this is a rule about where the *next* correction goes, nothing else.
  It is **not** a relaxation of content-immutability and it needed no new licence: the review gate's
  pairing rule has always offered two branches — "either (a) an update to the affected ADR(s) … or
  (b) a new ADR" — and this only fixes which branch applies above a threshold. Appending was never
  the sole legal channel; treating it as one is how `AD-0058` reached 1,262 lines and 14 amendments
  in eight days, with its operative specification buried in amendment 4 of 14 while its head still
  described the superseded plan.
  Six records were already over the cap on 2026-09-13 and are pinned, shrink-only, in
  `scripts/doc-hygiene.sh`, which enforces this as the release gate's `doc-hygiene` lane. The rule
  governs what is written from here on; nothing existing is rewritten to satisfy it.
- Resolved open issues are **not** records — they live in
  [`../project/open-issues-resolved.md`](../project/open-issues-resolved.md).

### Open-issue completion declarations (R1)

The 2026-10-19 R1 update removes keyword-based completion inference from
`scripts/doc-hygiene.sh`. Historical evidence, negation and another issue's state
must not decide whether an entry stays in the live register.

For an entry in `docs/project/open-issues.md` whose Status is `RESOLVED`, `CLOSED`,
`WONTFIX` or `DUPLICATE`:

- An unchecked box already records live work; no extra declaration is required.
- With no unchecked boxes, put exactly one declaration in the entry's header,
  beside Status and before its first subheading: `- **Outstanding:** none` or
  `- **Outstanding:** work: <concrete remaining obligation or ticket pointer>`.
- `none` means the author has checked all residual work, including obligations in
  prose. The entry is discharged and must move verbatim to
  `docs/project/open-issues-archive.md`, with its archive-index link updated.
- `work:` keeps an entry live even if its existing verification boxes all tick.
  It must name a nonempty obligation. Missing, duplicate or malformed declarations
  fail the gate; `none` also fails when an unchecked box contradicts it.

HTML evidence comments and fenced examples do not supply current declarations,
unchecked boxes or entry boundaries. Fields under historical Update sections do
not replace the current header. The gate checks structure; authors remain
responsible for checking that the declaration accounts for every obligation.
This keeps the existing status/checkbox signals and requires a declaration only
where they cannot distinguish completion from residual work. Merely narrowing
the old keyword scan would still misread negation and references to other issues.

The R1 baseline is zero exempt entries. Its introduction required no exemptions:
the four terminal entries then in the live register each had an unchecked box.
The R2 shrink-only record pins are unchanged. Run the structural regressions with
`python3 -B scripts/test_doc_hygiene.py` and the actual gate with
`bash scripts/doc-hygiene.sh`. The gate also runs those regressions before checking
the live register, so the new checker and its tests stay connected to the release lane.

### The two `status` fields

Two `status` fields exist in this store and they answer different questions. Audit tooling that
conflates them reports dozens of false contradictions.

- **`index.yaml` `status:`** is the record's *decision lifecycle*: `active` (the ruling still
  governs), `superseded` (a later record or a dated amendment replaced the ruling), `archived`
  (historical — the ruling is discharged, or was reversed with no single successor record to name;
  kept for provenance and audit). `archived` applies to **any** record type, not only the legacy
  DD-/IG- series that makes up most of its population: AD-/MADR- records whose subject is gone and
  cannot recur as written (e.g. AD-0030) or whose ruling was inverted by policy rather than by a
  successor record (e.g. MADR-0005) are archived too. Prefer `superseded` whenever a successor can
  be named; use `archived` when there is none. This is the field reviewer tooling should trust,
  and the one a supersession must flip.
- **A record's own frontmatter `status:`** is an OKF documentation-trust marker. Where a
  supersession is recorded, two surfaces are kept in step with `index.yaml`: the frontmatter
  `status:` and `description:`, and the `— _superseded_` suffix in [`index.md`](index.md). A third,
  the top-of-body `Status:` line, is flipped with them in the records that carry one — but most
  records carry none at all; see the note at the end of this file before filing its absence.
- Two divergences between the two fields are **deliberate and expected**:
  - `AD-0003`, `AD-0009`, `AD-0014` and `AD-0040` read `draft` in frontmatter because the OKF
    v0.2 migration resets legacy-provenance documents (`generated.by: unknown/unknown`) to
    `draft` until their content is re-verified. Their decisions remain `active`.
  - The 48 legacy `DD-`/`IG-` files still carry the v0.1 profile (`timestamp:` key,
    `status: active`) inherited from the 2026-08-04 split, while `index.yaml` records 47 of them
    as `archived` and `IG-020-003` as `superseded`. Rewriting those frontmatter blocks belongs
    to the owner-gated OKF v0.2 migration batch, not to record hygiene — the lifecycle answer is
    `index.yaml`'s.

Numbering note: `AD-0068` is the former archived `archive/0051` (renumbered to resolve its collision
with the top-level `AD-0051`). `AD-0023`/`AD-0045` are former archived rejects that filled number gaps.

### DCR impact sections — two headings, and no in-repo reader

Recorded 2026-10-09 (ticgit `1dece1fc`) so the question stops being re-derived. **No convention is
adopted here.** What is the case:

- The store carries two artifact-list headings and one absence. `DCR-001` heads its list
  `## Impacted artifacts`; `DCR-002` through `DCR-010` use `## Affected Areas`; `DCR-011` through
  `DCR-015` carry neither and name their artifacts in prose. The information is present in all
  fifteen — only its addressability differs.
- **Nothing in this repository reads either heading.** Neither string appears in `scripts/`, in
  this file, or in any test, and [`index.yaml`](index.yaml) — the catalogue this file designates
  authoritative — carries no artifact list by design.
- The two headings come from two authoring routes, both still live. The
  `design-first-architecture` skill's design-change-record template heads the list
  `## Impacted artifacts`, which is where `DCR-001`'s shape comes from. `/indy-review-prune` names
  `## Affected Areas` when it inventories a DCR — but it globs
  `docs/project/design-change-records/`, a directory this repository does not use, so it reads
  nothing here unless the agent applies the repo-local path override in the root `CLAUDE.md`.

A required heading would therefore have to pick against one of those two routes, and retro-fitting
the store is unavailable in any case: `DCR-012` and `DCR-015` are over the 400-line cap and pinned
shrink-only in `scripts/doc-hygiene.sh`, so neither can take the amendment that would add one.
Write whichever heading your authoring route produces, and do not re-file the divergence as drift.

### The top-of-body `Status:` line — a surface only some records have

Recorded 2026-10-09 (ticgit `0f62c2fe`) so the question stops being re-derived. What is the case:

- At 2026-10-09, 46 of the 161 catalogued records open their body with a `Status:` line and 115 do
  not. The 46 are `AD-0001`–`AD-0010`, `DCR-001`, the 24 legacy `DD-` files, and `AD-0050`,
  `AD-0051`, `AD-0053`, `AD-0054`, `AD-0058`, `AD-0062`, `MADR-0007`, `MADR-0011`, `MADR-0012`,
  `MADR-0022` and `MADR-0023`. All 24 legacy `IG-` files lack it. Neither this file nor any script
  requires it.
- Seven of the 14 `superseded` records therefore had no such line to flip: `AD-0011`, `MADR-0006`,
  `MADR-0008`, `MADR-0014`, `MADR-0024`, `MADR-0029` and the legacy `IG-020-003`. For each of the
  seven the other two surfaces are in step — frontmatter `status: superseded` with a `description:`
  naming the successor, and the `— _superseded_` suffix in [`index.md`](index.md); `IG-020-003`
  keeps the v0.1 legacy frontmatter covered by the second expected divergence above.
- **Nothing in this repository reads the line.** It appears in no script and in no test, and
  `scripts/doc-hygiene.sh`'s only `Status` matcher reads `docs/project/open-issues.md` entries, not
  record bodies. The lifecycle answer is `index.yaml`'s.

So a record that never opened with a `Status:` line is not a contradiction when its lifecycle flips,
and not a finding. The 2026-08-05 and 2026-08-07 batches flipped the line where one already existed,
treating it as a trust-marker surface alongside the frontmatter; inserting one where none exists is
a body edit, which nothing licenses. Do not re-file the absence as drift.
