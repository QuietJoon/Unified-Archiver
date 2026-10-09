---
type: ADR
title: "AD 0075: design-change effect is recorded in the change records themselves, not in a numbered impact-report series"
description: "Accepted (2026-10-09, owner decision on ticgit 87391a80) — retires this repository's local rule that each new design change record is followed by a new numbered implementation impact report, and defines what phase-state.yaml's active_impact_report names. The methodology's own step — update the one standing report when implementation has started — is untouched."
tags: [decision, ADR-0075, ADR-0069, DCR-001, project-control, impact-report]
status: active
---

# AD 0075: design-change effect is recorded in the change records themselves, not in a numbered impact-report series

## Status

Accepted (2026-10-09) — owner decision, recorded on ticgit `87391a80`. Retires the
successor-report rule stated in `docs/project/implementation-impact-report.md`.

## Context

`docs/project/implementation-impact-report.md` is IIR-001, dated 2026-04-13, and it states its own
successor rule in its Notes section:

> Subsequent reports should be filed when design changes are made (new DCRs), when implementation
> slices are rewound, or when new drift is discovered that affects the synced baseline version.

> When a future design change record is opened, bump `phase-state.yaml` →
> `implementation.active_impact_report` to point at the new report ID.

DCR-001 carries the same date as the report, so the rule's trigger — a *future* change record —
has fired fourteen times, for DCR-002 through DCR-015. No successor report was filed for any of
them, and `phase-state.yaml` still names IIR-001. DCR-001 separately carries a ticked box in its
Required actions — "Update `implementation-impact-report.md` (Closed rows for the addressed items;
new IIR-002 if Phase C lands)" — whose condition fired when Phase C landed on 2026-04-14, so one
record also claims a successor report was produced.

Three facts decide what to do about that.

**What the methodology obliges, and what this repository added on top.** The
`design-first-architecture` methodology this project names in `phase-state.yaml` keeps the artifact
at one fixed path. Its artifact-lifecycle table gives the cadence as "As needed", the update rule as
"Updated as needed", and the path column holds the single filename
`docs/project/implementation-impact-report.md`. Its change-control reference says "If
implementation has already started, also update `docs/project/implementation-impact-report.md`",
and its decision flowchart carries the node "Update implementation impact report". The methodology
is not silent on identity — its template gives the report a `Report ID:` and a `Related DCR(s):`
field — so the *idea* of a numbered report is not this repository's invention. What is this
repository's own addition is the obligation to **file a further numbered report per change record**
and to **move a pointer key** to it. The methodology also ships `active_impact_report: null` in its
`phase-state.yaml` template and defines that key nowhere, so the local rule above was its only
governing text.

**The artifact is a gate on in-flight work, and it has had nothing to gate.** The methodology's
template describes the report as an "Assessment of how a baseline change impacts in-flight
implementation slices", and the three questions it exists to answer are which slices are blocked,
which may run in parallel, and how far implementation must rewind. IIR-001 answers the first
"None. The implementation is complete for all in-scope MVP scenarios. No slice is blocked by this
report", the third "None. No rewind required; implementation is complete", and the second "All
slices are allowed in parallel — the implementation is complete". `phase-state.yaml` carries
`blocked_slices: []`, `allowed_parallel_slices: []` and `rewind_required_to_phase: null`, unchanged
across the period. None of the three answers has moved since 2026-04-13, so fourteen successor
reports would have restated one unchanged assessment fourteen times.

**The effect was recorded, in the change records.** DCR-002 through DCR-010 each head a section
listing the areas they touch and carry an `- **Affected ADRs:**` line. DCR-011 through DCR-015 name
their artifacts in prose; all five head a known-risks section — DCR-011's is the scoped
`## Known Risk: Sparse Entries` — DCR-011 through DCR-013 additionally head an
observable-behaviour-change section, and DCR-014 and DCR-015 a test-impact section. Where a claim
later proved wrong, a dated amendment records it; eleven of the fifteen carry at least one. So the
material a successor report would have digested is present at higher resolution than the digest.
What was absent was the artifact type, not the information.

## Decision

**The successor-report rule is retired.** Opening a change record does not oblige a new *numbered*
impact report, and the fourteen successor reports not filed since 2026-04-13 are not a debt.

**The methodology's own step is not retired.** If implementation has already started, the author
still updates `docs/project/implementation-impact-report.md` — one file, in place. What goes is the
instruction layered on top of it: file a further numbered report, and move a pointer key to it.

**`implementation.active_impact_report` names the single standing impact report.** Its value is the
Report ID carried by the file that `artifacts.implementation_impact_report` already names by path;
the two keys describe one file. It is not a cursor into a series, it does not move when a change
record is opened or closed, and it changes only if that file is replaced.

**An update with nothing to record is not an update.** The methodology says two things about
cadence: its change-control step and flowchart make the update unconditional once implementation
has started, while its lifecycle table gives the cadence as "as needed". This record reads them
together — the author consults the report on every change record, and writes to it when that change
alters one of its answers. That is the reading under which the period 2026-04-13 to 2026-10-09
owed no update, and it is stated here because the two statements have to be reconciled by someone.

Nothing here changes what a change record must contain, and nothing here retires the impact report.

## Consequences

- `phase-state.yaml` needs no bump when a change record opens. The key gains a comment naming this
  record, so the next reader does not re-derive the question from the retired rule.
- DCR-001's ticked box claimed a successor report that was never filed. It is disposed of by a
  dated amendment on DCR-001 rather than left standing: a ticked box is a claim a reader acts on.
- In `docs/project/implementation-impact-report.md`'s Notes section the two retired clauses are
  struck in place, and a dated bullet below them names this record. A reader arriving at the rule
  finds its disposition rather than an obligation.
- If implementation reopens — a new slice, a rewind, a baseline resync — the report has something
  to say again and is updated in place. This removes an obligation to *file*, not the obligation to
  *record*.
- Not fixed here: DCR-002 through DCR-015 carry no body `Status:` line, so their listing under
  `design.closed_change_records` stays unverifiable from the records rather than contradicted by
  them. That evidentiary gap is untouched by this decision.

## Alternatives considered

**File the successor reports.** Rejected. The three answers they exist to carry have not changed
since 2026-04-13, so each would have restated one unchanged assessment while appearing to document
a fresh design change's impact — which is worse than absence, because a reader trusts a filed
report. What they would have said is already said, more precisely, in the change records.

**Keep the rule and treat the missing reports as a backlog.** Rejected for the same reason,
fourteen times over. It also leaves `active_impact_report` undefined, which is the half of the
problem a run of filings would not touch.

**Record this as a DCR rather than an AD.** Rejected. `docs/records/README.md` describes a DCR as a
delta pointer "paired with an AD amendment", and there is no AD here to pair with — nothing about
the system's design changes. AD-0069 is the direct precedent: a project-control decision about how
this repository keeps its records, retiring a record form, recorded as an AD.

## Verification

- `docs/project/phase-state.yaml` names IIR-001 as `implementation.active_impact_report`, and
  `artifacts.implementation_impact_report` names the same file by path. Under this decision those
  two facts are the steady state rather than a lag.
- `phase-state.yaml` reads `blocked_slices: []`, `allowed_parallel_slices: []` and
  `rewind_required_to_phase: null`. IIR-001's matching sections read "None", "All slices are
  allowed in parallel", and "None. No rewind required". Neither side has moved since 2026-04-13.
  That is the test for whether an update is owed, and it is why none was.
- DCR-001 is the only change record carrying a body `- **Status:**` line, which is why the
  evidentiary gap named under Consequences is a gap and not a contradiction.
- The methodology statements this rests on are in the `design-first-architecture` skill: the
  artifact-lifecycle table's cadence row for the implementation impact report, the change-control
  reference's instruction to update that one file once implementation has started, the decision
  flowchart's "Update implementation impact report" node, and the impact-report template, which
  supplies both the artifact's description and its `Report ID:` / `Related DCR(s):` fields.
