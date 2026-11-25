---
type: Reference
title: Backlog
description: Shared open-work register — ready / needs-decision / blocked items.
tags: [project-control]
generated:
  by: codex/gpt-6
  at: 2026-11-25T15:17:15Z
---

This file holds live work recorded by the last `/reopen` sweep. Every open item the sweep found is here,
whether or not a TicGit ticket queues it; an entry with no `ticgit:` source was passed over at the
filing gate and is offered again on the next run. Discharged entries, superseded entry bodies and
the run journals that used to open this file are kept verbatim in
[`backlog-archive.md`](backlog-archive.md) (relocated 2026-10-18). Items the owner has ruled
security-sensitive are tracked in TicGit only (owner ruling 2026-10-16), so some open tickets have
no entry here.

Each entry carries its type, sources, a description, the background a reader needs without opening
the sources, the options compared on facts, and the evidence. Type 1 is ready to pick up, type 2
waits on a person's decision, type 3 waits on a named prerequisite.

In TicGit, add exactly one of `type1`, `type2`, or `type3` alongside the ticket's other
tags. `ti tag` accepts several tags in one call, for example
`ti tag type2 SCN-CRE-04 creation --ticket "$id" --json`, where `$id` is the full ticket UUID.
Tagging preserves the ticket's state and existing tags.

| Type | Search all open tickets of this type, including children |
| --- | --- |
| 1 | `ti list --open --subissues --tag type1 --json` |
| 2 | `ti list --open --subissues --tag type2 --json` |
| 3 | `ti list --open --subissues --tag type3 --json` |

Use repeated `--tag` with `--tag-mode all` to combine a type with a topic or scenario,
or `--tag-mode any` to search for several types together. Use `--all` in place of
`--open` to include closed tickets that carry these tags.

### Type 2 reassessment on 2026-11-26

The audit reviewed 45 tickets. Three «type 1» documentation corrections are resolved and their entries moved to `backlog-archive.md`. Five tickets now carry `type3` because a dated hold, a native platform run, or the bounded ZIP reader comes first. The other 37 tickets still have an owner choice. Options and the deciding evidence are recorded below for the public entries. Five analyses follow the existing TicGit-only rule.

### Reconciliation on 2026-11-25

- The current TicGit snapshot has 68 open tickets including child tickets. There are 45 tagged
  `type2` and 23 tagged `type3`. Eight of these are recorded in TicGit only under the owner's
  existing publication rule. The sections below cover the other 60 tickets.
- Review 0003 remains at `reviews/0003.md` with `STATUS: COMPLETED`. All 81 findings have a
  primary TicGit ticket. Four primary tickets are open and 77 are resolved. The 69 public
  resolutions and their evidence are indexed in `backlog-archive.md` by commit `f3a6d24`.
  Two distinct follow-ups are still open for findings with resolved primary tickets. Use the
  follow-up entries below for that remaining work.
- `docs/project/open-issues.md#OI-0080-004`, Required Action 3, still calls 7z numeric-volume
  routing a choice. Ticket `b997ddd4-bf3f-466a-b684-71695a58b60b` closed as resolved after
  adding inspection coverage. The adapter in `src/inspection.rs` and the inspection-path test
  in `tests/sevenz_multivolume_test.rs` support recording that closure on Required Action 3;
  the separate cross-format verification box remains open.
- The September amendment in `docs/records/DCR-010-extraction-rejects-special-entries.md` still
  describes skipped-entry warnings as libarchive-only. Ticket
  `af16a63a-b3a6-4927-b271-dc6393443cd4` closed as resolved for ZIP and 7z in commits
  `84f8fd6` and `8b047a5`. The two readers now call `skipped_unsupported_entry` in their
  selected extraction walks. The record's amendment is the place to note that narrowed scope.
- Two tickets remain open after a design record settled the documented behavior.
  Ticket `05e2dea4-de8f-4457-b4ff-fb364740dfa3` still waits in the queue after DCR-015
  retained staging for libarchive. Ticket `a4071277-3184-4a9c-9819-fc29205345da` still
  waits in the queue after the AD-0035 amendment and the DEF-004 register row accepted the
  incremental sink route. Their backlog entries carry the source decisions and keep the
  current ticket states visible.

# Type 1 — Ready

_none_

# Type 2 — Needs decision

## Decide the scope of the remaining architecture documentation audit

- **Type:** 2
- **Verified:** yes — the open row in the project's implementation impact report
- **Sources:** ticgit:7b772d2f-f1f3-4361-b3a9-7946f95647cf, docs/project/implementation-impact-report.md (Known documentation gaps, Architecture docs row)
- **First seen:** 2026-11-25
- **Last seen:** 2026-11-26

### Description

The implementation impact report keeps a project-wide row open for stale scenario assignments, verification evidence, and walkthroughs. Later work fixed specific findings. The row gives no list of remaining defects and no criteria for closing the wider audit.

### Background

The implementation impact report records work left after the first implementation baseline. Its documentation section separates two open rows, one for API contracts and one for architecture documents. This item covers the architecture row. The scenario matrix lists the behavior the project intends to support. The verification matrix records the evidence for that behavior. Walkthroughs show how individual calls reach the archive backends. A stale row can send a maintainer to the wrong test or make coverage appear stronger than the available evidence. The report says the older review rounds reconciled some of these documents. The later architecture sweep recorded eighteen concrete findings, and its ticket is resolved after the fixes in commit `de0aae8` and associated corrections. A separate open ticket still asks how to rate the encrypted-creation refusal scenario. The wide row does not define a document list, comparison baseline, or completion condition. The project owner needs to choose the scope before the row can be assigned as an audit.

### Options

- Audit the named documents (source: `docs/project/implementation-impact-report.md`, architecture-docs row). Compare the scenario matrix, verification matrix, and walkthroughs with named governing records and current test evidence. This has the most review effort and may produce several independent fixes. It can be done in small document changes and reversed individually.
- File only specific discrepancies (proposed by reopen). Record the scope as ongoing, and open a separate item when a named claim and its contradictory evidence are available. This avoids a fixed audit pass and leaves coverage limited to discrepancies reported over time.
- Close the broad row (proposed by reopen). Cite the later completed sweep and leave individually tracked contradictions in their existing tickets. This changes one register entry, gives no fresh coverage claim, and can be revisited if a future audit is commissioned.

### Reassessment on 2026-11-26

The architecture row in `docs/project/implementation-impact-report.md` is still open and names no
finish condition. A bounded sweep of specified documents gives a coverage claim. Tracking concrete
discrepancies individually makes each repair verifiable without claiming full coverage. Closing
the broad row records the limit of the earlier work. The owner must choose the coverage
obligation.

### Evidence

- `docs/project/implementation-impact-report.md`, Known documentation gaps, keeps the architecture row `Open` and says the earlier reconciliation was partial.
- Ticket `224b1071-13db-49d2-81d5-ae96485848dc` is resolved. Its closing comment records eighteen findings corrected and cites commit `de0aae8`.
- Ticket `496a5f01-9529-44c2-b32d-e4feb9f11b9c` separately tracks the still-open scenario-rating decision.

## Bound recursive ZIP/TAR creation memory as archive entry counts grow

- **Type:** 2
- **Verified:** yes — 2026-10-19 release measurement: 30 native-zero archive samples and independent full payload verification.
- **Sources:** ticgit:4ef67d2e-b791-41af-ad93-ab6d98c781c1, docs/implementation/creation-memory-measurement.md, docs/architecture/scenario-matrix.md#SCN-CRE-04
- **First seen:** 2026-10-19
- **Last seen:** 2026-11-26

### Description

A release measurement at 72f0a3d6e97acbff294779f0485685c5224ad3b1 found median peak resident memory increasing from 23.578125 to 80.078125 MiB for ZIP and from 16.671875 to 55.625 MiB for TAR when recursive input grows from 16,384 to 65,536 files of 4 KiB each. Those shapes contain 64 and 256 MiB of payload. All 30 archive samples completed and every payload was checked independently. The broad SCN-CRE-04 creation-memory expectation is not met for growing entry counts, even though single-file memory stayed flat between 1 and 4 GiB.

### Background

SCN-CRE-04 is the project's create-from-large-dataset scenario.
Its expectation includes bounded creation memory and progress callbacks.
The writers stream file payloads, which limits the buffer needed for one file.
That does not limit metadata retained for the complete archive.
Recursive creation first builds SourceManifest.entries as a Vec of ManifestEntry values.
NamespaceTracker retains file paths, directory paths and emitted-directory names in HashSets.
The ZIP dependency additionally retains its central-directory records in an IndexMap until finalization.
The single-walk manifest pins the source set and checks identity or metadata changes before emission.
The namespace tracker rejects duplicate and conflicting names without poisoning successful reservations after a failed add.
The measured growth therefore has correctness-sensitive owners, rather than being an unused allocation that can simply be deleted.
The run used macOS 26.7.1 arm64, Apple M4 Pro, rustc 1.99.1 and the release profile with default Cargo features.
Three separate child processes were measured for each format, shape and size, using macOS time -l maximum resident set size in bytes.
Input generation and Python payload verification happened outside those measured children.
ZIP single-file peak was 2.53125 MiB at both 1 and 4 GiB, and TAR was 2.484375 MiB at both sizes.
No numeric creation-memory ceiling has been approved, and the extraction-only 100 MB target is not a creation requirement.
The owner must decide how bounded creation should coexist with large entry counts and the existing preflight guarantees.

### Options

A. Spill metadata to disk while preserving accepted input sizes (proposed by reopen).
Replace or spill the manifest and namespace indexes and arrange disk-backed ZIP central-directory records.
This can satisfy a RAM bound without rejecting formerly accepted trees, but it touches both the facade and ZIP writer/dependency integration.
It adds temporary-disk use and cleanup/recovery requirements, and needs evidence that preflight, rollback and source identity checks still hold.
The runtime change can be reverted before public guarantees depend on it; record the storage/ownership design in a focused decision.

B. Add an explicit creation resource budget (proposed by reopen).
Stop collecting entries or names before a configured byte/count limit is exceeded, before writing the affected archive content.
An opt-in budget preserves existing callers but leaves unbudgeted creation proportional to entry count.
A default budget would give a general bound by refusing some previously accepted inputs, requiring an owner decision on defaults and failure semantics.
This touches options, preflight and error contracts but avoids replacing the ZIP writer; record the API and compatibility decision.

C. Narrow the memory guarantee to file-payload streaming plus entry-count-dependent metadata (proposed by reopen).
Document the measured behavior and its source owners without claiming whole-operation constant memory.
This changes no runtime behavior and is easy to revise, but explicitly accepts the current growth instead of fixing it.
It requires an owner-approved scope/acceptance change for SCN-CRE-04.

D. Stage a budget and then disk-backed metadata (proposed by reopen).
Ship a chosen explicit budget as a bounded interim route, then implement spill storage while retaining the same resource contract.
This distributes the implementation effort and preserves a measurable refusal bound during migration.
It inherits option B's default/API decision and option A's storage design; neither decision is implied by this filing.

Open decision
Should creation preserve acceptance of arbitrary entry counts with disk-backed metadata, impose a resource budget, or narrow the guarantee? The project owner chooses the contract and, for a budget, its default and error behavior. The mixed route is available but does not remove those choices.

### Reassessment on 2026-11-26

`docs/implementation/creation-memory-measurement.md` attributes observed growth to manifest and
namespace metadata; the payload copy is already bounded. Disk-backed records would cap metadata
memory at the cost of temporary I/O. An entry or byte budget would preserve in-memory indexing
with a predictable refusal. A narrower promise would keep current behavior and document the
metadata growth. The owner must choose the resource contract and acceptable refusal behavior.

### Evidence

- scripts/measure-creation-memory.py and examples/create_archive.rs at 72f0a3d6e97acbff294779f0485685c5224ad3b1.
- /Volumes/Scratch/Temp/codex/Unified-Archiver/resolve-20261019/creation-memory-57q3ennv/report.json: complete=true, 30 cases, all native statuses zero, all payloads checked.
- Full measurement terminal archive 9d94412938b0d92f, native exit 0.
- ZIP 16,384-file peaks in bytes: 24903680, 24641536, 24723456; 65,536-file peaks: 83968000, 86851584, 83591168.
- TAR 16,384-file peaks in bytes: 17481728, 17252352, 17645568; 65,536-file peaks: 58327040, 57655296, 60030976.
- src/creation/manifest.rs: SourceManifest.entries: Vec<ManifestEntry>.
- src/write_namespace.rs: NamespaceTracker file_paths, dir_paths and emitted_dirs HashSets.
- zip 2.4.2 src/write.rs: ZipWriter.files: IndexMap<Box<str>, ZipFileData>.
- Closed ticket 330f3851 introduced the manifest pin; this follow-up preserves it rather than reopening that work.
- Closed ticket 73b88a08 removed per-add clones with rollback transactions; the retained live metadata measured here is a different cost.

## Add a documentation-hygiene rule that catches a change which updated prose but left table rows behind

- **Type:** 2
- **Sources:** ticgit:a389c65d-48a4-4d3f-b7c2-c3a3f996ba84
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`scripts/doc-hygiene.sh` is the release gate's documentation lane. It has two rules: R1 (live registers hold only live work) and R2 (records over the amendment cap take no more amendments). Neither catches the failure behind most of the 2026-09 findings: a change that updates a document's prose but skips the table rows and mirror documents that state the same fact. The work is to design at least one new rule and land it with a pinned, shrink-only baseline of today's violations. The candidates are R3 (identifier co-location), R4 (named-type liveness) and R5 (cross-mirror date skew).

### Background

The ticket came out of the 2026-10-09 blocked-ticket review, which found that the most common cause across two `/reconcile-docs` batches was not disagreement but a propagation that updated prose and skipped a row, and that a gate rule was the only remedy in its comparison that prevents recurrence rather than patching one instance. Its first example: commit `9d22a69` rewrote the encryption sentence in `docs/project/design-baseline.md` but touched no scenario row there (`git show 9d22a69 -- docs/project/design-baseline.md | grep -c 'SCN-'` returns 0), leaving the row for SCN-CRE-03 (the scenario id for "create password-protected archive") behind; that one miss produced tickets 2fd231a6 and 6e7f9261 and the still-open flag ticket 496a5f01. The second: the 2026-09-05 flip of 7z's `multipart_read` left three `src/` doc comments and two scope rows describing the old behaviour (ticket 7b963bb2). The third: DCR-015's 2026-09-01 ruling (DCR = design change record; DCR-015 covers in-place offset opens for RAR and 7z) left the DEF-001 cell of `docs/project/stub-manifest.md` (DEF-nnn are stub-manifest deferral ids), `status.md`, `implementation-impact-report.md` and an `mvp-scope.md` row describing removed mechanisms, one of them naming an `OffsetReader` type that does not exist (tickets 8df623b9, b67f5f90, be1a831a, cba7c75c). All of those instances are now fixed; what is open is the gate. `scripts/doc-hygiene.sh` (commit `5ec1121`, 2026-09-13) runs as the `doc-hygiene` lane of `scripts/release-gate.sh` and keeps a pinned, shrink-only list of the six records already over the cap, which is the pattern a new rule would copy for existing violations. The ticket sketches three rules: R3 compares rows keyed by the same SCN- or DEF- id across documents and fails when one names a record the others do not; R4 fails on a backticked Rust type name in documentation that exists nowhere under `src/`; R5 flags a mirror pair (`phase-state.yaml`/`status.md`, `stub-manifest.md`/`implementation-impact-report.md`) where one side gained a dated "Superseded" annotation and the other did not. The ticket judges R4 the cheapest and highest-yield, to land first and alone. It carries a caution from the last gate change: in the 2026-09-13 pass a probe's regex bled into a neighbouring entry and matched the word "pending", and commit `2f02455` had to reword 17 reason lines, so every pattern must be scoped to one table row. A naive R4 would also fire on sentences that correctly report an absence — the DEF-001 cell now reads "There is no `OffsetReader` in the tree" — and on record bodies, which are content-immutable and will name retired types forever, so the rule needs scoping or a waiver list. While this stays open each instance is found only by a later sweep; the 2026-10-10 drift sweep's tickets (for example b9346da8, 1d2d44a2, 1d63f867 and 224b1071, with 40 verified drifts between them) are the current backlog of that kind. It is Type 2: the ticket names three candidate rules but does not settle which rule authors will be required to satisfy, which documents it covers, or the treatment of false positives. Done means at least one new rule is implemented in its own build/tooling commit, each probe is shown to fire against the four violation classes above, pre-existing violations sit in a pinned shrink-only baseline, `./scripts/release-gate.sh` is green with the lane, and `docs/records/README.md` is updated if authors must now do something new.

### Options

**Method (source: ticket):** extend `scripts/doc-hygiene.sh` rather than add a lane. The ticket says this is far cheaper than new machinery, and it is the lane that already runs inside the release gate. Add rules one at a time, each with its own probe fixtures and a pinned baseline in the same shrink-only style as R2's `PINNED` block. Ship it as a build/tooling commit, never folded into a docs commit.

**Two genuine routes for the first rule:**
- **R4 first (named-type liveness) (source: ticket, its stated preference).** Collect backticked CamelCase identifiers from a defined document set. Exclude `docs/records/**`, `*.ko.md` and `docs/investigation/**`. Then check each identifier against `struct|enum|trait|type` definitions under `src/`. Facts: one grep pass per name, so it is cheap. It needs a pinned waiver for sentences that correctly say a type is gone, such as the DEF-001 cell's "There is no `OffsetReader` in the tree". Its probe must use a fixture file, because the live `OffsetReader` instance is already fixed. It catches only one of the four example classes (the DCR-015 one).
- **R3 first (identifier co-location) (source: ticket).** For each `SCN-*`/`DEF-*` id, compare the rows that carry it across documents. Facts: this targets the class the title names, and three of the four examples. It has to parse four different table layouts: `scenario-matrix.md` has 11 columns, `design-baseline.md` 4, `verification-matrix.md` 7 and `intake.md` 5. It also carries the highest false-positive risk, which is the `2f02455` failure mode. SCN-CRE-03's flags would need a waiver until ticket 496a5f01 is ruled.

**R5 first (cross-mirror date skew) (source: ticket).** Parse dated annotations in the two YAML/Markdown mirror pairs. This touches fewer document structures than R3 but catches only changes that carry dates, so an undated stale statement escapes. Like R3 and R4, it can use the existing pinned, shrink-only baseline; choosing it does not prevent adding either other rule later.

The question for the project owner or documentation-gate maintainer is which rule to make mandatory first, with which document scope and exceptions: R3 identifier co-location, R4 named-type liveness, or R5 cross-mirror date skew. The ticket remains in state `new`; its classification is recorded here without changing the ticket.

**Reassessment 2026-10-19 — Retain Type 2.** Compared R4 named-type liveness, R3 repeated-id row comparisons, and R5 date skew. R4 alone cannot satisfy the ticket criterion that all four violation classes fire: it detects a retired type, not stale encryption/multipart/offset behavior. R3 citation equality is not semantic agreement, and R5 misses undated changes. A combined design option (proposed by reopen): an explicit small fact map for the known encryption-policy, multipart-capability and SFX-access mirrors, plus type-existence checks only on declared live structural references; exclude records, translations and historical absence quotations. Use row-bounded probes and a shrink-only baseline, not whole-document keyword matching. The existing gate still has only R1/R2. Promotion requires settling the maintained fact-map scope and whether the acceptance criterion means all four classes or only the first selected rule; the narrower R4-only route must not be passed off as satisfying all four.

### Reassessment on 2026-11-26

`scripts/doc-hygiene.sh` currently runs the record-amendment and live-register checks. A same-ID
row comparison catches inconsistent repeats but needs an equivalence rule. Named-type liveness
catches stale symbols but needs exclusions. Date-skew checks catch delayed mirrors but need an
authoritative date. The owner must choose blocking scope and waivers before adding a new mandatory
validation class.

### Evidence

- scripts/doc-hygiene.sh — header: "Two rules ... R1 The live registers hold live work ... R2 A record that already carries 5 or more `## Amendment` sections, or already exceeds 400 lines, takes no further amendment."; only `== R1` and `== R2` sections
- scripts/release-gate.sh — `run_lane doc-hygiene ./scripts/doc-hygiene.sh`
- commit 5ec1121 (2026-09-13) — "build(scripts): gate documentation hygiene where a gate can actually run"
- `git show 9d22a69 -- docs/project/design-baseline.md | grep -c 'SCN-'` → 0
- docs/project/stub-manifest.md — DEF-001 row: "There is no `OffsetReader` in the tree (`grep -rn OffsetReader src tests` finds nothing)"
- commit 2f02455 (2026-09-13) — "docs(open-issues): reword archive reason lines that shadowed the hygiene check"
- tickets 2fd231a6, 6e7f9261, 7b963bb2, 8df623b9, b67f5f90, be1a831a, cba7c75c — the instance tickets (all resolved or duplicate); ticket 496a5f01 — the open SCN-CRE-03 flag residual

## Decide how to close the incomplete-volume verification criterion for ZIP, RAR and 7z

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:31864280-506a-4c3a-a59c-7fd1626b380f, docs/project/open-issues.md#OI-0080-004 (Verification box 2)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

The multipart-volume issue's verification criterion requires incomplete sets to be diagnosed “before any backend open.” The current ticket distinguishes opening an archive handle from reading its payload: opening volume 1 can succeed, and listing then reports the missing volume. Commit `4c0705c` introduced the typed `ArchiveError::MissingVolume` for 7z and RAR, but that does not make the literal criterion true. ZIP split archives have a name-level report and no split extraction implementation. The remaining choice is whether to leave the original criterion unticked with these limits stated, or replace it with the guarantee the implementation actually provides and tick that revised criterion.

### Background

OI-0080-004 is the open-issues entry for a typed parser of multipart archive names and their sequence gaps. Its parser returns a list of defects so callers can identify missing volumes rather than receive only a boolean. The parser landed under ticket 513f99fc on 2026-08-21. Commit `4a791fc` connected `detect_multipart` to it on 2026-08-29. A 2026-10-09 comment left the verification box unticked because only the 7z behavior had been checked. Commit `4c0705c` subsequently gave both 7z and RAR a typed missing-volume error. The current body of ticket 31864280 records that 7z rejects the incomplete chain before handing it to the decoder, although `Archive::open` on its first volume still succeeds. RAR discovers the missing volume after UnRAR has opened the first one and asks for the next. Both can report the failure before extracting an entry. A sibling-name check cannot safely replace RAR's actual-volume discovery because a healthy first-volume archive can sit beside an unrelated, similarly named file. ZIP has name-level continuity reporting, but split ZIP extraction remains unsupported and the facade-level missing-part test is still absent. These distinctions mean that the old “before any backend open” wording cannot simply be ticked. This is type 2 because the issue owner must choose whether the recorded requirement remains unmet or is narrowed to the supported guarantee. Done means adding the missing ZIP report test, recording the current per-format evidence, and settling the box according to that choice. The ticket remains in state `new`; this sweep records the classification without changing its state.

### Options

First add the missing ZIP facade test and re-read the existing 7z and RAR regressions (source: ticket 31864280, current Options steps 1–3). The ZIP test stages `set.zip` and `set.z02` without `set.z01`, opens the main ZIP, and checks that `volume_set_report()` names the hole. The register comment should distinguish opening a handle, starting a decoder, and extracting an entry, and retain the older dated comment as history.

- **Leave the original criterion unticked** (source: ticket 31864280, option 4a, following the register's 2026-08-21 rule). Record which guarantees hold and why the literal requirement is unmet. This changes one test and the register's explanatory comment, preserves the existing requirement, and leaves the box open. It does not authorize adding a name-based RAR refusal that could reject a healthy archive.
- **Rewrite the criterion to the supported guarantee** (source: ticket 31864280, option 4b, originally proposed by reopen). Require a typed missing-volume error before entry extraction for supported multipart readers, and a name-level defect report for split ZIP sets. Cite `4c0705c`, record why the wording changed, and tick the revised criterion after checking the tests. This touches the same test and register but changes the acceptance criterion and therefore needs the issue owner's choice. Undoing it restores an unmet criterion; it does not require reverting runtime behavior.

Neither route needs a new architecture decision record merely to document the observed behavior; a broader change to multipart opening policy would be separate work. The question for the project owner is: preserve the original unmet requirement, or adopt the narrower, tested guarantee?

### Reassessment on 2026-11-26

`OI-0080-004` asks for a diagnostic before any backend opens. The 7z inspection report and its
refusal are covered, but name-based inspection and actual read guarantees differ across formats.
Keeping the broad box asks for stronger parity. Narrowing it to typed inspection evidence records
what is guaranteed today. Per-format criteria make the difference explicit and take more upkeep.
The owner must decide which guarantee the register adopts.

### Evidence

- `docs/project/open-issues.md#OI-0080-004`: “Incomplete sets produce a first-class diagnostic before any backend open.”
- Ticket 31864280's current Problem: “If ‘backend open’ means opening the handle, none of the three meets the box as written; if it means the decoder starting to read, 7z meets it and RAR does not.”
- Ticket 31864280's current Options: “Leave it unticked with the half named” or “Reword the criterion to what the tree now guarantees.”
- Commit `4c0705c`: “feat(volumes): report the volumes an archive consumed, check a 7z chain against its declared end, and type a missing volume.”
- `tests/sevenz_multivolume_test.rs`: `an_incomplete_set_is_refused_by_name_not_as_corruption` and `an_incomplete_split_set_names_its_missing_volume_through_the_inspection_path`.
- `tests/consumed_volumes_test.rs`: `a_7z_set_missing_its_middle_volume_names_it`, `a_rar_set_missing_its_middle_volume_names_the_volume_unrar_asked_for`, and `a_rar_set_missing_its_last_volume_names_it`, as cited by the current ticket.
- `tests/rar_multivolume_test.rs`: `volume_set_missing_its_middle_volume_fails_bounded`; the recorded behavior is “the first volume alone still opens.”
- `tests/multipart_continuity_test.rs`: `the_facade_reports_a_hole_that_the_layout_cannot_express` covers the RAR name-level report.
- `src/format.rs`: “ZIP split-volume reading (`.z01`, `.z02`, …) is detected at the *name* level only”; split extraction is not implemented end to end.

## Clear the rustdoc warnings (mostly dead intra-doc links) and decide whether the release gate should run `cargo doc`

- **Type:** 2
- **Sources:** ticgit:8dd83aaf-e31b-4e6d-9208-32d24b5ed4e8
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`cargo doc --no-deps --all-features` succeeds but prints 91 rustdoc warnings for the crate. Most are intra-doc links that do not resolve, so the generated documentation shows them as plain text. The worst cluster is in the v2 read/write/modify handles, whose docs point readers back to the older `Archive` method contracts. No lane in the release gate runs `cargo doc`, so nothing stops the count from growing, and whether to add one is an open owner decision.

### Background

The ticket was filed on 2026-10-14 against commit b29cf12 as part of the 2026-10-10 documentation-drift sweep, and it has no comments. It breaks the 91 warnings into three kinds. The largest is 68 `unresolved link` warnings. 48 of them are in `src/archive/mode_split.rs`, the v2 handles `ReadArchive`, `WriteArchive` and `ModifyArchive`, whose rustdoc writes links like [`Archive::open`] without a `crate::` path while `Archive` is not imported there. 18 are in `src/archive/facade.rs`, mostly unqualified `ArchiveError::…` variants, and 3 are in `src/inspection.rs`. The second kind is 22 `public documentation … links to private item` warnings, from accessors added by commit db66e9f when it made public fields `pub(crate)`: the accessors' docs still link the now-private field (16 in `src/entry.rs`, 5 in `src/options.rs`, 1 in `src/archive/facade.rs`). The last is one `incompatible link kind for Self::password` in `src/options.rs`. Spot checks at 4cadcef show the same state: `src/archive/mode_split.rs` still has 46 unqualified [`Archive::` links and imports no `Archive`, `src/archive/facade.rs` has 16 unqualified [`ArchiveError::` links and does not import `ArchiveError`, and no commit between b29cf12 and 4cadcef touched `src/`. The next commit, 4c0705c on 2026-10-18, touched twelve `src/` files including `src/archive/mode_split.rs`; both link counts are unchanged there, but the total of 91 is a b29cf12 measurement that has not been re-run since. The v2 module is where the `#[deprecated]` notes on `Archive` send users, so these are exactly the links a migrating reader follows, and on docs.rs or `cargo doc --open` none of them work. Nothing catches the class: `scripts/release-gate.sh` (the local pre-release gate, a list of `run_lane` steps covering fmt, clippy, tests per feature profile, doc hygiene and manual snippets) has no `cargo doc` step, and `src/lib.rs` sets no `rustdoc::` lint levels. The class has turned up before: closed ticket c7492400 fixed one unresolved link to `Display` in `src/password.rs` by hand, without a gate. Fixing the links is mechanical and needs no decision. The ticket leaves gating to the owner ("Adding a lane to release-gate.sh is an owner call"), and that is why this is type 2. Done means zero crate warnings from `cargo doc --no-deps --all-features` and from at least the minimal `--no-default-features --features read,zip-read` build (a link valid only behind a feature must not break a build without it), with a decision on gating recorded; if a lane is added, a deliberately broken link must make it fail.

### Options

Every route starts with the same mechanical fix: qualify the links (`crate::Archive::x`, `crate::ArchiveError::X`) and point the accessor docs at the accessor or at prose instead of the private field. The routes differ in what keeps the count at zero afterwards.

- **Add a `cargo doc` lane to the release gate** (source: ticket). Add one `run_lane` step such as `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features`, plus the feature-minimal variant if feature-gated links are a concern. Effort: one or two lines in `scripts/release-gate.sh` and a short note in CONTRIBUTING.md, plus the extra time of a doc build on each gate run. Blast radius: the gate only; no source changes beyond the link fixes. Reversibility: drop the lane. Record: none required beyond the ticket, though the gate's lane list is also described in CONTRIBUTING.md.
- **Set rustdoc lint levels in the crate** (source: ticket). Add `#![deny(rustdoc::broken_intra_doc_links, rustdoc::private_intra_doc_links)]` to `src/lib.rs`. Effort: one line. Caveat stated in the ticket: rustdoc lints fire only when rustdoc runs, so `cargo build` and `cargo clippy` never see them, and this still needs a `cargo doc` lane before it catches anything. Blast radius: any developer running `cargo doc` locally gets a hard error instead of a warning. Record: none.
- **Fix the links once, gate nothing** (proposed by reopen). Effort: the mechanical fix only. The ticket's own history argues against relying on it: the class came back after ticket c7492400 fixed one link by hand. Record: none.

Open question: should the release gate fail on rustdoc warnings, and if so through a lane, crate lint levels, or both? The owner answers it.

**Re-evaluation (2026-10-19):** retain Type 2 for the complete ticket because release-gate policy is explicitly reserved for the owner. The warning repairs themselves are mechanical and independently actionable; the historical count of 91 has not been remeasured in this pass. Compared routes: repairs alone remove today's broken links but add no recurrence check; crate rustdoc deny attributes still need a doc invocation and make every downstream doc build strict; a release-gate cargo doc lane with RUSTDOCFLAGS=-D warnings checks the maintained all-feature and read,zip-read surfaces without imposing global downstream lint policy. A combined option (proposed by reopen) is mechanical link repair plus strict documentation lanes for both feature surfaces and one broken-link positive control. Crate-wide deny attributes add no coverage once those lanes exist and are optional. The owner must choose whether those new lanes belong to the release contract; no release-gate change is made implicitly.

### Reassessment on 2026-11-26

Existing broken rustdoc references are repairable under the current documentation contract. The
outstanding ticket also asks how strict future documentation builds should be. A release-gate lane
checks the maintained build and adds runtime to releases. Crate lint levels extend the effect to
downstream builds. A one-time link repair preserves build policy. The enforcement level is still
an owner decision.

### Evidence

- ticket 8dd83aaf (description; measured on b29cf12; no comments)
- `git log b29cf12..4cadcef -- src` is empty; 4c0705c (2026-10-18) is the first later commit to touch src/, and both link counts below hold there too
- src/archive/mode_split.rs: 46 occurrences of [`Archive:: and no `use` of `Archive` among its imports (at 4cadcef and 4c0705c)
- src/archive/facade.rs: 16 occurrences of [`ArchiveError:: and no `use` of `ArchiveError` (at 4cadcef and 4c0705c)
- scripts/release-gate.sh: `run_lane` steps for doc-hygiene, fmt, clippy, tests and manual-snippets; no `cargo doc` or `RUSTDOCFLAGS`
- src/lib.rs: no `rustdoc::` lint attribute
- ticket c7492400 (closed): "Rustdoc: unresolved intra-doc link to `Display` in src/password.rs"

## Close or formally accept the remaining SC-010 extraction-speed gap against 7-Zip on the in-scope shapes

- **Type:** 2
- **Verified:** yes — 2026-09-10; the figures are `benches/extraction_ratio.rs`'s own recorded values
- **Sources:** ticgit:9a24b81e-6d8b-406f-b7db-ccb8da690345
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

SC-010, the specification's success criterion that extraction stay within 1.2x of the native 7-Zip command-line tool, is still unmet on three of its six in-scope bench lanes: ZIP with one 32 MiB entry at 1.27x, ZIP with ten 1 MiB entries at 1.35x, and 7z with one 32 MiB entry at 1.41x. 7z with ten entries (1.11x) and both stored-TAR lanes (0.73x and 1.09x) meet it. The stored-TAR lanes show the write path is not the cause at these shapes, so what remains is decoding: DEFLATE in the ZIP lanes and LZMA2 in the 7z lane. No approach has been chosen.

### Background

MADR-0033 (`docs/records/MADR-0033-sc010-measurement-scope-and-profile.md`, a decision record) disposed of ticket 2cc90a77's 5.14x as a debug-build artifact and defined the measurement: `benches/extraction_ratio.rs`, optimised builds on both sides, `7zz` (7-Zip's command-line binary) as baseline, incompressible generated payloads, one warm-up and five interleaved samples, medians compared. The 1.2x ceiling stays. Only the `single_large` (1 x 32 MiB) and `ten_mib` (10 x 1 MiB) shapes are in scope. `many_small` and `tiny_swarm` are measured and ratcheted but out of scope; their per-entry durability cost is ticket c4f35204's decision. The recorded values live in `tests/common/sc010.rs` with the host in `RECORDED_ON` (Apple arm64, macOS 25.6, 7-Zip 26.03), and the bench exits non-zero only when a lane regresses past its ratchet, not because the promise is unmet. The baseline is timed as a whole process, so its roughly 3.2 ms of exec and dynamic-link cost sits in the denominator and flatters this crate; net of it, the gap is wider. MADR-0033's 2026-09-10 amendment (ticket 19bf877c, closed) added 7z and stored-TAR lanes. Stored TAR has no decode step, and this crate beats the baseline there, so the atomic staging and the two `F_FULLFSYNC` calls per entry are not what costs the in-scope gap. ZIP decoding goes through the `zip` crate's `deflate` feature (`Cargo.toml` requires `zip` 2.2 with default features off), which rests on `flate2` and its default `miniz_oxide` backend; 7z decoding uses `sevenz-rust2` (`Cargo.toml` requires 0.22) with `lzma-rust2`. The exact versions are not in the repository, because `Cargo.lock` is git-ignored; on the host that recorded the figures they resolved to flate2 1.1.5, miniz_oxide 0.8.9, sevenz-rust2 0.22.2 and lzma-rust2 0.20.1. An earlier thread-count sweep ruled out the single-thread setting as the 7z cause. The ZIP double CRC pass (ticket 6576c349) is not in the measured path, because the bench uses default options with `verify_crc32` false. The `known_gap` text for ZIP `single_large` in `tests/common/sc010.rs` still names "two fcntl(F_FULLFSYNC)" as part of the cause, which the TAR lanes refuted. RAR is unmeasured by decision, and the 1 GiB lanes behind `SC010_FULL_SCALE` are reported but never recorded. While this stays open, the specification's within-20% promise is false for ZIP and 7z at these shapes, and the bench prints that on every run. It is Type 2 because the routes range from changing a decoder dependency to formally accepting the gap. Done means either the three lanes measure at or under 1.2x, with ratchets re-recorded and a reason given, or a record restates SC-010's ceiling per family or lane.

### Options

- **Faster DEFLATE backend** (proposed by reopen). Turn on `flate2`'s pure-Rust `zlib-rs` backend or the `zip` crate's `deflate-zlib-ng` feature (C zlib-ng) and re-measure. Effort: small to try. Blast radius: decoding for every ZIP read and the dependency set; zlib-ng adds a C build. Reversible. Record: none of the sources says whether a dependency swap needs one. Addresses only the two ZIP lanes. MADR-0033's drivers note that this crate's inflate is "already competitive" per byte in user CPU, so the wall-clock gain is uncertain.
- **Profile LZMA2 decoding** (proposed by reopen). Find where `7z/single_large` spends its time inside `lzma-rust2` and `sevenz-rust2`; fixes may have to land upstream. Effort: unknown and possibly large. Blast radius: a dependency version. Record: none unless the dependency changes. Addresses only the 7z lane.
- **Attribute before changing anything** (source: ticket 9a24b81e, "Prerequisite for judging any fix"). Split the remaining delta between decode and everything else with a profiler. The TAR lanes have already removed the write path. Effort: small, with no behaviour change. Decides nothing by itself.
- **Relax or restate the ceiling** (source: MADR-0033 Considered Option 4, "Relax or retire the ceiling"). State SC-010 per family, or accept decode-bound lanes. Effort: small. Reverses MADR-0033's "the 1.2x ceiling stands". Record: a MADR-0033 amendment or a new record, plus the specification text.

Open question: whether to fund decoder work or restate the promise, and for which lanes. The owner answers it.

### Reassessment on 2026-11-26

SC-010 still expresses a 1.2× performance threshold. The reported benchmarks include bottlenecks
beyond the decoder, so optimization can focus on measured routes. Narrowing the promise reduces
the coverage claim. Explicitly accepting the current gap keeps the requirement visible without
shipping a performance redesign. The owner must choose which workload claims must hold; the
historical ratios were not rerun for this classification.

### Evidence

- tests/common/sc010.rs: zip `single_large` `recorded: 1.27`, zip `ten_mib` `recorded: 1.35`, 7z `single_large` `recorded: 1.41`, 7z `ten_mib` `recorded: 1.11`, tar `recorded: 0.73` / `1.09`
- tests/common/sc010.rs `RECORDED_ON`: "Apple arm64, macOS 25.6; 7-Zip 26.03 (arm64); ..."
- tests/common/sc010.rs zip `single_large` `known_gap`: "... plus two fcntl(F_FULLFSYNC) the baseline never performs. Above SC-010's ceiling."
- docs/records/MADR-0033-sc010-measurement-scope-and-profile.md, Amendment (2026-09-10): "`zip/single_large`'s 1.27x and `7z/single_large`'s 1.41x are decode cost, not I/O policy"
- docs/records/MADR-0033-sc010-measurement-scope-and-profile.md, Considered Options 4: "**Relax or retire the ceiling**"
- Cargo.toml: `zip = { version = "2.2", default-features = false, features = ["deflate"], ... }` and `sevenz-rust2 = { version = "0.22", optional = true }`; `Cargo.lock` is git-ignored (`.gitignore`), so the resolved versions on the recording host (flate2 1.1.5, miniz_oxide 0.8.9, sevenz-rust2 0.22.2, lzma-rust2 0.20.1) are not part of the tree
- benches/extraction_ratio.rs: `.extract_all(ExtractionOptions::new(out.to_path_buf()))`
- ticket c4f35204 (per-entry double F_FULLFSYNC, out-of-scope shapes, state new); ticket 19bf877c (TAR/7z lanes, closed)

## Decide how an open-issues entry is closed when its remaining boxes describe a route that was deliberately not taken

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (CLAUDE.md, docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:6f24aa76-7439-42aa-a90b-ca802475f2e1, docs/project/open-issues.md#OI-0081-004 (CLOSED NOT PURSUED, box deliberately unticked), docs/project/open-issues.md#OI-0001-002 (fingerprint rejected, boxes cannot be ticked), CLAUDE.md (Register Archive Paths)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

Two entries in `docs/project/open-issues.md` have no work left but can never leave the live register under its current discharge rule, because the rule requires every Verification box to be ticked and their remaining boxes describe an approach the owner declined or replaced. OI-0081-004 is `CLOSED — NOT PURSUED` by AD 0074, and its one box asks for the very change AD 0074 declined. OI-0001-002's three boxes describe a per-entry metadata fingerprint that the owner rejected in favour of binding each read handle to the archive file (DCR-014), and its Status still says "PARTIALLY LANDED". The rule has no state for "declined", so both entries stay live indefinitely, and every pass over the register has to re-read and re-explain them.

### Background

The repository's `CLAUDE.md` section "Register Archive Paths" defines discharge for `docs/project/open-issues.md`: the Status line reads RESOLVED, CLOSED, WONTFIX or DUPLICATE, **every** `### Verification` box is ticked, and the body records no pending work; the register's own preamble repeats it, and `docs/project/open-issues-archive.md` holds no unticked box at all. That rule was set on 2026-09-13 to stop the register filling with finished entries, after 16 of 33 entries labelled RESOLVED turned out to be unfinished. OI-0081-004 ("ZIP extended-timestamp central-record convention", from Review 0081 finding R0081-0049) asked for the central-directory copy of the `0x5455` extended-timestamp block to carry the modification time only; AD 0074, an architecture decision record (AD) of 2026-09-06, declined both ways of doing it (writing ZIP central directories ourselves, or adding a second ZIP-writing dependency), and ticket 96be20d6 closed as NOT PURSUED. Its single box, "Central UT record carries mtime only (once the crate API allows)", is annotated "this criterion is not met and will not be ... Leave it unticked", and the 2026-10-09 update calls what remains "a register-convention question rather than ZIP work" and "an owner call". At HEAD nothing it describes has moved: `src/ffi/zip_writer.rs` still calls `options.add_extra_data(0x5455, extra, false)`, `Cargo.lock` pins `zip` 2.4.2, and AD 0074 is `status: active`. OI-0001-002 (from Review 0001 finding R0001-0020) asked for a per-entry metadata fingerprint in the listing-drift guards; the owner rejected it because the backends normalise those fields differently, so a widened comparison would refuse healthy archives, and DCR-014 — a design change record (DCR) of 2026-09-01 — records the substitute: every read backend binds its handle to the archive file and re-checks it at each re-open. Its three boxes are annotated "the fingerprint approach was rejected, not deferred" and "This box cannot be ticked by the change that discharged the exposure"; follow-ups it produced are tracked under their own tickets, so the body carries no pending clause of its own. The rule's gate is `scripts/doc-hygiene.sh` rule R1, which treats any `- [ ]` line as "not discharged" and also scans the whole entry for words such as "pending"; OI-0081-004 contains "pending" in a negated sentence, which is the false-suppression problem open ticket fc850ffd describes. The register already has a habit that bears on this: boxes whose criterion stopped fitting have been reworded and ticked with the reason given, such as OI-0001-004's third box and OI-0076-008's second box. This is type 2 because it is a rule about the register's contract, which the 2026-10-09 pass (ticket d8f6b11a) reported as "owner calls about the register's contract" and deliberately did not draft. Done means a ruling recorded where the rule lives, and both entries discharged under it or explicitly kept.

### Options

- **Restate the boxes and tick them** (source: ticket d8f6b11a's OI-0081-004 residual, "this box is restated as the no-change outcome AD 0074 chose and ticked on that basis"; precedent: OI-0001-004 box 3, OI-0076-008 box 2). OI-0081-004's box becomes "Decision recorded: the central record is not changed (AD 0074)" and ticks; OI-0001-002's boxes are restated in terms of the file-identity binding DCR-014 records and its existing test evidence, and its Status gets a terminal word naming DCR-014. The original wording stays in each box's comment. Effort: small, per entry. Blast radius: the register only; the rule and R1 are unchanged. Reversible. Record: none new (AD 0074 and DCR-014 exist). Cost: each future case needs the same per-entry judgement, and a restated box can read as if the original criterion was met.
- **Give the rule a "declined" state** (source: ticket d8f6b11a's OI-0081-004 residual, "the discharge rule gains a state for 'box records a declined route'"). A box marked as declined, citing the record that declined it, counts as discharged when the Status is CLOSED or WONTFIX; `CLAUDE.md`'s "Register Archive Paths", the register's preamble and R1's `- [ ]` test change together, and the archive would then hold declined boxes. Effort: moderate — a rule change plus a gate change that needs the probe discipline ticket fc850ffd sets out. Blast radius: every future discharge. Reversible. Record: the owner's rule in `CLAUDE.md`.
- **Leave them live** (source: the 2026-10-09 OI-0081-004 update, "this entry stays live"). Effort: none. Cost: the register keeps two entries with no work, which `/reopen` and every reconciliation pass will collect again.

Open question, for the owner: when an entry's remaining boxes describe a route that was deliberately declined or replaced, is it discharged by restating and ticking those boxes, by a new declined-box state in the rule, or not at all?

**Reassessment 2026-10-19 — Retain Type 2.** Compared restating/ticking the two entries, an explicit declined-box disposition, and leaving them live. An option (proposed by reopen): an explicit declined/replaced disposition that retains the original unchecked criterion and cites AD-0074 or DCR-014, with the register preamble and R1 taught the same rule. This avoids repeatedly rewriting a failed criterion into a different successful one. It needs row-bounded probes for an ordinary open box, a declined box, negated pending prose, and a neighboring entry; 101349cb and c9e726a8 remain separate open work. Current evidence still explicitly says Leave it unticked and the fingerprint approach was rejected. Promotion is not yet justified: the owner must choose the discharge convention and authorize its standing-instruction change. The existing rulings settle the ZIP/identity work, not this register contract.

### Reassessment on 2026-11-26

`CLAUDE.md` requires all verification boxes to be satisfied before archiving, while `OI-0081-004`
deliberately leaves a declined route unticked. Restating a criterion can record its replacement. A
distinct declined disposition changes register semantics and any validators. Keeping the entry
open retains visibility and leaves the archived set unchanged. The owner must choose how
deliberate non-work is recorded.

### Evidence

- CLAUDE.md — "Register Archive Paths": "An entry is discharged only when its `- **Status:**` line reads `RESOLVED`/`CLOSED`/`WONTFIX`/`DUPLICATE`, **every** `### Verification` box is ticked, and the body records no pending work."
- docs/project/open-issues.md — OI-0081-004 Status: "CLOSED 2026-09-06 — NOT PURSUED (AD 0074)."
- docs/project/open-issues.md — OI-0081-004 box: "this criterion is not met and will not be, because the item is closed as NOT PURSUED (AD 0074) rather than as done. Leave it unticked"
- docs/project/open-issues.md — OI-0081-004 Update (2026-10-09): "What remains is a register-convention question rather than ZIP work ... That is an owner call and nothing is drafted for it here."
- docs/project/open-issues.md — OI-0001-002 Status: "PARTIALLY LANDED 2026-09-01 ... the Verification boxes below stay unticked because of it"; box 1 comment: "the fingerprint approach was rejected, not deferred"
- docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md — the controlling record for OI-0001-002
- docs/records/index.yaml — AD-0074 `status: active`
- src/ffi/zip_writer.rs — `options.add_extra_data(0x5455, extra, false)`; Cargo.lock — `zip` version "2.4.2"
- docs/project/open-issues-archive.md — zero `- [ ]` lines
- scripts/doc-hygiene.sh — R1: `if re.search(r'^\s*-\s*\[ \]', blk, re.M) or PEND.search(blk): continue`
- ticket d8f6b11a (resolved) — OI-0081-004 residual: "Either the discharge rule gains a state for 'box records a declined route' ... or this box is restated as the no-change outcome AD 0074 chose and ticked on that basis. Both are owner calls"
- ticket fc850ffd (open) — R1's keyword scan is wrong in both directions
- ticket 96be20d6 (resolved, NOT PURSUED); ticket f84b31d1 (resolved)

## Decide the future of multi-volume (split) archive creation: build it, keep it deferred, or close it as a non-goal

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/architecture/mvp-scope.md, docs/project/implementation-impact-report.md, docs/project/intake.md, docs/project/stub-manifest.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:33a606e4-28bc-4989-aced-b4e9157e412f, docs/project/stub-manifest.md#DEF-002, docs/architecture/mvp-scope.md (Out-of-Scope: Split archive creation; Allowed DEFERRED Placeholders: split_size), docs/project/intake.md (Explicit Non-Goals), docs/project/implementation-impact-report.md (Immediate actions: decide whether to promote any DEF entry)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

No writer in the crate can produce an archive split across several volume files, for any format. The only trace of the feature is a reserved `split_size` value on the shared `CompressionOptions`: callers outside the crate cannot set it (the field is crate-private and has no setter), and inside the crate the create and modify paths refuse any value with `OperationBlocked`. The stub manifest still carries the gap as DEF-002, now its only row that is not closed, and the implementation impact report still holds an open action asking the project lead whether any deferral should be promoted into scope. No decision in either direction has ever been recorded, so as things stand the item can only close by building the feature.

### Background

DEF-002 is a row in `docs/project/stub-manifest.md`, the project's register of features that are architecturally present but not functional (each row is a numbered stub-manifest deferral, DEF-nnn); its exit condition reads "At least one writer honors split_size" and its status is "Open". Every other row in that table is closed — DEF-004, the last other open one, closed on 2026-09-05 — so DEF-002 is the manifest's only live deferral. The feature was planned from the start: task T058 in `specs/001-unified-archive/tasks.md`, "Implement multi-part archive support in src/creation.rs per CompressionOptions.split_size (DEFERRED to v0.2.0 - non-critical feature)", is still unticked, and `docs/architecture/mvp-scope.md` notes that "the v0.2.0 release shipped without it — R0071-0020". Earlier reviews deferred it without deciding it: IG-005-08 (a Review 0005 disposition record of 2025-01-07, catalogued `archived` in `docs/records/index.yaml`) rejected the finding because "Split archive creation is a complex feature that is not currently planned for implementation", and MADR-0028 (a decision record) rejected Review 0060's re-raise by pointing back at DEF-002. Ticket 9713ff01 asked for exactly this decision — its acceptance criterion was "A decision, recorded: implement, remove (breaking), or document as reserved with the rejection as the permanent contract" — but it was closed on 2026-08-21 as already-resolved because its premise ("accepted but ignored") was stale, and its closing comment left the feature deferred without choosing among the three. In the code, `CompressionOptions` in `src/options.rs` holds `pub(crate) split_size: Option<u64>` with a public read accessor `split_size()`, and the field's own rustdoc says "No setter replaces it", so options built outside the crate always carry `None`. Inside the crate, `CompressionOptions::validate_for_format` refuses `Some(_)` for every format with `OperationBlocked` and the message "split_size is not supported by any backend yet (DEF-002); leave it None"; the create path (`create_with_privacy` in `src/creation.rs`) and the modify commit preflight in `src/modification.rs` both call it, and the unit test `split_size_is_rejected_for_every_writable_format` pins the refusal. The per-format typed builders (`ZipCompressionOptions`, `SevenZCompressionOptions`, `LibarchiveCompressionOptions`) have no split field at all, and the field rustdoc already says where a working knob would go: "When split-volume creation ships, the knob returns on the typed builder for the format that implements it, not on this shared bag." The capability table in `src/format.rs` reports `multipart_write: Support::None` for every format, and `Limitations.md` §3 says "Creating a split 7z is not supported". The read side is further along: RAR multi-volume sets read fully, 7z numeric volume sets (`.001`, `.002`, …) have read end to end since 2026-09-05 as one concatenated archive through `src/volume_chain.rs`, and ZIP split volumes are only detected by name. Creation runs through two writers — the `zip` crate for ZIP (`src/ffi/zip_writer.rs`) and libarchive for 7z and the TAR family — and neither is wired to emit volumes. `docs/project/implementation-impact-report.md` (IIR-001, the project's single standing implementation impact report) still lists "Decide whether to promote any DEF entry into a subsequent MVP scope (requires new design change record if so)" as Open with owner "Project lead"; with DEF-002 the last open row, that action is in practice this decision. While the question stays open the deferral keeps being re-raised and re-derived — by Review 0005, by Review 0060, by ticket 9713ff01 and, for the intake wording, by ticket dae55e78. It is type 2 because nothing blocks any route: what is missing is the owner's choice, and each route needs a different record. Done means one route chosen and recorded — a design change record (DCR) if the feature is promoted, as IIR-001 requires, or a decision record if it is closed — with DEF-002 and the IIR-001 action updated to match, and, if the feature is built, at least one writer producing volumes plus a round-trip read test (ticket 9713ff01's own bar).

### Options

- **Promote and build split creation** (source: `docs/project/implementation-impact-report.md`, Immediate actions; ticket 9713ff01, "implement"). Needs a new DCR naming the format(s), the volume-naming scheme and where the option lives; the field rustdoc already puts the knob on the per-format typed builder. Format facts that set the effort: per `docs/CAPABILITY_MATRIX.md`, a 7z volume set is a plain byte split — the form `src/volume_chain.rs` already reassembles on read — while a split ZIP carries a spanning marker and disk-relative central-directory offsets and the `zip` crate refuses multi-disk archives; neither the `zip` crate writer nor the libarchive writers are wired for volumes today. Blast radius: `src/options.rs`, `src/creation.rs`, the chosen writer, `multipart_write` in `src/format.rs`, new tests, and every document that calls DEF-002 deferred. Largest effort of the four. Once a release ships it, it is public API, so it is cheaply reversible only before then.
- **Keep it deferred as it is** (source: `docs/architecture/mvp-scope.md` Out-of-Scope and Allowed DEFERRED Placeholders; `docs/project/intake.md` Explicit Non-Goals; MADR-0028). No effort and no record. DEF-002 stays Open against an exit condition only building the feature can meet, the IIR-001 action stays Open, and the item stays a candidate for the next review or drift sweep to re-raise.
- **Close as a non-goal, keep the reserved accessor and the refusal** (source: ticket 9713ff01, "document as reserved with the rejection as the permanent contract"). Needs a decision record, a strike or a rewritten exit condition on the DEF-002 row, and matching edits to mvp-scope's placeholder row, intake, IIR-001 and `docs/project/status.md`; the error text "not supported by any backend yet" and the rustdoc sentence "When split-volume creation ships" would be reworded so they stop promising the feature. No API change; reversible by a later DCR.
- **Close as a non-goal and remove the surface** (source: ticket 9713ff01, "remove (breaking)"; `docs/architecture/effort-and-risk.md`, "Implement or narrow API surface"). The same record and document edits, plus removing the public `CompressionOptions::split_size()` accessor — a breaking change, so it would be deprecated in one release and removed in a later breaking one — while the crate-private field, the refusal branch and its test can go at once. `multipart_write` can stay, reporting `None`. Reversible: re-adding an accessor later is additive.

Open question: should multi-volume creation be built, stay deferred, or be closed as a non-goal — and if closed, does the reserved accessor stay? Answered by the owner (IIR-001 names the project lead).

### Reassessment on 2026-11-26

`DEF-002` and `CompressionOptions` still reserve an accessor but offer no split-write request.
Implementation creates a new multi-volume output and failure contract. Continued deferral
preserves the accessor and current refusal. Closing the scope question can leave the accessor
reserved or remove it in a breaking release. The owner must pick supported formats and public API
direction.

### Evidence

- docs/project/stub-manifest.md DEF-002 row: "At least one writer honors split_size" | "Open"
- src/options.rs: "pub(crate) split_size: Option<u64>," and "No setter replaces it"
- src/options.rs validate_for_format: "split_size is not supported by any backend yet (DEF-002); leave it None"
- src/options.rs test split_size_is_rejected_for_every_writable_format
- src/options.rs: "When split-volume creation ships, the knob returns on the typed builder for the format that implements it, not on this shared bag."
- src/creation.rs create_with_privacy: "options.validate_for_format()?;"
- src/modification.rs commit preflight: "compression.validate_for_format()?;"
- src/format.rs: "multipart_write: Support::None" for every format
- Limitations.md §3: "Creating a split 7z is not supported."
- docs/architecture/mvp-scope.md Out-of-Scope: "Split archive creation | `split_size` exists but is **rejected, not ignored**"
- docs/architecture/mvp-scope.md Allowed DEFERRED Placeholders: "`split_size` | `src/options.rs` (CompressionOptions) | Field reserved for future multi-part creation"
- docs/project/implementation-impact-report.md Immediate actions: "Decide whether to promote any DEF entry into a subsequent MVP scope (requires new design change record if so) | Project lead | Open"
- specs/001-unified-archive/tasks.md: "- [ ] T058 [US3] Implement multi-part archive support in src/creation.rs per CompressionOptions.split_size (DEFERRED to v0.2.0 - non-critical feature)"
- docs/records/IG-005-08-split-size-unused.md: "Split archive creation is a complex feature that is not currently planned for implementation." (index.yaml status: archived)
- docs/records/MADR-0028-r0060-reject-already-tracked-gaps.md (Review 0060 re-raise rejected, pointing at DEF-002)
- docs/CAPABILITY_MATRIX.md: "unlike 7z a split ZIP is **not** a plain byte split (spanning marker, disk-relative central-directory offsets)"
- src/volume_chain.rs (7z numeric volume sets read as one concatenation)
- ticket 9713ff01 (resolved 2026-08-21; acceptance criterion asked for a recorded implement / remove / reserve decision)
- ticket dae55e78 (open; intake wording of the same field)
- commit db66e9f (2026-09-10, field demoted to pub(crate))

## Decide what RAR 'file reference' entries (written by rar -oi) become: extracted copies, or a skipped kind of their own

- **Type:** 2
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:e1128264-f4ac-4b53-9430-a3c106ae8db4
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

When the rar tool's -oi switch ('save identical files as references') finds a file whose content repeats an earlier one, it stores a file-reference entry: a header with no data that names the earlier file (UnRAR calls this redirection type FSREDIR_FILECOPY). The official unrar tool extracts it as an ordinary copy of that file. This crate lists it as a hard link, skips it in bulk extraction with a hard-link warning, and refuses it in single-file extraction, so the file is missing from the output under a warning that names the wrong thing. No record says this was intended; it falls out of how redirection types are mapped.

### Background

The item comes from the 2026-10-16 UnRAR source trace in docs/architecture/insight/unrar-file-bridge.md (finding F3, numbered F9 when first filed) and is TicGit ticket e1128264, already marked blocked with a 'Needs decision' comment; TicGit is the repository's local ticket tracker. RAR5, the current RAR archive format, can attach a redirection record to a file header, with five types: Unix symbolic link, Windows symbolic link, junction, hard link (type 4) and file copy (type 5). In src/ffi/wrapper.rs, parse_header_named turns each header into the crate's ArchiveEntry and maps redirection types 4 and 5 alike to EntryType::HardLink. Bulk extraction (extract_all_with_options) then emits ArchiveWarning::SkippedHardLink and skips the entry, and the shared single-entry gate validate_single_entry in src/security.rs refuses it with 'is a hard link; refusing to materialize per FR-022 link-skip policy'. FR-022, a functional requirement in specs/001-unified-archive/spec.md, says symbolic and hard links are skipped with a warning because their cross-platform handling is unreliable; a file reference is not a filesystem link but a regular file stored by reference to save space. A second reader reproduced the behaviour on 2026-10-18: rar 7.23 with -oi1:1 stored two identical 54000-byte files as one.bin plus a reference two.bin ('Type: File reference', 'Target: one.bin'), unrar x wrote two identical files, and the crate listed two.bin as HardLink, extracted only one.bin and three.bin with a SkippedHardLink warning, and refused two.bin in extract_file and extract_to_memory. Inside UnRAR, ExtractFileCopy performs the copy when a reference is extracted; its list of reference sources is built by AnalyzeArchive, which only ExtractArchive calls, and the library API this crate uses (dll.cpp) calls ExtractArchiveInit but never ExtractArchive. ExtractFileCopy also looks for the source under UnRAR's extraction directory, which this crate never sets because it hands UnRAR one staging file name per entry, so the library's own routine cannot simply be switched on. The wrapper does not ask UnRAR for the reference's target name either (it passes no RedirName buffer when reading headers), so today's listing carries no link target for these entries. While this is open, a caller loses a file that unrar would produce, and a security-auditing caller is told a hard link was present when none was; validate_integrity also counts the entry as a non-file. No record under docs/records mentions FILECOPY, so the behaviour is an accident of the redirection mapping rather than a decision. This is type 2 because the outcomes differ in kind (produce the file, or not) and the owner has to choose; every option is additive, because ArchiveWarning, UnsupportedEntryKind and EntryType are all #[non_exhaustive]. Done is a recorded policy, a listing type that matches it, and a test over an archive made with rar -oi.

### Options

Option 1, materialise (source: ticket e1128264, its acceptance criteria and its 'Needs decision' comment): list the entry as EntryType::File, optionally with its target in link_target (which needs a RedirName buffer on each header read); in extract_all, when the walk reaches a reference whose target was extracted earlier in the same walk, copy the target's output in Rust to the reference's sanitised path through the same temp-then-rename install the other files use; for single-file extraction, memory and stream reads and digests, resolve the target through the listing and decode the target's payload under the reference's name. Effort: moderate. The target name comes from the archive and needs the same path validation as any entry name; a selection that includes the reference but not its target needs handling (unrar itself unpacks the source to a temporary name in that case); integrity and digest code must decide what a reference contributes. Blast radius: RAR extraction output, listing types, validate_integrity counts, content digests. Reversibility: low once callers rely on the files appearing. Record: a new architecture decision record (AD) stating that file references are regular files and that FR-022 does not cover them. Option 2, skip under its own kind (source: ticket e1128264, acceptance criteria): list the entry with a distinct type and warn with a dedicated ArchiveWarning variant instead of SkippedHardLink; single-entry paths refuse with a matching message. Effort: small. Blast radius: callers matching on the warning and type. Reversibility: high, it can later move to option 1. Record: an AD documenting the deliberate gap, plus a note in docs/CAPABILITY_MATRIX.md because unrar produces the file. Option 3, skip through the existing special-entry class (proposed by reopen): list the entry as EntryType::Other and report ArchiveWarning::SkippedUnsupportedEntry with a new UnsupportedEntryKind (for example FileReference) and reason UnsupportedKindOnExtract, the way FIFOs and device nodes are reported under DCR-010 (the change record that makes extraction reject non-regular, non-directory entries on every backend). Effort: smallest; no new warning variant and an already-audited path. It does file a regular-file-by-content entry next to device nodes, which may mislead a reader about why it was skipped. Record: a dated amendment to DCR-010. Question to answer, by the owner: should RAR file-reference entries be produced as copies of their target, or reported as skipped — and if skipped, under a new warning or under DCR-010's unsupported-entry warning?

### Reassessment on 2026-11-26

`parse_header_named` still classifies RAR file references with hard links. Materializing
references changes which entries are produced and requires an explicit reference contract.
Retaining a skip with a dedicated reason is smaller and changes diagnostics. Documenting the
current skip preserves the observable result. The owner must decide which file-reference behavior
the API promises.

### Evidence

- src/ffi/wrapper.rs parse_header_named: '} else if header.redir_type == 4 || header.redir_type == 5 {' followed by 'EntryType::HardLink'
- src/ffi/wrapper.rs extract_all_with_options: 'warnings.push(ArchiveWarning::SkippedHardLink {' then 'fresh.skip_entry()?;'
- src/security.rs validate_single_entry: 'EntryType::HardLink => {' returning link_extract_blocked with LinkKind::Hard
- src/ffi/native/unrar/dll.cpp: 'Data->Extract.ExtractArchiveInit(Data->Arc);' and no call to ExtractArchive or DoExtract
- src/ffi/native/unrar/extract.cpp: AnalyzeArchive (the only RefList filler) is called from ExtractArchive; ExtractFileCopy handles FSREDIR_FILECOPY; ExtrPrepareName starts from 'DestName=Cmd->ExtrPath;'
- Second-reader probe 2026-10-18 at commit 4cadcef: rar a -oi1:1 archive, two.bin listed as HardLink, extract_all warned SkippedHardLink and wrote only one.bin and three.bin; unrar x wrote two.bin identical to one.bin
- specs/001-unified-archive/spec.md FR-022: 'Library MUST skip symbolic links and hard links during archive operations with a warning'
- docs/records/DCR-010-extraction-rejects-special-entries.md and src/error.rs ArchiveWarning::SkippedUnsupportedEntry
- docs/architecture/insight/unrar-file-bridge.md, finding F3

## Decide what the stub manifest's version number means, then make the stamp and its citations agree

- **Type:** 2
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:f1579596-5240-4a11-a4ab-f4d02f85cd8c
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

The stub manifest, the register of deferred and not-yet-functional features, still carries "Manifest version: 1, Date: 2026-04-13", and five other project documents cite version 1 as the manifest they are synced against. Eight commits have rewritten rows under that stamp since April, including changes to four rows' exit conditions, so "version 1" no longer names one specific body. Either the version must move when rows change, or the documents must stop presenting it as a pin to a fixed body.

### Background

docs/project/stub-manifest.md is the design-first-architecture workflow's inventory of placeholders: each of its seven DEF rows (DEF-001 to DEF-008; there is no DEF-003) names an out-of-scope feature that is architecturally present but not functional, its dummy behaviour, an exit condition and a status. Its header stamps "Manifest version: 1" and "Date: 2026-04-13". docs/project/phase-state.yaml records implementation.synced_stub_manifest_version as 1 and docs/project/status.md mirrors it, while docs/project/design-baseline.md, docs/project/skeleton-plan.md and docs/project/implementation-impact-report.md (the standing impact report, IIR-001) also cite version 1. The workflow's baseline rule says to "update the stub manifest version if placeholders changed", and the implement-working-mvp workflow's phase-0 check treats a difference between the pinned version and the manifest as drift that requires an impact report. Since 2026-04-13, git log --follow shows eight commits that changed the manifest: f94fdbe and 167eea0 (2026-04-14), 9d22a69 and 0a2e44e (2026-04-18), 2c7f349 (the 2026-08-20 repository reconstruction), 5246582 (2026-09-03 owner rulings), and, after this item was filed, 9a27f0a and 2dbe088 (both 2026-10-09). Several of those rewrites moved exit conditions, which is what a version stamp exists to freeze: DEF-001's and DEF-005's changed in April, DEF-007's was marked "criterion withdrawn by R0070-0076" in August, and DEF-004's was rewritten (following an amendment to AD-0035, architecture decision record 0035) and its row closed in October. Because the number never moved, the phase-0 drift check compares 1 with 1 and passes whatever the body says, and "synced to version 1" cannot tell a reader which of the many version-1 bodies anything was synced against. A first reader running the reconcile-docs command filed this as TicGit ticket f1579596 on 2026-09-14, and the second-reader check on 2026-10-18 found the drift wider than filed. One later change pulls the other way: commit 9a27f0a added a header note saying each row is "a live register entry, not a frozen closure record" whose cells are annotated in place with dated Superseded notes, a policy under which rows are expected to change without ceremony. That leaves a genuine choice about what the version number means, which is why this is type 2: one reading follows the workflow's bump rule, the other follows the register's own stated policy, and each touches different files. The workflow also ties version changes to baseline handling ("issue a new baseline ID or explicitly supersede the old one" when a material design change is approved), so a bump could raise the question of whether BL-001-retroactive, the current approved design baseline, is superseded. Done means the manifest's version stamp and every document that cites it agree, and the manifest says whether row edits bump the version.

### Options

- Bump and carry. Raise the manifest to version 2 with a new date, carry the new number into phase-state.yaml and status.md in the same change, and decide for design-baseline.md, skeleton-plan.md and the impact report whether they keep 1 as the value at baseline approval or move. Effort: a small edit across two to five files. Blast radius: the phase-0 drift check works again; if design-baseline moves, the workflow's baseline rule may call for superseding BL-001-retroactive. Reversible. Record: a design change record naming the affected artifacts is what the workflow expects for a material change. (source: ticket f1579596)
- Change record for the past rewrites. Write a design change record that lists the exit-condition changes the eight commits made and bumps the version as part of closing. Effort: larger, because it reconstructs eight commits' worth of row changes into one record. Gives the bump an auditable reason; ends in the same file edits as the first option. (source: ticket f1579596)
- Declare a series number. Keep version 1, extend 9a27f0a's header note to say that in-place row annotations do not change the version and that it changes only when the manifest's structure or scope changes, and reword the phase-state and status.md citations so they do not read as a pin to a fixed body. Effort: small. Blast radius: departs from the workflow's "update the stub manifest version if placeholders changed" rule and leaves the phase-0 drift check permanently blind to row edits. Reversible. Record: a decision record or change record, since it sets a project-level deviation from the workflow. (proposed by reopen)
- Bump with a version history. As the first option, plus a short version-history list in the manifest header mapping each version to its date and commit, so any cited version is determinate. Slightly more effort than the first option; makes later bumps cheaper to audit. (proposed by reopen)

Question to answer: when a stub-manifest row's exit condition or status changes, must the manifest version move and its citations follow, or is the version a series number under a live register? The project owner answers it, acting for the design track, to which the ticket assigns the manifest (phase-state.yaml's artifacts list names docs/project/stub-manifest.md but assigns no track).

**Reassessment 2026-10-19 — Retain Type 2.** Compared a content revision bump, treating 1 as a permanent series number, and a new DCR that carries a revised manifest. A combined option (proposed by reopen): retain the baseline identity, assign a new manifest content revision with a dated change summary, synchronize the two live pins (phase-state/status), and explicitly label the baseline/skeleton/IIR references as historical or update them through the design change that governs them. A series number alone leaves the implementation drift check unable to detect changed exit criteria. The manifest remains version 1 despite dated criterion changes and its live-row declaration. Promotion still requires the owner to settle whether the three baseline references are frozen snapshots or live sync assertions; a blind five-file number replacement would assert a re-sync that has not been established.

### Reassessment on 2026-11-26

`stub-manifest.md` calls its rows live, yet `phase-state.yaml` still pins version 1 after row
changes. Treating the number as a revision would require refreshing its mirrors when content
changes. Treating it as a series number would preserve the value and qualify what sync means.
Publishing a new baseline snapshot separates historical evidence from the live register. The owner
must decide the version semantics.

### Evidence

- docs/project/stub-manifest.md header: 'Manifest version: 1', 'Date: 2026-04-13'
- docs/project/stub-manifest.md header note (added by 9a27f0a): 'A live register entry, not a frozen closure record.'
- docs/project/stub-manifest.md: seven DEF rows (DEF-001, 002, 004, 005, 006, 007, 008)
- docs/project/phase-state.yaml: 'synced_stub_manifest_version: 1'; its 'artifacts:' list: 'stub_manifest: docs/project/stub-manifest.md'
- docs/project/status.md: 'Stub manifest version: 1'
- docs/project/design-baseline.md and docs/project/skeleton-plan.md: 'Stub manifest version: 1'; docs/project/implementation-impact-report.md: 'New stub manifest version: 1'
- git log --follow on the manifest after 2026-04-13: f94fdbe, 167eea0, 9d22a69, 0a2e44e, 2c7f349, 5246582, 9a27f0a, 2dbe088
- Exit-condition changes: DEF-001 and DEF-005 in 0a2e44e; DEF-007 'criterion withdrawn by R0070-0076' in 2c7f349; DEF-004 'criterion rewritten 2026-09-05' in 2dbe088
- design-first-architecture skill, change-control-and-resync reference, Baseline rule: 'update the stub manifest version if placeholders changed'
- implement-working-mvp skill, phase 0: drift exists if 'implementation.synced_stub_manifest_version differs from the manifest'
- ticket f1579596

## Decide when to remove the two superseded, caller-less `add_directory_recursive` methods on the raw ZIP and libarchive writers

- **Type:** 2
- **Verified:** yes — follow-up a design change record (DCR) calls for; checked undone against the tree on 2026-10-18
- **Sources:** ticgit:097fe228-5485-4126-bdc3-ff67de569b98, docs/records/DCR-013-recursive-creation-emits-directory-metadata.md
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`ZipWriter::add_directory_recursive` in `src/ffi/zip_writer.rs` and `LibarchiveArchive::add_directory_recursive` in `src/ffi/libarchive_wrapper/writer.rs` still implement the old leaf-only directory strategy that DCR-013 replaced, and nothing calls either of them. They survive only because they are `pub` inside the `#[doc(hidden)] pub mod ffi`, so the compiler does not flag them as dead. DCR-013 left removing or rerouting them to the work that decides what `ffi` exposes, but no current ticket or record carries that question. The decision needed is whether to remove (or reroute) them now or at a later release.

### Background

DCR-013 (design change record "Recursive creation emits every directory once, carrying source metadata, on both writers", 2026-08-21) changed recursive creation so every walked directory gets an entry with its source mtime and mode, instead of only empty leaf directories. The live route is `ArchiveState::add_directory_recursive` in `src/creation.rs`, which builds a `SourceManifest` and writes it through `Manifest::write_into`; both the deprecated `Archive::add_directory_recursive` facade method and `v2::WriteArchive::add_directory_recursive` forward to it. DCR-013's Known risk 3 records the leftovers: "The superseded leaf-only emit is still in the tree, with no caller", and both writers' methods "still branch on `DirWalkEntry::is_leaf_dir`, which is the exact strategy this record replaces". That still holds at HEAD: a search of `src/`, `tests/`, `examples/` and `benches/` finds no call to either writer method — every `add_directory_recursive` call in the test suites goes through the facade or the v2 handle — and no file under `tests/` imports `unified_archive::ffi::zip_writer` or calls a libarchive writer method. The `is_leaf_dir` field of the crate-private `DirWalkEntry` in `src/ffi/common.rs` is read only by those two methods; the manifest also uses `walk_directory_tree` but never reads that field. `src/lib.rs` exports the module as `#[doc(hidden)] pub mod ffi`, with a comment explaining that it is hidden rather than `pub(crate)` so integration tests can reach backend types, and that "Doc generation skips the module so it stays out of the published API surface". AD-0062 (architecture decision record, v0.3 API shaping) had decided to flip the module to `pub(crate) mod ffi`; the tree kept it public-but-hidden instead, for those tests. DCR-013 declined to act because removal "is a public-surface change on a hidden module and belongs with the AD 0058 / OI-0058-001 work that decides what `ffi` exposes at all". That work does not hold the question: ticket a0503f35 (open; the feature-first footprint split of OI-0058-001, an open-issues entry) is about feature gating and facade crates, names the libarchive FFI surface only as build footprint and never mentions what `ffi` exposes; AD-0058 Stage 1 is complete, and its Stage 2 facade crates are parked. The next release is already a breaking one: the CHANGELOG's Unreleased section opens "This will be 0.5.0, and the bump is forced", so removing a hidden public method at that release adds no new version cost. The risk of leaving them, as DCR-013 puts it, is "a future reader treating them as the live implementation, or copying from them"; a downstream crate calling one would also silently get the pre-DCR-013 archive layout. It is type 2 because the timing and shape of a public-surface removal, even on a hidden module, is an owner call that DCR-013 explicitly deferred. Done means the methods (and the `is_leaf_dir` field, if nothing else needs it) are gone or rerouted, or a recorded decision says when they will be, with a dated amendment on DCR-013 discharging Known risk 3.

### Options

- **Remove both methods now** (source: DCR-013 Known risk 3, "Removing them"). Delete `ZipWriter::add_directory_recursive`, `LibarchiveArchive::add_directory_recursive` and the `is_leaf_dir` field with its computation; no in-tree caller or test changes. Lands in the release already marked breaking (0.5.0); a `CHANGELOG.md` line covers any downstream caller of the hidden module. Smallest effort; record: a dated amendment on DCR-013. Reversible only by re-adding code.
- **Reroute them to the manifest now** (source: DCR-013 Known risk 3, "or pointing them at the manifest"). Keep both signatures and have each build a `SourceManifest` for its own output path and write it through `Manifest::write_into`, so a hidden caller gets the DCR-013 layout. Preserves the surface but needs namespace tracking that today lives on `ArchiveState`, so it duplicates the facade's route for methods nobody calls. More effort; record: DCR-013 amendment.
- **Deprecate now, remove at a later breaking release** (proposed by reopen). Mark both `#[deprecated]` naming the facade/v2 method in 0.5.0 and delete them in the release after. Gives any hidden caller one cycle of warning, at the cost of keeping the superseded code one release longer.
- **Leave them for an `ffi` exposure decision** (source: DCR-013, "belongs with the AD 0058 / OI-0058-001 work"). No effort now, but nothing currently tracks that decision (ticket a0503f35 does not mention `ffi`), so this route needs that question given an owner first; until then the dead code stays.

Open question: remove or reroute the two methods now, deprecate first, or wait for a decision on what `ffi` exposes? Answered by the owner.

### Reassessment on 2026-11-26

The raw `add_directory_recursive` methods remain public in the hidden `ffi` module, while
`src/creation.rs` uses the manifest path. Removal changes availability for direct users.
Deprecation gives those users a transition. Delegating to the manifest changes directory and
conflict handling. The owner must choose the compatibility policy even though the facade has no
need for the two methods.

### Evidence

- docs/records/DCR-013-recursive-creation-emits-directory-metadata.md Known risk 3: "The superseded leaf-only emit is still in the tree, with no caller."
- DCR-013: "Removing them, or pointing them at the manifest, is not attempted here: it is a public-surface change on a hidden module and belongs with the AD 0058 / OI-0058-001 work that decides what `ffi` exposes at all."
- src/ffi/zip_writer.rs: `pub fn add_directory_recursive(&mut self, dir_path: impl AsRef<Path>) -> Result<()>` with `if item.is_leaf_dir {`
- src/ffi/libarchive_wrapper/writer.rs (`impl LibarchiveArchive`): `pub fn add_directory_recursive(&mut self, dir_path: impl AsRef<Path>) -> Result<()>` with `if item.is_leaf_dir {`
- src/ffi/common.rs: `pub(crate) struct DirWalkEntry` field `pub is_leaf_dir: bool` — read only in zip_writer.rs and libarchive_wrapper/writer.rs
- src/creation.rs: `pub(crate) fn add_directory_recursive` builds `SourceManifest::build(...)` (the live route)
- src/archive/facade.rs and src/archive/mode_split.rs: both public add_directory_recursive methods forward to ArchiveState
- grep of src/, tests/, examples/, benches/: no call to ZipWriter::add_directory_recursive or LibarchiveArchive::add_directory_recursive; no `unified_archive::ffi::zip_writer` import in tests/
- src/lib.rs: `#[doc(hidden)] pub mod ffi;` with "Doc generation skips the module so it stays out of the published API surface"
- src/ffi.rs: `pub mod zip_writer;` (feature zip-write), `pub mod libarchive_wrapper;` (feature libarchive)
- docs/records/AD-0062-r0069-group-a-v0.3-api-shaping.md A.1: "`src/lib.rs` flips `pub mod ffi` → `pub(crate) mod ffi`"
- CHANGELOG.md Unreleased: "**This will be 0.5.0, and the bump is forced.**"
- ticket a0503f35 (open; feature split, does not mention ffi exposure)

Re-evaluated 2026-10-19: remains Type 2. Compared removing the two hidden-public leaf-only methods in the already-breaking 0.5 release, rerouting them through the manifest with duplicated namespace state, deprecating now and removing at a later break, and leaving them until an owned ffi-surface decision. A combined option (proposed by reopen) is deprecation toward the facade/v2 API followed by removal at an explicitly selected breaking release; it warns any external caller while avoiding a second manifest implementation. Immediate removal is smaller if the owner confirms no compatibility window is needed. DCR-013 Known risk 3 explicitly defers this public-surface choice, and the parked facade-crate ticket does not own ffi exposure. Neither doc(hidden) nor the existing 0.5 breaking release authorizes choosing a removal schedule. Jev confirms the decision dependency at 0.96. No code or release promise changed.

## Decide where the project constitution lives, since CONTRIBUTING.md binds contributors to a file no clone contains

- **Type:** 2
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:60902dc5-9ee1-4427-83aa-141a77ff7e7d
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`CONTRIBUTING.md`'s "Constitutional Principles" section summarises five principles "(see `.specify/memory/constitution.md`)" and ends with "All contributions must align with these principles." That file is not in the repository: `.gitignore` excludes `.specify/`, and `git ls-files .specify` returns nothing. It exists only in the owner's working copy. A contributor therefore cannot read the authority the guide binds them to, or tell whether the five-line summary is current. The fix is not a wording edit: someone has to decide where the constitution lives.

### Background

The constitution is a governance document produced by the spec-kit workflow (the `.specify/` tooling that also generated the design documents under `specs/001-unified-archive/`). In the owner's working copy it carries the five core principles plus sections on technology stack, resource constraints, development workflow, quality gates and an amendment procedure. `.gitignore` lists `.specify/` under its agent and AI configuration block, so none of it has ever been committed, and the ticket keeps the rest of `.specify/` out of scope because ignoring it is deliberate. `CONTRIBUTING.md` restates the five principles in one line each ("Robustness & Stability", "Pragmatic Performance", "Unified Interface", "Comprehensive Testing" with ">90% coverage", "Clear Contracts") and then makes them binding. CONTRIBUTING.md has been edited recently: commit 55bb533 on 2026-10-10 fixed its clone URL, and f6f72ee on 2026-10-15 added the snippet lane to its gate steps. The constitution reference was left as it was, because the ticket says a decision is needed first. The same file is also cited from tracked design documents: `specs/001-unified-archive/spec.md` points to constitution sections by line, `contracts/errors.md` cites "constitution Principle V", and `data-model.md` names `.specify/memory/constitution.md` directly, so those references dangle in a clone as well. The repository's `origin` remote is public, so committing the file publishes it, which is a choice only the owner can make. Until this is settled, the contribution guide's one normative pointer is unreachable for every contributor except the owner. It is type 2 because the ticket explicitly asks for a decision on where the principles live and offers alternatives, and the owner alone can choose to publish or retire a governance document. Done means every path `CONTRIBUTING.md` cites as normative exists in a fresh clone, made under `/Volumes/Temp/claude/Unified-Archiver/`, and, if the constitution stays out of the repository, no committed document binds a contribution to it.

### Options

- **Commit the constitution** (source: ticket). Either change the ignore rules so the one file is tracked, or move it. A bare `!.specify/memory/constitution.md` line after `.specify/` would not work, because git does not re-include a file whose parent directory is excluded; the rules would have to become `.specify/*`, `!.specify/memory/`, `.specify/memory/*` and `!.specify/memory/constitution.md`. The alternative is to move the file to a tracked location such as `docs/` and update the path in `CONTRIBUTING.md` and the `specs/001-unified-archive/` citations. Effort: small. Blast radius: the reference in CONTRIBUTING.md and the `specs/001-unified-archive/` citations all start resolving, and the document becomes public on `origin`, including sections beyond the five principles. Reversibility: low once pushed, because history keeps it. Record: none required; a short AD (architecture decision record) if the constitution is to govern alongside the AD and DCR (design change record) records.
- **Make CONTRIBUTING.md the authoritative copy** (source: ticket). Expand the existing five-line summary into the binding text and drop the `.specify` path. Effort: small. Blast radius: CONTRIBUTING.md only; the untracked file and the tracked copy can then drift apart, and the `specs/` citations still point at the untracked file. Reversibility: high. Record: none.
- **Stop presenting it as binding** (source: ticket). Rewrite the section to say what contributors must actually satisfy, such as the release gate, the records under `docs/records/` and the rules elsewhere in CONTRIBUTING.md, and keep the principles as background or remove them. Effort: small. Blast radius: changes the stated governance of contributions; the `specs/` citations would need a note that they refer to an uncommitted planning artefact. Reversibility: high. Record: optional AD to record the change of governance.

Open question: should the constitution be published in the repository, restated in CONTRIBUTING.md, or dropped as a binding authority? The owner answers it.

**Reassessment 2026-10-19 — Retain Type 2.** Compared publishing the entire private constitution, making the existing five public principles authoritative, and dropping the binding principles. A combined option (proposed by reopen): keep the five already-public principles and current contribution checks as the public policy, replace normative spec citations with links to that tracked policy, and mark any older constitution citations retained for provenance as historical. Leave agent configuration ignored. This is reversible and avoids publishing additional private sections merely to fix a link. Current search still finds the dangling path in CONTRIBUTING and data-model; other specs cite principles by name. Promotion requires an owner decision about whether any additional untracked governance sections remain binding; those obligations cannot be silently discarded or published.

### Reassessment on 2026-11-26

`CONTRIBUTING.md` cites the untracked constitution while telling contributors to follow its
summarized principles. Publishing the whole authority exposes material currently outside Git.
Making the public principles authoritative changes where contributors look. Removing the normative
reference reduces the policy rather than moving it. The owner must say which policy is public and
authoritative.

### Evidence

- ticket 60902dc5 (description; no comments)
- CONTRIBUTING.md: "The project follows five core principles (see `.specify/memory/constitution.md`):" and "All contributions must align with these principles."
- .gitignore: `.specify/`
- `git ls-files .specify` returns no paths at 4cadcef
- specs/001-unified-archive/contracts/errors.md: "Per constitution Principle V (Clear Contracts):"
- specs/001-unified-archive/data-model.md: "Constitution v1.1.0: `.specify/memory/constitution.md`"
- commits 55bb533 (2026-10-10) and f6f72ee (2026-10-15) edited CONTRIBUTING.md without touching this section

## Decide whether callers get a public way to read one entry's bytes by its listing id, for archives whose entry names collide

- **Type:** 2
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:81f344c0-8584-4ca9-afaf-a0d7d97613b5, docs/project/open-issues.md#OI-0076-001 (RA5 residual)
- **First seen:** 2026-09-13
- **Last seen:** 2026-11-26

### Description

When two entries in an archive have names that display the same, for example two names differing only in bytes that are not valid UTF-8 and so both render with the same replacement character, the name-based single-entry reads (`extract_to_memory`, `extract_to_stream`) refuse rather than guess, and tell the caller to use `extract_by_ids`. That route picks the right entry by its position in the listing but always writes to disk. There is no public way to get the bytes of one such entry into memory or as a stream, although the crate already does this internally. Exposing it adds public API, which the owner's ruling on the non-UTF-8 policy declined to do as part of that ruling, so it needs its own decision.

### Background

AD-0064 (architecture decision record 0064) sets the crate's non-UTF-8 path policy: each listed entry carries a lossy string `path` and, where the stored name differs, the exact bytes in `raw_path`. OI-0076-001, the open-issues entry for non-UTF-8 path fidelity in write and extract paths, asked in its Required Action (RA) 5 for a public way to extract an entry that a string cannot address. The owner ruled on 2026-09-03, recorded as an AD-0064 amendment, that `extract_by_ids` is that way and that no lookup keyed by raw name bytes will be added, because names are not unique and an id is. The same amendment measured what remains: a uniquely named non-UTF-8 entry still round-trips through its lossy `path`, but when two names collide, the name-keyed routes refuse with "Multiple entries match ...; refuse to pick one for single-entry extraction" and point to `extract_by_ids`, which extracts to a directory. The same refusal applies to an archive that simply stores one name twice, so the gap is not limited to non-UTF-8 names. The amendment names the internal routes that already read one entry by id, `ValidatedSource::extract_to_stream_by_id` in `src/extraction.rs` and `ReadBackend::extract_to_stream_by_listing_id` in `src/backend.rs` (overridden by the ZIP, 7z and libarchive backends), both `pub(crate)`, and says promoting either is adding public surface, which that ruling would not do, so it was filed separately as ticket 81f344c0. OI-0076-001 is marked mostly resolved with its RA5 box ticked and points to this ticket for the residual. `tests/integration/non_utf8_entry_names.rs` pins today's behaviour, including the refusal that names the id route. The v2 `ReadArchive` handle exposes `extract_to_memory(file_path)`, `extract_to_stream(file_path, bound)` and their `_with_options` forms, all keyed by name, plus `extract_by_ids` to disk; the legacy `Archive` equivalents are deprecated since 0.5.0, so a new route would naturally be added to v2 only. Until this is decided, a caller who needs one colliding entry's bytes must extract it to a temporary directory and read the file back, and on disk the two colliding names land on the same lossy filename (OI-0076-001's still-open actions). It is type 2 because it adds public API that the 2026-09-03 ruling did not take on; done means either a documented public by-id read route on `v2::ReadArchive` with tests, or a recorded decision that the disk route is the answer.

### Options

- **Promote a by-id stream route on v2 only** (source: ticket 81f344c0). Add a public `ReadArchive` method that takes an entry id and a `StreamBound` and returns a `StreamingExtractor`, delegating to the existing `extract_to_stream_by_id`. Small effort. One new public method; the name-keyed refusal message can then name it. Record: a dated AD-0064 amendment, since the 2026-09-03 amendment declined new surface. Reversible only before release.
- **Promote both stream and in-memory by-id routes** (source: ticket 81f344c0, "Promote a by-id `extract_to_memory` too, or stream only?"). As above plus a by-id `extract_to_memory`, and possibly `_with_options` forms to match the name-keyed set. More surface (two to four methods) and more tests, but it mirrors the existing name-keyed API one for one. Same record.
- **Decline and record the disk route as the answer** (proposed by reopen). An AD-0064 amendment states that colliding entries are read through `extract_by_ids` to a directory and gives the temporary-directory workaround; the ticket closes. No code; no new surface. Callers needing in-memory access to colliding entries keep the workaround.

Open question for the owner: should `v2::ReadArchive` gain a public by-id read route, stream only or stream and memory, or is extraction to disk the accepted answer?

### Reassessment on 2026-11-26

`ReadArchive` exposes extraction by ID to disk, while the internal by-ID readers already carry
backend-specific rules. A public bounded reader would cover remote or in-memory consumers. Adding
both stream and memory conveniences makes a broader commitment. Keeping disk-only access retains
the existing API. The owner must choose a public routing and lifetime contract.

### Evidence

- docs/records/AD-0064-r0075-non-utf8-path-policy-option-a.md, '## Amendment (2026-09-03, owner ruling — the id route is the answer to R0076-0083)': "No by-raw-bytes extraction surface will be added."
- Same amendment: "So the residual is exactly: **obtaining the bytes of one of two entries whose names collide, without touching the filesystem.**" and "Promoting either is adding public surface, which this ruling forbids, so it is tracked separately"
- src/security.rs `multiple_entries_reason`: "Multiple entries match '{}'; refuse to pick one for single-entry extraction. Use Archive::extract_by_ids() with the desired entry ID from list_files() instead."
- src/extraction.rs: `pub(crate) fn extract_to_stream_by_id(`; src/backend.rs: `fn extract_to_stream_by_listing_id(` (trait method, overridden in src/ffi/zip_wrapper.rs, src/ffi/sevenz_wrapper.rs, src/ffi/libarchive_wrapper/reader.rs)
- src/archive/mode_split.rs: `pub fn extract_to_memory(&self, file_path: &str)`, `pub fn extract_to_stream(&self, file_path: &str, bound: StreamBound)`, `pub fn extract_by_ids(`
- src/archive/facade.rs: `extract_by_ids` carries `#[deprecated(since = "0.5.0", note = "use unified_archive::v2::ReadArchive::extract_by_ids")]`
- docs/project/open-issues.md OI-0076-001: its 'Residual, tracked separately' note points at ticket 81f344c0 and reads "no in-memory route to one of two entries whose names collide"; its action list carries "- [x] Public extract-by-id (or extract-by-raw-bytes) API lands and is documented"
- tests/integration/non_utf8_entry_names.rs: `fn the_name_keyed_route_refuses_the_collision_and_names_the_id_route()` and `fn the_destination_name_is_still_lossy_which_this_ruling_does_not_close()`

Re-evaluated 2026-10-19: remains Type 2. Compared a v2-only by-id stream, paired stream/memory convenience methods, and retaining the current disk route. A proposed option is a bounded v2 stream built on the existing validated-id path, with callers able to collect it into memory under a cap; add a convenience memory method only if separately wanted. This avoids enlarging the deprecated facade and preserves id-based selection without a raw-byte-name API. AD-0064 explicitly says promoting the private route adds public surface that the ruling forbids, so the owner must authorize that specific change. This is different from the new collapse and per-member metadata tickets, which expressly request public methods without that prohibition. Jev classifies needs_decision 0.99, auto. No public byte-read API changed.

## Decide whether crate-internal write and modify backend traits (`WriteBackend`, `ModifyBackend`) are wanted at all

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/architecture/mvp-scope.md, docs/project/intake.md, docs/records/AD-0053); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:46663f13-8f3b-4f05-82b7-b66862fb6535, docs/architecture/mvp-scope.md (Out-of-Scope: Backend trait abstraction), docs/project/intake.md (Explicit Non-Goals: Write/modify backend trait abstraction), docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md (LibarchiveWriter impls a future WriteBackend)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

The crate abstracts its read backends behind a crate-internal `ReadBackend` trait, but writing and modifying still dispatch by hand over enums. `docs/architecture/mvp-scope.md` and `docs/project/intake.md` both say `WriteBackend` / `ModifyBackend` traits remain deferred "per AD 0053", yet AD-0053's own list of the unexecuted work it governs does not include them, and no ticket, open-issues entry or stub-manifest row tracks them. The deferral therefore points at a record that does not hold it, and nobody has decided whether the traits should exist.

### Background

AD-0053 (architecture decision record "Review 0068 Group D — design baseline for the remaining architectural pass") planned a backend trait under D1 and, under D9, a libarchive reader/writer split in which "`LibarchiveWriter` impls a future `crate::backend::WriteBackend`". D1 shipped as `pub(crate) trait ReadBackend` in `src/backend.rs`, implemented by the ZIP, 7z, libarchive and UnRAR backends, and AD-0053's 2026-09-01 amendment records it complete. D9 was executed on 2026-07-20 as a module split (`src/ffi/libarchive_wrapper/{reader,writer}.rs`) that kept one `LibarchiveArchive` struct, so there is no separate writer type for a write trait to attach to; the amendment keeps "the D9 field-level split" as later work. The same amendment names what AD-0053 still governs as "D2 migration steps 3-4, the D3 `&ReadArchive` re-homing, the D9 field-level split, and D10's large-file splits" — no write or modify trait — and its 2026-09-03 amendment records D2 step 3 as done. The `src/backend.rs` module doc still says "This file is the read core only; the planned `WriteBackend` / `ModifyBackend` traits sit alongside the OI-0076-004 parity work", but OI-0076-004 (an open-issues entry, OI) was resolved on 2026-06-06 without them. Write dispatch today is enum-based: since 2026-09-10 (commit 5d1d6c7, under ticket 9448d81e) `WriteArchiveBackend` in `src/archive.rs` holds `ZipWriter` and `Libarchive`, and `src/creation.rs` adds a local `pub(crate) enum WriteBackend<'a>` with `Zip` and `Libarchive` arms — an enum that shares the deferred trait's name but is not it, a trap both ticket dd9d7321 and ticket be1a831a flagged. Modification covers only ZIP and 7z (`Limitations.md` §2) and reads through libarchive per AD-0071 (architecture decision record "libarchive owns ZIP modification"), so the modify side has one reader and two writers. Three documents carry the deferral: `docs/architecture/mvp-scope.md`'s Out-of-Scope row has read "Further `WriteBackend` / `ModifyBackend` traits remain deferred — see AD 0053" since at least the 2026-08-20 reconstruction of the tree, and on 2026-10-09 commit 32c59a8 (ticket dd9d7321 resolved, ticket be1a831a closed as its duplicate) narrowed `docs/project/intake.md` and `docs/project/design-baseline.md` to the same position — intake adding that IG-014-001's rationale, manual dispatch "is explicit and maintains performance", "still stands for the write/modify path", while design-baseline's Out-of-Scope line keeps "*write/modify* backend trait abstraction". IG-014-001 is a Review 0014 disposition record (IG = legacy review-disposition record, read-only), catalogued `archived`, whose future consideration was "Consider during next major refactoring of the backend architecture". Because the traits would be crate-internal, adding or dropping them changes no public API; the cost is internal code and test churn only. While the item stays open, those three documents and the `src/backend.rs` module doc promise deferred traits that no governing record or tracker holds, so following the records can never close or withdraw the deferral. It is type 2 because building, re-homing or withdrawing the deferral are all available and the choice is the owner's. Done means the choice is recorded (an AD-0053 amendment or a new record) and mvp-scope, intake, design-baseline and the `src/backend.rs` module doc say the same thing.

### Options

- **Build the two traits** (source: AD-0053 D9, "`LibarchiveWriter` impls a future `crate::backend::WriteBackend`"; mvp-scope and intake, "remain deferred"). Define `pub(crate)` traits over the two writers (and, for modify, over the one-reader/two-writer pairing), replacing the `WriteBackend` enum in `src/creation.rs` and the match arms on `WriteArchiveBackend`. With only two write backends the trait removes little dispatch; AD-0053's D9 field-level split is a natural precursor because `LibarchiveArchive` is one type with read and write constructors. Medium effort, internal only, no public API change; needs an AD-0053 amendment adding it to the governed remainder.
- **Withdraw the deferral; enum dispatch is the design for write and modify** (source: IG-014-001's rationale as intake keeps it for the write/modify path). Record it (an AD-0053 amendment, or an amendment to IG-014-001), reword mvp-scope and intake, and fix the `src/backend.rs` module doc. Smallest effort; reversible by a later record if a third writer ever appears.
- **Keep it deferred but give it a home** (proposed by reopen). An AD-0053 amendment that adds the traits to the governed remainder with a stated trigger (for example "a third write backend"), or a backlog entry. No code; the deferral gains an owner and a condition.
- **Leave as is** (source: current mvp-scope and intake wording). No effort; the deferral keeps pointing at a record that does not hold it.

Open question: are internal write/modify traits wanted, or is enum dispatch the settled design for those paths? Answered by the owner.

### Reassessment on 2026-11-26

`src/creation.rs` uses an enum for its two writers, and AD-0053 does not put a write trait in its
final remaining scope. Introducing traits changes internal routing and multiplies the
implementation changes. Retaining enum dispatch requires only a scope correction. Recording a
trigger such as a third backend preserves the option with little immediate code cost. The owner
must settle the internal architecture target.

### Evidence

- docs/architecture/mvp-scope.md Out-of-Scope: "Further `WriteBackend` / `ModifyBackend` traits remain deferred — see AD 0053." (present since the 2026-08-20 reconstruction, commit 2c7f349; untouched by 32c59a8)
- docs/project/intake.md: "`WriteBackend` and `ModifyBackend` traits remain deferred per AD 0053. (`src/creation.rs`'s `WriteBackend` is a local enum, not that trait.)"
- docs/project/design-baseline.md Out-of-Scope: "*write/modify* backend trait abstraction"
- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md D9: "`LibarchiveWriter` impls a future `crate::backend::WriteBackend`."
- AD-0053 2026-08-04 amendment: D9 "**executed 2026-07-20** as a module-level split"
- AD-0053 2026-09-01 amendment: "The unexecuted remainder this record governs is therefore now: D2 migration steps 3-4, the D3 `&ReadArchive` re-homing, the D9 field-level split, and D10's large-file splits."
- AD-0053 2026-09-03 amendment: "D2 migration step 3 is done"
- src/backend.rs: "pub(crate) trait ReadBackend" with four implementations
- src/backend.rs module doc: "This file is the read core only; the planned `WriteBackend` / `ModifyBackend` traits sit alongside the OI-0076-004 parity work."
- docs/project/open-issues.md, Archived entries index: "OI-0076-004 — RESOLVED 2026-06-06"
- src/creation.rs: "pub(crate) enum WriteBackend<'a> { Zip(&'a mut ZipWriter), Libarchive(&'a mut LibarchiveArchive) }" (each arm feature-gated)
- src/archive.rs: "pub(crate) enum WriteArchiveBackend" — commit 5d1d6c7 (2026-09-10, "split ArchiveBackend into read and write halves per AD-0053 D2")
- docs/records/IG-014-001-manual-dispatch-in-archive-methods.md: "The current manual dispatch is explicit and maintains performance."; "Consider during next major refactoring of the backend architecture." (index.yaml status: archived)
- commit 32c59a8 (2026-10-09; touches docs/project/intake.md and docs/project/design-baseline.md only); ticket dd9d7321 (resolved); ticket be1a831a (duplicate); ticket 9448d81e (resolved)

## Decide whether file extraction keeps paying two full disk-cache flushes for every extracted entry

- **Type:** 2
- **Verified:** yes — 2026-09-10; `AtomicOutputFile::commit` and `sync_parent_dir` are both in `src/ffi/common.rs`
- **Sources:** ticgit:c4f35204-e6ca-4656-94d4-30f749410a68
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

Every entry this crate extracts from a ZIP or 7z archive is written to a temporary file, flushed to the device, renamed into place, and then its parent directory is flushed as well. On macOS each of those flushes is a full device-cache barrier (`F_FULLFSYNC`), so an extraction of many small files spends most of its time waiting on the disk. The 7-Zip command-line tool the project benchmarks against performs no flush at all, which makes this crate 4.4 to 5.3 times slower on many-entry archives. Relaxing it would reverse two deliberate earlier review decisions, so it waits on an owner ruling about how much durability extraction should promise.

### Background

The cost sits in `AtomicOutputFile::commit` in `src/ffi/common.rs`, the staged writer behind `write_entry_atomically`, which the ZIP backend (`src/ffi/zip_wrapper.rs`) and the 7z backend (`src/ffi/sevenz_wrapper.rs`) use for every entry they write to disk. `commit` first calls `sync_all()` on the payload file; the in-code comment cites review finding R0080-0071 (finding 71 of review 0080), which chose `sync_all` over `sync_data` because permissions and modification time are stamped onto the handle just before commit and `fdatasync` does not promise to flush inode metadata. After the rename it calls `sync_parent_dir`, which opens the parent directory and calls `sync_all()` on it; that call comes from review finding R0075-0037, so that a crash cannot leave a file whose name was never made durable, and a failure there is reported as a warning rather than an error. On Apple targets Rust's standard library implements both `sync_all` and `sync_data` with `fcntl(F_FULLFSYNC)`, so the R0080-0071 choice between them changes nothing on macOS and only matters on Linux. The cost was exposed by MADR-0033 (a lightweight architecture decision record under `docs/records/`), which defined how success criterion SC-010 is measured: extraction within 1.2x (20%) of the native `7zz` tool, a ceiling the ticket says must not be relaxed to accommodate whatever is chosen here. `tests/common/sc010.rs` records the out-of-scope many-entry shapes at 4.37x for `many_small` (500 entries of 64 KiB) and 5.31x for `tiny_swarm` (2000 entries of 1 KiB), ratcheted at 5.00x and 6.50x, measured on a RAM-disk destination, so the cost on physical storage has not been measured and is likely higher. Those shapes are excluded from the SC-010 promise precisely because their cost is this durability policy rather than extraction speed; MADR-0033's 2026-09-10 amendment attributes the in-scope single-entry gap to decode cost instead. The policy is also not uniform across backends today: the UnRAR extraction path in `src/ffi/wrapper.rs` (`finalize_staged_file` plus `sync_parent_dir`) flushes both and treats a failed directory flush as an error, while the libarchive extraction path used for TAR and the other libarchive formats (`install_staged_file` in `src/ffi/libarchive_wrapper/reader.rs`) renames its staged file with no flush at all. The owner has also said the Linux and Windows halves of this item are not to be worked until called for, so only the macOS behaviour is in play now. It is type 2 because every route either keeps a measured cost or weakens a crash-safety guarantee that two reviews added on purpose, and that trade belongs to the owner. Done means a recorded durability policy for extraction, the code and the backends brought in line with it, and the SC-010 ratchets re-recorded with a reason if the numbers move.

### Options

- **Keep both flushes and accept the ratio** (source: ticket c4f35204). No code change; the many-entry ratchets stay as they are and the per-entry cost remains the documented price of crash-safe extraction. Effort is a short record (a MADR stating the extraction durability policy) so the question is not re-raised. Fully reversible. Leaves the backend inconsistency (libarchive extraction never flushes) to be answered separately.
- **Flush each parent directory once per extraction instead of once per entry** (source: ticket c4f35204). `commit` stops calling `sync_parent_dir`; the extraction loops in the ZIP, 7z and UnRAR paths collect the directories they wrote into and flush each once at the end. Roughly halves the barrier count on many-entry archives and keeps the payload flush. Moderate effort across three backends; changes R0075-0037's guarantee from per entry to per extraction, so a crash mid-run can lose names of files already reported extracted. Needs a record superseding that review decision. Reversible.
- **Make durability a caller choice on `ExtractionOptions`, defaulting to today's behaviour** (source: ticket c4f35204). Adds public API (a builder method, and its mirror on the v2 surface if one is kept) and plumbing into every staging path, including deciding what the libarchive path does under each setting. Largest effort and a permanent public surface once released; nothing changes for callers who do not opt in. Needs an architecture decision record for the new option.
- **Use `sync_data` where the platform distinguishes it** (source: ticket c4f35204). A one-line change in `commit`, but a no-op on macOS, where both calls are `F_FULLFSYNC`, so it does not move the measured ratios; it only affects Linux, whose work is deferred by owner instruction. Reverses R0080-0071's reasoning about metadata durability.

Whichever route is taken, the libarchive extraction path that flushes nothing should be brought to the same policy or the difference written down (proposed by reopen). Open question for the owner: should extraction keep paying two full flushes per entry, and if not, which guarantee is given up?

### Reassessment on 2026-11-26

The staging path and final installation have separate persistence concerns. Keeping both flushes
preserves the strongest current durability. Using one full flush changes which failure window the
library covers. Exposing a caller durability option adds API and test surface but allows callers
to choose the cost. The owner must select the default guarantee.

### Evidence

- src/ffi/common.rs, `AtomicOutputFile::commit`: "// R0080-0071: `sync_all` (fsync), not `sync_data` (fdatasync)." followed by `.sync_all()` on the payload file
- src/ffi/common.rs, `AtomicOutputFile::commit`: "// R0075-0037: best-effort parent-directory sync so the new directory entry is durably observable after a crash." then `if let Err(e) = sync_parent_dir(&final_path)` with an `eprintln!` warning
- src/ffi/common.rs, `sync_parent_dir`: opens the parent with `std::fs::File::open(parent)` and calls `dir.sync_all()`
- src/ffi/common.rs, `write_entry_atomically` calls `AtomicOutputFile::create`; callers are in src/ffi/zip_wrapper.rs and src/ffi/sevenz_wrapper.rs
- `src/ffi/wrapper.rs` commits the RAR staging file with `AtomicOutputFile::commit_with_required_parent_sync`, which flushes both the file and the parent and reports either failure.
- src/ffi/libarchive_wrapper/reader.rs, `install_staged_file`: renames via `rename_with_overwrite` / `rename_noclobber` with no flush of file or directory
- tests/common/sc010.rs: `many_small` "recorded: 4.37, ceiling: 5.00" and `tiny_swarm` "recorded: 5.31, ceiling: 6.50", both `in_scope: false`; known_gap "two fcntl(F_FULLFSYNC) per entry (payload file plus parent directory) that the baseline never performs"
- tests/common/sc010.rs `RECORDED_ON`: "destination /Volumes/Temp (HFS+ on a RAM disk)"; `MAX_RATIO: f64 = 1.2`
- docs/records/MADR-0033-sc010-measurement-scope-and-profile.md, Consequences: "On Apple targets Rust maps both `sync_all` and `sync_data` to `F_FULLFSYNC`, so the `sync_all`-over-`sync_data` reasoning recorded in R0080-0071 is a no-op on this platform."
- ticket c4f35204: "Do NOT relax SC-010's ceiling to accommodate whichever is chosen." and "the Linux/Windows halves of this are not to be worked until the owner calls for them"

## Decide whether in-place opening of self-extracting payloads should stay limited to files named like executables

- **Type:** 2
- **Verified:** yes — 2026-09-10, filed from the code as part of `32ae28`'s second half
- **Sources:** ticgit:b0818b4c-656b-42ed-b2e2-30953542f05e
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

`Archive::try_open_in_place` in `src/archive.rs` serves a self-extracting (SFX) payload in place only when the outer file has an executable-looking extension (`extension_suggests_executable`: `exe`, `com`, `scr`, `app`, `run`, `sh`, `bash`). Any other file given to `open_at_offset` is first copied to a temp file. The reason the gate was installed went away on 2026-09-10, but the gate was kept on purpose, because lifting it changes documented behaviour for callers nobody has decided about. The owner has not chosen whether to lift it, keep it, or narrow it. The inline comment at the check still restates the old, discharged reason, although it points at the doc comment that gives the current one.

### Background

An SFX file is a program stub followed by an archive payload. `Archive::open_at_offset(path, offset)` opens that payload, and `open_sfx` finds the offset by detection. Both reach `try_open_in_place` through the crate-internal `open_at_offset_with_format_hint_and_progress`, and the password reopen path calls it as well. Since 2026-08-21 (ZIP) and 2026-09-01 (RAR and 7z), payloads in those formats are opened where they lie, under DEF-001 (a deferral in `docs/project/stub-manifest.md`) and DCR-015 (a design change record). The extension check is the first statement of `try_open_in_place`, and every arm shares it. It was installed because a password-bearing extraction reopened the archive through `Archive::open_encrypted` against the outer file, which finds an embedded payload only through its SFX fallback, and an executable extension is what admits a file to that fallback. Ticket 32ae28fe (closed) removed that dependency on 2026-09-10. `reopen_with_password_if_set` in `src/extraction.rs` now calls `try_reopen_in_place_with_password` with the handle's recorded offset and never looks at the outer name. The doc comment on `try_open_in_place` records this re-evaluation ("The gate is nevertheless **kept**"), but the inline comment above the check still says "without an executable extension a password-bearing extraction cannot reopen an in-place handle". Lifting the gate changes two documented behaviours for callers whose file is not named like an executable. `Archive::payload_access()`, which is public so a caller can budget temp space, starts answering `InPlace` where it answered `Staged`. And the handle reads the live file instead of a private copy: `PayloadAccess::InPlace`'s documentation describes that trade, saying an in-place handle is exactly as exposed to changes in the source file as an ordinary `Archive::open`. The same documentation notes that the AD 0040 payload ceiling (`docs/records/AD-0040-sfx-payload-size-ceiling.md`) doubled as a size refusal for staged handles, and that it does not apply in place. Nothing is blocked on the answer: every SFX-shaped input already opens in place on all three arms, with and without a password. The "staging backends" row of `docs/architecture/mvp-scope.md` records that the gate is kept and was re-filed as its own ticket. It is Type 2 because each option changes, or deliberately keeps, a documented behaviour. Done means a recorded ruling; code that matches it, including the corrected inline comment; and, if the gate is lifted or narrowed, updated `PayloadAccess` and AD 0040 text and an updated mvp-scope row.

### Options

- **Lift the gate** (source: ticket b0818b4c). Delete the extension check. Effort: a one-line code change plus documentation and tests. Blast radius: every `open_at_offset` caller whose file is not named like an executable. For them `payload_access()` flips to `InPlace`, the AD 0040 ceiling stops applying, and reads go to the live file. Reversible in code, but callers can observe the behaviour once it ships. Record: an AD 0040 amendment, the `PayloadAccess` rustdoc, and the mvp-scope row.
- **Keep the gate** (source: ticket b0818b4c). No behaviour change; correct the stale inline comment so it gives the reason the gate is kept. Effort: smallest. Leaves non-executable-named payloads paying the copy. Record: a dated note that the gate is kept on purpose (an AD 0040 amendment or the mvp-scope row).
- **Narrow to explicit offsets** (source: ticket b0818b4c). Admit any name when the caller passed an explicit offset to the public `open_at_offset`, and keep the gate for detection-driven opens such as `open_sfx`. Effort: small to moderate, because the explicit and detection-driven paths currently converge on one internal function and would need a flag telling them apart. Blast radius: explicit-offset callers only. Record: as for lifting.

Open question: whether `try_open_in_place` keeps requiring an executable-looking name. The owner answers it.

### Reassessment on 2026-11-26

DCR-015 and the scope register distinguish the executable-name guard from the already-landed
encrypted reopen. Lifting the guard expands which inputs use in-place access and changes snapshot
behavior. Keeping it preserves disk-copy behavior on nonmatching paths and warrants an accurate
rationale. A narrowed rule needs its own scope and tests. The owner must decide the observable
in-place policy.

### Evidence

- src/archive.rs `try_open_in_place`: `if !crate::format::extension_suggests_executable(path_ref) { return Ok(None); }`
- src/archive.rs inline comment at that check: "without an executable extension a password-bearing extraction cannot reopen an in-place handle, so admitting one here would trade a copy for a failure"
- src/archive.rs doc comment: "**Re-evaluated 2026-09-10, when that reopen landed** ... The gate is nevertheless **kept**"
- src/extraction.rs `reopen_with_password_if_set`: `if let Some(offset) = handle.in_place_payload_offset() && let Some(reopened) = ArchiveState::try_reopen_in_place_with_password(handle.path(), offset, pw.as_str())?`
- src/archive.rs `PayloadAccess` rustdoc: "A staged handle read a private copy, so it was **immune to a concurrent rewrite of the source**" and "**The ceiling doubled as a size refusal.**"
- src/format.rs `extension_suggests_executable`: exe, com, scr, app, run, sh, bash
- docs/architecture/mvp-scope.md "staging backends" row: "the gate is kept anyway, for a cause that is not the one recorded above"
- ticket 32ae28fe (offset-aware encrypted reopen, closed)

## Decide whether libarchive streaming should refuse an entry that decodes short of the data it promises

- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket; `tests/libarchive_sparse_entry_test.rs` carries the `short_map` builder it names
- **Sources:** ticgit:654fadbe-9261-4125-b3df-f32b30561b20
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

For a libarchive-backed entry (TAR family, ISO, raw compressed streams) whose decoder reaches a clean end before the last data run the entry promises, `extract_all`, `extract_files`, `extract_to_memory` and `validate_integrity` report corruption. `extract_to_stream` instead returns `Ok` with a full-length stream whose missing part is zeros. The case is reproduced with an old-GNU sparse tar whose second data run has no bytes behind it. One entry is a failure through four calls and a success through one, and nothing in the API warns about it. The streaming documentation also promises that under `StreamBound::DeclaredSize` a violation never surfaces "as silent success", which this case contradicts.

### Background

Ticket 654fadbe was found on 2026-09-09 while fixing R0002-0004 (commit `d6c6f70`, "stop reading a sparse entry's trailing hole as truncation"; the ticket cites the id `69a5233`, which does not resolve in this repository), which taught the reader that a sparse entry's declared size counts its holes; the behaviour was there before that change. The non-streaming paths in `src/ffi/libarchive_wrapper/reader.rs` compare the decoded logical end with the end of the entry's last sparse run (`entry_sparse_data_end`, falling back to the declared size). On a mismatch they raise `Corruption` "Declared size N bytes but decoded M bytes", the declared-size contract from review findings R0080-0014 and R0001-0017. Streaming goes through `LibarchiveStreamReader`, whose `Read` calls `archive_read_data` and stops at its first zero return, with no comparison against the promised extent. `archive_read_data` fills holes with zeros, so the stream reaches the full declared length and the `StreamBound::DeclaredSize` exact-length check, which turns an early end into `UnexpectedEof`, is satisfied. `stream_payload_to_sink_by_listing_id` uses the same reader, so the sink path, which the digest walk uses, behaves the same way. `tests/libarchive_sparse_entry_test.rs` builds the case with `short_map`, and `a_sparse_run_the_decoder_cannot_fill_is_still_corruption` asserts the rejecting paths while deliberately saying nothing about streaming. The ticket reports that bsdtar, libarchive's own command-line tool, accepts this input and zero-pads it, so the permissive reading is defensible; the crate has committed to the strict one everywhere else. While this stays open, a streaming consumer cannot tell fabricated zeros from real data, and the `src/streaming.rs` violation table overstates what the libarchive backend guarantees. It is Type 2 because refusing would newly reject archives that stream successfully today, while staying permissive needs a written exception to a documented contract. Done means either streaming reports the same corruption at end of stream, pinned by extending the test to the streaming and sink paths, or the exception is documented on `extract_to_stream` and in the `StreamBound` table, pinned by a test that expects `Ok`.

### Options

- **Make streaming refuse it** (source: ticket 654fadbe, option a). Give the stream reader the entry's sparse map, either by reading with `archive_read_data_block` as the non-streaming paths do or by comparing the position at end of stream against `entry_sparse_data_end`, and return an error at end of stream when they disagree. Effort: moderate. Blast radius: every libarchive streaming read and the sink path, and some archives that stream today would start failing (bsdtar accepts them). Reversible. Record: none new, since this implements the existing declared-size contract, but the behaviour change deserves a changelog line.
- **Stay permissive and document** (source: ticket 654fadbe, option b). Document on `extract_to_stream` and in the `src/streaming.rs` table that libarchive sparse entries are zero-filled and not checked against their map, and pin `Ok` in a test. Effort: small. Blast radius: documentation and one test. Record: a written exception to the declared-size contract; where to record it is part of the decision.
- **Strict only when asked** (proposed by reopen). Keep plain `extract_to_stream` permissive, but have `StreamBound::DeclaredSize`, the mode whose documentation already promises "never as silent success", enforce the sparse map. Effort: moderate (the same reader work as the first option, behind a mode). Blast radius: only callers that ask for exact length. Record: a rustdoc change on `StreamBound`.

Open question: whether streaming reads hold libarchive entries to their promised data extent. The owner answers it.

### Reassessment on 2026-11-26

The pull libarchive reader still calls `archive_read_data`, whereas other paths inspect reported
data extents. Strict validation of sparse data requires retaining valid holes while checking that
data extents are present. Limiting strict validation to an explicit stream option creates two
reader contracts. Documenting the existing behavior preserves compatibility. The owner must settle
whether and where strictness applies.

### Evidence

- src/ffi/libarchive_wrapper/reader.rs: `"Declared size {} bytes but decoded {} bytes"` raised when `logical_end != expected` (R0080-0014)
- src/ffi/libarchive_wrapper/reader.rs `impl std::io::Read for LibarchiveStreamReader`: `archive_read_data(...)`; `if n == 0 { self.eof = true; Ok(0) }` with no extent check
- src/ffi/libarchive_wrapper/reader.rs `stream_payload_to_sink_by_listing_id` opens the same `LibarchiveStreamReader`
- src/streaming.rs `StreamBound` docs: "a violation surfaces **no later than the read that observes it, and never as silent success**"
- tests/libarchive_sparse_entry_test.rs: `fn short_map` and `fn a_sparse_run_the_decoder_cannot_fill_is_still_corruption` (no streaming assertion)
- commit d6c6f70 (2026-09-09, R0002-0004, where the divergence was found; the ticket's `69a5233` does not resolve at HEAD)

Re-evaluated 2026-10-19: remains Type 2. Compared strict sparse-map validation on every libarchive stream, documenting current permissive padding, and strictness only for an explicit bound. An option (proposed by reopen) is strict validation using a block-based reader shared by pull and sink routes, preserving genuine sparse holes but rejecting absent promised data. A final byte-count check alone is insufficient because archive_read_data has already padded the malformed entry to its advertised length. Current LibarchiveStreamReader still returns clean EOF without sparse extent validation. The mixed alternative (strict only on requested bounds) preserves permissive callers but leaves two integrity contracts and requires threading mode through both routes. Original ticket explicitly reserves this behavior choice and notes bsdtar accepts the malformed input. Jev confirms needs-decision at 0.96; no promotion until strictness is selected.

## Decide whether the archive-name policy stays a process-wide switch or becomes an option of each create or modify operation

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:b6bd8046-5752-433f-8d51-972fe4c0d6f5, docs/project/open-issues.md#OI-0001-004 (Related: Residual, reported not resolved)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

Which naming rules a write uses — the portable default or the writing host's own — is ambient state, not an argument. `security::set_archive_path_policy` sets one process-wide value, and `security::with_archive_path_policy` overrides it for the calling thread while a closure runs. A per-operation option was proposed on 2026-08-21 and expected to land with the OI-0076-005 encapsulation work; that work finished on 2026-09-10 (ticket c1296744) without it, and `add_file_from_data` still takes only a name and the data on the facade, on `WriteArchive` and on both writer backends. OI-0001-004 lists this as "Residual, reported not resolved", and no ticket owns it.

### Background

OI-0001-004 is an open-issues entry (OI) in `docs/project/open-issues.md`, from Review 0001 finding R0001-0040; its fix (ticket 9c00264f, 2026-08-21) made write-side entry-name validation archive-portable by default and added `ArchivePathPolicy::Host` for callers who want the writing host's rules. The fix chose to make that choice ambient: a process-wide `AtomicU8` behind `set_archive_path_policy`, which returns the previous value so it can be restored. The closing comment on ticket 9c00264f raised that shape with the owner and said that, if a per-operation option were preferred, it belonged with OI-0076-005, which was about to touch the option types anyway. On 2026-09-01 the entry recorded that OI-0076-005's `#[non_exhaustive]` half had landed without a write-path option, and on 2026-09-10 ticket c1296744 closed the rest of OI-0076-005 — field demotion and accessors on `CompressionOptions`, `ExtractionOptions` and six other types — also without one. The 2026-10-09 re-check (ticket d8f6b11a) found no open ticket naming the residual and recorded one mitigation: `with_archive_path_policy` installs a thread-scoped override (`ARCHIVE_PATH_POLICY_SCOPE`, a `thread_local!` cell with a guard that restores it even on panic), pinned by `test_with_archive_path_policy_does_not_leak_across_threads`. `src/security.rs` has taken no commit since 2026-09-10, and at HEAD the policy is read only inside `src/security.rs`: `validate_archive_internal_path` calls `validate_archive_internal_path_as(archive_path, archive_path_policy())`, and the create and modify paths in `src/creation.rs` and `src/modification.rs` call the former. What the ambient shape costs is stated in `set_archive_path_policy`'s own rustdoc: it is "process-wide mutable state in a library", so two libraries linked into one process share one slot and the last writer wins. The scoped form has its own limit, also in its rustdoc: the override does not follow work onto threads spawned inside the closure, which see the process-wide value instead. Both are about naming only; the rustdoc notes the knob does not change what the extraction side accepts. The timing is favourable for an additive change: `CHANGELOG.md`'s `[Unreleased]` section is the 0.5.0 breaking window, and `CompressionOptions` and `ModificationOptions` are both `#[non_exhaustive]` with crate-private fields and `with_` setters, so a new field can be added without breaking callers. This is type 2 because it chooses a public API shape for every write-side call, which is the owner's decision. Done means the choice recorded (an AD-0044 amendment, or a DCR if behaviour changes), implemented or explicitly kept, and OI-0001-004's residual paragraph closed with a pointer to the ruling.

### Options

- **Keep the ambient switch plus the thread scope** (source: the 2026-08-21 implementation and the 2026-10-09 note on the scoped override). Record that this is the intended shape and close the residual. Effort: trivial. Blast radius: none. Reversible. Record: an AD-0044 amendment.
- **Add the policy to the write options** (source: OI-0001-004's residual, which names "a per-operation options field"). Give `CompressionOptions` and `ModificationOptions` an optional policy with a `with_` setter and a getter, carry it on the create and modify handles, and pass it to `validate_archive_internal_path_as` at every write-side call; the ambient value becomes the fallback when the option is unset. Effort: moderate — every write-side validation site in `src/creation.rs` and `src/modification.rs`, plus the handles that carry options. Blast radius: additive on two `#[non_exhaustive]` types, no signature changes. Reversible. Record: AD-0044 amendment, and a DCR if the ambient switch is later deprecated.
- **Take the policy as an argument per call** (source: OI-0001-004's residual, "signature changes on the write path (`add_file_from_data` and friends take no options today)"). Effort: larger — new or changed signatures on the facade, `WriteArchive`, `ModifyArchive` and both writer backends. Blast radius: breaking or a parallel family of methods. Reversible only by another breaking change. Record: AD-0044 amendment and a DCR.
- **Keep only the scoped form** (proposed by reopen). Deprecate `set_archive_path_policy` in 0.5.0 and remove it later, leaving `with_archive_path_policy` as the one way to opt in. Effort: small. Blast radius: callers of the setter. Reversible before removal. Record: AD-0044 amendment.

Open question, for the owner: should the write-side naming policy stay ambient or travel with each create or modify operation?

### Reassessment on 2026-11-26

The amendment to `AD-0044` documents the portable default and the existing ambient override.
Keeping the switch preserves the API but shares policy among callers. A per-operation field allows
isolation and changes how callers pass the policy. Binding it to the write handle avoids per-call
plumbing and changes when policy is captured. The owner must select the scope of the override.

### Evidence

- docs/project/open-issues.md — OI-0001-004 Related: "**Residual, reported not resolved:** the host opt-in is a process-wide switch, so two consumers of this crate in one process share it"
- docs/project/open-issues.md — OI-0001-004 Related (2026-09-01): "OI-0076-005's `#[non_exhaustive]` half has now landed ... and it added **no** per-operation options parameter to the write path"
- docs/project/open-issues.md — OI-0001-004 Related (2026-10-09): "no open TicGit ticket names it"
- src/security.rs — `pub fn set_archive_path_policy(policy: ArchivePathPolicy) -> ArchivePathPolicy` with rustdoc "This setter is **process-wide mutable state in a library**"
- src/security.rs — `pub fn with_archive_path_policy<T, F: FnOnce() -> T>(policy: ArchivePathPolicy, f: F) -> T`; "The override does **not** propagate to threads spawned inside `f`"
- src/security.rs — `pub(crate) fn validate_archive_internal_path(archive_path: &str) -> Result<()> { validate_archive_internal_path_as(archive_path, archive_path_policy()) }`
- src/security.rs — test `test_with_archive_path_policy_does_not_leak_across_threads`
- src/archive/facade.rs — `pub fn add_file_from_data(&mut self, path: &str, data: &[u8]) -> Result<()>`; src/archive/mode_split.rs — `pub fn add_file_from_data(&mut self, archive_path: &str, data: &[u8])`
- src/options.rs and src/modification.rs — `#[non_exhaustive] pub struct CompressionOptions` / `ModificationOptions`
- ticket 9c00264f (resolved) — "Moving it to a per-operation options field would need signature changes on the write path ... Raised with the owner"
- ticket c1296744 (resolved 2026-09-10) — OI-0076-005 residual; adds no path-policy option

## Decide whether the five legacy Archive methods with no v2 replacement get one, or are dropped on purpose

- **Type:** 2
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:7dd69d12-b8f8-49bf-bb89-aa8a5457780c
- **First seen:** 2026-09-13
- **Last seen:** 2026-11-26

### Description

The crate is moving callers from its original all-in-one `Archive` type to separate v2 read, write and modify handles. Sixty-five of `Archive`'s seventy public methods are now marked deprecated and name their v2 replacement, but five have no replacement to name: three ways of opening a self-extracting archive or an archive at an offset with caller-chosen limits, the accessor that says whether the self-extracting payload was copied or read in place, and the commit that returns the warnings a modification produced. Until each is either added to the v2 handles or recorded as deliberately dropped, `Archive` cannot be removed without taking those abilities away.

### Background

AD-0053 (architecture decision record 0053) planned typed handles, `v2::ReadArchive`, `v2::WriteArchive` and `v2::ModifyArchive` in `src/archive/mode_split.rs`, to replace the single `Archive` facade, and DCR-004 (design change record 004) described them as a "curated subset" of the legacy surface. The deprecation pass under ticket 9448d81e (now resolved) put `#[deprecated(since = "0.5.0", ...)]` on 65 of the 70 public methods in `src/archive/facade.rs`, each naming its v2 replacement, and left the five without one undeprecated, because a deprecation with nowhere to point tells a caller to go nowhere. The five are `open_sfx_with_limits`, `open_at_offset_with_limits` and `open_with_sfx_progress_and_limits`, which accept an `ExtractionLimits` value, while `ReadArchive` has only the limits-free `open_sfx`, `open_at_offset` and `open_with_sfx_progress`. The fourth is `payload_access`, which reports whether a self-extracting (SFX) archive's payload was staged as a copy or read in place (the `PayloadAccess` enum's `Staged` and `InPlace`); it tells a caller whether their `max_sfx_payload_size` setting had any effect, since that limit only applies to a staged copy, and the v2 handles have no equivalent. The fifth is `commit_changes_with_warnings`, which returns `Result<ResultWithWarnings<()>>`, while `ModifyArchive`'s `commit_changes` and `try_commit_changes` return `Result<()>`, so a v2 caller cannot see, for example, the `ArchiveWarning::SkippedUnsupportedEntry` warnings raised when a rewrite drops link or special entries. The module documentation of `src/archive/facade.rs` lists all five as a finding, and the doc comment on `commit_changes_with_warnings` says its missing deprecation is deliberate and cites this ticket. The v2 handles now hold the internal `ArchiveState` directly rather than wrapping `Archive`, and the facade methods delegate to the same state, so the underlying behaviour exists and only the public v2 spelling is missing. The ticket blocks the last step of the migration, removing `Archive` and the `v2-api` feature after a deprecation cycle, which ticket 9448d81e left open and which no other open ticket tracks. While it stays open nothing breaks today, but the removal cannot be scheduled. It is type 2 because either route fixes public API: adding five methods to v2 is permanent surface once released, and dropping them removes capabilities, and no record covers either; done means each of the five is in v2 or recorded as not carried over, and all 70 legacy methods can then carry a deprecation note.

### Options

- **Add all five to the v2 handles as they are** (source: ticket 7dd69d12). Three limits-taking constructors on `ReadArchive`, `ReadArchive::payload_access`, and `ModifyArchive::commit_changes_with_warnings`, each delegating to the existing `ArchiveState` method; then deprecate the five legacy methods pointing at them. Small effort, since the behaviour exists. Blast radius: five new public v2 methods, permanent once released. Record: a dated amendment to DCR-004 widening the curated subset.
- **Add the capabilities through a smaller surface** (proposed by reopen; the ticket notes three of the five are one shape). One limits-carrying way to open an SFX or offset archive (for example a single constructor taking options) instead of three methods, plus `payload_access` and a warnings-returning commit. More design work and a new options type, but a smaller and more uniform v2 surface. Record: a DCR-004 amendment or a new DCR for the new type. Reversible only before release.
- **Record some or all as deliberately not carried over** (source: ticket 7dd69d12, "record a decision that each is deliberately not carried over and say what a caller does instead"). For each dropped method the record says what a caller does instead; the legacy method is then deprecated with a note saying it has no replacement. Least code; callers who relied on custom SFX limits, the payload-access answer or commit warnings lose them when `Archive` is removed. Record: DCR-004 amendment listing what is dropped and why.

Open question for the owner: for each of the five, does v2 gain a counterpart (as is, or through a consolidated constructor), or is it dropped on the record?

### Reassessment on 2026-11-26

`src/archive/facade.rs` and DCR-004 identify legacy methods without replacements. Adding all
counterparts preserves capability and expands the typed API. Adding selected replacements reduces
API surface but requires a recorded withdrawal for the rest. Keeping the facade delays the
migration and avoids immediate loss of old entry points. The owner must decide which guarantees
survive removal.

### Evidence

- src/archive/facade.rs module docs: "Sixty-five of the seventy methods carry `#[deprecated]` naming the v2 handle and method that replaces them. **Five do not, and that is a finding rather than an oversight**"
- src/archive/facade.rs: `pub fn open_sfx_with_limits(path: impl AsRef<Path>, limits: &ExtractionLimits)`, `pub fn open_at_offset_with_limits(`, `pub fn open_with_sfx_progress_and_limits(`, `pub fn payload_access(&self) -> PayloadAccess`, `pub fn commit_changes_with_warnings(self) -> Result<ResultWithWarnings<()>>`
- src/archive/facade.rs on `commit_changes_with_warnings`: "**Carries no `#[deprecated]`, and that is deliberate:** neither of the v2 handle's commit methods returns warnings"
- src/archive/mode_split.rs: `ReadArchive` has `pub fn open_at_offset(path: impl AsRef<Path>, offset: u64)`, `pub fn open_sfx(path: impl AsRef<Path>)`, `pub fn open_with_sfx_progress(` and no limits-taking or payload-access method; `ModifyArchive` has `pub fn try_commit_changes(&mut self) -> Result<()>`
- src/archive/mode_split.rs: `pub struct ReadArchive { state: ArchiveState, ... }` and `pub struct ModifyArchive { state: Option<ArchiveState>, ... }`
- docs/records/DCR-004-oi-0076-004-v2-api-parity-and-drop-ownership.md: the handles "shipped as a *curated subset* of the legacy `Archive`"
- ticket 9448d81e (resolved), 2026-09-10 comment: "REMAINING: criterion 4 only - remove Archive and the v2-api flag, after a deprecation cycle, and gated on 7dd69d."
- ticket 7dd69d12 (state new): "Either add the five to the v2 handles, or record a decision that each is deliberately not carried over and say what a caller does instead."

## Decide whether the parked plan to split the crate into separate read-only and full packages stays tracked

- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** ticgit:a0503f35-f61b-4f56-be84-d4ec26a5a2df, docs/project/open-issues.md#OI-0058-001
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-26

### Description

The plan to let small consumers avoid paying for code they do not use had two stages. The first, Cargo features that switch individual operations and formats on and off, is finished and in the tree. The second, publishing the crate as three packages (an internal core, a small read-only facade and the full facade), was parked by the owner and has no work scheduled and no trigger defined. Its ticket and its open-issues entry are still open only because of that parked second stage, so the remaining question is whether to close them or keep them as the tracker for an option nobody is currently pursuing.

### Background

The item comes from AD-0058 (architecture decision record 0058, `docs/records/AD-0058-feature-first-footprint-split-and-facade-crates.md`), written 2026-04-25 and tracked as OI-0058-001, an entry in `docs/project/open-issues.md`, the register of accepted open issues. Stage 1 defined five operation features (`read`, `integrity`, `create`, `modify`, `full`) and seven format or backend features, optional dependencies, feature-gated native build probes, six test profiles and a footprint measurement; these are Required Actions (RA) 1 to 5 of OI-0058-001. Stage 2, RA 6, would move the implementation into `unified-archive-core` and publish `unified-archive-read` and a full `unified-archive` facade, with migration notes for existing users. On 2026-09-02 the owner accepted a 2026-07-19 review's re-scope: Stage 1 became queued work, and Stage 2 was parked, to be revisited only if measurement showed feature selection alone leaves the footprint unacceptable, with the explicit note that if that measurement never happens Stage 2 never happens and that is acceptable. Stage 1 landed in increments between 2026-09-06 and 2026-09-09 and is complete: `Cargo.toml`'s `[features]` carries every operation and format feature, `default` reproduces the pre-split capability set, and `modify = ["read", "create", "libarchive"]` records that modification depends on libarchive (AD-0071). The measurement the parking ruling referred to was taken as RA 5: the `read-minimal` profile links 578 KB stripped against 1,897 KB for `full`, a 3.28x spread, with no C toolchain and no system library needed, and both AD-0058 and OI-0058-001 state that these numbers did not make the case for Stage 2. The tree has one package, `unified-archive`, and no `[workspace]`, so nothing of Stage 2 exists. OI-0058-001 is still marked OPEN with one unticked verification box, "Facade-crate migration notes are documented before publishing the split", which only Stage 2 could tick, and ticket a0503f35 is still in state new although its three acceptance criteria (a recorded topology, defaults preserving behaviour, a ZIP-only build compiling neither UnRAR nor libarchive) are met by Stage 1. No scanned register other than open-issues lists the item. While both trackers stay open the item reads as outstanding work in every backlog pass even though nothing is waiting on it, and no one has said what measurement would count as 'feature selection is insufficient'. It is type 2 because closing the trackers is a statement about whether Stage 2 is ever revisited, which the owner reserved; done means either both trackers closed with AD-0058 saying what became of Stage 2, or both kept with a stated revisit trigger.

### Options

- **Close the trackers and retire Stage 2** (proposed by reopen). A dated AD-0058 amendment says Stage 2 will not be pursued; ticket a0503f35 closes; OI-0058-001's last verification box is marked not applicable, its status set to CLOSED, and the entry moved to `docs/project/open-issues-archive.md`. Small effort, documents only. Reversing it later means a new record proposing the facade crates again.
- **Close the trackers but leave Stage 2 parked in the record** (proposed by reopen, following the 2026-09-02 ruling's own wording that never revisiting it is acceptable). Same tracker changes as above, but AD-0058 keeps "parked, not retired"; any future revisit starts from the record rather than from an open ticket. Small effort; a short amendment noting that no tracker remains is optional. Cheapest to reverse: re-file a ticket.
- **Keep the parked option tracked** (source: AD-0058's 2026-09-02 amendment and OI-0058-001's status line). Ticket a0503f35 and OI-0058-001 stay open as the Stage 2 tracker. To stop the item reading as ready work, the ticket would be restated to Stage 2 only and moved to a waiting state with a concrete revisit trigger (for example a consumer reporting the `read-minimal` footprint as too large, or a stated size threshold) (trigger proposed by reopen). No code; the item keeps appearing in register passes until the trigger fires.

Open question for the owner: is Stage 2 closed, parked without a tracker, or kept open with a named trigger?

### Reassessment on 2026-11-26

AD-0058's first-stage feature profiles have landed and the facade-package stage is parked. Closing
the stage removes a future obligation. Parking it with an explicit trigger preserves a roadmap
without scheduling work. Reopening it would require separate package and release compatibility
decisions. The owner still needs to choose the roadmap disposition.

### Evidence

- docs/records/AD-0058-feature-first-footprint-split-and-facade-crates.md status line: "Stage 1 implemented (2026-09-07) — Required Actions 1–5 complete; Stage 2 (facade crates) parked by the 2026-09-02 owner ruling."
- AD-0058, '## Amendment (2026-09-02, owner ruling — Stage 1 accepted, Stage 2 parked until measured)': "It is revisited only if measurement shows feature selection alone leaves the footprint unacceptable. If that measurement never happens, Stage 2 never happens, and that is an acceptable outcome rather than an oversight."
- AD-0058, closing summary: "Stage 2 (facade crates) remains parked by the 2026-09-02 owner ruling; Required Action 5's numbers did not make the case for it."
- docs/project/open-issues.md OI-0058-001 status: "OPEN — **Stage 1 COMPLETE 2026-09-07.** ... the entry stays open only for RA 6 (facade crates) ... closing it is a decision about whether Stage 2 is ever revisited."
- docs/project/open-issues.md OI-0058-001 RA 5: "`read-minimal` is **578 KB stripped** against 1,897 KB for `full` — a **3.28×** spread"
- docs/project/open-issues.md OI-0058-001 Verification: "- [ ] Facade-crate migration notes are documented before publishing the split." (the only unticked box)
- Cargo.toml: single `[package]` `name = "unified-archive"`, no `[workspace]`; `[features]` carries `read`, `integrity`, `create`, `modify = ["read", "create", "libarchive"]`, `full`, `zip-read`, `zip-write`, `zip-crypto`, `sevenzip`, `rar-support`, `libarchive`, `sfx`
- ticket a0503f35 (state new): acceptance criteria "A decided topology (workspace members vs pure features), recorded", "Default features preserve today's behaviour", "Each backend's dependencies gated so a ZIP-only build compiles neither UnRAR nor libarchive"

Re-evaluated 2026-10-19: remains Type 2. Compared (A) retiring Stage 2 and closing both trackers, (B) closing Stage 1 tracking while keeping the architectural option parked, and (C) retaining a Stage-2-only parked tracker. A combined option (proposed by reopen) is C with the existing qualitative trigger (measured feature selection leaves unacceptable footprint), recording any future consumer budget before new measurements; do not invent a numerical threshold or start facade crates now. The 2026-09-02 ruling explicitly says parked, not retired; AD-0058 says the measured 578 KB versus 1,897 KB did not justify Stage 2. Stage 1 acceptance is implemented, but OI-0058-001 retains RA6 and expressly reserves closure as a decision. Owner choice remains tracker disposition/threshold, not implementation of the already completed feature split. Jev confirms needs-decision at 0.92; the original ruling and completion amendment were re-read. Clarification: an existing qualitative trigger is defined; a concrete unacceptable-footprint budget is not.

## Decide whether the portable archive-name rules need their own design change record

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:c3a4e97a-b0ed-40d7-8f75-510e2464dffa, docs/project/open-issues.md#OI-0001-004 (Verification box 2)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

OI-0001-004's second Verification box, "Decision recorded; DCR written if behaviour changes", is half met. The decision is recorded, as a dated 2026-08-20 amendment to AD-0044, and behaviour did change: entry names that the crate used to write are now refused. But no design change record (DCR) was written, and nobody has ruled whether the amendment discharges that clause or a DCR is still owed. Until someone with authority over the record store answers, the box stays unticked and the entry cannot be archived on that account.

### Background

OI-0001-004 ("Write-side path validation is host-dependent rather than archive-portable") is an open-issues entry (OI) in `docs/project/open-issues.md`, from Review 0001 finding R0001-0040, and its code was fixed on 2026-08-21 under ticket 9c00264f. The fix stopped `security::validate_archive_internal_path` from delegating to the host's `Path::components()`, which on Unix treated `C:`, `CON`, `name:stream` and `name.` as ordinary names and silently dropped `.` segments in the middle or at the end of a path. Under the new default, `ArchivePathPolicy::Portable`, every segment is judged in place on every host: `.`, `..`, empty segments, NUL and absolute prefixes are refused anywhere, as are drive-letter prefixes, any `:`, a segment ending in `.` or a space, and the Windows reserved device names; `ArchivePathPolicy::Host` is the explicit opt-out. That is a behaviour change callers can see — a Unix user adding `aux.txt` now gets an error — and AD-0044's amendment adds that a modify rebuild now refuses a non-portable directory name it would have re-added before. In this repository a DCR is, in `docs/records/README.md`'s words, a "delta pointer paired with an AD amendment": the AD carries the reasoning and the DCR records what changed. `docs/records/index.yaml`, the authoritative catalogue, lists fifteen DCRs (DCR-001 to DCR-015), none of which records this policy; DCR-013 names AD-0044 only in passing, and AD-0044's own row reads `ois: [OI-0001-004]` and `mentions: [AD-0066]`. The register has a precedent for this exact clause: OI-0001-010's "DCR written; affected record updated" box was left unticked on 2026-08-21 for the same reason and ticked on 2026-09-02 once DCR-013 existed, so here the clause has so far ticked on a DCR existing, not on an amendment standing in for it. It also has a precedent the other way: boxes whose criterion stopped fitting have been reworded and ticked with the reason given, including this entry's own third box ("a *round-trip* test is unreachable by construction") and OI-0076-008's second box. AD-0044 has one amendment and 156 lines, well under the record store's cap of five amendments or 400 lines, so either route remains open. A new record in this bundle is also registered in `docs/index.md` and `docs/log.md`, not only in `index.yaml`. Even with this box ticked, OI-0001-004 stays live because of the separate open question about where the policy is chosen (process-wide switch or per-operation option). This is type 2 because it is a call for whoever owns the record store, which the 2026-08-21 and 2026-10-09 passes both reported rather than made. Done means either a DCR written and registered with the box ticked against it, or a recorded ruling that the amendment suffices with the box reworded and ticked against that ruling.

### Options

- **Write a DCR** (source: the box's own wording, and the OI-0001-010 / DCR-013 precedent). A short DCR-016 recording the delta — host path grammar replaced by portable per-segment rules, the reject list, the `Host` opt-out, and the modify-rebuild consequence — pointing at AD-0044's 2026-08-20 amendment for the reasoning. Register it in `docs/records/index.yaml` (`ois: [OI-0001-004]`, mentions AD-0044 and AD-0066), add it to AD-0044's `mentions`, and add the `docs/index.md` and `docs/log.md` lines. Effort: small, documents only. Blast radius: none in code. Reversible (a record can be marked superseded or archived). Record: one new DCR.
- **Rule that the amendment is enough** (source: the box's 2026-08-21 comment, which names this as the alternative). The owner records that an AD amendment carrying the full delta discharges the DCR clause; the box is reworded to say so and ticked, keeping the original criterion in its comment, as was done for this entry's third box. Effort: trivial. Blast radius: none in code, but it sets a reading that differs from the OI-0001-010 precedent, so future entries with the same clause would follow it. Reversible. Record: none beyond the ruling itself.

Open question, for the owner of `docs/records/`: is a separate DCR owed for the 2026-08-20 path-policy change, or does AD-0044's amendment discharge the clause?

### Reassessment on 2026-11-26

`OI-0001-004` has an unticked DCR criterion, and the effective policy already appears in the dated
`AD-0044` amendment. Writing a retrospective design change record would satisfy the literal
criterion and add another registered record. Accepting the amendment would require the record
owner to say it discharges that criterion. Preserving the unchecked box keeps the discrepancy
visible. The source reserves the discharge decision for the record owner.

### Evidence

- docs/project/open-issues.md — OI-0001-004 box 2 comment (2026-08-21): "Whether the AD amendment discharges the DCR clause or a DCR is still owed is a record-owner call"
- docs/project/open-issues.md — OI-0001-004 box 2 comment (2026-10-09): "in this register the DCR clause ticks on the DCR existing, not on the AD amendment standing in for it"
- docs/records/AD-0044-validate-archive-internal-paths-at-facade-boundary.md — "## Amendment (2026-08-20, archive-portable validation replaces host semantics)"
- docs/records/index.yaml — AD-0044 row: `ois: [OI-0001-004]`, `mentions: [AD-0066]`; fifteen `type: DCR` rows, DCR-001 to DCR-015
- docs/records/README.md — "**DCR-NNN** — design change records, delta pointers paired with an AD amendment." and the five-amendment / 400-line cap
- src/security.rs — `ArchivePathPolicy::{Portable, Host}`, `validate_archive_internal_path_as`
- docs/project/open-issues-archive.md — OI-0001-010's "DCR written; affected record updated" box, ticked 2026-09-02 once DCR-013 existed
- ticket 9c00264f (resolved) — acceptance criterion "Decision recorded; DCR written if behaviour changes"

## Decide whether the repeated per-entry path checks during extraction can be collapsed

- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket; measured at ~27 us/entry
- **Sources:** ticgit:e33a2ca7-80e4-414a-8118-cd1a3e90ad04
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

During extraction, each entry's output path is resolved and checked more than once. `check_overwrite_conflicts` in `src/extraction.rs` runs `sanitize_entry_path_with_base` over every entry as a preflight. Each backend's extraction loop runs it again for the entry it is about to write. Then `security::create_parent_dirs_verified` re-checks the parent after creating it. The ticket measured about 27 µs per entry for the repetition: small next to the per-entry syncs, but it grows with entry count. Whether the repetition can go is a judgment about a path-safety defence, not a mechanical cleanup; the details are in the ticket.

### Background

Ticket e33a2ca7 was filed on 2026-09-09 while attributing the SC-010 gap (SC-010 = the specification's success criterion that extraction stay within 1.2x of native 7-Zip; MADR-0033 is the decision record that defines its measurement). `check_overwrite_conflicts` runs on the `extract_all`, selective and single-file paths in `src/extraction.rs`. It canonicalises the destination once and, for every file and directory entry, resolves the would-be output path through the same pipeline the extractors use. That lets it refuse duplicate paths, file/directory clashes and overwrite conflicts, and warn on case-fold collisions, before anything is written. Each backend's extraction walk then calls `sanitize_entry_path_with_base` again for the entry it is writing and writes to the result: ZIP in `src/ffi/zip_wrapper.rs`, 7z in `src/ffi/sevenz_wrapper.rs`, libarchive in `src/ffi/libarchive_wrapper/reader.rs` and RAR in `src/ffi/wrapper.rs`. The ticket names only ZIP, but all four repeat the call. `create_parent_dirs_verified` in `src/security.rs` is the newest of the three checks. It was wired into every extraction site on 2026-09-03 under item 1 of OI-0076-003 (OI = an entry in `docs/project/open-issues.md`, the project's open-issues register; commit `8517e56`) to re-check containment after the directories exist. The preflight and the in-loop call answer at different times: the first refuses the whole archive up front, and the second guards the write itself. The ticket proposes handing the preflight's computed paths to the backends and moving the parent canonicalise out of the per-entry loop. It also warns that removing a check means trusting an earlier result for a later write, which is a security-relevant change, and that whatever lands needs a test that fails if the surviving check is bypassed. MADR-0033's stored-TAR lanes show the write path does not cause the in-scope SC-010 gap, so this cost matters mainly on the many-entry shapes, where the two syncs per entry dominate anyway. While this stays open, extraction does duplicated work in proportion to entry count, and nothing in the code says whether the duplication is deliberate. It is Type 2 because whether the duplicate is load-bearing is a judgment about a defence. Done means a recorded decision. If the checks are collapsed, the bypass test the ticket requires comes with it; if they are kept, a comment at the in-loop call says the repetition is deliberate and the ticket is closed.

### Options

- **Reuse the preflight's result** (source: ticket e33a2ca7). The preflight returns each entry's resolved output path, and the backends write to it instead of resolving again. Effort: moderate, since all four backend walks and the selective paths take a new input. Blast radius: every extraction path. Reversible. Record: a record of the trust decision; none governs it today. Needs the bypass test the ticket asks for.
- **Hoist the parent check** (source: ticket e33a2ca7). Canonicalise each distinct parent once per extraction instead of once per entry. Effort: small to moderate. Blast radius: the `create_parent_dirs_verified` call sites. It changes when OI-0076-003 item 1's after-creation re-check runs, and whether that matters is part of the call; the details are in the ticket.
- **Keep all three and document** (proposed by reopen). Add a comment at each in-loop call saying the repetition is deliberate, and close the ticket. Effort: smallest. The cost stays. Record: none, or a note on the ticket.

Open question: whether the repetition is a deliberate layer of the defence. The owner answers it.

### Reassessment on 2026-11-26

The facade and backends perform checks at different stages of extraction. Sharing validated input
can remove repeat name work while retaining destination checks. Removing checks more broadly would
change when risk is detected. Keeping both stages preserves the current defense at a throughput
cost. The owner must settle which guarantees and validation boundaries are mandatory for the
optimization.

### Evidence

- src/extraction.rs `check_overwrite_conflicts`: `let output_path = sanitize_entry_path_with_base(&entry.path, destination, &canonical_dest)?;`
- src/ffi/zip_wrapper.rs, src/ffi/sevenz_wrapper.rs, src/ffi/libarchive_wrapper/reader.rs, src/ffi/wrapper.rs: per-entry `sanitize_entry_path_with_base(...)` inside each extract walk
- src/security.rs: `pub(crate) fn create_parent_dirs_verified(` called from all four backends
- commit 8517e56 "security(extract): re-verify parent containment after mkdir (OI-0076-003 item 1)"
- ticket e33a2ca7: "Measured contribution is about 27 us/entry"

## Decide whether to pursue a modification path that needs less temporary disk than a full archive rewrite

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/architecture/mvp-scope.md, docs/project/intake.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:4d6039a9-c65e-44e1-a557-d1c2420a43be, docs/architecture/mvp-scope.md (User Story 4: minimal-temp optimization deferred to future release), docs/project/intake.md (SCN-MOD-04)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

Every archive modification rewrites the whole archive. `commit_changes()` builds a complete new copy next to the original and renames it over the original, so modifying a large archive needs free space roughly equal to the archive (plus a second full copy if a backup was requested) and decodes and re-encodes every retained entry. `docs/architecture/mvp-scope.md` promises a "minimal-temp optimization" for a future release, but no design, tracker or ruling says whether it is wanted. The promise therefore sits in the scope document with no owner and no route to either delivery or withdrawal.

### Background

The promise is the last bullet of User Story 4 in `docs/architecture/mvp-scope.md`: "Modify archives via copy-on-write full rewrite (minimal-temp optimization deferred to future release)". Its scenario is SCN-MOD-04 (a scenario id from `docs/project/intake.md`, "Modify large archive efficiently"), whose expected output is "Temp disk scales with archive size (copy-on-write rewrite)" — the scenario describes today's behaviour rather than the optimisation; intake's `Critical?` column says No for it, and `docs/architecture/scenario-matrix.md` marks it neither core verification nor a critical negative path. Unlike split creation it has no stub-manifest row (DEF-nnn, a stub-manifest deferral), no open-issues entry and no ticket, so nothing in the project's registers would ever close or withdraw it. In the code, `commit_changes()` in `src/modification.rs` writes the new archive to a uniquely named sibling path (the original name plus `.tmp.<pid>.<nanos>.<counter>`), replays each retained entry by reading it through libarchive and writing it through the format's writer (the crate's `ZipWriter` over the `zip` crate for ZIP, libarchive for 7z), and then replaces the original with an atomic rename. Entries whose uncompressed size the source does not report are additionally drained to an anonymous tempfile so the writer learns their size (R0069-0065), and an optional backup is a full copy of the original. Nothing in the commit path copies compressed bytes across unchanged or appends to the existing file: there is no call to the `zip` crate's `raw_copy_file` or `ZipWriter::new_append`, although both exist in the locked `zip` 2.4.2. The contract in `specs/001-unified-archive/contracts/archive.md` states the cost plainly — "temporary disk space equal to the full archive size is required during `commit_changes()`" — and `Limitations.md` §2 says modification "is not an in-place editor". Two settled positions bound any change. `Limitations.md` §2 records, under the 2026-09-03 owner ruling that closed DEF-005, that "there is no crash-recovery journal; the operation is temporary-file + atomic-rename based", which an in-place route would give up. AD-0071 (architecture decision record "libarchive owns ZIP modification") keeps the ZIP modify read side on libarchive, and its 2026-09-05 amendment makes a move to the `zip` crate reconsiderable only once "DEF-004's ZIP streaming reader" lands; the stub manifest shows DEF-004 closed on 2026-09-05 under a sink-shaped criterion, and ticket 1d2d44a2 (open, finding sfx-coverage-4) records that the manifest's DEF-005 row still calls libarchive the permanent ZIP rewriter although AD-0071 withdrew that permanence and tied it to DEF-004 — so whether the precondition is now met is written down nowhere. Modification covers only ZIP and 7z (`Limitations.md` §2), and the 7z write side is libarchive, which writes a new archive from the start; the crate has no append route for 7z. Nothing measures the cost today: `docs/architecture/verification-matrix.md` cites `tests/performance_test.rs` for SCN-MOD-04 as "Partial — exploratory; no defined size threshold or pass/fail criteria", and that file contains no modification test. While the item stays open, the scope document promises an optimisation nobody has agreed to build, and a reader cannot tell whether full-rewrite modification is the design or a stopgap. It is type 2 because no design exists and the first question is whether the work is wanted at all; the routes differ in whether they change the commit contract or only the documents. Done means the owner has chosen a route and the mvp-scope bullet either names tracked work or says plainly that full rewrite is the design.

### Options

- **Withdraw the promise; full rewrite is the design** (proposed by reopen). Reword the mvp-scope bullet and record the ruling (a short decision record, or an amendment to AD-0071). Smallest effort, no code, no change to the atomic-rename contract; reversible by a later DCR (design change record).
- **Keep it as an untracked future item** (source: `docs/architecture/mvp-scope.md` User Story 4). No effort; the bullet keeps promising work with no owner, register row or ticket.
- **Append in place for add-only ZIP commits** (proposed by reopen). The `zip` crate's `ZipWriter::new_append` adds entries to an existing ZIP, so a commit that only adds entries would need almost no temporary disk. It writes into the live file, so it gives up the atomic-replace behaviour `Limitations.md` §2 documents as the crash story; it cannot express removals or replacements, which still need a rewrite; and it puts the `zip` crate on the modify path, which touches AD-0071. Needs a DCR changing the commit contract; medium-to-large effort; ZIP only.
- **Rewrite ZIPs by raw-copying retained entries** (proposed by reopen). `raw_copy_file` copies an entry's compressed bytes without decoding, so a ZIP commit stops decompressing and recompressing every retained entry. Temporary disk stays equal to the archive size — this answers SCN-MOD-04's "efficiently" in time, not the "minimal-temp" wording — and it needs the source read through the `zip` crate, which is exactly AD-0071's question. Needs an AD-0071 amendment; medium effort; ZIP only.

Open question: is a cheaper-than-full-rewrite modify path wanted at all, and if so for which format and which operations? Answered by the owner.

### Reassessment on 2026-11-26

The scope document still describes full-rewrite modification with a lower-disk optimization
deferred. The project can retire the optimization, track a bounded study limited to specific
operations, or design a new mutation route. The last option changes failure recovery and
durability, and the study only buys evidence. The owner must choose which archive formats and
operations justify work.

### Evidence

- docs/architecture/mvp-scope.md User Story 4: "Modify archives via copy-on-write full rewrite (minimal-temp optimization deferred to future release)"
- docs/project/intake.md SCN-MOD-04: "Modify large archive efficiently | Large archive + modification | Temp disk scales with archive size (copy-on-write rewrite) | No" (the last column is `Critical?`)
- docs/architecture/scenario-matrix.md SCN-MOD-04: "Temp disk scales with archive size (full rewrite)."
- docs/architecture/verification-matrix.md SCN-MOD-04: "`tests/performance_test.rs` | Partial — exploratory; no defined size threshold or pass/fail criteria for "large""
- tests/performance_test.rs: no modification or commit_changes test
- src/modification.rs: "let suffix = format!(".tmp.{pid}.{nanos}.{counter}");" then `rename_with_overwrite(temp_path, &self.path)`
- src/modification.rs: "R0069-0065: libarchive needs a known entry size in the header" (unknown-size entries staged to a tempfile)
- specs/001-unified-archive/contracts/archive.md: "**Disk usage**: temporary disk space equal to the full archive size is required during `commit_changes()`."
- Limitations.md §2: "Modification is implemented by recreating the archive and swapping the result into place. It is not an in-place editor."
- Limitations.md §2: "there is no crash-recovery journal; the operation is temporary-file + atomic-rename based"
- docs/records/AD-0071-libarchive-owns-zip-modification.md, 2026-09-05 amendment: "The migration is not planned work *while DEF-004's ZIP streaming reader is open*."
- docs/project/stub-manifest.md DEF-004 Status: "**Closed (2026-09-05, AD-0035 amendment + `1f1cdd7`)**"
- Cargo.lock: zip 2.4.2; its src/write.rs defines `pub fn new_append` and `pub fn raw_copy_file`
- ticket 1d2d44a2 (open; finding sfx-coverage-4: the manifest's DEF-005 row still calls libarchive the permanent ZIP rewriter while AD-0071's amendment tied that permanence to DEF-004, which the manifest shows closed)

## Decide, file by file, what `specs/001-unified-archive/` still is: maintained contract, stale but cited, or history

- **Type:** 2
- **Sources:** ticgit:ff94878b-c746-4d25-9132-69973851d8ab, docs/project/implementation-impact-report.md (Known documentation gaps: Contract drift row, Open)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`specs/001-unified-archive/` holds 14 tracked files and 6,331 lines of planning-era specification, and nobody has decided what any of them is now. Nine of the files open with a 2026-04-18 "Post-v0.1.0 reality check" banner admitting they were never line-edited to the shipped crate, and a tenth carries a later reality-check note. Even so, live material keeps pointing at them as authority: test module docs, the design baseline's contract table, the API reference, a README link, records and the backlog. The implementation impact report's "Contract drift" row for the `contracts/` subtree is still Open. The owner needs to rule per file: keep, correct, or move to the cold archive.

### Background

The directory is the original feature specification produced during planning: `spec.md`, `plan.md`, `research.md`, `tasks.md`, `data-model.md`, `quickstart.md`, `clarifications.md`, `checklists/requirements.md` and six API contracts under `contracts/` (`archive`, `errors`, `extraction`, `inspection`, `progress`, `streaming`, 2,658 lines between them). The 2026-09-13 documentation compaction pass left it out of scope, and its completeness critic filed this ticket after noticing that six survey agents had examined every documentation tree except this one; the ticket calls it the second-largest after `docs/records/`, though by line count `manual/` (8,100 lines then, 8,599 now, excluding translation mirrors) was already larger, so it is the third. Nine of the fourteen files carry the 2026-04-18 banner (`spec.md`, `plan.md`, `research.md`, `tasks.md`, `data-model.md`, `checklists/requirements.md` and the `archive`, `errors` and `progress` contracts); `contracts/inspection.md` carries a 2026-08-17 reality-check note mid-file instead, and `clarifications.md`, `quickstart.md`, `contracts/extraction.md` and `contracts/streaming.md` carry none. `tasks.md` still shows 13 unchecked `- [ ]` boxes beside 118 checked ones. That is the profile for which the same pass moved `docs/superpowers/plans/2026-04-29-deferred-oi-closure.md` to the out-of-repo cold archive `../docs-cold-archive-2026-09-13/`, because stale checkboxes read as live work to anything that opens the file. The directory is not uniformly historical, though. The six contract-test modules under `tests/contract/` each open with "Validates the contract defined in specs/001-unified-archive/contracts/...", and `tests/contract/mod.rs` and `tests/contract_tests.rs` point at the same directory; `docs/project/design-baseline.md` lists the six contracts as its contract documents, and `docs/API_REFERENCE.md` sends readers to `contracts/progress.md` for "the full progress reporting contract". `spec.md` is also partly live: commit `4c028e8` (2026-09-10) edited it to state what SC-010 (the success criterion of being within 20% of 7-Zip's extraction speed) measures and that it is not met, MADR-0021 (a Markdown Architectural Decision Record, MADR) cites its FR-022 (FR = functional requirement) as "the governing requirement", and `docs/project/implementation-slice-checklists.md` takes FR-025 through FR-031 from it as design inputs. `README.md` links `specs/001-unified-archive/quickstart.md` as the "Quickstart Guide", and `docs/implementation/workspace-topology.md` calls the contracts "Canonical API contract documents" (item structural-maps-1 of ticket 1d63f867), even though the banners on three of the contracts (`archive`, `errors`, `progress`) say canonical behaviour lives in `src/` and `docs/API_REFERENCE.md`. `docs/project/implementation-impact-report.md` lists this under "Known documentation gaps" as the "Contract drift" row, "reconciled partially during Review 041/042 review rounds but not exhaustively audited", status Open. While this stays undecided, every reader has to guess file by file whether a sentence binds, and the impact-report row cannot close. It is Type 2 because whether the contracts are still normative is a statement about the project's authority structure, which is the owner's to make, and two of the routes below need a new AD (architecture decision record); the ticket warns against bulk moves for exactly that reason. Done means each file has a recorded disposition, the files that are kept are corrected or clearly marked, the moved files' inbound links are repointed, and the impact report's Contract drift row is closed or narrowed to match.

### Options

- **Leave everything in place under the banners (proposed by reopen; the "leave" outcome named in the ticket).** Effort: none. Blast radius: none. Reversible: yes. Record: none. The cost stays: 13 unchecked task boxes read as live work, README's Quickstart link points into a planning file, the topology page keeps calling the contracts canonical, and the impact-report row stays Open with nothing to close it.
- **Per-file triage (source: ticket).** Classify each of the 14 files as current, normative but stale, or historical. Correct or mark the files still cited: the six contracts, which the contract tests, the design baseline and the API reference point at, and `spec.md`, which holds SC-010 and the FR- requirements. Relocate the wholly historical ones to `../docs-cold-archive-2026-09-13/` and repoint links; `research.md`, `tasks.md`, `plan.md`, `clarifications.md` and `checklists/requirements.md` are the likely candidates. Effort: medium to high, because 6,331 lines need reading. Blast radius: about 18 documents and 8 test files that cite the directory. Record citations inside immutable record bodies cannot be repointed. Reversible: yes, from git. Record: none required; the impact-report row is updated.
- **Declare the whole directory non-normative and retire it (proposed by reopen).** Name `docs/API_REFERENCE.md`, the rustdoc and `manual/` as the API contract. Retarget the live citations: test module docs, the design-baseline table, the API reference, README, topology and slice checklists. Move SC-010's status out of `spec.md` to a maintained home, then relocate the tree. Effort: medium; less reading than triage, but more rewriting. Blast radius: largest. MADR-0021 and other record bodies would keep citing paths that leave the repository, and only an amendment or a redirect could fix that. The ticket's explicit caution ("Do not bulk-move - the contracts/ subtree is the reason") only falls away if the owner rules the contracts non-normative. Record: an AD stating what replaces the contract set that the design baseline names.
- **Make the contracts maintained and normative (proposed by reopen).** Line-edit the six contracts (2,658 lines) to the shipped API, remove their banners, keep `tests/contract/` aligned, and relocate the rest. Effort: highest. Blast radius: it creates a third API description beside `docs/API_REFERENCE.md` and the rustdoc, which every future API change must update. Record: an AD, because it reverses the banners' "canonical behavior is in the source tree".

**Open question:** for each file under `specs/001-unified-archive/`, is it a maintained contract, a stale reference that is still cited, or history to move out of the repository? The owner answers it, because the ticket records that this was outside the scope the owner approved for the compaction pass.

### Reassessment on 2026-11-26

The spec bundle still holds frozen or historical materials alongside citations from live
documents. Retaining the bundle preserves old links and leaves readers to distinguish authority.
Promoting an explicit subset makes those contracts maintainable and requires reference cleanup.
Moving retired files to history changes links and provenance. The owner must choose which
individual contracts remain normative.

### Evidence

- `git ls-files specs | grep -v .ko.md | xargs wc -l` → 14 files, 6331 total; contracts/*.md total 2,658 lines
- 9 of 14 files carry "Post-v0.1.0 reality check (2026-04-18)" (spec, plan, research, tasks, data-model, checklists/requirements, contracts/archive, errors, progress); contracts/inspection.md carries "Reality check (2026-08-17)" mid-file; clarifications, quickstart, contracts/extraction and contracts/streaming carry none
- `git ls-files manual | grep -v .ko.md | xargs cat | wc -l` → 8,599 at HEAD (8,100 at 2f02455, 2026-09-13), larger than specs/
- specs/001-unified-archive/tasks.md — 13 unchecked `- [ ]`, 118 checked
- tests/contract/archive_contract.rs (and five siblings, plus tests/contract/mod.rs, tests/contract_tests.rs) — "Validates the contract defined in specs/001-unified-archive/contracts/..."
- docs/project/design-baseline.md — contract table rows `specs/001-unified-archive/contracts/archive.md` ... `errors.md`
- docs/API_REFERENCE.md — "See `specs/001-unified-archive/contracts/progress.md` for the full progress reporting contract."
- README.md — "- [Quickstart Guide](./specs/001-unified-archive/quickstart.md)"
- specs/001-unified-archive/spec.md — SC-010 "**Current status**: **not met on 3 of 6 in-scope lanes**"; commit 4c028e8 (2026-09-10) "docs(spec): state what SC-010 measures, and that it is not met"
- docs/records/MADR-0021-r0056-zip-creation-reject-symlinks.md — "The governing requirement is FR-022 in `specs/001-unified-archive/spec.md`"
- docs/project/implementation-impact-report.md — Known documentation gaps: "| Contract drift | ... | `specs/001-unified-archive/contracts/*.md` | Open |"
- docs/implementation/workspace-topology.md — "| `specs/001-unified-archive/contracts/` | Canonical API contract documents (6 files) |"
- ../docs-cold-archive-2026-09-13/ (outside the repository) — holds 2026-04-29-deferred-oi-closure.md, the precedent relocation

## Declare inside the repository which of the four scope documents wins when they disagree

- **Type:** 2
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:dabd1403-0d3e-4e95-bb29-f3b00dc67bb6
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

Four documents describe the project's scope: the design baseline, the MVP (minimum viable product) scope document, the intake record, and the architecture overview. None of them, and no other document under `docs/`, says which one wins when they disagree. The only written order is in the definition of the `reconcile-docs` command, which lives outside the repository. The owner deferred the decision on 2026-10-09.

### Background

Four documents state what the project covers: `docs/project/design-baseline.md` (the approved handoff baseline), `docs/architecture/mvp-scope.md` (in-scope and out-of-scope definition), `docs/project/intake.md` (the original requirements record), and `docs/architecture/README.md` (the system overview). The `reconcile-docs` documentation-coherence command treats them as an "authority ladder" in that order. Its definition says the baseline sits on top because every scope change reaches it through a design change record (DCR) and a phase rewind, and intake may legitimately have been superseded. That definition lives in the user's global command directory, not in the repository. A grep of the four documents and `docs/project-index.md` for authoritative, takes precedence, source of truth, scope authority, precedence, authority, ladder and outrank finds no ranking of documents. The hits are about the record catalogue and about data stores. The design-first-architecture method the repository follows does not state an order either. Its artifact inventory gives only each document's purpose, and the ticket's 2026-10-08 review notes that this purpose-based reading could make `mvp-scope.md` the scope definition and the baseline a downstream snapshot, which is the reverse of the command's order. The question matters because several earlier documentation runs treated the ladder as "not self-consistent" and froze every scope-dependent repair. On 2026-10-09 an independent review found that none of the eight tickets blocked that way needed this ruling, and those repairs went ahead on the strength of code or records. In the same pass the owner deferred the ladder ruling. `docs/log.md` records that "the intra-ladder precedence ruling is deferred — its carrier ticket stays open and blocks nothing", and this ticket is that carrier. The 2026-10-08 review split the question into two clauses. Clause 1 says an `active` record in `docs/records/index.yaml` plus the code outrank all four documents; it restates what AD-0071 (an architecture decision record, AD) and DCR-015 already do and awaits ratification. Clause 2 is the real choice of order among the four. The ticket was filed by `reconcile-docs` on 2026-09-20. A 2026-10-18 re-check confirmed the absence. It did not confirm the ticket's remark that the design-first method also defines the order. While the question is open, every scope conflict has to be settled one subject at a time from code or records, and the command keeps assuming an order the repository never declared. This is type 2 (needs decision): the text cannot be written until the owner picks an order, or rules that none applies. Done means a record under `docs/records/` states the ruling, it is reachable from the scope documents or the project index, and this ticket is closed against it.

### Options

(A) Adopt the command's order: design baseline (when its body says Status: approved), then mvp-scope, then intake, then the architecture README (source: reconcile-docs command definition; quoted in ticket dabd1403's 2026-10-08 comment). Effort: one new architecture decision record (AD) in `docs/records/`, registered in `index.yaml`, plus a one-line pointer from `docs/project-index.md`. Blast radius: future conflicts resolve toward the baseline, so lower documents get annotated, and the command's assumption becomes repository fact. Reversible by a superseding record. (B) Adopt the design-first derivation: mvp-scope is the scope definition, the baseline is a downstream snapshot re-synced through DCRs, and intake is the origin (source: ticket dabd1403's 2026-10-08 comment, citing `phase-state.yaml` and the method's artifact inventory). Same record cost as (A). It differs wherever the baseline and mvp-scope disagree: the baseline would be corrected toward mvp-scope rather than the reverse, and the command's definition would then disagree with the repository. That would need a ticket in the repository that holds the global commands, since global commands are not edited from here. (C) Ratify clause 1 only: active records in `docs/records/index.yaml` and the code outrank all four documents, and there is no order among the four (source: same comment, codifying AD-0071 and DCR-015). Lowest effort, and it matches how the 2026-10-09 repairs were actually decided, but conflicts between two of the four with no record or code behind either stay unresolvable. (D) Keep the deferral (source: owner decision 2026-10-09, `docs/log.md`). No cost now, and the gap stays. (C) can be combined with (A) or (B). Question to answer: what is the declared precedence among design-baseline.md, mvp-scope.md, intake.md and architecture/README.md, if any? The project owner answers it.

### Reassessment on 2026-11-26

The design baseline, scope, intake, and architecture overview serve different roles, and none
establishes a universal precedence order. A single hierarchy is easy to apply but may discard a
domain-specific authority. A hierarchy by field preserves existing ownership and needs explicit
tie rules. Requiring a decision record for each conflict preserves case-by-case review. The owner
must authorize the conflict-resolution rule.

### Evidence

- docs/project-index.md: '- [records/index.yaml](./records/index.yaml) — the authoritative catalogue' (the only case-sensitive hit)
- docs/project/design-baseline.md: '## Ownership and Source of Truth' (data stores); '- **Replaces:** (none — initial baseline)'
- docs/project/intake.md: '| Entity / State | Why it must persist | Source of truth |' (data stores)
- docs/log.md, 2026-10-09 entry: 'The intra-ladder precedence ruling is **deferred** — its carrier ticket stays open and blocks nothing.'
- reconcile-docs command definition (outside the repository): 'The authority ladder, in order: docs/project/design-baseline.md with body Status: approved, then docs/architecture/mvp-scope.md, then docs/project/intake.md, then docs/architecture/README.md'
- design-first-architecture skill, references/artifacts-lifecycle.md: purposes only ('In-scope vs out-of-scope definition'; 'Approved handoff baseline'), no ordering
- TicGit ticket dabd1403 comment 2026-10-08: 'Owner decision 2026-10-09: DEFERRED'
- Records cited for clause 1: AD-0071, DCR-015; closed sibling ticket d5af941b (ladder timestamps)

## Make `verify_crc32` say what it does for ZIP, and stop hashing ZIP payloads twice

- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket and the `zip` 2.4.2 source it cites
- **Sources:** ticgit:6576c349-e301-461f-91f3-47d11ee30fe8
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

The `zip` crate (`Cargo.toml` requires 2.2 with default features off; the development host resolves 2.4.2, and `Cargo.lock` is git-ignored) wraps every entry reader in a `Crc32Reader` that checks the stored CRC-32 at the end of the entry, whatever the caller asked for. AE-2 (WinZip AES, version 2) encrypted entries are the one exception, because their stored CRC is a placeholder. This crate then runs its own `crc32fast` pass in `copy_with_optional_crc_bounded` (`src/ffi/common.rs`) whenever it passes an expected CRC: on `extract_all` and `extract_file` only when `verify_crc32` is true, and always on `extract_to_memory` and the by-id streaming path. Those paths hash every payload twice. The larger problem is the documentation. The `verify_crc32` rustdoc says "ZIP: explicit per-entry CRC32 verification is honoured", which implies `false` turns verification off. For ZIP the check runs regardless, so a caller who sets `false` to skip it still pays for it, and a caller who sets `false` to tolerate a bad CRC still gets an error.

### Background

CRC-32 is the 32-bit cyclic redundancy check ZIP stores for each entry. `verify_crc32` is an `ExtractionOptions` field that defaults to false. Its meaning was fixed by AD-0062 §A.3 (`docs/records/AD-0062-r0069-group-a-v0.3-api-shaping.md`; AD = architecture decision record): the libarchive-backed formats return `Unsupported` for `true`, 7z and RAR "always validate" so `false` is a no-op there, and ZIP "honour[s] the flag". A later amendment repeats that the native ZIP reader "honours `verify_crc32` exactly as this section describes". In zip 2.4.2, `make_reader` builds `Crc32Reader::new(Decompressor::new(..), crc32, ae2_encrypted)`, which fails at end of entry on a mismatch. This crate's ZIP paths compute `expected_crc` as `(verify_crc32 && !crc32_check_exempt(&zip_file)).then(|| zip_file.crc32())` in `extract_all_with_options` and `extract_file_with_options_preserve`, and without the flag in `extract_to_memory_capped` and `extract_to_stream_by_listing_id`. `copy_with_optional_crc_bounded` creates a hasher only when an expected CRC is passed. Ticket 6576c349 was filed on 2026-09-09 while attributing the SC-010 gap (SC-010 = the specification's success criterion that extraction stay within 1.2x of the native 7-Zip tool; MADR-0033 defines how it is measured). The SC-010 bench (`benches/extraction_ratio.rs`) calls `extract_all(ExtractionOptions::new(..))` with default options, so `verify_crc32` is false and this crate's own pass never runs there. The double hash is therefore not part of the measured gap, although the ticket and ticket 9a24b81e both count it. Where it does run, the ticket measured about 0.7 ms on the SC-010 fixture, a cost that grows with payload size. The 7z backend has the same shape, passing an expected CRC only when the flag is true on top of the library check the rustdoc describes, so the ticket's advice to check the other backends before changing the flag's meaning applies. While this stays open, the option is documented wrongly for ZIP, which is the one backend where it claims to make a difference. It is Type 2 because every route changes either what the documented option means or what it costs. Done means the field and accessor rustdoc and AD-0062 §A.3 state the real per-backend behaviour, the duplicate pass is either removed for ZIP or kept on purpose, and a test pins that a bad CRC fails on ZIP with `verify_crc32 = false`.

### Options

- **Drop this crate's pass for ZIP and take the reader's verdict** (source: ticket 6576c349). Pass no expected CRC on the ZIP paths, keep the AE-2 handling, and make sure the `zip` crate's mismatch error still surfaces as this crate's corruption error, not as a generic I/O error. Effort: small to moderate. Blast radius: ZIP extraction paths, and possibly the error shape on a CRC mismatch. `verify_crc32` becomes a no-op for ZIP. Reversible. Record: an AD-0062 §A.3 amendment, because ZIP moves into the "always validates" group.
- **Keep the pass and document it** (source: ticket 6576c349). Rewrite the rustdoc and §A.3: ZIP always verifies through the `zip` crate, and `true` adds a second check on this crate's side. Effort: small. Blast radius: documentation only, and the double cost remains where it runs today. Record: an AD-0062 §A.3 amendment.
- **Make `false` really skip verification** (proposed by reopen). Read ZIP entries without the `zip` crate's `Crc32Reader`, using its raw access (`by_index_raw`) and decompressing here, so `false` means unverified and a bad CRC can be tolerated. Effort: large, since it reimplements the crate's decompression dispatch and encryption handling. Blast radius: every ZIP read. Record: an AD-0062 amendment.

Open question: what `verify_crc32` should mean for ZIP. The owner answers it.

### Reassessment on 2026-11-26

`src/ffi/zip_wrapper.rs` still passes an extra expected CRC when `verify_crc32` is enabled, and
the ZIP reader has its own validation. Removing the extra pass improves throughput but needs
agreement on diagnostics and alternate readers. Retention keeps the stronger current
interpretation and can be documented. A true opt-out changes the integrity contract and needs an
explicit policy. The owner must choose what the flag promises.

### Evidence

- Cargo.toml: `zip = { version = "2.2", default-features = false, features = ["deflate"], ... }`; the resolved 2.4.2 is the development host's (`Cargo.lock` is git-ignored)
- zip 2.4.2 src/read.rs `make_reader`: `Ok(ZipFileReader::Compressed(Box::new(Crc32Reader::new(Decompressor::new(..), crc32, ae2_encrypted))))`
- src/options.rs `verify_crc32` field: "- **ZIP**: explicit per-entry CRC32 verification is honoured."
- src/ffi/zip_wrapper.rs `extract_all_with_options` and `extract_file_with_options_preserve`: `(verify_crc32 && !crc32_check_exempt(&zip_file)).then(|| zip_file.crc32())`
- src/ffi/zip_wrapper.rs `extract_to_memory_capped` and `extract_to_stream_by_listing_id`: `(!crc32_check_exempt(&zip_file)).then(|| zip_file.crc32())`
- src/ffi/common.rs `copy_with_optional_crc_bounded`: `let mut hasher = expected_crc.map(|_| crc32fast::Hasher::new());`
- benches/extraction_ratio.rs: `.extract_all(ExtractionOptions::new(out.to_path_buf()))` (default `verify_crc32: false`)
- docs/records/AD-0062-r0069-group-a-v0.3-api-shaping.md §A.3: "- Piz, ZIP: existing behaviour, both honour the flag." (`Piz` was a second ZIP backend removed by DCR-009; the record's later amendment says that arm no longer exists and the native ZIP reader "honours `verify_crc32` exactly as this section describes")

Re-evaluated 2026-10-19: remains Type 2. Compared dropping the duplicate ZIP CRC pass, retaining it with precise documentation, and bypassing upstream CRC to make false a true verification opt-out. A combined option (proposed by reopen): rely on upstream ZIP verification, preserve AE-2 handling and typed corruption errors, and document that false does not disable codec integrity checks; pin bad-CRC behavior for both flag values before removing duplicate work. Current source still hashes disk extraction explicitly only when verify_crc32 is true, and memory/stream extraction always adds its own CRC when applicable. Default disk extraction already has false, so removing the extra pass cannot be credited as an SC-010 improvement for that lane without a new measurement. Backend inventory and the public option/AD-0062 contract choice remain necessary; a documentation-only correction can be separated as ready work. Jev confirms the decision at 0.98. This option does not require replacing the ZIP decoder.

## RAR extraction errors: name the destination on write failures, keep the missing-volume message on every path, and name UnRAR's remaining result codes

- **Type:** 2
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:cba8dddc-3134-4b93-9c38-573f2ef58f88
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

When UnRAR fails while writing an extracted file, the crate reports an I/O error naming the archive rather than the file being written, so a full disk looks like a damaged or unreadable archive. Several UnRAR result codes reach callers only as 'UnRAR error code: N', and one code, ERAR_EREAD, is used by UnRAR for real archive read errors, for a failed close of the output file, and for faults that retrying cannot fix. Separately, single-file extraction and uncapped in-memory extraction lose the crate's typed 'missing volume' error when a volume of a multi-volume set disappears after the archive was listed, and a directory standing where the next volume should be is reported as a checksum error on every path.

### Background

This comes from finding F2 of docs/architecture/insight/unrar-file-bridge.md (filed as F8 on 2026-10-16) and is TicGit ticket cba8dddc; TicGit is the repository's local ticket tracker, and a second reader reproduced the claims on 2026-10-18 at commit 4cadcef. In src/ffi/wrapper.rs, unrar_extract_atomic stages every extracted RAR file: it creates a temporary sibling of the destination, asks UnRAR (the vendored RARLAB C++ library under src/ffi/native/unrar/) to write the entry there, and renames it into place; on failure it calls map_unrar_error(result, archive_path), so every result code is labelled with the archive's path. The probe extracted under a per-process file-size limit, which makes UnRAR's write fail through the same code path a full disk takes, and got an Io error with operation 'write', the archive's path, and the text 'UnRAR ERAR_EWRITE: write failed for' the archive; the destination was not named. UnRAR converts its internal exit codes (RARX_*) to the API codes the crate sees (ERAR_*) in RarErrorToDll in dll.cpp: RARX_FATAL and RARX_READ both become ERAR_EREAD (18), and RARX_WARNING and RARX_USERBREAK fall to ERAR_UNKNOWN (21). RARX_FATAL is what a failed close of the output file records (File::Close calls ErrorHandler::CloseError), and it is also raised for an unknown encryption version (Archive::UnkEncVerMsg) and for a seek failure (ErrorHandler::SeekError), so once they arrive as ERAR_EREAD the crate cannot tell them from a genuine archive read error and reports all of them as an Io 'read' error, a class the code comments describe as retryable. map_unrar_error has no arm for ERAR_UNKNOWN (21), ERAR_EREFERENCE (23, a file reference whose source cannot be opened) or code 25 (details in ticket df80bbd4), and src/ffi/unrar.rs defines no constants for 23 or 25, so these reach callers as 'UnRAR error code: N'. The missing-volume half builds on resolved ticket 03ddc65f, which registered a callback for each handle's whole life so that a missing volume met during a listing produces a typed missing-volume error telling the caller to run parse_volume_set and read VolumeSetReport::defects(). The probe showed that still works when a volume is missing from the start, because every extraction first lists the archive and the listing visits every volume; it fails when a volume disappears after a successful listing, which is memoised for the life of the handle. In that case extract_file_with_options and uncapped extract_to_memory returned Io 'UnRAR ERAR_EOPEN: cannot open archive at' the first volume, because they install no extract context and unrar_extract_atomic never reads the abort reason the handle callback recorded, while extract_all and the capped extract_to_memory_with_limit returned the typed error. When a directory stands at the next volume's name, UnRAR's MergeArchive gives up without asking the callback at all, so nothing records a reason: after listing, both extract_file_with_options and extract_all reported 'CRC32 checksum verification failed', and a listing in that state reported ERAR_EOPEN; ticket d1f83508 records the same branch from the volume-identity side. Callers that decide whether to retry, or which path to blame, from these errors get the wrong answer while this is open. The item needs a decision (type 2) because one expectation, that deterministic faults are not reported as retryable I/O, cannot be met from Rust while UnRAR folds them into ERAR_EREAD; the destination labels, the context lookup and the named codes are ready and can land first. Done looks like write-side errors naming the destination, the typed missing-volume error on every extraction path including after listing, named mappings for 21, 23 and 25, and an agreed treatment of ERAR_EREAD.

### Options

Ready parts (proposed by reopen; no decision needed): (1) in unrar_extract_atomic, label ERAR_ECREATE, ERAR_EWRITE and ERAR_ECLOSE with the destination path, which the function already holds as safe_path, instead of the archive; (2) when the result is not success and there is no extract context, or the extract context recorded no abort, consult the handle's UnrarHandleContext (its pointer is already passed in as handle_context) the way UnrarArchive::unrar_error does, so single-file and uncapped memory or stream extraction get the typed missing-volume error; (3) add constants and named arms for ERAR_UNKNOWN, ERAR_EREFERENCE and code 25, with code 25 handled together with ticket df80bbd4. The directory-at-next-volume case reaches no callback; it can stay a checksum error documented as a known gap, or, when an extraction from a multi-volume set fails, the crate can check whether the next volume's name is a directory (parse_volume_set already reports volume-set defects) and return the typed error, at the cost of a filesystem probe after failure. The open question is ERAR_EREAD. Option A (proposed by reopen): leave the code as UnRAR returns it, but when ERAR_EREAD comes back from an extraction, report an Io error that names both the archive and the destination and says the library does not distinguish a read failure from an output-close failure; small, Rust-only, reversible, no record. Option B (proposed by reopen): patch the vendored dll.cpp RarErrorToDll or File::Close so that a close failure and the deterministic faults return distinct codes; precise, but nothing in the repository records a local patch to the vendored tree today, every UnRAR upgrade would have to re-apply the patch, and AD-0039, the record for the hermetic UnRAR build, would have to say the tree is patched. Option C (proposed by reopen): accept the ambiguity, drop that expectation from the item, and document in map_unrar_error and the error rustdoc that ERAR_EREAD may be a fault that retrying will not fix; smallest, no behaviour change. Question to answer, by the owner: should the crate try to separate UnRAR's ERAR_EREAD causes (A or B), or document that it cannot (C)?

### Reassessment on 2026-11-26

The current Rust-owned staging path identifies its own writes and prior work covers the
single-entry missing-volume diagnostic. `map_unrar_error` still receives one SDK read code for
multiple causes. Keeping that code and adding narrowly proven context preserves compatibility.
Differentiating causes in the vendored SDK increases maintenance. Documenting the unresolved
ambiguity preserves the current mapping. The owner must choose the SDK error contract for the
remaining scope.

### Evidence

- src/ffi/wrapper.rs unrar_extract_atomic: 'return Err(map_unrar_error(result, archive_path));'
- src/ffi/wrapper.rs map_unrar_error: 'UnRAR ERAR_EWRITE: write failed for {}', 'UnRAR ERAR_ECREATE: cannot create output for {}', fallback 'UnRAR error code: {}'
- src/ffi/native/unrar/dll.cpp RarErrorToDll: 'case RARX_FATAL: case RARX_READ: return ERAR_EREAD;' and 'default: return ERAR_UNKNOWN;'
- src/ffi/native/unrar/file.cpp File::Close: 'ErrHandler.CloseError(FileName);'; errhnd.cpp ErrorHandler::CloseError: 'SetErrorCode(RARX_FATAL);'
- src/ffi/native/unrar/arcread.cpp Archive::UnkEncVerMsg: 'ErrHandler.SetErrorCode(RARX_FATAL);'; errhnd.cpp ErrorHandler::SeekError: 'Exit(RARX_FATAL);'
- src/ffi/native/unrar/dll.hpp: 'ERAR_UNKNOWN 21', 'ERAR_EREFERENCE 23', 'code 25 25'; src/ffi/unrar.rs defines neither 23 nor 25
- src/ffi/native/unrar/volume.cpp MergeArchive: 'if (FileExist(NextName) && IsDir(GetFileAttr(NextName)))' sets FailedOpen before any callback; DllVolChange: 'Cmd->DllError=ERAR_EOPEN;'
- Second-reader probe 2026-10-18 at commit 4cadcef: write failure gave Io write naming the archive; volume removed after listing gave Io open ERAR_EOPEN from extract_file_with_options and uncapped extract_to_memory, the typed missing-volume error from extract_all and extract_to_memory_with_limit; a directory at the next volume name gave 'CRC32 checksum verification failed' on both
- ticket 03ddc65f (resolved), ticket df80bbd4, ticket d1f83508
- docs/architecture/insight/unrar-file-bridge.md, finding F2

Re-evaluated 2026-10-19: remains Type 2 for its complete scope. The late missing-volume slice is now implemented in 312c1ba under e487def0: all seven new single-entry regressions fail before the fix and pass after it, and 26 multi-volume component tests pass. This does not cover a directory occupying a later volume name. Compared contextual Rust error mapping, patching the vendored DLL to distinguish read/close/deterministic causes, and documenting the SDK ambiguity. A combined option (proposed by reopen): destination paths for unambiguous write/create/close codes, named result-code mappings, and both archive/destination context with explicit ambiguity for ERAR_EREAD; keep the vendor unmodified unless precise cause separation is selected. The original deterministic-fault expectation still needs a ruling because the SDK merges those causes. Jev returned 0.83 uncertain; manually confirmed the original acceptance criteria and the October 18 comment that explicitly separates ready work from this decision. No claim that the complete ticket is resolved.

## Settle the non-UTF-8 path sites OI-0076-001 left for an owner decision, starting with the on-disk name of an extracted entry

- **Type:** 2
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:6fc17efc-8e7a-48f2-b9e3-83b622c8bac8, docs/project/open-issues.md#OI-0076-001 (Status: Still open; Verification boxes 1-3)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

The open-issues entry OI-0076-001 still says seven `to_string_lossy` sites in the write and extract paths are "escalated as needing an owner decision", "chiefly `compose_archive_path` / `DirWalkEntry::archive_path` (changing its type is an owner call) and `path_to_cstring`'s `cfg(not(unix))` arm". That description is out of date in one direction and incomplete in another. The chief site was decided on 2026-09-06 (the recursive add now refuses a non-UTF-8 source name, and `DirWalkEntry::archive_path` stays a `String`), but the entry was never updated. The other five escalated sites were never written down anywhere, so nobody can say what they are without redoing the classification. Meanwhile one gap is measured and pinned by a test: when an archive entry's stored name is not valid UTF-8, extraction writes the file under the lossy rendering of that name (U+FFFD in place of the bad byte), not under the stored bytes. Of the entry's four Verification boxes, the fourth (a public extract-by-id route) is ticked; the first is now satisfied in the tree but unticked, and the second and third need evidence from a Linux or Windows host.

### Background

OI-0076-001 is an open-issues entry (OI) in `docs/project/open-issues.md`, filed on 2026-05-01 from Review 0076, which found twelve places in the write and extract paths where a filesystem path was converted with Rust's `to_string_lossy`. That conversion replaces any byte sequence that is not valid UTF-8 with U+FFFD, the Unicode replacement character, so a path that reaches the filesystem or a native library that way is a different path. The governing policy is AD 0064, an architecture decision record (AD) titled "Non-UTF-8 path policy — preserve raw bytes (Option A)": raw bytes are kept wherever a path is used to touch the filesystem, and the lossy form is allowed only for display. On 2026-09-03 a structured pass classified all 49 lossy sites in the affected files as 19 load-bearing, 16 display-only, 7 already fixed and 7 escalated; it converted Required Actions (RA) 1, 2, 3 and 6 in commits `c9e78f0`, `45e9211`, `0b94a14` and `bf430c2`, landed RA 4 (UnRAR destinations) in `607c949` on compile evidence only, and recorded the result in commit `905628d`. RA 5 was settled the same day by an owner ruling: the id-addressed `extract_by_ids` is the supported way to reach an entry whose name is not unique or not valid UTF-8, and no extract-by-raw-bytes surface will be added. The register's Status line names only two of the seven escalated sites, and neither the entry, commit `905628d`, commit `c9e78f0` nor the closing comments of ticket f1d3f5fc lists the other five. The first named site is closed: on 2026-09-06 the owner ruled that the write side rejects rather than preserves (AD 0064's 2026-09-06 amendment, commit `321fcbb`), so `walk_directory_tree` in `src/ffi/common.rs` now calls `reject_non_utf8_relative` before `compose_archive_path`, the type stays `String`, and ticket f1d3f5fc was closed — but OI-0076-001's Status still calls it an open owner call. The second named site, the Windows arm of `path_to_cstring`, needs wide-character libarchive bindings and a Windows host, and is carried by this backlog's separate item on Linux and Windows non-UTF-8 verification. What is still lossy on Unix, and measured rather than inferred, is the per-entry half of an extraction destination: the libarchive extract loops in `src/ffi/libarchive_wrapper/reader.rs` build each destination from `CStr::from_ptr(archive_entry_pathname(...)).to_string_lossy()` and hand that string to `security::sanitize_entry_path_with_base`, which takes `&str`; RA 2's commit `45e9211` made the destination directory byte-exact, not the entry's own name. `tests/integration/non_utf8_entry_names.rs` pins this on purpose in `the_destination_name_is_still_lossy_which_this_ruling_does_not_close`, whose failure message says RAs 2 and 4 "can be re-examined" the day it changes, and AD 0064's 2026-09-03 amendment says the same hand-off stays open. The first Verification box ("One shared archive-path helper covers create/recursive-add/zip-writer paths") holds at HEAD — the facade's manifest walk in `src/creation/manifest.rs`, `ZipWriter::add_directory_recursive` and the libarchive writer all call `walk_directory_tree` and derive no name of their own — yet it is unticked; the second and third boxes need runtime evidence on a filesystem that stores raw bytes. The macOS filesystems in use cannot hold a non-UTF-8 file name (APFS refuses it with EILSEQ, and HFS+ on `/Volumes/Temp` rewrites the byte to the text `%FF`), so none of this is observable on the dev host, and the owner has deferred Linux- and Windows-dependent work until they call for it. This is type 2 because the remaining substance is a policy choice about the on-disk name of an extracted non-UTF-8 entry, which decides what the extract loops and the path sanitiser take as input and needs an AD 0064 amendment whichever way it goes. Done means the five unnamed sites re-derived and each classified, the destination-name policy ruled and recorded, OI-0076-001's Status rewritten to match the tree, and the first box ticked with a comment naming what was read. Ticket 81f344c0 (open) is related but different work: an in-memory route to one of two entries whose non-UTF-8 names collide.

### Options

Whichever route is chosen, the first step is the same: re-derive the five unnamed escalated sites by grepping `to_string_lossy` over the affected files at HEAD and classifying each, because no record of them survives, and rewrite OI-0076-001's Status to drop the decided `compose_archive_path` site.

- **Write extracted files under their stored bytes on Unix** (proposed by reopen). Each backend's extract-to-disk loop derives the entry's on-disk name from the stored bytes (`ArchiveEntry::raw_path`) instead of the lossy `path`, so `sanitize_entry_path_with_base` and the destination join work on `OsStr` rather than `&str` on Unix. Effort: moderate — every extract-to-disk loop plus the sanitiser's input type; no public API change. Blast radius: the path sanitiser every extraction goes through; Windows stays lossy until wide bindings exist. Reversible. Record: AD 0064 amendment. Verification needs a Linux run (the pinned "still lossy" test would flip), which the owner has deferred.
- **Accept the lossy on-disk name as the policy** (proposed by reopen, consistent with AD 0064 allowing lossy names for display). Amend AD 0064 to say an extracted non-UTF-8 entry lands under its display rendering, and turn the tripwire test into a pinned contract. Effort: small. Blast radius: none in code. Reversible. Record: AD 0064 amendment. Cost: two entries whose names differ only in invalid bytes also collide on disk, which AD 0064's 2026-09-03 amendment already records.
- **Refuse to extract such an entry to disk** (proposed by reopen, mirroring the 2026-09-06 write-side ruling that refuses rather than substitutes). Effort: small to moderate. Blast radius: archives that extract today, with substituted names, start failing, so an opt-out would likely be wanted. Reversible. Record: AD 0064 amendment, and a design change record (DCR) for the behaviour change.

Open question for the owner: should an extracted entry whose stored name is not valid UTF-8 land on disk under its exact bytes, under the lossy rendering, or not at all?

### Reassessment on 2026-11-26

The open issue still separates archive listing identity from how an output filename is
represented. Preserving exact bytes on Unix improves round-tripping and requires a
platform-specific contract. Using the display name preserves compatibility but can collapse
distinct names. Refusing unrepresentable names avoids ambiguity and changes successful
extractions. The owner must choose the public behavior and the supported platform split.

### Evidence

- docs/project/open-issues.md — OI-0076-001 Status: "**Still open:** the 7 escalated sites, chiefly `compose_archive_path` / `DirWalkEntry::archive_path` (changing its type is an owner call) and `path_to_cstring`'s `cfg(not(unix))` arm"
- docs/records/AD-0064-r0075-non-utf8-path-policy-option-a.md — "## Amendment (2026-09-06, owner ruling — the write side rejects, and the two add paths now agree)": "`DirWalkEntry::archive_path` therefore stays a `String`"
- commit 321fcbb — "feat(create): reject non-UTF-8 source path components on recursive add"
- src/ffi/common.rs — `walk_directory_tree` calls `reject_non_utf8_relative(fs_path, relative)?` before `compose_archive_path(relative, synthetic_root.as_deref())`
- commit 905628d — "Also names what is left: 7 sites escalated as owner decisions, chiefly DirWalkEntry::archive_path's type." (the other five are not listed)
- ticket f1d3f5fc (resolved 2026-09-06) — "Owner ruled REJECT on the write-side question ... DirWalkEntry::archive_path stays a String."
- src/ffi/libarchive_wrapper/reader.rs — `let raw_name = CStr::from_ptr(archive_entry_pathname(entry_ptr)).to_string_lossy();` followed by `crate::security::sanitize_entry_path_with_base(pathname.as_ref(), dest_path, &canonical_dest)`
- src/security.rs — `pub(crate) fn sanitize_entry_path_with_base(entry_path: &str, dest: &Path, canonical_dest: &Path)`
- tests/integration/non_utf8_entry_names.rs — `the_destination_name_is_still_lossy_which_this_ruling_does_not_close`: "if this ever passes, the destination hand-off stopped being lossy and OI-0076-001 Required Actions 2 and 4 can be re-examined"
- src/creation/manifest.rs, src/ffi/zip_writer.rs, src/ffi/libarchive_wrapper/writer.rs — the three callers of `walk_directory_tree` (Verification box 1 holds)
- tests/integration/non_utf8_paths.rs — four lanes `#[cfg_attr(target_os = "macos", ignore = "macOS APFS/HFS+ reject non-UTF-8 filenames (EILSEQ) ...")]`
- commit 607c949 — "NOT behaviour-verified. This cluster is untestable on macOS by construction"
- ticket 81f344c0 (open) — no in-memory route to one of two colliding non-UTF-8 names (related, different work)

## Settle the release gate's thread count and make its default artifacts path work off the owner's machine

- **Type:** 2
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:cb344fde-5ecb-4ba6-840f-625ef25d0081
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

`scripts/release-gate.sh` has three open owner calls. With no `--artifacts` argument it writes to `/Volumes/Temp/claude/gate/release-<date>-<sha>-<run_id>`, a path that exists only on the owner's machine, so a contributor who runs the bare command as `CONTRIBUTING.md` instructs does not get a usable run. That default also sits in a generic `gate/` directory directly under a temp root shared by every project on the machine, not in a per-project subdirectory. And all 13 `cargo test` lanes pass `--test-threads=4`, while the machine's standing rule caps local `cargo test` at 2 threads.

### Background

The release gate is the repository's only verification authority. The project has no hosted CI (continuous integration) service, and AD-0070 (the architecture decision record that defines "release-verified") makes a release one recorded run of this script. `CONTRIBUTING.md`'s "Run the gate and record it" step tells every contributor to run it "in the foreground of a terminal you own". The artifacts logic was hardened under review item R0002-0043: each run claims a fresh directory with `mkdir` (without `-p`) on the leaf so two runs cannot mix evidence, and an explicit `--artifacts DIR` works on any host. The default branch is the problem: it hard-codes `/Volumes/Temp/claude/gate/...` with no fallback and no hint. The script runs under `set -uo pipefail` and deliberately not `-e`, so by reading, a failed `mkdir` does not stop it. Each lane's `> "${log}"` redirect then fails instead, so lanes record failures without running and the evidence-failure counter rises; the ticket describes the outcome as the run dying before its first lane. Either way no usable gate run happens off this machine, and the `--help` text gives the default without its `<run_id>` suffix. On threads, the 13 lanes are `test-all-features`, the six AD-0058 feature-profile lanes and the per-feature isolation lanes. CONTRIBUTING.md repeats `--test-threads=4` in its own manual test commands. The newest lane, `manual-snippets` (commit f6f72ee, 2026-10-15), uses 2 threads, and its comment says "the count for everything else is ticgit cb344fde's question", so the script itself defers to this item. The 2-thread cap is a standing rule of the owner's machine, set for its storage, so whether the gate is an intended exception is the owner's to decide. The ticket also files rather than edits these points because the script is owner territory. It is type 2 because each of the three points needs a recorded decision: the ticket's acceptance criteria ask for one per point. **Update 2026-11-18:** the thread-count point is now decided. An owner-policy comment on the ticket, dated 2026-10-26, confirms that every local `cargo test` run on this machine caps test threads at 2, and that each agent writes temp files under its own `/Volumes/Temp/<agent>/Unified-Archiver/`, so the current default under `/Volumes/Temp/claude/gate/` is one agent's store and is ruled out as a shared default too. A 2026-10-27 clarification on the sibling ticket eb966c7a scopes the one-Cargo-run-at-a-time rule to each resolved target directory. What stays open is only what the gate does when no `--artifacts` is given. Done means the bare command either completes on a host without `/Volumes/Temp` or fails with a message naming `--artifacts`, the thread count is settled in the script with its reason, CONTRIBUTING.md still describes what happens, and runs with no arguments and with `--artifacts <fresh path>` both record native exit statuses.

### Options

Thread count (point 3) — **decided 2026-10-26 by owner policy (2 threads); the options below are kept for the record of what was compared:**
- **Keep 4 and document the exception** (source: ticket). Add a comment in the script saying the machine's 2-thread cap does not bind the gate, and why. Effort: one comment. Blast radius: none in behaviour. Reversibility: high. Record: the comment itself, which the ticket accepts as the record.
- **Change the lanes to 2** (source: ticket). Edit the 13 `--test-threads=4` occurrences and the matching lines in CONTRIBUTING.md's test-command block. Effort: small. Blast radius: longer gate wall-clock (not measured here); the `manual-snippets` lane already uses 2. Reversibility: high. Record: a line in the script or CONTRIBUTING.md giving the reason.

Artifacts default (points 1 and 2):
- **Per-project default with a portable fallback** (proposed by reopen, combining the ticket's two expectations). Default to `/Volumes/Temp/claude/Unified-Archiver/gate/...` when that volume exists, otherwise to a location any host has (for example under `${TMPDIR}`), keeping the leaf `mkdir` claim. Effort: a few lines. Blast radius: CONTRIBUTING.md's description of where evidence lands; AD-0070 recording practice unchanged. Reversibility: high. Record: none beyond the script comment.
- **Per-project default, refuse clearly elsewhere** (source: ticket, "or fails with a message that names `--artifacts` as the remedy"). Keep a machine-specific default but scope it to `Unified-Archiver/gate/`, and when its parent cannot be created, exit before any lane with a message naming `--artifacts`. Effort: a few lines. Blast radius: contributors off this machine must always pass `--artifacts`, and CONTRIBUTING.md must say so. Reversibility: high. Record: none.

Open question (narrowed 2026-11-18): with the thread count settled at 2 and one agent's store ruled out as a shared default, should the gate's default artifacts path come from the running agent's own store with a portable fallback, or should the bare command refuse with a pointer to `--artifacts`? The owner answers it. The review finding R0003-0024 (an `--artifacts` directory inside the checkout invalidates the run's own fingerprint) is a separate entry that bears on the same argument.

### Reassessment on 2026-11-26

The local Mac mini thread ceiling is settled. `scripts/release-gate.sh` still carries a
machine-specific default for its output and uses four threads in several lanes. Taking an explicit
path leaves ownership with the caller. An agent-owned default needs a portable fallback and a way
to identify the right store. A tool-created portable default needs an evidence-retention policy.
The owner must choose the fallback contract; the local thread cap is a separate mechanical
requirement.

### Evidence

- ticket cb344fde (description; no comments)
- scripts/release-gate.sh: `artifacts="/Volumes/Temp/claude/gate/release-${today}-${short_sha}-${run_id}"` in the no-argument branch
- scripts/release-gate.sh: `set -uo pipefail   # deliberately NOT -e: each lane's status is captured, not fatal`
- scripts/release-gate.sh: 13 lanes with `--test-threads=4`, e.g. `run_lane test-all-features cargo test --all-features -- --test-threads=4`
- scripts/release-gate.sh: "Two test threads rather than the four the lanes above use: there are only two tests here, and the count for everything else is ticgit cb344fde's question."
- scripts/release-gate.sh `--help`: "Default: /Volumes/Temp/claude/gate/release-<date>-<sha>" (no run id)
- CONTRIBUTING.md: "Run `scripts/release-gate.sh` in the foreground of a terminal you own"; test commands with `--test-threads=4`

## Make the `operation` label in refusal errors the same for one public call on every backend

- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket
- **Sources:** ticgit:c9e726a8-379f-46c7-8cd4-82123825515a, docs/project/open-issues.md#OI-0001-002
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-26

### Description

`ArchiveError::OperationBlocked { operation, .. }` is meant to name the caller's own operation, and the identity refusal from DCR-014 relies on it, but the backends label their own guards differently. The 7z backend's `extract_all_with_options` opens its reader with `ops::EXTRACT`, where the RAR, ZIP and libarchive backends use `ops::EXTRACT_ALL`. `is_solid()` on 7z borrows `ops::LIST_FILES` because no `is_solid` label exists. And libarchive's `extract_all_with_options` labels its identity guard `ops::EXTRACT_ALL` even when it is serving a selective extraction. Today the facade's compression-ratio gate re-checks the file's identity first, under the public call's own label, so the usual refusal names the right call. The backend labels surface when that check passes and the backend's own guard fires. No test pins the label matrix.

### Background

OI-0001-002, an entry in `docs/project/open-issues.md` (OI = open-issues entry), was partly closed on 2026-09-01 by DCR-014 (`docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md`; DCR = design change record). DCR-014 binds every read handle to the identity of the archive file and refuses a reopen of a changed file with `OperationBlocked` carrying "identity changed". The review of that change found the labels inconsistent and filed ticket c9e726a8 as out of scope, because threading labels through backend signatures is a decision, not a mechanical edit. The labels are `&'static str` constants in `crate::error::ops` (`src/error.rs`). In `src/ffi/sevenz_wrapper.rs`, `extract_all_with_options` calls `self.open_reader(crate::error::ops::EXTRACT)`. The RAR backend calls `fresh_handle(crate::error::ops::EXTRACT_ALL)` and the ZIP backend `reject_if_collapsed(crate::error::ops::EXTRACT_ALL)`. A comment on 7z `is_solid` calls `LIST_FILES` "the honest stand-in", because adding a label is a change to `crate::error`. Since the ticket was filed, the headline public-facade case has been masked. `src/extraction.rs` calls `payload_size_for_ratio` with the public call's label (`ops::EXTRACT_ALL` for `extract_all`) before dispatching, and that call revalidates the binding. The 7z unit test in `src/ffi/sevenz_wrapper/tests.rs` now asserts `ops::EXTRACT_ALL` for `extract_all`, with a comment saying the backend's own `extract` would show through if that gate were removed and pointing at ticket c9e726a8. `tests/listing_identity_test.rs`'s shared `assert_identity_refusal` helper still asserts only that the label is non-empty, and its doc comment says labels differ "by backend and by altitude". Callers that match on the variant and the "identity changed" phrase are unaffected; only the `operation` field is unreliable. It is Type 2 because the fix changes many internal signatures, and two sub-questions are policy: whether `is_solid` gets its own label, and what the shared selective-extraction engine should report. Done means `extract_all`, `extract_file`, `extract_files`, `extract_by_ids`, `extract_to_memory`, `extract_to_stream` and `validate_integrity` each report one label on all four backends, `is_solid` has a label or a recorded rule, and the shared test helper pins exact labels with a check that fails when one backend's label is changed.

### Options

- **Thread the caller's label through** (source: ticket c9e726a8). Give backend entry points an `op: &'static str` parameter (or a small context value) so every guard reports the public call, and add `ops::IS_SOLID`. Effort: moderate to large, across four backends, the `ReadBackend` trait in `src/backend.rs` and their call sites. Blast radius: internal signatures, plus some public `operation` strings change, which callers matching on the string can see. Reversible. Record: the ticket asks for the selective-engine question to be "decided and recorded", which fits a DCR-014 amendment.
- **Fix the constants only** (proposed by reopen). Change 7z's `open_reader(ops::EXTRACT)` to `ops::EXTRACT_ALL`, add `ops::IS_SOLID`, and record that the shared libarchive engine reporting `extract_all` for selective calls is acceptable. Effort: small. Blast radius: a few strings. Leaves selective calls on libarchive mislabelled at backend level. Record: a short decision note, as the ticket requires.
- **Document the facade rule** (proposed by reopen). Document on `OperationBlocked` that `operation` names the public call when the facade's check fires and may name a backend operation otherwise, and pin today's labels in tests. Effort: small. Leaves the field unreliable whenever the backend guard fires first. Record: rustdoc only.

Open question: how far the label must be threaded. The owner answers it.

### Reassessment on 2026-11-26

The public error carries an `operation` string, while facade and backend code still use a mix of
generic and specific labels. Threading the requested operation through the routes gives uniform
attribution and changes observable strings. A limited correction can preserve some compatibility
and leaves known exceptions. Documenting and testing existing labels preserves the surface. The
owner must settle which compatibility promise applies.

### Evidence

- src/ffi/sevenz_wrapper.rs `extract_all_with_options`: `let mut reader = self.open_reader(crate::error::ops::EXTRACT)?;`
- src/ffi/sevenz_wrapper.rs `is_solid`: "`LIST_FILES` is the honest stand-in"; `self.open_reader(crate::error::ops::LIST_FILES)?`
- src/ffi/libarchive_wrapper/reader.rs `extract_all_with_options`: `Self::bound_read_handle(..., crate::error::ops::EXTRACT_ALL)`
- src/ffi/wrapper.rs: `self.fresh_handle(crate::error::ops::EXTRACT_ALL)?`; src/ffi/zip_wrapper.rs: `self.reject_if_collapsed(crate::error::ops::EXTRACT_ALL)?`
- src/extraction.rs: `archive.payload_size_for_ratio(ops::EXTRACT_ALL)?` before dispatch
- src/ffi/sevenz_wrapper/tests.rs: "The 7z backend's own guard still says `extract` and would be what a caller saw if the gate were removed — that divergence is real and is tracked separately", pointing at ticket c9e726a8
- tests/listing_identity_test.rs `assert_identity_refusal`: `!operation.is_empty()`
- docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md

## Owner ruling needed: is scenario SCN-CRE-03 (refused encrypted creation) a core-verification scenario?

- **Type:** 2
- **Sources:** ticgit:496a5f01-9529-44c2-b32d-e4feb9f11b9c
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-26

### Description

Three documents rate the same scenario differently. `docs/architecture/verification-matrix.md` marks SCN-CRE-03 `Core Skeleton? = Yes`. `docs/architecture/scenario-matrix.md` and `docs/project/design-baseline.md` mark it `Core Verification? = No`. Yet the verification matrix's own column note says the two columns are meant to be the same flag. A second flag also differs: the scenario matrix says `Critical Negative Path? = Yes` and the design baseline says `No`. Nothing in the repository defines these columns well enough to say which value is right.

### Background

SCN-CRE-03 is the scenario id for "Create password-protected archive (rejected)": since MADR-0027 (a Markdown Architectural Decision Record, "This Library Does Not Produce Encrypted Archives") every format answers that request with `ArchiveError::OperationBlocked`, while encrypted reading stays supported through `open_encrypted()`. Scenario rows appear in four documents with different flag columns: the scenario matrix and the design baseline carry `Core Verification?` and `Critical Negative Path?`, the verification matrix carries `Smoke?` and `Core Skeleton?`, and `docs/project/intake.md` carries `Critical?`. The verification matrix's column note says `Core Skeleton?` "is *intended* as the same flag" as `Core Verification?`, that the three documents agree on 26 of 27 shared scenarios, and that they disagree on SCN-CRE-03 — and it says the flag values "are deliberately left as they stand: which of them is authoritative is still an owner ruling that has not been made". Its stated likely cause is that the flags were reworked at different times when MADR-0027 turned the scenario into a rejection path. The row descriptions themselves were already corrected: commit `9d22a69` had propagated the rejection into prose but skipped the rows, and ticket 2fd231a6 fixed the descriptions on 2026-10-09 (commit `9a27f0a`), leaving only the flags, which is this ticket. Only one of the columns is defined anywhere: `intake.md`'s `Critical?`, by a legend adopted 2026-10-09 that equates it to "`Core Verification?` **or** `Critical Negative Path?`" and calls itself "an adopted definition, not a recovery of the original intent". Under that legend intake's `Yes` for SCN-CRE-03 agrees with the scenario matrix, through its Critical Negative Path, but not with the design baseline, where both flags are `No`. Nothing consumes any of these flags — `grep -rn 'Core Verification\|Core Skeleton\|Critical Negative Path' src/ tests/ scripts/` returns nothing — so no behaviour turns on the answer, which is why the ticket is low priority. While it is open, the four tables cannot be checked against each other mechanically for this row, and any row-consistency gate such as the one ticket a389c65d proposes would need a waiver for it. It is Type 2 because the columns have no recorded meaning: picking a value means deciding what "core" means, which the 2026-10-09 blocked-ticket review judged cleaner as an owner pick than an agent pick. Done means one ruling is recorded, the documents agree on SCN-CRE-03, and the columns are either defined in their own files or declared one flag under one name.

### Options

- **SCN-CRE-03 is core: `Yes` (source: ticket, option (a)).** The argument is that a refusal every format must honour is part of the skeleton. Change `Core Verification?` to `Yes` in the scenario matrix and the design baseline. Effort: two cells, plus rewriting the verification matrix's note. Blast radius: intake's `Yes` stays consistent under its legend. The `Critical Negative Path?` split (scenario matrix Yes, design baseline No) still needs its own answer. Reversible: yes. Record: none beyond the ruling written into the note, or a short decision record if the owner wants one.
- **SCN-CRE-03 is not core: `No` (source: ticket, option (b)).** The argument is that the scenario is now a negative path with no creation behaviour to verify. Change the verification matrix's `Core Skeleton?` to `No`. Effort: one cell plus the note. Blast radius: the `Critical Negative Path?` split is still open. If the design baseline moves to `Yes`, intake stays `Yes`; if the scenario matrix moves to `No`, intake's `Critical?` has to flip to `No`. Reversible: yes. Record: as above.
- **Define the columns first, then let an agent derive the value (source: ticket, "delegate it with a legend as was done for `Critical?`").** The owner writes legends for `Core Skeleton?`, `Core Verification?` and `Critical Negative Path?`, and the value for SCN-CRE-03 follows. Effort: three short legends. Blast radius: the 26 rows that agree today could stop agreeing if a legend disagrees with them, so every row is re-checked. Reversible: yes. Record: none.
- **Merge the duplicated flags (proposed by reopen).** Nothing consumes them, so keep one core-verification flag in one document (for example the scenario matrix) and have the other tables refer to it. Effort: largest, touching four tables. Blast radius: removes this class of drift for every row, and gives ticket a389c65d's proposed row gate less to check. Reversible: with effort. Record: a note in each affected document; a decision record if the owner wants the convention fixed.

**Open question:** is SCN-CRE-03 a core-verification scenario, and should the three flag columns be defined or merged? The project owner answers it.

### Reassessment on 2026-11-26

The scenario and verification matrices still disagree on whether encrypted-creation refusal is
core. Marking it core commits to that test in the relevant profile. Leaving it outside core keeps
the current baseline boundary while preserving ordinary tests. Separating the flag meanings would
permit different values but changes the documentation schema. The owner must choose the coverage
guarantee.

### Evidence

- docs/architecture/verification-matrix.md — `| SCN-CRE-03 | Create password-protected archive (rejected) | No | Yes | Integration |` (columns Smoke?, Core Skeleton?)
- docs/architecture/verification-matrix.md — column note: "They do not agree on `SCN-CRE-03`" ... "which of them is authoritative is still an owner ruling that has not been made"
- docs/architecture/scenario-matrix.md — SCN-CRE-03 row ends `| No | Yes |` (Core Verification?, Critical Negative Path?)
- docs/project/design-baseline.md — `| SCN-CRE-03 | Create password-protected archive (rejected per MADR-0027 ...) | No | No |`
- docs/project/intake.md — legend "`Critical?` ... corresponds to `Core Verification?` **or** `Critical Negative Path?`"; SCN-CRE-03 `Critical?` = Yes
- `grep -rn 'Core Verification\|Core Skeleton\|Critical Negative Path' src/ tests/ scripts/` → no match
- commit 9d22a69 (skipped the rows), commit 9a27f0a (2026-10-09, descriptions corrected under ticket 2fd231a6)
- ticket 2fd231a6 (resolved, description half), ticket a389c65d (open, proposed row-consistency gate)

## Release gate artifacts folder inside the checkout makes the gate fail its own tree check

- **Type:** 2
- **Verified:** no — un-gated finding R0003-0024 in reviews/0003.md (Review 0003, a static review completed 2026-10-25; indy-review-gate has not processed it)
- **Sources:** ticgit:c4a7add4-fdd1-4f95-b1a7-d3f6222c534b, reviews/0003.md#R0003-0024
- **First seen:** 2026-11-18
- **Last seen:** 2026-11-26

### Description

`scripts/release-gate.sh --artifacts DIR` accepts any directory, including one inside the repository checkout that git does not ignore. The script creates that directory, takes the starting fingerprint (the digest of the tree), then writes `SUMMARY.md` and every lane log into it. The ending fingerprint lists untracked files with `git ls-files --others --exclude-standard`, so it now includes those output files, and its digest differs from the starting one. The gate then reports "INPUTS CHANGED DURING THE RUN" and exits non-zero even though nothing the lanes compile changed. A successful run is thereby turned into a failed one by its own output.

### Background

Review 0003 (a static review completed 2026-10-25, not yet processed by `indy-review-gate`) raised it as a medium finding and cites no earlier finding. It follows from R0002-0045 in Review 0002 (`reviews/reviewed/0002.md`), which added the end-of-run fingerprint comparison, and R0002-0044, which made untracked file contents part of the fingerprint (commit `abbef35`). Neither considered where the output goes.

The default artifacts path is `/Volumes/Temp/claude/gate/release-<date>-<sha>-<run id>`, outside the checkout, so the default never hits this. Only an explicit `--artifacts` pointing inside the checkout does, and that includes a relative path: the script runs `cd "${repo_root}"` before it handles the argument, so a relative value such as `--artifacts out` is created under the repository root, not under the caller's working directory. The directory is empty when the first digest is taken (git does not list empty directories), so the first digest does not contain it, and the second one contains every file written during the run. `.gitignore` already hides `reviews/` and some other directories, which is why in-checkout paths under an ignored directory work. For other paths the first run fails its own attribution check.

Ticket cb344fde (open, owned in the backlog) records that the gate's artifacts path, its default, and its lane thread counts are owner territory, and the script itself defers to it in a comment. What goes in or is refused by `--artifacts` is such a path decision, which is why this is type 2: both fixes in the finding are workable, and which one the gate should have is the owner's to say. Neither contradicts an existing decision record. "Done" means a gate run with an in-checkout `--artifacts` either refuses before any lane starts with a message that says why, or finishes with the attribution check passing when only its own output changed.

### Options

1. Refuse an in-checkout artifacts directory before launching (source: reviews/0003.md#R0003-0024). After the directory exists, resolve its real path and the checkout's real path, and exit with code 2 and a message if the artifacts path is inside the checkout. The check must follow symlinks and `..`; comparing strings is not enough. Cost: a few lines and a message; a caller who wants the evidence beside the code has to choose a path outside, which also changes the behaviour of relative paths (they would now fail unless they point outside). Blast radius is limited to the argument handling. Reversible. No record is needed unless the owner wants the refusal named in AD-0070's surrounding text.
2. Accept it and exclude this run's own output directory from every fingerprint input (source: reviews/0003.md#R0003-0024). That means a pathspec exclusion (for example `:(exclude)` entries) applied to `git status --porcelain`, `git diff HEAD` and the `git ls-files --others` call in `fingerprint_inputs`, using the path relative to the checkout. Cost: the exclusion has to work for each of the three commands and for a path given in a different spelling than git reports. A mistake would drop other files from the fingerprint, which is a quieter failure than option 1's refusal. It also keeps a place where run output sits beside the sources, so a later `git add -A` can pick it up. The recorded "dirty" flag has to ignore the same path too. Reversible.
3. Accept an in-checkout path only when git already ignores it (proposed by reopen). After creation, `git check-ignore -q -- "${artifacts}"` decides: an ignored directory is not listed by `--exclude-standard` and does not alter the digest, and an unignored one is refused as in option 1. It uses what the fingerprint already respects and adds no exclusion logic. Cost: a git call and the same real-path care; it depends on the contributor's ignore rules, so the same command can be accepted in one clone and refused in another. Reversible.

The question for the owner: should the gate refuse any artifacts directory that its own fingerprint would see (option 1), exclude its own output from the fingerprint (option 2), or accept exactly the directories the checkout already ignores (option 3)? The owner answers it, together with the open ticket cb344fde on the gate's path settings.

### Reassessment on 2026-11-26

`fingerprint_inputs` in `scripts/release-gate.sh` includes visible untracked inputs, and
`--artifacts` can write inside the checkout. Early refusal preserves that fingerprint boundary but
changes the failure point. An explicit exception admits the output path but narrows the inputs the
run covers. Permitting only already ignored paths preserves the boundary and limits where callers
may put logs. The owner must choose the accepted path contract.

### Evidence

- `scripts/release-gate.sh`: `cd "${repo_root}" || ...` runs before the `--artifacts` handling; the `artifacts` block creates the directory with `mkdir`; the fingerprint is computed afterwards, and `SUMMARY.md` is written afterwards.
- `fingerprint_inputs` uses `git ls-files --others --exclude-standard -z`, `git status --porcelain` and `git diff HEAD`, none with an exclusion.
- The end-of-run branch `if [[ "${tree_digest_after}" != "${tree_digest}" ]]` writes the "INPUTS CHANGED DURING THE RUN" section and sets `gate_exit=1`.
- `.gitignore` lists `reviews/` among the ignored paths.
- `docs/backlog.md`, entry on ticket cb344fde (default artifacts path and thread count), and the comment in the `manual-snippets` lane naming it.
- `reviews/reviewed/0002.md`, R0002-0044 and R0002-0045; commit `abbef35`.

# Type 3 — Blocked

## Decide whether extracted ZIP files should honor a zero permission mask

- **Type:** 3
- **Blocked by:** The owner deferred the permission decision until December 2026.
- **Sources:** ticgit:9290eadb-f35d-4183-aba7-88b6f16d21d7
- **First seen:** 2026-11-25
- **Last seen:** 2026-11-26

### Description

An extracted regular ZIP file can receive a mode that grants no access when the source record carries zero permission bits. Directory extraction already treats the same zero mask as absent. The owner deferred the choice about regular files until December 2026.

### Background

ZIP directory records and regular-file records can both carry Unix permissions. The extraction option `preserve_permissions` controls whether the extractor copies that metadata. For a ZIP record with zero permission bits, the library must distinguish a requested mode from missing metadata. The current regular-file route can apply a zero mask. That result can leave an owner unable to read the extracted file until the permissions are changed. The ZIP directory fix for Review 0003 finding R0003-0009 omits zero mode when applying directory metadata. The 7z backend also treats a zero permission mask as absent. The original directory ticket is resolved, and this ticket records the separate file policy. Changing the file policy would affect existing callers who preserve permissions. Keeping it would preserve the observed regular-file behavior and the difference between entry kinds. The owner's dated hold prevents work until December 2026. The permission policy remains open for that review.

### Options

- Treat zero as absent for regular files (source: ticket 9290eadb). Match ZIP directories and the 7z backend. Update the permissions contract and release notes, and add a test for a record with a zero mask. The change affects file modes on extraction and is reversible by changing the rule again.
- Honor stored zero for regular files (source: ticket 9290eadb). Keep current output modes. State the distinction in the options documentation and pin it with a regression test. No output mode changes.

### Reassessment on 2026-11-26

Applying zero as an explicit permission mask preserves existing regular-file modes. Treating zero
as absent aligns regular files with ZIP directory extraction and changes outputs for those
records. Both choices remain available during the December review. The dated owner hold is the
immediate prerequisite.

### Evidence

- Ticket `9290eadb-f35d-4183-aba7-88b6f16d21d7` records the choice and the owner comment that defers it to December 2026.
- `src/ffi/zip_wrapper.rs`, directory metadata capture, filters modes with `mode & 0o7777 != 0`. The resolved directory finding is `reviews/0003.md#R0003-0009`.

## Choose and build the way build.rs finds libarchive on Windows (OI-0065-001)

- **Type:** 3
- **Blocked by:** The owner must recall Windows work and provide native Windows verification. A discovery method still needs a choice, and AD-0070 already governs hosted CI.
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** ticgit:1340e934-91c5-49f4-8334-48de16220409, docs/project/open-issues.md#OI-0065-001
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-26

### Description

On Windows, `build.rs` emits no link directives for libarchive. Its Windows arm only prints a warning, and only when it cannot see that the operator already supplied a link path by hand. A default-feature Windows build therefore cannot link the libarchive-backed formats (TAR family, ISO, raw compressed files) or the `modify` operation unless the user configures the link by hand or leaves the `libarchive` feature out. Which discovery mechanism to adopt has never been decided, no Windows build has ever been recorded, and the owner deferred Windows work on 2026-09-05.

### Background

OI-0065-001 is the entry in `docs/project/open-issues.md` raised by Review 0065 (findings R0065-0004, R0065-0013 and R0065-0020), and ticket 1340e934 tracks it. With `libarchive` enabled, `build.rs` on macOS links Homebrew's keg-only libarchive or falls back to pkg-config, and on other Unix systems uses pkg-config. On Windows it deliberately emits no `rustc-link-search` or `rustc-link-lib` and prints "Windows libarchive linking will be configured in future implementation" unless `windows_libarchive_link_config_present()` finds a `-L` flag in the rustflags or an `archive.lib`, `libarchive.lib` or `archive_static.lib` in `LIBARCHIVE_LIB_DIR` or `LIB`. The crate's bindings are hand-written: `src/ffi/libarchive.rs` declares `#[link(name = "archive")]` and no C code is compiled against libarchive's headers, so the linker needs only a search path, and README documents two manual routes (vcpkg plus `RUSTFLAGS="-L native=<path>"`, or a vendored precompiled `.lib`). The UnRAR half of the original problem is resolved: since 2026-07-22 the vendored UnRAR sources compile on Windows through the `cc` crate, so Required Action 2 is done and README no longer asks for `make`. Required Action 1 offers two mechanisms, autodetecting a vcpkg root from `VCPKG_ROOT` or `VCPKG_INSTALLATION_ROOT`, or accepting `LIBARCHIVE_LIB_DIR` and `LIBARCHIVE_INCLUDE_DIR` and failing fast with a precise diagnostic; the ticket adds vendoring libarchive and gating Windows support explicitly. Since the AD 0058 feature split (AD = architecture decision record), a Windows user can avoid the problem by selecting features without `libarchive`, at the cost of TAR, ISO, `modify` (which AD-0071 binds to libarchive for every format) and therefore the default-on `v2-api` typed handles. The ticket's second ask, standing up CI, is retired: AD-0070 (2026-09-03) rules that the project adopts no hosted CI and that a platform counts as verified only through a recorded run under `docs/verification/` on a host that can observe it, and Required Action 4 was restated to "run the release gate on a Windows host and record it". AD-0070 also splits this item three ways: the discovery choice is host-independent, the `cfg(windows)` arms can be type-checked on the dev host (release-gate lane L6, owner-invoked only), and only linking and running need Windows. AD 0046 rejected downgrading the Windows support message; README now says Windows is unverified and not auto-configured for libarchive, while `docs/architecture/mvp-scope.md` still says "Build expected to work". A separate defect sits in front of any libarchive-enabled Windows build: `src/ffi/libarchive_wrapper/writer.rs` calls two `libc` functions by names the crate does not export (ticket 0fa86dc7), so no mechanism chosen here can be verified until that is fixed. The Windows arm in `build.rs` is itself selected by the host `#[cfg(target_os = "windows")]`, the same shape OI-0080-001 (cross-compilation) records for the Unix arms. The owner put the Windows lane on hold on 2026-09-01 and deferred Windows platform work on 2026-09-05, which defers this choice with it; AD-0046's position that Windows is a first-class target is unchanged. The Windows hold and native verification come first. The choice of discovery mechanism remains with the owner. Done means the three Verification boxes: Windows builds succeed with default features and with the `read-minimal` profile, and RAR extraction works on Windows, recorded under `docs/verification/` from a Windows host.

### Options

- **vcpkg autodetect** (source: OI-0065-001 Required Action 1, first bullet). Read `VCPKG_ROOT` / `VCPKG_INSTALLATION_ROOT`, find the installed triplet's library directory, emit the link lines. Effort: moderate; either hand-rolled or through the `vcpkg` build-dependency crate (proposed by reopen), which would be a new dependency. Blast radius: the Windows arm of `build.rs` only, but whether vcpkg's libarchive is static or dynamic decides what else has to link, and that is observable only on Windows. Reversible. Record: an OI-0065-001 update plus README and manual edits; no new decision record unless the support message changes.
- **Explicit environment variables, fail fast** (source: OI-0065-001 Required Action 1, second bullet; the entry's 2026-09-03 update calls it "the smallest step from what ships"). Turn the `LIBARCHIVE_LIB_DIR` that `build.rs` already reads into a `rustc-link-search` line and refuse with a precise message when no route is configured. `LIBARCHIVE_INCLUDE_DIR` would go unused, because nothing compiles against libarchive's headers. Effort: small, no new dependency. Blast radius: Windows builds that succeed today through `RUSTFLAGS="-L ..."` must keep working, so the fail-fast has to accept that route too. Reversible; same record needs as above.
- **Vendor libarchive** (source: ticket 1340e934 comment of 2026-08-12; README's second manual route). Build libarchive from source the way UnRAR is built, or ship a precompiled `.lib`. Effort: large, since libarchive is a sizeable C library with optional codec dependencies and its own build system. Gives a self-contained Windows build but adds a vendored tree or binary to maintain; needs a decision record, comparable to the UnRAR build records (AD 0039, MADR-0020).
- **Gate libarchive off on Windows explicitly** (source: ticket 1340e934 comment, "gate Windows support explicitly"). Make a libarchive-enabled Windows build stop with a clear error, or document that Windows builds must leave the feature out. Effort: small. Blast radius: TAR, ISO, `modify` and the `v2-api` handles become unavailable on Windows by policy, which runs against AD-0046's first-class position and needs an AD-0046 amendment. Reversible.

### Reassessment on 2026-11-26

AD-0070 already settles hosted CI. For Windows discovery, vcpkg introduces a managed dependency,
vendoring adds build maintenance, and an explicit feature or supplied path changes installation
requirements. Windows work remains on hold and the accepted route must be verified natively. The
choice of discovery mechanism follows that prerequisite.

### Evidence

- build.rs `#[cfg(target_os = "windows")]` arm: prints "cargo:warning=Windows libarchive linking will be configured in future implementation" when `windows_libarchive_link_config_present()` is false; `WINDOWS_LINK_CONFIG_VARS` = `CARGO_ENCODED_RUSTFLAGS`, `RUSTFLAGS`, `LIBARCHIVE_LIB_DIR`, `LIB`
- src/ffi/libarchive.rs: "Manual bindings to libarchive"; `#[link(name = "archive")]`
- docs/project/open-issues.md#OI-0065-001 Status: "OPEN (narrowed 2026-08-04 — the UnRAR half of Required Action 2 landed with Innovation I4; see the update note)"; three Verification boxes unticked
- docs/project/open-issues.md#OI-0065-001, Update (2026-09-03): explicit env vars are "the smallest step from what ships"
- docs/records/AD-0070-ci-means-recorded-per-platform-verification.md: "Windows libarchive discovery (OI-0065-001). ... Genuinely blocked — and this is the only one of the four that is."
- scripts/release-gate.sh lane L6 (`--with-windows-check`, owner-invoked only): `cargo check --target x86_64-pc-windows-msvc --no-default-features --features read,zip-read,create,zip-write,external-rar-create`
- README.md, Build Requirements, Windows: "Not yet auto-configured. The blocker is libarchive discovery"
- docs/architecture/mvp-scope.md, platform table: Windows "Unverified — no verification record | Build expected to work."
- docs/verification/: four macOS records, no Windows record
- Cargo.toml: `modify = ["read", "create", "libarchive"]`; `v2-api = ["read", "integrity", "create", "modify"]`
- ticket 1340e934 (state blocked), comment 2026-08-12: "Needs decision: Adopt vcpkg, vendor libarchive, or gate Windows support explicitly? And stand up any CI at all"
- ticket 0fa86dc7: `libc::_open_osfhandle` / `libc::_close` in src/ffi/libarchive_wrapper/writer.rs do not exist under those names

## Make `src/external/rar.rs`'s test module compile: give `RarCreator` a `Debug` impl or change three tests

- **Type:** 3
- **Blocked by:** The owner must recall non-macOS work and provide a Windows test build. The assertion-only fix needs no new public Debug contract.
- **Verified:** yes — 2026-09-09, by lifting the cfg gate locally and reading the three `E0277`s
- **Sources:** ticgit:883f0f6a-c343-4874-ad46-1edf3cfee724
- **First seen:** 2026-09-09
- **Last seen:** 2026-11-26

### Description

The `#[cfg(test)]` module in `src/external/rar.rs` has never compiled. Three tests call `Result::expect_err` on a `Result<RarCreator, _>`, which needs `RarCreator: Debug`, and `RarCreator` has no `Debug` implementation, derived or manual. So the three construction-time refusal tests (a batch-file shim, a missing binary, an occupied output) have never run on any platform. Three fixes are on the table and none has been chosen.

### Background

Ticket 883f0f6a was filed on 2026-09-09, after its filer lifted the module's `cfg` gate locally to verify the R0002-0011 and R0002-0012 redaction fixes and the build stopped on three `E0277` errors in this file. `src/external/rar.rs` is the optional WinRAR command-line creator; it compiles only under `cfg(all(target_os = "windows", feature = "external-rar-create"))`, the feature is off by default and outside the `full` aggregate, and nothing on the macOS host builds it. The failing tests are `a_batch_shim_is_refused_at_construction`, `a_missing_binary_is_refused_at_construction` and `an_occupied_output_is_refused_at_construction`, each calling `RarCreator::with_rar_exe_path(...).expect_err(...)`. Nothing about the error is Windows-specific, so `cargo test --features external-rar-create` on Windows cannot build the library's test binary either. `RarCreator` holds `output_path`, `compression_level`, `password: Option<Password>`, `entries`, `rar_exe_path` and `runner: Box<dyn CommandRunner>`, and the public `CommandRunner` trait is declared `pub trait CommandRunner: Send + Sync` with no `Debug` supertrait, which is why a plain derive fails. The ticket's open sub-question is answered by the tree: `Password`'s own `Debug` in `src/password.rs` prints `Password(***)`, so a `Debug` that printed the field through it would not show the value. `AddArgv`, the request struct one module over in `src/external/rar/argv.rs`, already has a hand-written redacting `Debug` that reports only whether a password is present (R0002-0011), which gives a house style to copy. The ticket also asks whoever fixes it to check whether anything else under `src/external/rar/` fails to compile once the gate is lifted, since these three errors were only what surfaced before the build stopped. Ticket e0c7486e notes that any new test in this module waits on this fix, and OI-0076-006's planned layout test would too. The work is also held by the owner's standing instruction to defer non-macOS work, since the fix can be type-checked here only by lifting the gate locally and run only on Windows. The assertions can be fixed without changing public interfaces. The Windows work hold and native test build are the remaining prerequisites. Done means one fix applied, the module's test binary building with `external-rar-create` on Windows, and the three tests passing there.

### Options

- **Derive `Debug`, making it a supertrait of `CommandRunner`** (source: ticket 883f0f6a, option (a)). Effort: small. Blast radius: a breaking change to a public trait, since every outside implementer of the process seam must then implement `Debug`; the derived output would show the password field as `Password(***)` and would print the runner. Reversible before a release; the crate is unpublished, so no external user is broken today. No record required beyond a changelog note.
- **Hand-written redacting `Debug` that leaves out the runner** (source: ticket 883f0f6a, option (b), which the ticket calls "probably right"). Effort: small, one impl, no public trait change. It needs one deliberate call: show the password as presence only, as `AddArgv` does, or through `Password(***)`. Reversible; no record.
- **Rewrite the three tests** (source: ticket 883f0f6a, option (c)). Use `assert!(matches!(...))` on the `Result`, or `.err().expect(...)`. Smallest blast radius, test code only; `RarCreator` stays impossible to log or print. Reversible; no record.

**Re-evaluation (2026-10-19):** retain Type 2 because the owner's non-macOS work hold remains. Current rar.rs still has three constructor expect_err calls and no RarCreator Debug; CommandRunner has no Debug bound, while Password::Debug returns only Password(***). Compared routes: derive plus a CommandRunner supertrait changes public implementor requirements; a custom redacted Debug adds logging surface and maintenance/tests; replacing the three assertions with explicit Result matches or err().expect preserves the checks without any API addition. One option after the owner lifts the hold is the test-only change, followed by the Windows-gated target's compile/test check. A custom Debug may be a separate logging feature; it is unnecessary for testing refused constructors. No gate was lifted and no Windows validation is claimed.

### Reassessment on 2026-11-26

The three `expect_err` calls in the Windows-only test module require a `Debug` implementation for
the success type. Matching on `Result` preserves the assertions and avoids a public interface
change. A redacted `Debug` implementation would add observable formatting, and adding a runner
trait bound would change requirements for implementors. The owner hold and native verification
determine when the assertion-only repair can be completed.

### Evidence

- src/external/rar.rs: `pub struct RarCreator { ... password: Option<Password>, ... runner: Box<dyn CommandRunner>, }`, with no `Debug` impl anywhere
- src/external/rar.rs tests: `.expect_err("a batch shim must be refused")`, `.expect_err("a missing binary must be refused")`, `.expect_err("an occupied output must be refused")`
- src/external/rar/runner.rs: `pub trait CommandRunner: Send + Sync {`
- src/password.rs: `impl std::fmt::Debug for Password` writes `Password(***)`
- src/external/rar/argv.rs: `impl std::fmt::Debug for AddArgv<'_>`, a redacting impl that reports only presence (R0002-0011)
- src/lib.rs: `#[cfg(all(target_os = "windows", feature = "external-rar-create"))] pub mod external;`
- ticket 883f0f6a (state new): fixes (a), (b) and (c) as listed

## Decide whether modifying a ZIP archive should eventually read it with the same Rust library as every other ZIP operation

- **Type:** 3
- **Blocked by:** AD-0071 holds migration until a ZIP reader can feed retained entries to the rewrite without buffering a whole entry. The checksum sink is separate.
- **Verified:** yes — reopen verified 2026-08-16: `src/modification.rs`'s backend selection rejects only `Rar`/`Rar5` and sends every other format, ZIP included, to `LibarchiveArchive::open`
- **Sources:** ticgit:fdd5f381-8103-476c-ba2a-f8b1f53c6618, docs/architecture/mvp-scope.md (Deferred Integrations)
- **First seen:** 2026-08-16
- **Last seen:** 2026-11-26

### Description

When a ZIP archive is modified, the crate reads the original through the C library libarchive but writes the result with the Rust `zip` crate, which handles every other ZIP operation. The owner ruled on 2026-09-02 that libarchive stays, and AD-0071 recorded that as permanent; three days later an amendment to AD-0071 found its reasons false and made the arrangement conditional on a streaming precondition (DEF-004). DEF-004 was then closed by a different mechanism than the one the amendment had in mind, so it is unclear whether the precondition is now met. The ticket still sits blocked on its original 'migrate or keep' question, and three documents still call the arrangement permanent.

### Background

`Archive::modify` (in `src/modification.rs`) opens the source archive with `LibarchiveArchive::open` for every modifiable format, ZIP included, while a ZIP produced by `commit_changes` is written by the `zip` crate's writer (`WriteArchiveBackend::ZipWriter`). DCR-009 (design change record 009) had earlier made the `zip` crate the only ZIP reader, but it covered the read path only and said nothing about modification. Ticket fdd5f381 was filed on 2026-08-16 because `docs/architecture/mvp-scope.md`, the document listing what the minimum viable product defers, still described a 'ZIP-native modify pipeline' as planned work nobody had committed to; it asked the owner to choose between migrating and accepting libarchive permanently. The owner chose libarchive on 2026-09-02; the mvp-scope row was rewritten to "Accepted as permanent" and AD-0071 (architecture decision record 0071) recorded the decision, which met the ticket's first acceptance criterion. On 2026-09-05 an amendment to AD-0071, checked against AD-0072 (the record making one uniform interface across formats the library's purpose), ruled the record's two stated reasons false. It named the costs of the split instead: each ZIP commit walks the central directory a second time through the `zip` crate to recover the archive comment and per-entry compression method libarchive cannot report, a cross-check exists only to reconcile the two readers, and `src/modification.rs` is the one orchestration module importing a backend crate directly. It gave the real reason as a precondition: the `zip` crate's pull-style reader (`extract_to_stream`) loads a whole entry into memory, so moving the modify read path to it today would lose the rewrite's bounded memory use; the migration is "not planned work while DEF-004's ZIP streaming reader is open" and "becomes reconsiderable when that lands", and "It is the answer" was withdrawn. DEF-004 is the stub-manifest deferral for true streaming on the non-libarchive backends; it was closed the same evening (commit 1f1cdd7) on a rewritten criterion, a push route that hands each entry's bytes to a caller-supplied sink in 64 KiB chunks, while the pull reader the amendment named still buffers and the modify replay of retained entries still uses the pull reader; DEF-004's own ticket a4071277 is still blocked. A related cost of the current arrangement is that the `modify` Cargo feature must pull in `libarchive` (AD-0058 decision 1), so no build without the C library can modify even a ZIP. The mvp-scope row, the debt row in `docs/architecture/effort-and-risk.md`, AD-0071's own frontmatter description and a comment in `src/modification.rs` still call the binding permanent; tickets c651c52a and 5b288a15 track that wording. The current amendment holds migration until a bounded ZIP reader can feed the retained-entry rewrite. Once that route is available, the owner can revisit which reader the rewrite uses.

### Options

- **Close the ticket as answered by AD-0071** (proposed by reopen). Its first acceptance criterion (a record naming which pipeline owns ZIP modification) is met by AD-0071, and its second (the mvp-scope row restated) was met when written. The wording now stale against the amendment is left to tickets c651c52a and 5b288a15. Effort: one ticket closure, no record. Leaves the amendment's 'reconsiderable when DEF-004 lands' trigger with no ticket watching it.
- **Rule the precondition met and plan the migration** (proposed by reopen; the migration itself is the ticket's first route). The owner decides the push route that closed DEF-004 is the streaming reader AD-0071 waited for. A dated AD-0071 amendment says so, and this ticket becomes the work: open ZIP sources with the `zip` crate in `Archive::modify`, replay retained entries through a non-buffering route, and remove the second central-directory walk and the reader cross-check. Large effort in `src/modification.rs` and its tests; it could also let ZIP modification build without libarchive, which would mean revisiting the `modify` feature's dependency (AD-0058 decision 1). Reversible until released.
- **Rule the precondition not met and wait on a named prerequisite** (proposed by reopen). The owner decides the push route does not discharge AD-0071's condition because the replay needs a non-buffering pull reader, or a replay rebuilt on the push route. An AD-0071 amendment names that prerequisite, since DEF-004 as a manifest row is closed and can no longer carry it; this ticket stays open as a blocked item waiting on it. Small effort now (one amendment); no code.

In every route the stale 'permanent' wording is corrected through tickets c651c52a and 5b288a15. Open question for the owner, who made the 2026-09-02 ruling: does DEF-004's closure through the push-to-sink route satisfy the precondition in AD-0071's 2026-09-05 amendment?

### Reassessment on 2026-11-26

Migration now would need a bounded retained-payload route, while adopting a permanent libarchive
rule would supersede the current amendment. A separate ZIP visitor compatible with
`visit_payloads_by_listing_id` could provide evidence of bounded rewrite reads.
`src/modification/replay.rs` already consumes such a visitor but ZIP has no implementation of that
visitor. The internal checksum sink does not supply the rewrite with its reader. Reconsider
migration when that prerequisite is met.

### Evidence

- src/modification.rs: `let archive = LibarchiveArchive::open(&path_buf)?;` under `#[cfg(feature = "libarchive")]`, preceded by the comment "AD-0071 makes this binding permanent for every modifiable format"
- src/archive.rs: `pub(crate) enum WriteArchiveBackend { ZipWriter(Box<ZipWriter>), ... }`, held as `ArchiveBackend::Write(WriteArchiveBackend::ZipWriter(..))`
- docs/records/AD-0071-libarchive-owns-zip-modification.md, The decision: "**Modify mode reads ZIP through libarchive, permanently.**"
- AD-0071, '## Amendment (2026-09-05, the stated reasons were wrong; the real one is a precondition)': "**they are false**" and "**Permanence becomes conditional.** The migration is not planned work *while DEF-004's ZIP streaming reader is open*. It becomes reconsiderable when that lands. \"It is the answer\", and the blanket ban on the phrase appearing anywhere, are withdrawn."
- commit 19d2494 (2026-09-05, evening) "docs(records): AD 0071's stated reasons were false; name the real one"; commit 1f1cdd7 (same evening, about three and a half hours later) "feat(streaming): push payloads into a sink, on every backend (DEF-004)"
- docs/project/stub-manifest.md, DEF-004: "**Closed (2026-09-05, AD-0035 amendment + `1f1cdd7`)**" and "The buffered `Cursor` described above is still what `extract_to_stream` returns on the three non-libarchive backends"
- src/ffi/zip_wrapper.rs `extract_to_stream`: "Note: Currently loads the entire file into memory before wrapping in a cursor."
- src/modification.rs `retained_stream`: `src.extract_to_stream_by_id(...)` with fallback `src.extract_to_stream(&entry.path)`
- docs/architecture/mvp-scope.md, Deferred Integrations row 'ZIP-native modify pipeline': "**Accepted as permanent, owner ruling 2026-09-02 ...** ... It is the answer."
- docs/architecture/effort-and-risk.md: "modify mode reads ZIP through libarchive permanently and the ZIP-native pipeline is not coming"
- Cargo.toml: `modify = ["read", "create", "libarchive"]`
- ticket fdd5f381 (blocked), only comment 2026-08-16: "Needs decision: does ZIP modification migrate to the `zip` crate ... or does libarchive stay the permanent ZIP rewriter"
- tickets c651c52a and 5b288a15 (both state new, no comments); ticket a4071277 (DEF-004, blocked)

### Re-evaluation (2026-10-19)

Re-evaluated 2026-10-19: remains Type 2. Compared (A) migrate the modify reader immediately to the zip crate, (B) restore permanent libarchive ownership by a new ruling, and (C) keep current libarchive reads/native writes while proving a bounded ZIP reader seam, then decide migration. A combined option (proposed by reopen): C, plus correction of withdrawn permanence in the scope/debt summaries. AD-0071 lines 148-169 already makes permanence conditional and separates DEF-005 caveats from reader ownership; the sink route closing DEF-004 does not itself supply the pull reader consumed by modify replay. A needs an implementation/ownership decision and parity/performance evidence; B would reverse the September 5 amendment. Neither is authorized merely by a documentation drift. Promotion condition: an owner selects the migration criterion and implementation disposition, or a narrowly scoped prose-only correction is split off. Jev: needs_decision auto (0.89); original record and ticket inspected.

## Hold the UnRAR lock for a whole RAR operation so concurrent threads stop reading each other's error codes

- **Type:** 3
- **Blocked by:** The owner deferred the concurrency decision until December 2026.
- **Verified:** yes — 2026-09-13, from the ticket, which carries a measured reproduction
- **Sources:** ticgit:b614375a-10e6-4020-85e7-0f3906d0ceb9
- **First seen:** 2026-09-13
- **Last seen:** 2026-11-26

### Description

`unrar_lock()` in `src/ffi/wrapper.rs` serialises each individual UnRAR FFI call (FFI = foreign function interface, here the calls into the vendored C++ UnRAR library), such as open, read header, process file and close. It releases the lock between calls, even though UnRAR keeps its error state process-wide across the several calls that make up one operation. A second thread's calls can slip in between, and each thread can then read the other's error code. Ticket b614375a measured this as an encrypted RAR reporting `UnRAR error code: 21` (`ERAR_UNKNOWN`) in place of a password error in about one run in three. The test suite is kept deterministic by serialising RAR tests, which does nothing for library callers. The fix is not mechanical, because the lock deliberately refuses re-entry on the same thread.

### Background

AD-0019 (`docs/records/AD-0019-unrar-process-wide-mutex.md`; AD = architecture decision record) introduced `UNRAR_LOCK`, a process-wide `std::sync::Mutex<()>`. It chose to hold the lock around each FFI call, not around each method, because `fresh_handle()` re-enters `RAROpenArchiveEx` from inside other methods and a method-level lock would deadlock itself. Its 2026-07-18 amendment (R0081-0063) added the thread-local `IN_UNRAR` sentinel. A caller's progress callback runs inside `RARProcessFile` while the lock is held, so a callback that starts another UnRAR operation on the same thread now gets a typed `OperationBlocked` error instead of a permanent deadlock. Ticket b614375a (filed 2026-09-05) measured what the call-level scope costs: `archive::tests::test_open_encrypted_rar` failed about one run in three, and none of ten runs failed after the RAR tests were serialised. A 2026-10-16 source trace, section F1 of `docs/architecture/insight/unrar-file-bridge.md` (an advisory analysis, commit `e63a0f8`), names the mechanism. UnRAR's `ErrHandler` exit code is process-global and sticky, only `RAROpenArchiveEx` clears it, and the per-handle `Cmd.DllError` survives across `RARReadHeaderEx`. The same trace notes that AD-0019 names "file-pointer registries", which the vendored UnRAR 7.13 does not have. In the tree, each guarded site takes and drops the lock around one call: in `open_with_mode_and_password`, `open_with_password`, `read_header_with_flags`, `skip_entry`, `extract_all_with_options`, `stream_payload_to_sink_by_listing_id`, `test_integrity`, `unrar_extract_atomic` and `Drop for UnrarArchive`. The mitigation has grown since the ticket counted 13 serialised tests: 158 `#[serial_test::file_serial(rar)]` annotations across 35 files at `4cadcef`, and 174 across 36 after the 2026-10-18 volumes commit. Moving the existing guard up to operation scope does not work as it stands, because every nested acquisition inside a held operation would trip the sentinel and fail. AD-0019's 2026-09-05 amendment reopened its Considered Option 5, a dedicated UnRAR worker thread or worker-process pool, as ordinary work, and said that landing it needs its own record because it interacts with cancellation, progress callbacks and the sentinel. A single worker would serialise whole operations as a side effect. Ticket 6830d822 covers the single-thread effect of the same sticky error state, and ticket 5c74fd19 covers the split-file double count. Neither is fixed by this item alone, and process-wide UnRAR effects that no lock can cover are tracked separately in ticket 9b933d97. While this stays open, a caller driving two RAR archives from two threads can get the wrong error kind. The most visible case is an encrypted archive that does not report a password error, which callers rely on to prompt for one; the extracted data itself is not affected. The dated owner hold applies until December 2026. The subsequent decision covers the lock scope and the re-entry diagnostic. Done means concurrent RAR operations on different archives each return their own error codes, pinned by a regression test that runs two operations at once and checks the encrypted one still reports the password error, with AD-0019 amended or superseded.

### Options

- **Re-entrant lock** (source: ticket b614375a). Replace the `Mutex<()>` with a lock the owning thread may take again, and acquire it once at the start of each operation. `std::sync::ReentrantLock` is still unstable, and the crate's `rust-version` is 1.93, so this means a dependency or a small owner-thread-plus-count wrapper. Effort: small to moderate. Blast radius: every guarded site. The `IN_UNRAR` sentinel no longer detects same-thread re-entry once the lock admits it, so the R0081-0063 diagnostic would have to be rebuilt some other way. Reversible. Record: an AD-0019 amendment.
- **Guard passed through the walks** (source: ticket b614375a). Take `unrar_lock()` once at the top of each public operation and pass the guard, or a token proving it is held, into `fresh_handle`, `read_header_with_flags`, `skip_entry` and the other helpers, which then call UnRAR without locking again. Effort: moderate, with signature changes across the internals of `src/ffi/wrapper.rs`. Blast radius: that file only, and the sentinel and its diagnostic stay as they are. RAR operations then never overlap, which costs no throughput because their FFI calls already never run concurrently. Reversible. Record: an AD-0019 amendment, since its outcome "Lock scope is the individual `unsafe` block" changes.
- **Dedicated worker thread** (source: AD-0019 amendment of 2026-09-05, Considered Option 5). Run every UnRAR call on one thread and send it whole operations. Effort: large, touching cancellation, progress callbacks, the sentinel and the synchronous open contract. A worker-process pool would also lift the throughput limit, at greater cost. Record: its own record, which the amendment requires. Fixes this item as a side effect.
- **Keep per-call scope and document** (proposed by reopen). State in AD-0019 and the RAR documentation that using RAR from several threads at once can misreport error kinds. Effort: small. Leaves the defect in place, and goes against AD-0019's own driver that callers should not need to know RAR is special, and against AD-0072 (the record stating that one uniform interface across formats is the product). Record: an AD-0019 amendment.

Open question: which way the lock should cover a whole operation, and what happens to the same-thread re-entrancy diagnostic. The owner answers it.

### Reassessment on 2026-11-26

An operation-wide lock gives a stronger serialization boundary and requires a defined re-entry
policy. More precise error ownership could preserve the current per-call lock and needs a separate
contract with the SDK. Keeping the current boundary preserves the implementation and leaves the
documented limitation. The owner's comment defers this decision until December 2026.

### Evidence

- src/ffi/wrapper.rs: `static UNRAR_LOCK: Mutex<()> = Mutex::new(());` and doc "The lock is acquired at small scopes (one `unsafe { ffi_call() }` each)"
- src/ffi/wrapper.rs `unrar_lock()`: `if IN_UNRAR.get() { return Err(ArchiveError::operation_blocked(... "re-entrant UnRAR access detected ..."`
- docs/records/AD-0019-unrar-process-wide-mutex.md: "Lock scope is the individual `unsafe` block (not the surrounding method) so that re-entrant paths through `fresh_handle()` do not self-deadlock."
- docs/records/AD-0019-unrar-process-wide-mutex.md, Amendment (2026-09-05): "Considered Option 5 (a dedicated UnRAR worker thread, or a worker-process pool) is reopened"
- docs/architecture/insight/unrar-file-bridge.md section F1: "`UNRAR_LOCK` serialises UnRAR calls but does not isolate their error state"
- ticket b614375a: "got: Format { format: Some(Rar), message: \"UnRAR error code: 21\" }"; 1/3 runs failed before serialising, 0/10 after
- `#[serial_test::file_serial(rar)]`: 158 uses across 35 files under src/ and tests/ at 4cadcef; 174 across 36 at 4c0705c
- Cargo.toml: `rust-version = "1.93"`; `std::sync::ReentrantLock` is `#[unstable(feature = "reentrant_lock", issue = "121440")]`
- ticket 6830d822 (sticky error code, single thread), ticket 5c74fd19 (split-file double count), ticket 9b933d97 (process-wide effects outside the lock)

## Set directory modification times in the Windows archive rewrite tests

- **Type:** 3
- **Blocked by:** The owner must lift the Windows work hold and make a native Windows verification run available.
- **Sources:** ticgit:aa95a7da-0636-4bf1-9c74-ba99f0a24168
- **First seen:** 2026-11-25
- **Last seen:** 2026-11-25

### Description

The rewrite tests set the modification time on a fixture directory through `File::open`. The ticket identifies this setup as incompatible with opening a Windows directory for timestamp changes. A native run is needed to confirm the failure and verify the selected test change.

### Background

The archive rewrite tests create a source directory and give it a known modification time. They then rewrite the archive and inspect the retained directory entry. This catches accidental replacement of the source timestamp by a writer default. The fixture helper calls `File::open` on that directory before calling `set_modified`. The ticket explains that Windows needs a directory handle opened with permission to change attributes. A fixture setup failure would stop the tests before they reach the archive rewrite. The underlying rewrite finding R0003-0010 and this Windows setup issue have separate tickets. The ZIP rewrite change in commit `c556824` changed the assertion to compare against the source listing and still uses the same fixture setup. The holder of the platform-work decision must lift the existing hold. A native Windows run is also required to establish that the fixture setup and assertions work there. This is type 3 because those prerequisites are outside the test's implementation.

### Options

- Use a Windows-capable directory open for the fixture (source: ticket aa95a7da). Keep the known timestamp and its assertions on Windows. The change stays in test setup and needs a native run.
- Condition the fixture stamp and fixed-time assertion on the platforms that can set it (source: ticket aa95a7da). Keep the before-and-after listing check everywhere. This uses less test setup code on Windows and drops the fixed-time evidence there.
- Wait for native Windows verification (source: the ticket's blocking comment). Keep the full check pending until the owner authorizes Windows work and a host is available.

### Evidence

- `tests/modification_rewrite_test.rs`, `source_tree`, calls `File::open(&kept)` before `set_modified(dir_mtime())`.
- Ticket `aa95a7da-0636-4bf1-9c74-ba99f0a24168` records the Windows handle requirements and the hold. Commit `c556824` records the ZIP rewrite timing change.

## Verify RAR fractional-second extraction on Intel macOS

- **Current implementation:** Rust applies the timestamp to the output handle after decoding. The SDK-only path described below was the one checked by the November 18 sweep. Intel macOS runtime verification is still required.
- **Type:** 3
- **Verified:** partly — reopen verified 2026-11-18 the source and preprocessor half (UNIX_TIME_NS is defined for arm64 and undefined for x86_64 with build.rs's defines, and the crate leaves post-1970 mtimes to UnRAR); the Intel runtime result was not reproduced
- **Blocked by:** an Intel macOS runner or an authorized working x86_64 execution environment
- **Sources:** ticgit:b81fcef0-8610-4401-bbc4-7530e3fd5d97
- **First seen:** 2026-10-19
- **Last seen:** 2026-11-25

### Description

Compare stored FILETIME, listed timestamp and extracted mtime on Intel macOS, then repair or document the precision limit against the supported deployment baseline.

### Background

Both architecture preprocessors completed successfully with the repository's actual build defines. `UNIX_TIME_NS` is defined for arm64 and absent for x86_64; the latter SDK branch calls whole-second `utime`. This host cannot run the required runtime check: `arch -x86_64 /usr/bin/true` failed with `Bad CPU type in executable`. Preprocessing is evidence of the selected code path, not execution of that path. The 2026-11-18 /reopen run re-checked the source half on HEAD 9c33cd6 and recorded a "partly confirmed" verdict on the ticket. `src/ffi/native/unrar/os.hpp` defines `UNIX_TIME_NS` only under `_POSIX_C_SOURCE >= 200809L || defined(__APPLE__) && defined(__arm64__)`, and `clang++ -E` with build.rs's defines (`-DRARDLL -D_FILE_OFFSET_BITS=64 -D_LARGEFILE_SOURCE -DRAR_SMP`; Apple clang 21.0.0, SDK 27.0) gives the macro for `-arch arm64` and not for `-arch x86_64`. In `file.cpp`, `File::SetCloseFileTimeByName` then calls `utimensat` with a nanosecond field when the macro is defined and whole-second `utime` otherwise. The crate does not repair this afterwards: `finalize_staged_file` in `src/ffi/wrapper.rs` sets no mtime of its own for a post-1970 entry when `preserve_times` is true, and only calls `restore_historical_mtime` for a pre-1970 FILETIME (the Windows 100-nanosecond timestamp RAR stores). So on an Intel Mac the extracted file would most likely carry whole seconds, but nobody has run it there: this host is an Apple M4 Pro without Rosetta, and no installation was attempted. Done means a recorded Intel run that compares the stored FILETIME, the listed time and the extracted `stat` value, followed by either a targeted repair or a documented platform limit.

### Options

- Use the nanosecond syscall on Intel deployments whose supported minimum guarantees it.
- Keep a compatibility fallback only where older deployments require it, with tests at the boundary.
- Document the whole-second limitation if preserving those deployments prevents a precision repair.

First obtain runtime evidence and the existing supported deployment constraint. Do not silently raise the minimum macOS version or treat the current arm64 run as Intel validation. The standing non-macOS execution hold remains unchanged.

### Evidence

- `src/ffi/native/unrar/os.hpp` selects `UNIX_TIME_NS`; `file.cpp` uses it to choose timestamp syscalls.
- Preprocessor native exits 0: arm64 `2d7d3e5ecd00f6d9`, x86_64 `e91018fd2860fdf1`.
- x86_64 execution probe native exit 1: `d8a35f7e88c4f881`.
- `tests/rar_timestamp_test.rs` contains a 12345.5-second post-epoch FILETIME fixture for the eventual execution probe.

## Bounded-memory streaming for the ZIP, 7z and RAR backends (DEF-004): the ticket is still open after the sink route closed the deferral

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** Ticket a4071277's filer. The ticket is `blocked` on "upstream crate APIs ... cannot hand out an owned entry reader", which AD-0035's 2026-09-05 amendment withdrew as the blocker of DEF-004, and nothing in the tree waits on upstream for the rewritten criterion. Only the owned-pull-reader reading of the ticket is still blocked upstream (`sevenz-rust2` 0.22.2 hands out entry readers only inside a callback).
- **Sources:** ticgit:a4071277-3184-4a9c-9819-fc29205345da, docs/project/stub-manifest.md#DEF-004
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

DEF-004 asked that the ZIP, 7z and RAR backends stop materialising a whole entry before handing it out. On 2026-09-05 AD-0035 was amended to the owner's narrower definition of streaming, a push-shaped "sink" route landed on all four backends, and `docs/project/stub-manifest.md` now marks DEF-004 Closed. Ticket a4071277 is still `blocked` on the upstream-API reason that amendment withdrew, three other registers still list DEF-004 as open, and the public `extract_to_stream` still buffers on those three backends, so whether anything is left to do here is the ticket owner's call.

### Background

DEF-004 is a row in `docs/project/stub-manifest.md`, the register of deferred or stubbed behaviour (DEF-nnn = one recorded deferral), and ticket a4071277 tracks it. The original gap: `Archive::extract_to_stream` on ZIP and 7z decoded the whole entry into a `Vec<u8>` and wrapped it in a `Cursor`, and the UnRAR path staged the entry to a temporary file, so peak memory or disk use was the entry size; only the libarchive formats (TAR family, ISO, raw compressed files) streamed. The first step landed on 2026-08-12 (R0001-0011, DCR-006 Amendment 3, where DCR is a design change record): each backend's materialisation budget is `min(bound, max_file_size, max_total_size)`, so an over-budget entry is refused before it is buffered. DCR-006 Amendment 4 (2026-08-13) added a per-backend "What is actually bounded" table to `StreamBound`'s rustdoc in `src/streaming.rs`, which satisfies the ticket's second acceptance criterion, and the ticket stayed open "for genuine incremental readers". AD-0035, the architecture decision record that deferred 7z source streaming, had found that `sevenz-rust2` offers no owned entry-level `Read`, and that is still true at 0.22.2, the version commit de17620 (2026-09-09) moved the crate to (`Cargo.toml` asks for `0.22`; the lockfile that resolves it is not tracked), where an entry's reader exists only inside a callback. AD-0035's 2026-09-05 amendment recorded the owner's definition (deliver an entry's payload without writing it to disk, processed in memory, mainly for checksums and integrity) and rewrote DEF-004's exit criterion to "every backend can deliver an entry's payload to a caller-supplied sink without a temp file". Commit 1f1cdd7 (2026-09-05) implemented `stream_payload_to_sink_by_listing_id` on the ZIP, 7z, UnRAR and libarchive backends, with UnRAR feeding the sink from its `UCM_PROCESSDATA` callback under `RAR_TEST` so nothing is written to disk; the content-multiset digest uses it through `crc32_for_digest_via_sink` in `src/inspection.rs`, and commit 5010d5d (2026-09-06) wired the per-backend tests in `src/backend/sink_streaming_tests.rs`. The route is internal to the crate: `ReadBackend` and `PayloadChunkSink` are `pub(crate)`, so no public method lets a library user supply a sink. `extract_to_stream` is unchanged; the stub manifest calls its buffering "the pull-shaped API's cost, not a remaining deferral", while `StreamBound`'s rustdoc still says violations move to read time "when DEF-004 lands genuine incremental readers for the staging backends". Ticket 13265280 (resolved) corrected the stub-manifest row, but deliberately left `docs/project/status.md` and `docs/project/implementation-impact-report.md`, which still list DEF-004 as deferred and "Open", and Slice 2 of `docs/project/implementation-slice-checklists.md` still reads "Deferred: True streaming (DEF-004)". The ticket's first acceptance criterion asks for genuine incremental reads on at least one non-libarchive backend, or a recorded decision that the pre-materialisation cap is the permanent answer: the sink route delivers incremental chunks but is not a read through the public API, and the "permanent answer" exists only as manifest prose, not as a record under `docs/records/` (AD-0035's amendment itself says it should become `superseded` once the sink decision has its own record). It is type 3 as given because the ticket is still blocked on its 2026-08-12 reason; in substance the in-tree work for the rewritten criterion is done, and what remains is the ticket owner's closure decision plus register reconciliation. Done means the ticket is closed or re-scoped to a named remainder, and every register agrees with the stub manifest's Closed row.

### Options

- **Close the ticket against the rewritten criterion** (source: the stub-manifest DEF-004 row; ticket 13265280's note that ticket a4071277 "needs its filer's call"). Effort: a ticket comment and closure, plus reconciling `status.md`, `implementation-impact-report.md`, the Slice 2 line and the `StreamBound` rustdoc sentence. Optionally a record naming the sink decision, so AD-0035 can be marked `superseded` as its amendment asks. Blast radius: documentation only. Reversible.
- **Re-scope the ticket to a public sink API** (proposed by reopen). Expose the sink route on the public facade or the v2 handles, so callers and not only the digest can process an entry without disk or a whole-entry buffer. Effort: moderate; a public API addition that needs an AD or DCR; not blocked upstream; reversible only until a release.
- **Keep the ticket for owned pull readers** (source: ticket a4071277 comment of 2026-08-13, "this ticket STAYS OPEN for genuine incremental readers"). Still blocked upstream for 7z (`sevenz-rust2` 0.22.2 hands out entry readers only inside a callback), and the ZIP crate's entry reader borrows the archive, per the 1f1cdd7 commit message. It contradicts AD-0035's amendment and the manifest's Closed row, needs an amendment to say so, and would stay blocked indefinitely.

### Evidence

- docs/project/stub-manifest.md, DEF-004 row: "**Closed (2026-09-05, AD-0035 amendment + `1f1cdd7`)** — the sink route is implemented on all four backends and the content-multiset digest walks it"
- docs/records/AD-0035-oi-0057-007-sevenz-source-streaming-deferred.md: `## Amendment (2026-09-05, the option set was incomplete; "disproportionate" is withdrawn as the verdict on the gap)`
- src/backend.rs `ReadBackend::stream_payload_to_sink_by_listing_id`, implemented in src/ffi/zip_wrapper.rs, src/ffi/sevenz_wrapper.rs, src/ffi/wrapper.rs and src/ffi/libarchive_wrapper/reader.rs; `pub(crate) trait ReadBackend`; `pub(crate) type PayloadChunkSink`
- src/inspection.rs `crc32_for_digest_via_sink`: "CRC32 of one entry's payload, computed while the backend pushes it (DEF-004)."
- src/backend/sink_streaming_tests.rs (wired in commit 5010d5d, 2026-09-06)
- src/streaming.rs `StreamBound` rustdoc: "Only libarchive hands out a genuinely incremental reader today (AD 0035 / DEF-004)" and "when DEF-004 lands genuine incremental readers for the staging backends"
- docs/project/status.md: "DEF-004 (true streaming for non-libarchive backends) ... tracked as DEFERRED"; docs/project/implementation-impact-report.md: DEF-004 row "Open"; docs/project/implementation-slice-checklists.md Slice 2: "Deferred: True streaming (DEF-004)"
- ticket a4071277 (state blocked), comment 2026-08-12: "Blocked: upstream crate APIs - zip, sevenz-rust2 and the UnRAR SDK cannot hand out an owned entry reader"; last comment 2026-08-13
- ticket 13265280 (resolved): fixed the stub-manifest DEF-004 row; "`a4071277` needs its filer's call"
- Cargo.toml: `sevenz-rust2 = { version = "0.22", optional = true }`; commit de17620 (2026-09-09, "fix(7z): upgrade sevenz-rust2 to 0.22.2 and clamp decode to one thread"); `Cargo.lock` is git-ignored and not part of the tree; sevenz-rust2 0.22.2 `src/reader.rs` has `pub struct BlockDecoder<'a, R: Read + Seek>` and `for_each_entries` handing `&mut dyn Read` to a callback

## Close out OI-0076-003: record the item-5 ruling and finish the item-6 verification

- **Type:** 3
- **Verified:** yes — reopen verified 2026-09-05; split out of OI-0076-003 by the owner's option (c) ruling, which settled item 5 and left this half with nothing to wait for
- **Blocked by:** Ticket 3f7dfa37 (state blocked) bundles item 6 with item 5 and is this item's only owner; closing or narrowing it is its filer's call, and OI-0076-003 in docs/project/open-issues.md, which /reopen does not edit, still lists item 6 as open.
- **Sources:** ticgit:3f7dfa37-4ca0-47a7-bd02-7660e1244253, docs/project/open-issues.md#OI-0076-003
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

OI-0076-003 bundled six security and durability boundary items from Review 0076, and its ticket now covers the last two: item 5 (R0076-0045, the staging unlink-then-reopen-by-name race in the libarchive extractor) and item 6 (R0076-0089, splitting `commit_changes` into phases). The owner ruled item 5 accepted and documented on 2026-09-05, and item 6's split is in the tree. Neither the register entry nor the ticket records either outcome, so both still read as blocked.

The split of the modification commit path into a plan, a rewrite session and a swap has landed: `ArchiveState::commit_changes_with_warnings` in `src/modification.rs` now composes `commit_plan`, `commit_session` and `commit_swap`, and six tests call `commit_plan` directly. Three things are still not finished. First, the per-phase tests the open-issues entry asks for exist for the plan phase only: backup no-clobber, retained-entry replay and duplicate-path handling are tested only through a whole commit, no test calls `commit_session` or `commit_swap`, and no test observes the poison flag a failed commit sets. Second, the split left a documentation residue: the old doc comment of `commit_changes_with_warnings` ("[`Archive::commit_changes`] that also hands back the warnings...") and a redundant `#[cfg(feature = "modify")]` now sit on `commit_plan`, `commit_changes_with_warnings` has no doc comment at all, and the `CommitPlan` doc links to `Archive::commit_plan`, `Archive::commit_session` and `Archive::commit_swap`, which do not exist (the methods are on `ArchiveState`). Third, `docs/project/open-issues.md#OI-0076-003` still lists item 6 under "Still OPEN" with its verification box unticked, and ticket 3f7dfa37, which covers it, is still in state `blocked`.

### Background

OI-0076-003 is an entry in `docs/project/open-issues.md` (OI = open-issues entry, the project's canonical open-issues tracker) that bundles six boundary refactors raised by Review 0076. Its item 6, review finding R0076-0089, said `commit_changes` was one long transaction mixing backup policy, option validation, staging, retained-entry replay, writer finish, rename, backup cleanup and poison/finalized state, so failure-order regressions were likely. Required Action 6 asks for a split into a commit plan, a rewrite session and a commit swap "with narrow invariants and per-phase tests", and the matching verification box asks that per-phase tests cover backup-noclobber, retained-replay, dup-path and poison. The split landed on 2026-09-06 in commit `f14210d`, with `7d311c5` adding six tests that call `commit_plan` directly and `652332c` fixing a defect the split exposed (a partially written backup sidecar was left on disk by several early-return sites; it is now removed on every failure after the backup path is claimed). In the tree, `commit_plan` makes every decision that needs no file on disk and returns `None` for an empty tracker, `commit_session` builds the staging archive, and `commit_swap` begins with the identity re-check and then backs up and renames. The composing body keeps an immediately-invoked closure on purpose, and its comment says why: both phases must funnel into one `Result` so the staging-file cleanup and the poison/finalized flags run on either phase's failure. The other properties are covered end to end through a full commit by `tests/modification_options_test.rs`, `tests/review_0068_test.rs` and `tests/modification_fidelity_test.rs`. The poison flag has no observable effect for a modify-mode handle: `commit_changes_with_warnings` consumes the handle and the `Drop` implementation in `src/archive.rs` does nothing in Modify mode, so a poison test would have only the field value to assert. Ticket 3f7dfa37 recorded item 6 as coupled to AD 0053 D2 (AD = architecture decision record; D2 is the planned backend reshape and `ModifyArchive` handle in `docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md`), but the split landed without D2, so that coupling was never a prerequisite. Item 5 of the same OI was ruled accept-and-document by the owner on 2026-09-05 and documented in commit `ad5d6db`, so the ticket, which covers items 5 and 6, now holds no unfinished design work and is still `blocked`. `/reopen` treats `docs/project/open-issues.md` as read-only, so the status line and the box cannot be corrected from this register; this entry includes both the item-5 ruling and the remaining item-6 verification. It is Type 3 because what keeps the item open is a ticket state and a register line owned by others, not work in this entry. Done means the doc-comment residue is fixed, a ruling exists on whether end-to-end coverage satisfies the per-phase-tests box (or the missing session and swap tests are written), OI-0076-003 records item 6 as landed, and ticket 3f7dfa37 is closed or narrowed.

### Options

Every closeout route must also record the existing item-5 accept-and-document ruling in OI-0076-003; that ruling is settled and does not require a new choice (source: the existing parent entry and commit `ad5d6db`).

- **Wait for the filer** (source: ticket 3f7dfa37's scope; the previous entry noted "re-filing this half is the filer's call"). The owner closes or narrows ticket 3f7dfa37 and updates OI-0076-003's status line and item-6 box. Effort: none here. Blast radius: registers only. Reversible. Record: none. Leaves the doc-comment residue unless someone names it.
- **Clear it here** (proposed by reopen). Move the `commit_changes_with_warnings` doc block back onto that function, drop the redundant `cfg` on `commit_plan`, point the `CommitPlan` links at `ArchiveState`, and add direct tests for `commit_session` (retained-entry replay, duplicate paths) and `commit_swap` (backup no-clobber). Effort: small for the docs, moderate for the tests; commit `652332c` records that some failure sites in this path cannot be driven from a test, and poison has nothing observable to assert. Blast radius: `src/modification.rs` and `src/modification/tests.rs`. Reversible. Record: none; the OI box is then tickable.
- **Descope the test half** (proposed by reopen). Rule that the existing end-to-end tests plus the six plan tests meet the verification box, note it on OI-0076-003, and fix only the doc comments. Effort: smallest. Leaves session and swap without direct tests. Record: a dated note on the OI entry.
- **Work around the bundle** (proposed by reopen). File a fresh ready ticket for the item-6 residual so it stops inheriting the bundle's `blocked` state. Effort: trivial. Adds a ticket; does not by itself close 3f7dfa37.

### Evidence

- `src/ffi/libarchive_wrapper/reader.rs`, `build_staging_path`: “**Ruled accepted and documented on 2026-09-05** — option (c).” (commit `ad5d6db`).
- src/modification.rs: `pub(crate) fn commit_changes_with_warnings(mut self)` composes `self.commit_plan()?`, `self.commit_session(..)` and `self.commit_swap(..)`
- src/modification.rs: the doc block beginning "[`Archive::commit_changes`] that also hands back the warnings the rewrite produced" and `#[cfg(feature = "modify")]` sit directly above `fn commit_plan`
- src/modification.rs: `CommitPlan` doc reads "Produced by [`Archive::commit_plan`] and consumed by [`Archive::commit_session`] and [`Archive::commit_swap`]" while the methods are in `impl ArchiveState`
- src/modification.rs: "This closure is a result trap, not a scoping nicety."
- src/modification/tests.rs: six `commit_plan_*` tests; no test calls `commit_session` or `commit_swap`
- tests/modification_options_test.rs: `backup_noclobber_refuses_to_overwrite_existing_backup`, `commit_rejects_retained_vs_added_duplicate_path`
- tests/modification_fidelity_test.rs: `a_rewrite_keeps_every_retained_entry_intact`
- src/archive.rs (Drop for ArchiveState): "Modify mode: nothing to do"
- docs/project/open-issues.md#OI-0076-003 status line: "**Still OPEN:** items 5 (...), 6 (R0076-0089 `commit_changes` phase split ...)"
- docs/project/open-issues.md#OI-0076-003 verification: "- [ ] `commit_changes` split into named phases; per-phase tests cover backup-noclobber, retained-replay, dup-path, poison"
- commit f14210d "refactor(modify): split the commit path into plan / session / swap" (2026-09-06)
- commit 7d311c5 "test(modify): pin the commit-plan properties the split made reachable"
- commit 652332c "fix(modify): remove the backup sidecar on every post-claim failure"
- commit ad5d6db "docs(extract): document the staging race accurately (OI-0076-003 item 5)"
- ticket 3f7dfa37: state blocked; 2026-09-02 comment narrows it to items 5 and 6

## Windows builds with libarchive do not type-check: two C runtime calls use names the libc crate does not export

- **Type:** 3
- **Verified:** yes — 2026-09-10, against the vendored source of libc 0.2.186, which declares `open_osfhandle` and `close` without the leading underscore
- **Blocked by:** The owner's standing instruction to defer non-macOS work (Windows platform work deferred 2026-09-05; the Windows lane on hold since 2026-09-01). It clears when the owner calls Windows work back in.
- **Sources:** ticgit:0fa86dc7-eeaa-44b8-bf71-256ae1e3a93b, docs/project/open-issues.md#OI-0065-001
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-25

### Description

The `#[cfg(windows)]` arm of the libarchive writer's constructor in `src/ffi/libarchive_wrapper/writer.rs` calls `libc::_open_osfhandle` and `libc::_close`. The `libc` crate exports these as `open_osfhandle` and `close`, bound to the underscored C runtime symbols through `#[link_name]`, so any Windows build that enables the `libarchive` feature, the default feature set included, stops at two `E0425` errors before it reaches the linker. The comment above the call still says the arm "compiles correctly".

### Background

Ticket 0fa86dc7 was filed on 2026-09-03 while an unrelated change (Required Action 4 of OI-0076-001, an entry in `docs/project/open-issues.md`, the open-issues register) was being verified, and it is in state `new`. The writer's Windows arm hands its output file to libarchive's `archive_write_open_fd`, which wants a C runtime file descriptor, so it converts the file's operating-system handle with the runtime's `_open_osfhandle` and closes it with `_close` on the error path (the ownership notes there cite review finding R0075-0028). In `libc` 0.2.177, the version resolved on the development host (`Cargo.lock` is git-ignored, so the repository pins no version), `src/windows/mod.rs` declares `pub fn open_osfhandle(osfhandle: intptr_t, flags: c_int) -> c_int;` and `pub fn close(fd: c_int) -> c_int;`, with no leading underscore in the Rust names; the ticket checked the same in 0.2.186. The 2026-10-10 documentation drift sweep (ticket a69a248d) reproduced the failure: `cargo check --offline --lib --target x86_64-pc-windows-msvc --no-default-features --features read,zip-read,libarchive` fails with rustc error E0425 (unresolved name) on both names (exit 101), while the libarchive-free set `read,zip-read,create,zip-write` type-checks cleanly. The error survived because nothing builds the Windows target with `libarchive` on: `src/ffi.rs` compiles `libarchive_wrapper` only under `#[cfg(feature = "libarchive")]`, and the release gate's Windows lane L6 (`--with-windows-check`, owner-invoked only and never run) selects `read,zip-read,create,zip-write,external-rar-create`, which leaves `libarchive` out. The comment above the call ("Until then this Windows arm compiles correctly and documents the ownership story") and the `Cargo.toml` comment on the Windows-only `libc` dependency both name the wrong functions and change with the fix. Documents disagree about what this means: README's Windows paragraph says "the Windows build does not currently compile", AD-0046 and `docs/GETTING_STARTED.md` still say Windows is "present but not release-verified" (`docs/index.md` only quotes the phrase in its catalogue line for the IG-0064 cluster), and `docs/architecture/mvp-scope.md` says "Build expected to work". The ticket's expected fix is either the names `libc` actually exports or a route through `std::os::windows::io` handle types instead of the C runtime shim, "whichever the OI-0065-001 design lands on", plus a corrected comment and a re-check of the whole `cfg(windows)` surface, which nothing has ever type-checked as a whole. Its acceptance criterion is that a Windows-target `cargo check` reaches the link stage; linking libarchive itself stays OI-0065-001's problem. This defect sits in front of every libarchive-enabled Windows verification, OI-0065-001's included. It is held by the owner's standing instruction to defer non-macOS work and by the 2026-09-05 Windows deferral. It is type 3 because that deferral, not a missing decision, is what stops it; the code change itself is two identifiers. Done means a Windows-target check with `libarchive` enabled gets past type-checking, both comments are corrected, and the rest of the `cfg(windows)` surface has been re-checked.

### Options

- **Wait for the Windows deferral to lift** (source: ticket 0fa86dc7, filed rather than fixed). No effort. Every libarchive-enabled Windows build stays broken, which README already says.
- **Rename the two calls** (source: ticket 0fa86dc7, Expected). Use `libc::open_osfhandle` and `libc::close`, and correct the writer comment and the `Cargo.toml` comment. Effort: tiny; blast radius limited to `cfg(windows)` code; reversible; no record. A libarchive-enabled Windows-target check can be run on the dev host, as the drift sweep did, but that is Windows-target work the owner has deferred, and lane L6 would need `libarchive` added to its feature set to keep the fix from regressing unseen.
- **Replace the C runtime shim** (source: ticket 0fa86dc7, Expected, "or call through std::os::windows::io::OwnedHandle / FromRawHandle instead of the CRT shim"). `archive_write_open_fd` takes a C runtime descriptor, so dropping the shim means changing how the writer opens its output on Windows, together with the ownership story documented there. Larger effort, tied by the ticket to the OI-0065-001 design, and verifiable only on Windows.

### Evidence

- src/ffi/libarchive_wrapper/writer.rs, `#[cfg(windows)]` arm: `let crt_fd = libc::_open_osfhandle(handle as libc::intptr_t, 0);` and `libc::_close(raw_fd);`
- src/ffi/libarchive_wrapper/writer.rs comment: "Until then this Windows arm compiles correctly and documents the ownership story"
- `libc` 0.2.177 as resolved on the development host (`Cargo.lock` is git-ignored): its `src/windows/mod.rs` declares `pub fn open_osfhandle(osfhandle: intptr_t, flags: c_int) -> c_int;` and `pub fn close(fd: c_int) -> c_int;`, each with a `#[link_name]` to the underscored C runtime symbol
- src/ffi.rs: `#[cfg(feature = "libarchive")] pub mod libarchive_wrapper;`
- scripts/release-gate.sh lane L6 feature set: `read,zip-read,create,zip-write,external-rar-create` (no `libarchive`)
- Cargo.toml comment above `[target.'cfg(windows)'.dependencies]`: "libarchive_wrapper.rs uses `libc::_open_osfhandle` and `libc::_close`"
- ticket a69a248d (2026-10-10 drift sweep), finding tutorials-build-9: the libarchive-enabled Windows check fails with E0425; `read,zip-read,create,zip-write` type-checks (exit 0)
- README.md: "the Windows build does not currently compile, so that lane is not reachable today either"
- docs/architecture/mvp-scope.md: Windows "Build expected to work."
- src/lib.rs: `compile_error!` when none of `zip-read`, `zip-write`, `sevenzip`, `rar-support`, `libarchive` is selected
- ticket 0fa86dc7: state new, created 2026-09-03

## Close the ticket for in-place opening of libarchive-backed self-extracting payloads, which DCR-015 has already decided against

- **Type:** 3
- **Verified:** yes — 2026-09-10, from the ticket
- **Blocked by:** The ticket's filer has to close ticket 05e2dea4. DCR-015's 2026-09-05 amendment reserves that close to the filer, and /reopen does not close tickets.
- **Sources:** ticgit:05e2dea4-de8f-4457-b4ff-fb364740dfa3, docs/records/DCR-015-in-place-offset-opens-for-rar-and-sevenz.md (Follow-through), docs/architecture/mvp-scope.md
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-25

### Description

Ticket 05e2dea4 asks for libarchive-backed self-extracting (SFX) payloads to be opened where they lie instead of being copied to a temp file first. In practice that class is makeself `.run` and `.sh` installers: a shell stub followed by a gzip-compressed tar. DCR-015's 2026-09-05 amendment decided the opposite: in-place opening is for ZIP, RAR and 7z, and libarchive payloads stage a copy, "and that is the answer, not a pending item". The code carries the ruling: `try_open_in_place` in `src/archive.rs` returns `Ok(None)` after the three in-place arms, under a comment that reads "That is DECIDED, not pending". The record says the ticket "is closed by this decision rather than by implementation; closing it is its filer's call", yet the ticket is still open in state `blocked`. One register line still reads as if work were pending: the "In-place `open_at_offset` for every backend" row of `docs/architecture/mvp-scope.md` says "Tracked as ticket `05e2dea4`, which carries the design" without naming the amendment.

### Background

DEF-001 is a deferral in `docs/project/stub-manifest.md` (DEF-nnn = a stub-manifest deferral). It covered `Archive::open_at_offset` and was closed on 2026-04-18 with an implementation that copies the payload to a temp file, capped by the payload ceiling in `docs/records/AD-0040-sfx-payload-size-ceiling.md` (AD = architecture decision record). Ticket 1ddc37ec (ZIP, 2026-08-21) and ticket 5858e17b (RAR and 7z, 2026-09-01) removed the copy for those three formats, and `Archive::payload_access()` reports which path a handle took. Ticket 05e2dea4 was split out of 5858e17b for the libarchive family. Its own body says the obstacle is the gate, not the roughly thirteen FFI (foreign function interface) declarations: libarchive formats carry no strong magic bytes at the payload offset, so a cheap check would admit garbage. A ticket comment dated 2026-09-02 recorded an owner approval for running an eager first-header probe inside the gate. DCR-015's amendment (`docs/records/DCR-015-in-place-offset-opens-for-rar-and-sevenz.md`; DCR = design change record) says nothing in the repository corroborated that approval and treats the comment as superseded. The amendment also narrowed the affected class. TAR was removed from the SFX signature table and ISO was never in it, so `detect_sfx` cannot discover a plain-tar or ISO self-extractor; what remains is makeself installers (NVIDIA drivers, CUDA, VirtualBox Linux packages), which are routinely several gigabytes. Its reasoning is that every in-place arm decides from magic bytes before any backend exists. Confirming that libarchive could open the payload would mean building a reader and reading a header on spec, a cost paid on every decline too. Under AD-0072 (`docs/records/AD-0072-the-uniform-interface-is-the-product.md`) this counts as a performance difference, not an interface one, because makeself installers list and extract with the same calls and errors as any other SFX. The amendment calls it "reconsiderable if the cost becomes real for someone". The DEF-001 row of `docs/project/stub-manifest.md` and the "staging backends" row of `docs/architecture/mvp-scope.md` both cite the amendment, while the "every backend" row keeps the older wording. A 2026-10-09 review of a batch of tickets marked `blocked` on 2026-09-14 (ticket cba7c75c, closed) found the state had been set from a subject label. It flagged this ticket for its filer without changing it. No code is owed. What remains is a close by the filer, or an explicit owner choice to reopen the decision. It is Type 3 because the only thing keeping it open is that close, which this command does not make. Done means ticket 05e2dea4 is closed as resolved by decision and the mvp-scope "every backend" row cites the amendment; if the decision is ever reopened instead, a new record supersedes the amendment and a new ticket carries the work.

### Options

- **Wait for the filer to close it** (source: DCR-015 Follow-through, "closing it is its filer's call"). Effort: none here. Blast radius: the ticket and this entry, which is discharged once the ticket closes. Reversible. Record: none.
- **Clear the register drift alongside** (proposed by reopen). In the same pass, align the mvp-scope "every backend" row with the amendment so no register still points at 05e2dea4 as pending work. Effort: one sentence. Blast radius: `docs/architecture/mvp-scope.md` only. Record: none.
- **Reopen the decision** (source: DCR-015 amendment, "reconsiderable if the cost becomes real for someone"). Build the probe gate and the client-callback FFI: about thirteen declarations, eight libarchive reopen sites, and an ownership rework in the stream reader that DCR-015 recommends landing first. Effort: large. Blast radius: `src/ffi/libarchive.rs`, `src/ffi/libarchive_wrapper/reader.rs` and `src/archive.rs`. Record: a new DCR or an amendment superseding the 2026-09-05 one. Trigger: a named user who pays the copy; none is recorded.
- **Descope** (proposed by reopen). Leave the ticket open but drop it from this register as decided. That conflicts with the rule that every open ticket carries a live entry, so it is listed only for completeness.

### Evidence

- docs/records/DCR-015-in-place-offset-opens-for-rar-and-sevenz.md, Amendment (2026-09-05): "Decision: in-place opening is for ZIP, RAR and 7z. libarchive-backed payloads stage a copy, and that is the answer, not a pending item."
- docs/records/DCR-015-in-place-offset-opens-for-rar-and-sevenz.md, Follow-through: "Ticket `05e2dea4` is closed by this decision rather than by implementation; closing it is its filer's call"
- src/archive.rs `try_open_in_place`: "That is DECIDED, not pending (DCR-015 amendment 2026-09-05)." followed by `Ok(None)`
- docs/architecture/mvp-scope.md, "In-place `open_at_offset` for every backend" row: "Tracked as ticket `05e2dea4`, which carries the design"
- docs/architecture/mvp-scope.md, "In-place `open_at_offset` for the staging backends" row: "**Superseded 2026-09-05 (DCR-015 amendment, which names this row)**"
- docs/project/stub-manifest.md DEF-001 row: "Only the TAR/ISO arms still stage a tempfile slice, and per the DCR-015 amendment of 2026-09-05 that is the answer rather than a pending item."
- ticket 05e2dea4: state blocked; 2026-10-09 comment "the close is yours"
- ticket cba7c75c (closed): re-review of the 2026-09-14 blocked batch

## Cross-compilation: make build.rs choose libarchive's link settings for Cargo's target, not for the build host

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** The owner's standing ruling (Review 0080 gate, 2026-07-17) that cross-compilation is out of scope before v2; it clears when the owner lifts it or v2 planning takes it up. Linking a cross-built Linux binary also needs a Linux sysroot or container, whose use the owner deferred on 2026-09-03.
- **Sources:** ticgit:ffccd4e8-515b-4dd9-9976-3bb992e0fb55, docs/project/open-issues.md#OI-0080-001
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

`build.rs` still picks how to find and link libarchive with `#[cfg(target_os = ...)]` attributes. In a build script those attributes describe the machine running the build, not the `--target` being built, so a cross build runs the build host's discovery branch (on this macOS host, Homebrew then pkg-config) and emits link directives meant for the wrong platform. The other half of the original problem, the vendored UnRAR build, already follows the target. No cross-target build has ever been recorded, and the owner has ruled cross-compilation out of scope before v2.

### Background

This is OI-0080-001 (an OI is an entry in `docs/project/open-issues.md`, the project's open-issues register), raised by Review 0080 as findings R0080-0049 (libarchive discovery keyed on the build host) and R0080-0050 (the vendored UnRAR build ignoring the target toolchain). The UnRAR half was resolved on 2026-07-22 by the change the register calls Innovation I4: `build_unrar` in `build.rs` now compiles the vendored UnRAR C++ with the `cc` crate and selects sources and defines from `CARGO_CFG_TARGET_OS` and `CARGO_CFG_TARGET_ENV`, which Cargo sets to the target. The libarchive half is unchanged: its discovery block is split by `#[cfg(not(target_os = "windows"))]`, `#[cfg(target_os = "macos")]` and `#[cfg(target_os = "windows")]`, and it runs only when the `libarchive` Cargo feature is on (`CARGO_FEATURE_LIBARCHIVE`). Native builds, where host and target are the same machine, are unaffected; the defect only matters when someone builds for a different target. The owner ruled at the Review 0080 gate on 2026-07-17 that cross-compilation is out of scope before v2, with native Windows, macOS and Linux builds as the support matrix, and ticket ffccd4e8 has been in state `blocked` on that ruling since 2026-08-04. AD-0070 (an architecture decision record, "CI means recorded per-platform verification, not a hosted service", 2026-09-03) re-examined every item that cited missing CI as its blocker and found this one blocked by the scope ruling alone. The register's Required Action 3 now says that, once the item is unparked, release-gate lane L7 in `scripts/release-gate.sh` should be turned on; that lane runs `cargo check --target x86_64-unknown-linux-musl --no-default-features --features read,zip-read` behind the `--with-cross-check` flag, and the musl standard library is installed on the dev host. That lane does not enable the `libarchive` feature, so `build.rs` skips the very block this item is about; and because `cargo check` never links, wrong link directives would not fail it even with the feature on, since they only bite at link time. The libarchive discovery code is shared with OI-0065-001 (Windows libarchive discovery), whose Windows arm has the same host-`cfg` shape, so a change here touches that item's code as well. The owner's standing instruction of 2026-09-03 also defers work that needs a non-macOS host, and linking and running a cross-built Linux binary needs a Linux sysroot or container. While the item stays open the crate cannot be cross-built with libarchive, which nothing in the documentation currently claims. It is type 3 because a standing owner ruling, not a missing decision or dependency, keeps it out of scope. Done means `build.rs` branches on `CARGO_CFG_TARGET_OS` (with a matching `rerun-if-env-changed` line) for libarchive discovery, native macOS and Linux builds behave exactly as before, and one documented cross target builds and links, which are the two unticked Verification boxes of OI-0080-001.

### Options

- **Wait for the scope ruling to lift** (source: OI-0080-001 `Decision:` line; ticket ffccd4e8 comment of 2026-08-04). Cleared by the owner, or by v2 planning. No effort, nothing else changes, fully reversible, no record needed. The libarchive block keeps its host-`cfg` shape meanwhile.
- **Clear it here, Required Action 1 only** (source: OI-0080-001 Required Action 1). Replace the host `#[cfg]` branches around libarchive discovery with runtime checks of `CARGO_CFG_TARGET_OS`. Effort: small, one file, but it also rewrites the Windows arm that OI-0065-001 owns. Blast radius: every libarchive-enabled build passes through this code, so Verification box 1 (native builds unchanged) must be shown; macOS can be shown on the dev host, Linux cannot. Verification box 2 (a cross target builds and links) still needs a Linux sysroot or container, whose use the owner deferred on 2026-09-03. No record beyond an OI update, but it runs against the standing scope ruling, so the owner would have to lift it first.
- **Turn on lane L7 first** (source: OI-0080-001 Required Action 3). Effort: a flag. As written the lane cannot see this defect: its feature set leaves `libarchive` off, and a check never links. To be useful it would need `libarchive` added to its feature list plus a link step, which brings back the sysroot need.
- **Descope until v2** (proposed by reopen). Record in OI-0080-001 that cross-compilation is unsupported before v2 and close the ticket rather than carry it as blocked. Effort: a register edit and a ticket update by its filer; reversible by re-opening. It removes the item from the live registers but leaves the defect described only in the archive.

### Evidence

- build.rs: the libarchive discovery block is gated `#[cfg(not(target_os = "windows"))]` / `#[cfg(target_os = "macos")]` / `#[cfg(target_os = "windows")]` and runs only `if std::env::var_os("CARGO_FEATURE_LIBARCHIVE").is_some()`
- build.rs `build_unrar`: `let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();` (the resolved UnRAR half)
- docs/project/open-issues.md#OI-0080-001 Status: "PARTIALLY RESOLVED 2026-07-22 (Innovation I4) — the vendored-UnRAR half (R0080-0050) is resolved; the libarchive-discovery half (R0080-0049) is still OPEN"; both Verification boxes unticked
- scripts/release-gate.sh, lane L7 (`--with-cross-check`, off by default): `cargo check --target x86_64-unknown-linux-musl --no-default-features --features read,zip-read`
- Cargo.toml: `read = []` and `zip-read = ["dep:zip"]`; neither enables `libarchive`
- docs/records/AD-0070-ci-means-recorded-per-platform-verification.md: "Cross-compilation smoke (OI-0080-001). Blocked by the owner's standing pre-v2 scope ruling"
- ticket ffccd4e8 (state blocked), comment 2026-08-04: "Ticket stays open but BLOCKED by owner decision: cross-compilation is explicitly out of scope pre-v2 (native Win/macOS/Linux only)."
- `rustup target list --installed` on the dev host includes `x86_64-unknown-linux-musl` and `x86_64-pc-windows-msvc`

## external-rar: two Review 0002 findings in the WinRAR runner and argument builder (child-output capture, entries beginning with `@`)

- **Type:** 3
- **Verified:** yes — 2026-09-10, by reading the code and the vendored SDK, not by running it
- **Blocked by:** The owner's standing instruction to defer non-macOS work: `src/external/rar/` compiles on nothing on this host. It clears when the owner calls Windows work back in.
- **Sources:** ticgit:e0c7486e-86ce-4405-a089-9f802b997eb4
- **First seen:** 2026-09-10
- **Last seen:** 2026-11-25

### Description

Two Windows-only findings from Review 0002, R0002-0040 and R0002-0041, against the optional WinRAR creator in `src/external/rar/`: one about how `SystemRunner` captures the `rar` child process's output, the other about how `rar` treats an entry name that begins with `@`. Both were verified by reading the code and the vendored SDK, not by running them. Details are in the ticket.

### Background

Ticket e0c7486e was filed on 2026-09-10 and registered in this backlog the same day. The code concerned is `SystemRunner` in `src/external/rar/runner.rs` and the argument builder in `src/external/rar/argv.rs`, part of the opt-in `external-rar-create` creator. That module is compiled only under `cfg(all(target_os = "windows", feature = "external-rar-create"))`, so nothing on the macOS dev host builds it. The ticket records the review's recommended change for each finding, and notes that no new test can run in `src/external/rar.rs` until that file's test module compiles (ticket 883f0f6a). It was filed rather than fixed under the owner's standing instruction to defer non-macOS work. Done means both findings are addressed as the ticket describes, with contract tests, on a host that can build the module.

_Held at its pre-2026-10-16 level of detail under the owner's security ruling; the ticket carries the rest._

### Options

- **Wait for the owner to call Windows work back in** (source: ticket e0c7486e). No effort, no record.
- **Clear it here** (source: ticket e0c7486e, the review's recommendations). One change per finding, both confined to `src/external/rar/` plus argument-contract tests. Neither can be compiled or run on this host, and new tests in the module wait on ticket 883f0f6a.
- **Take it with the rest of the external-rar work** (proposed by reopen). Handle it together with OI-0076-006's remainder and ticket 883f0f6a when the Windows lane is picked up, since all three touch the same module and the same test module. No effort now; it only fixes the order.

### Evidence

- ticket e0c7486e (state new): Windows-only findings R0002-0040 and R0002-0041, "Filed rather than fixed under the standing instruction to defer non-macOS-dependent work until called for"
- src/lib.rs: `#[cfg(all(target_os = "windows", feature = "external-rar-create"))] pub mod external;`
- src/external/rar/runner.rs: `SystemRunner`; src/external/rar/argv.rs: argument builder
- ticket 883f0f6a: the `#[cfg(test)]` module of src/external/rar.rs does not compile

## Finish non-UTF-8 path handling where only a Linux or Windows host can show it works

- **Type:** 3
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Blocked by:** A Linux host for the Unix runtime evidence and a Windows host for the wide-character work, each producing a recorded release-gate run under docs/verification/ (AD-0070), plus the owner's call lifting the standing deferral of non-macOS work; the Windows half additionally waits on ticket 0fa86dc7 (the crate does not type-check for Windows with libarchive) and OI-0065-001 (libarchive discovery on Windows).
- **Sources:** ticgit:60ff23d2-fd91-4c3e-b475-78a3c991f083, docs/project/open-issues.md#OI-0075-001 (Status narrowed 2026-10-09; last Verification box), docs/project/open-issues.md#OI-0076-001 (RA4 compile-verified only; path_to_cstring cfg(not(unix)) arm)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-25

### Description

Two pieces of the non-UTF-8 path work cannot be finished or observed on the macOS host. On Linux (and any Unix whose filesystem stores raw bytes), OI-0076-001 Required Action 4 — handing the UnRAR SDK the extraction destination and the atomic-tempfile path as raw bytes — landed on compile evidence only, and the four lanes in `tests/integration/non_utf8_paths.rs` that build non-UTF-8 fixtures are skipped on macOS, so they have never run on a recorded host. On Windows, `src/ffi/common.rs::path_to_cstring` still converts through `to_string_lossy` under `cfg(not(unix))`, `src/ffi/libarchive.rs` binds no wide-character entry points, UnRAR still opens an archive through the narrow path even though its destination now goes through `RARProcessFileW`, and no `#[cfg(windows)]` non-UTF-8 test exists. OI-0075-001's last Verification box and OI-0076-001's second and third boxes stay unticked until both halves are done.

### Background

OI-0075-001 ("Non-UTF-8 path fidelity across backends") and OI-0076-001 ("Non-UTF-8 path fidelity round 2") are open-issues entries (OI) in `docs/project/open-issues.md` that implement AD 0064, the architecture decision record (AD) that says raw path bytes are preserved wherever a path touches the filesystem or a native library. OI-0075-001 was narrowed on 2026-10-09 (ticket d8f6b11a): its Unix half is done, and its Status says the Windows halves of its Required Action (RA) 2 — libarchive's `archive_entry_copy_pathname_w` hand-off — and RA 3 — a `#[cfg(windows)]` non-UTF-8 test — never landed. OI-0076-001's RA 4 (commit `607c949`) gave `UnrarDestName` in `src/ffi/wrapper.rs` a byte form on Unix and a UTF-16 form on Windows that drives `RARProcessFileW`, and its commit message says plainly that it is not behaviour-verified anywhere and that the Linux round-trip was read from the vendored source, not executed. The macOS dev host cannot construct the case: APFS refuses a non-UTF-8 file name with EILSEQ and HFS+ on `/Volumes/Temp` rewrites the byte to the text `%FF`, so the RA 4 change is a byte-for-byte no-op there and the four fixture-building lanes of `non_utf8_paths.rs` are `#[ignore]`d on macOS with a pointer to run them on Linux. AD-0070 ("CI means recorded per-platform verification, not a hosted service") defines coverage as a committed command run on a host that can observe the property, with its native exit status recorded against a commit; the observing-host condition is the one no script on macOS can meet. `docs/verification/` holds four records, all macOS and all dated 2026-09-03, and each lists the Windows compile lane `check-windows-cfg` as not run; there is no Linux record. On Windows the code is not written yet: `path_to_cstring` takes the lossy arm, `src/ffi/libarchive.rs` binds only `archive_read_open_filename` and `archive_write_open_filename` with no `_w` variants, and `UnrarArchive` opens through `path_to_cstring_checked` and `RAROpenArchiveEx`. Windows also has prerequisites of its own: the crate does not type-check for `x86_64-pc-windows-msvc` with the `libarchive` feature (ticket 0fa86dc7 — the libarchive writer's Windows arm calls `libc::_open_osfhandle` and `libc::_close`, which the libc crate does not export under those names), and how libarchive is found on Windows is undecided (OI-0065-001, ticket 1340e934, blocked). The owner's standing instruction of 2026-09-03 defers Linux- and Windows-dependent issues until the owner calls for them, the owner does not run cargo for platforms other than macOS on this host, and the release gate's Windows lane (L6, `--with-windows-check`) is owner-invoked only under the 2026-09-01 hold. The project still treats Windows, macOS and Linux as first-class targets, so the gap is scheduled work, not a scope cut. This is type 3 because nothing in it can be finished or verified on the only host with a recorded run. Done means a recorded Linux run with the four `non_utf8_paths.rs` lanes executed and a test for the UnRAR destination bytes, then Windows wide-character handling in `path_to_cstring`, libarchive and the UnRAR open path with a `#[cfg(windows)]` test, verified by a recorded Windows run — after which OI-0075-001's last box and OI-0076-001's boxes 2 and 3 can tick.

### Options

- **Wait for the owner's call** (source: owner instruction of 2026-09-03; AD-0070). The Linux half needs any Linux machine with an ext4, xfs, btrfs or tmpfs temp directory and a recorded release-gate run; the Windows half needs the owner's Windows machine, after ticket 0fa86dc7 and OI-0065-001. Effort now: none. Nothing changes in the tree. Reversible by definition.
- **Write the Windows code now and stop at a compile check** (source: OI-0065-001's 2026-09-03 update, which says the `cfg(windows)` arms can be compiled on the dev host through release-gate lane L6). Effort: moderate — bind `archive_read_open_filename_w`, `archive_write_open_filename_w` and `archive_entry_copy_pathname_w`, give `path_to_cstring`'s callers a wide form, and switch the UnRAR open to the wide structure. Blast radius: every libarchive and UnRAR open on Windows. Cost: it lands code nobody can run, which the owner's instruction says not to do, and L6 may only be enabled by the owner.
- **Descope Windows path fidelity** (proposed by reopen). Amend AD 0064 to say Windows paths are limited to what the narrow (ANSI code page) entry points carry. Effort: small. Record: AD 0064 amendment. It conflicts with the owner's directive that Windows is a first-class target, so it is listed for completeness only.
- **Clear it here**: not open. Both halves need a non-macOS host, and the owner does not run cargo for other platforms on this machine.

### Evidence

- docs/project/open-issues.md — OI-0075-001 Status: "`src/ffi/common.rs::path_to_cstring` still takes the `to_string_lossy` arm under `cfg(not(unix))`; `src/ffi/libarchive.rs` binds only `archive_read_open_filename` and `archive_write_open_filename` ... and no `#[cfg(windows)]` non-UTF-8 path test exists (Required Action 3). Not scheduled"
- docs/project/open-issues.md — OI-0076-001 Status: "**RA4** (`607c949`) — ... **Compile-verified only** ... Needs a recorded Linux or Windows run to close (AD-0070)."
- src/ffi/common.rs — `path_to_cstring`: `#[cfg(not(unix))] { CString::new(path.to_string_lossy().into_owned()) }`
- src/ffi/libarchive.rs — declares `archive_read_open_filename` and `archive_write_open_filename`; no `_w` variants
- src/ffi/wrapper.rs — `let c_path = crate::ffi::common::path_to_cstring_checked(&path_buf)?;` on the open path; `RARProcessFileW` used for the destination under `#[cfg(windows)]`
- tests/integration/non_utf8_paths.rs — `#![cfg(unix)]`; header "Unix-only: Windows path-name testing is deferred to the OI-0065-001 follow-up"; four lanes ignored on macOS
- docs/verification/ — four records, all `*-macos.md`, dated 2026-09-03; each lists "`check-windows-cfg` — not run (owner-invoked only; 2026-09-01 hold)."
- scripts/release-gate.sh — "--with-windows-check   add the Windows cfg-compile lane (L6). OWNER-INVOKED ONLY"
- docs/records/AD-0070-ci-means-recorded-per-platform-verification.md — "condition 2 is the only one a script cannot satisfy"
- ticket 0fa86dc7 (new) — Windows build is broken: `libc::_open_osfhandle` / `libc::_close` do not exist
- ticket 1340e934 (blocked) — Windows libarchive discovery (OI-0065-001)
- commit 607c949 — "NOT behaviour-verified ... The Linux CharToWideMap/WideToCharMap round-trip is read from the vendored source, not executed."

## Make the internal 'validated source' token impossible to create before the archive listing it vouches for has been checked

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** Removal of the deprecated legacy `Archive` facade so the typed v2 handles are the only facade; that removal waits on ticket 7dd69d12 (five methods with no v2 counterpart) and a deprecation cycle, and no ticket owns it.
- **Sources:** ticgit:84b324d1-ad74-423b-9498-3ceda4ab5bf1, docs/project/open-issues.md#OI-0069-002
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

`ValidatedSource` is an internal type whose existence is meant to prove that the code holding it has already obtained and checked a listing of the archive, so the reads it offers can rely on that. In practice any internal code with access to the archive's shared state can create one with a plain constructor, and the modify commit path creates it one line before it fetches the listing. The promise is therefore kept by convention rather than enforced by the type. This is the last open sub-item of an April 2026 architecture review, and it has been parked until the typed v2 handles are the only public facade; details of what the token guards are in the ticket.

### Background

The token comes from AD-0055 (architecture decision record 0055, the 'D3 validated-source token' of the AD-0053 architectural pass), which replaced internal `extract_to_*_unchecked` methods whose precondition lived only in a doc comment with a type that callers could obtain only after validating the listing. Review 0069 found that the token is created before the fresh listing (finding R0069-0063), and review 0070 found that it can be obtained from any archive handle and does not carry the listing it claims to validate (R0070-0008); AD-0055's 2026-08-04 amendment records the invariant as not structurally enforced. R0069-0063 is the ninth and last sub-item of OI-0069-002, the open-issues entry for that review's modify and extraction clean-ups; the other eight landed by 2026-04-30, and its first Required Action sequences this one "after AD 0053 D2 (`Archive` god-object split)". Ticket 84b324d1 was filed on 2026-08-12 and blocked with "the construction-order change only makes sense once the typed-handle split (AD 0053 D2) is the only facade"; AD-0055's 2026-08-21 amendment points readers at it. Since then the D2 reshape landed (ticket 9448d81e, resolved 2026-09-10, and AD-0053's 2026-09-10 amendment): the crate-private `ArchiveState` now holds all the archive logic, the backend enum is split into `ReadArchiveBackend` and `WriteArchiveBackend`, the v2 `ReadArchive`, `WriteArchive` and `ModifyArchive` hold an `ArchiveState` directly, and the legacy `Archive` is a thin wrapper whose methods carry `#[deprecated(since = "0.5.0")]` (65 of 70; the type itself is not deprecated, and it is not removed). `ValidatedSource` now wraps `&ArchiveState`, which every handle shares, and `ArchiveState::validated_source()` builds it as a plain struct literal with no precondition. Its callers today are the modify commit's retained-entry replay in `src/modification.rs` (where the token is created just before `self.list_files()`), the content-digest walk in `src/inspection.rs` (two sites), and three single-entry read paths in `src/extraction.rs`; `extract_to_stream_unchecked` still exists behind it. The token's rustdoc still says it "wraps `&Archive` today" and will wrap `&ReadArchive` once D2 lands, a plan the shared-state design no longer matches. Removing `Archive` is gated on ticket 7dd69d12 (five legacy methods with no v2 counterpart) and a deprecation cycle, and no open ticket owns the removal itself. While this stays open, a future internal caller can obtain the token in the wrong order without any compile error, and the token's name and documentation overstate what it proves. It is type 3 because the ticket waits on the facade removal; done means the token cannot be constructed before its validating check, and the `_unchecked` naming and the token tell the same story at every call site.

### Options

- **Wait for the legacy facade to be removed** (source: ticket 84b324d1 and OI-0069-002 Required Action 1). The prerequisite clears when `Archive` and the `v2-api` feature are removed, which waits on ticket 7dd69d12 and a release carrying the deprecation; nobody owns the removal step today. No effort now; the gap stays open indefinitely, and the token's rustdoc stays wrong in the meantime.
- **Enforce the order at the shared-state level now** (proposed by reopen). Because the token wraps the crate-private `ArchiveState` that all handles share, the constructor can require the validated listing (or carry it, as R0070-0008 asks) without waiting for `Archive` to go: change `validated_source()` and its six call sites (one in `src/modification.rs`, two in `src/inspection.rs`, three in `src/extraction.rs`), then retire `extract_to_stream_unchecked`. Moderate, internal-only change with no public API effect. Record: a dated AD-0055 amendment replacing the 'wrap `&ReadArchive`' plan; OI-0069-002's sequencing note updated.
- **Descope to a documented convention** (proposed by reopen). Record in AD-0055 that the token is a naming convention for internal callers rather than an enforced proof, correct its rustdoc, and close the ticket and OI-0069-002's last item as accepted. Small effort; reverses the intent of AD-0055's D3 decision, so it needs the owner's agreement.

The second route also clears the blocker itself: it removes the dependency on the facade removal.

### Evidence

- src/extraction.rs: `pub(crate) struct ValidatedSource<'a> { archive: &'a ArchiveState, }`
- src/extraction.rs: `pub(crate) fn validated_source(&self) -> ValidatedSource<'_> { ValidatedSource { archive: self } }` with doc "The token's existence is the safety invariant: callers obtain it only after they have a validated listing of this archive in hand"
- src/extraction.rs `ValidatedSource` rustdoc: "This wraps `&Archive` today; once D2 (Archive god-object split) lands, the wrap becomes `&ReadArchive`"
- src/modification.rs commit replay: `let src = self.validated_source();` followed by `let entries = self.list_files()?;`
- callers of `validated_source()`: one in src/modification.rs, two in src/inspection.rs (digest by id and by path), three in src/extraction.rs; `pub(crate) fn extract_to_stream_unchecked(` still present
- docs/project/open-issues.md OI-0069-002 status line: "PARTIALLY LANDED (8/9 sub-items as of 2026-04-30 ...", naming ticket 84b324d1 as the open, blocked ninth item; Required Action 1 "Sequence after AD 0053 D2 (`Archive` god-object split)"
- docs/records/AD-0055-r0068-d3-validated-source-token.md: amendments "(2026-08-04, ... invariant not structurally enforced; R0070-0008 live)" and "(2026-08-21, the D3 residual is tracked as its own ticket — do not file it twice)"
- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md: the amendment dated 2026-09-10 for ticket 9448d81e, "D2's reshape landed, and it needed a second half D2 did not name"
- src/archive/facade.rs: `#[deprecated(since = "0.5.0", ...)]` on 65 of the facade's 70 public methods (ticket 9448d81e comment, 2026-09-10)
- ticket 9448d81e (resolved): "ArchiveState is crate-private and carries the thirteen fields, the Drop impl and all seventy method bodies ... ReadArchive/WriteArchive/ModifyArchive hold an ArchiveState directly"
- ticket 84b324d1 (blocked), 2026-08-12: "Blocked: the v0.4 API pass - the construction-order change only makes sense once the typed-handle split (AD 0053 D2) is the only facade"

## OKF v0.2 documentation-metadata migration (tracked outside this repository by owner ruling)

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** Ownership: the owner ruled on 2026-09-03 that the migration is tracked externally (codex) and is not agent work in this repository. It clears only if the external effort stalls or hands the work back, recorded as a dated note on ticket 2fe44544.
- **Sources:** ticgit:2fe44544-99d0-48ea-9e7e-9bea63985bcb
- **TicGit status:** in progress, assigned to `developer@yongjoon.net` for the external migration.
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

The `docs/` bundle is part-way through a staged move from version 0.1 to version 0.2 of the OKF documentation profile, the frontmatter and index convention `docs/` follows. Four records and the taxonomy page have been moved; the rest of the bundle, including `docs/index.md` and 48 legacy `DD-`/`IG-` record files, is still on 0.1. The owner ruled on 2026-09-03 that the migration is tracked externally (codex) and is not agent work in this repository, so nothing here is to be started.

### Background

Ticket 2fe44544, "Migrate docs bundle to OKF v0.2", tracks moving this repository's `docs/` bundle to version 0.2 of the OKF profile, the frontmatter, index and log conventions `docs/` follows (`docs/index.md` declares `okf_version: "0.1"`); the repository never spells the acronym out. The work was carried out with a separate tool (codex) in owner-approved batches: a read-only inventory on 2026-08-02, then batches C1 to C4 between 2026-08-02 and 2026-08-04. Those batches moved four records, AD-0003, AD-0009, AD-0014 and AD-0040, to draft v0.2 frontmatter with `generated: by: unknown/unknown` legacy provenance and `status: draft`, and created `docs/project/taxonomy.md`, itself `status: draft`, as the approved vocabulary. By design each batch needed explicit owner approval before it was applied. On 2026-09-03 the owner ruled that the migration is tracked externally and is not agent work in this repository; the ruling is a comment on the ticket, which stays `in-progress` because the work continues elsewhere. The same comment asks that, if the external effort stalls or hands the work back, the item be re-opened with a dated note rather than silently re-absorbed. One piece of in-repo state belongs to the migration: the 48 legacy `DD-`/`IG-` record files in `docs/records/` still carry the v0.1 profile (`timestamp:` and `status: active`), while `docs/records/index.yaml` records 47 of them as `archived` and IG-020-003 as `superseded`. That divergence is deliberate and is explained in `docs/records/README.md` under "The two `status` fields": the index field is the decision lifecycle, the frontmatter field is a documentation-trust marker, and only the migration batch should rewrite those frontmatter blocks. No register in this repository (open issues, stub manifest, slice checklists) lists the migration, so the ticket is its only tracker here. No code depends on it; while it is open, an audit that reads frontmatter `status:` as lifecycle will keep reporting the DD/IG mismatch unless it reads that README section. It is type 3 because ownership sits outside this repository by owner ruling: no decision is owed here and there is no in-repo work an agent may start. Done is decided by the external effort: every in-scope document on the v0.2 profile, `docs/index.md` at `okf_version` 0.2, and the ticket closed by its owner.

### Options

- **Wait for the external effort** (source: ticket 2fe44544 comment recording the 2026-09-03 ruling). No effort here; the entry stays so that the open ticket has a live backlog entry. No record needed.
- **Re-absorb it here** (source: the same comment, only "if the external effort stalls or hands back", with a dated note on the ticket). Effort: large; the C4 progress comment of 2026-08-04 counted 188 in-scope concepts, 183 of them not yet migrated, and every batch needs owner approval. Blast radius: frontmatter across `docs/`, with a risk of colliding with the external tool's batches. Reversible per batch.
- **Close the ticket here as externally owned** (proposed by reopen). The ticket's owner closes or relabels it so this repository stops carrying an in-progress ticket for work it does not do. Effort: one ticket update; reversible by re-opening. The in-repo pointer to the DD/IG frontmatter question then lives only in `docs/records/README.md`.

### Evidence

- ticket 2fe44544 (state in-progress), comment recording the owner ruling: "Relabelled 2026-09-03 by owner ruling: this is tracked EXTERNALLY (codex), not agent work in this repository."
- docs/project/taxonomy.md frontmatter: `generated:` `by: unknown/unknown`, `status: draft`
- docs/records/AD-0003-safety-gates-before-extraction.md, AD-0009-isolate-unsafe-behind-safe-wrappers.md, AD-0014-reject-deferred-password-validation.md, AD-0040-sfx-payload-size-ceiling.md: frontmatter `generated:` block and `status: draft`
- docs/records/: 48 `DD-`/`IG-` files, every one with `timestamp:` and `status: active` frontmatter; docs/records/index.yaml: 47 of them `archived`, IG-020-003 `superseded`
- docs/records/README.md section "The two `status` fields"
- docs/index.md frontmatter: `okf_version: "0.1"`

## Opt-in creation of password-protected ZIP and 7z archives (paused by the owner)

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** The owner's hold of 2026-09-01 on the opt-in, recorded as MADR-0027's 2026-09-02 amendment and on ticket 2c54e53e. Only the owner lifting it clears it.
- **Sources:** ticgit:2c54e53e-4ca0-4b32-ba26-aee055befb6a, docs/project/open-issues.md#OI-0081-006, docs/project/implementation-slice-checklists.md (Slice 3)
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

The crate cannot create encrypted archives: every creation path refuses a password with `OperationBlocked`, as MADR-0027 established. The owner turned that permanent ban into a deferred, default-off opt-in on 2026-07-20, then paused the opt-in on 2026-09-01. Nothing has been designed or built for it since, and a deprecated setter plus two older items still point at it as the thing that will change them.

### Background

OI-0081-006 is the entry in `docs/project/open-issues.md` that tracks shipping encrypted ZIP and 7z creation behind an explicit opt-in, and ticket 2c54e53e is its ticket. MADR-0027 (a Markdown architecture decision record in `docs/records/`, "This Library Does Not Produce Encrypted Archives") originally rejected encrypted creation for good, on the ground that owning the cryptography was too large a commitment. Its 2026-07-20 amendment, an owner decision, reversed that to "deferred behind an explicit opt-in": the `zip` crate (`aes-crypto`) and `sevenz-rust2` (`aes256`) own the ciphers, so the crate would wire them rather than write crypto, and the remaining objection, AE-2 interoperability with other tools and the support load it brings, argues for default-off rather than for a ban (AE-1 and AE-2 are the two WinZip AES entry formats; AE-2 leaves out the CRC-32). Today `CompressionOptions::validate_for_format` in `src/options.rs` refuses any password with "encrypted creation for {:?} is not supported (MADR-0027); password must be None", and `ZipWriter::create` in `src/ffi/zip_writer.rs` and the libarchive writer refuse again at their own boundaries. `CompressionOptions::password` is `#[deprecated(since = "0.5.0")]` with no removal date, and its note says the deprecation lifts when this opt-in ships. On 2026-09-01 the owner put the opt-in on hold; the ruling is MADR-0027's amendment of 2026-09-02 ("the opt-in work is PAUSED, not merely unscheduled") and a comment on ticket 2c54e53e, whose state is `blocked`. README states it plainly ("Encrypted creation is paused, and the facade refuses it meanwhile"), but the register entry OI-0081-006 still reads plain `OPEN` and does not mention the hold. Three things wait on this item: the deprecation above; Required Action 2 of OI-0081-002 (now archived as resolved), which deferred a 7z password setter to it; and DEF-005's encrypted-ZIP re-encryption caveat, which the owner ruled rejected on 2026-09-03 but which `docs/project/implementation-slice-checklists.md` still describes as coupled to this item. Required Action 1 names the design questions: the shape of the opt-in surface (for example a password plus algorithm on the ZIP and 7z creation builders, inert unless set), AES-256 as the default, and whether to expose AE-1 or AE-2 for ZIP; Required Action 4, reconciling the record chain, is done, since MADR-0007 and MADR-0022 are marked superseded in `docs/records/index.yaml`. One fact the register does not state: in this crate 7z creation goes through libarchive (`archive_write_set_format_7zip`), `sevenz-rust2`'s writer appears only in tests, and the `WriteBackend` enum has only `Zip` and `Libarchive` variants, so Required Action 2's "`sevenz-rust2` aes256 path" means adding a second 7z writer rather than setting a flag on the existing one. ZIP is the smaller half: `ZipWriter` already writes through the `zip` crate (`Cargo.toml` asks for `2.2`, which the dev host resolves to 2.4.2; the lockfile is not tracked), and `zip/aes-crypto` is already pulled in by the `zip-crypto` feature for reading. While the item is paused users cannot produce password-protected archives with this library, but nothing is broken, because the refusal is documented and deliberate. It is type 3 because the owner's hold, not a missing decision, is what stops it: the design questions are real, but nobody is asked to answer them while the work is paused. Done means the three Verification boxes of OI-0081-006: opt-in encrypted ZIP creation and opt-in encrypted 7z creation each round-trip, and a creation without the opt-in still refuses any password exactly as MADR-0027 established.

### Options

- **Wait for the owner to lift the hold** (source: MADR-0027 amendment of 2026-09-02; ticket 2c54e53e comment of 2026-09-02). No effort and no blast radius; MADR-0027 says it needs no further amendment if the hold lifts, because the 2026-07-20 decision still governs. The deprecation and the two older items stay parked.
- **Clear it here, ZIP only first** (source: OI-0081-006 Required Actions 1-3; the ZIP-first split is proposed by reopen). Needs the owner's answers on the opt-in surface, the default algorithm and AE-1 versus AE-2, then wiring `zip` AES in `ZipWriter`, letting `validate_for_format` pass an opted-in ZIP password, lifting the deprecation, and writing the AE-2 caveat. Effort: moderate; it adds public API to the option types, which is reversible only until a release. Record: an amendment to MADR-0027 or a new record for the opt-in shape. It contradicts the hold, so it needs the owner first.
- **Clear it here, ZIP and 7z** (source: OI-0081-006 Required Action 2). As above, plus a `sevenz-rust2` write path for encrypted 7z beside libarchive's 7z writer: a second write backend for one format, a new `WriteBackend` arm, and a change to the `sevenzip` feature, which Cargo.toml describes as read-only today. Larger effort and blast radius than the ZIP half.
- **Return to a permanent rejection** (proposed by reopen). A MADR-0027 amendment reverting the 2026-07-20 reversal, OI-0081-006 closed, and the password setter either un-deprecated with a permanent note or removed. Effort: small; reversible by another amendment. It contradicts the owner's 2026-07-20 reasoning, which the 2026-09-02 amendment says still stands ("This is a pause, not a second reversal").

### Evidence

- docs/project/open-issues.md#OI-0081-006: `- **Status:** OPEN`; three Verification boxes unticked
- docs/records/MADR-0027-reject-encrypted-archive-creation.md: `## Amendment (2026-07-20, owner decision)` and `## Amendment (2026-09-02, owner ruling — the opt-in work is PAUSED, not merely unscheduled)`
- src/options.rs `validate_for_format`: "encrypted creation for {:?} is not supported (MADR-0027); password must be None"
- src/options.rs `CompressionOptions::password`: `#[deprecated(since = "0.5.0", note = "... No removal date — the deprecation lifts when the opt-in of OI-0081-006 ships.")]`
- src/ffi/zip_writer.rs: "Encrypted ZIP creation is not supported by this library."
- Cargo.toml: `zip-crypto = ["zip/aes-crypto", "zip-read"]`; comment "7z *creation* and *modification* go through libarchive (`archive_write_set_format_7zip`), not sevenz-rust2"
- src/creation.rs: the write backends are `WriteBackend::Zip` and `WriteBackend::Libarchive` only
- ticket 2c54e53e (state blocked), comment 2026-09-02: "Owner ruling 2026-09-01, recorded here 2026-09-02: this ticket is ON HOLD."
- README.md: "Encrypted creation is paused, and the facade refuses it meanwhile."
- docs/project/implementation-slice-checklists.md Slice 3: "Shipping the capability behind an explicit opt-in is deferred to OI-0081-006 (OPEN)."
- docs/records/index.yaml: MADR-0007 and MADR-0022 `status: superseded`

## Record a release-gate run on a Linux host so Linux can be called verified

- **Type:** 3
- **Verified:** yes — gated register or approved baseline (docs/architecture/mvp-scope.md, docs/project/intake.md); re-checked against the tree on 2026-10-18
- **Blocked by:** A Linux host or container on which the owner runs `scripts/release-gate.sh` and commits the record under `docs/verification/` (AD-0070 condition 2) — deferred by the owner's 2026-09-03 instruction to hold work that needs a non-macOS host until called for; the gate's machine-specific default artifacts path (ticket cb344fde) must be overridden with `--artifacts` or fixed before such a run.
- **Sources:** ticgit:0feec95e-136d-4a75-ba91-5adf9f2f5c32, docs/architecture/mvp-scope.md (Platform Status: Linux), docs/project/intake.md (Explicit Non-Goals: Windows/Linux production-grade support)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-25

### Description

Linux has never been verified for this crate in the sense the project itself defines: no record under `docs/verification/` was produced on a Linux host. `docs/architecture/mvp-scope.md` therefore rates Linux "Unverified — no verification record", and `docs/project/intake.md` keeps "Windows/Linux production-grade support" as an explicit non-goal for that reason. The only records are four macOS runs from 2026-09-03. Producing a Linux one needs a Linux machine or container that this development host cannot stand in for, and the owner has deferred work that needs a non-macOS host until the owner calls for it.

### Background

AD-0070 (architecture decision record "CI means recorded per-platform verification, not a hosted service", accepted 2026-09-03 as an owner ruling) defines a platform as release-verified only when a record exists under `docs/verification/` whose fingerprint matches the released commit and shows the gate's lanes green on that platform. Of its four conditions, condition 2 ("Observing host") is the one a script cannot satisfy: a macOS run cannot observe Linux behaviour. `docs/verification/` holds four records, all macOS (`2026-09-03-*-macos.md`), and each one ends with "Linux test run — **not runnable on this host.** Needs a Linux host or container (AD-0070)." `scripts/release-gate.sh` is the committed recipe; it names the host kind from `uname -s`, so the same script run on a Linux host would make that run the Linux one, while its separate `check-linux-musl` lane is only a cross-compile check, parked pre-v2 under OI-0080-001 (an open-issues entry in `docs/project/open-issues.md`). Ticket cb344fde (open) records why the gate does not travel as it is: with no `--artifacts` argument it creates its log directory under `/Volumes/Temp/claude/gate/`, which does not exist on another host, so a Linux run has to pass `--artifacts` or the default has to change first. Linux-specific code exists and is exactly what such a run would observe: the UnRAR `wchar_t` width, handled by the `RarWchar` alias in `src/ffi/unrar.rs` (IG-020-003 — a legacy review-disposition record under `docs/records/` — reopened and fixed in Review 0080); the `pthread` link directive `build.rs` emits only when the target OS is `linux` or `android`; libarchive discovery through pkg-config; and non-UTF-8 file names, which `docs/CAPABILITY_MATRIX.md` notes Linux filesystems accept and macOS APFS rejects. The product position, recorded in `docs/API_REFERENCE.md`, is that "Windows, macOS and Linux are all first-class native targets (owner directive, 2026-07-17)". The working position is narrower: since 2026-09-03 work that needs a non-macOS host waits for the owner's call, and OI-0080-001 records that a Linux container tool is installed on the development machine and that "its use is deferred by owner ruling 2026-09-03". Several user-facing pages still call Linux tested — `docs/USER_MANUAL.md` ("- Linux: tested"), `docs/GETTING_STARTED.md` ("macOS and Linux are tested") and `manual/reference/operator/en/build-environment.md` ("macOS and Linux are the tested platforms.") — which ticket 595ea346 (open) records as drift; `README.md`, `Limitations.md` and `docs/CAPABILITY_MATRIX.md` already say Linux is unverified. Until a Linux record exists, every Linux cell in the capability matrix stays "untested", and a Linux-only defect in the paths above can only surface from a downstream user. It is type 3 because the prerequisite sits outside the repository: a host that can observe Linux, and the owner's call to lift the 2026-09-03 deferral. Done means a `docs/verification/<date>-<sha>-linux.md` record produced by the release gate on a Linux host with every lane's native exit status, after which mvp-scope's Platform Status row, the intake non-goal's stated reason and the pages that call Linux tested can cite it.

### Options

- **Wait for the owner's call** (source: owner instruction of 2026-09-03, recorded in `docs/project/open-issues.md` OI-0080-001 and in `docs/backlog.md`'s platform entries). No effort now. Linux stays "Unverified", which mvp-scope, README and `Limitations.md` already say; the stale "tested" pages on ticket 595ea346 can be corrected without a run.
- **Run the gate in a Linux container on the development machine** (source: `docs/verification/2026-09-03-7120dee-macos.md`, "Needs a Linux host or container"; OI-0080-001, container tool installed, use deferred). Lowest hardware cost. Needs the deferral lifted, an image with libarchive development files, pkg-config and a C/C++ toolchain, and the `--artifacts` override; the record's own wording already treats a container as an observing Linux host.
- **Run the gate on a separate Linux machine** (source: AD-0070, "on machines they control"). Same record, with a real kernel and filesystem behind it; needs such a machine and the same `--artifacts` override.
- **Descope Linux to supported-but-unverified** (proposed by reopen). Record that no Linux run is planned. This conflicts with the 2026-07-17 directive that all three platforms are first-class, so it would need that directive revisited by the owner.

Clearing it from this repository alone is not possible: a macOS run cannot satisfy AD-0070's observing-host condition for Linux.

### Evidence

- docs/architecture/mvp-scope.md Platform Status: "Linux (x86_64) | Unverified — no verification record"
- docs/project/intake.md Explicit Non-Goals: "Windows/Linux production-grade support (macOS is primary target)" and "no verification record exists under `docs/verification/` for a Linux host, per AD-0070"
- docs/records/AD-0070-ci-means-recorded-per-platform-verification.md: "2. **Observing host.** It runs on a host that can actually observe `P`."
- docs/verification/: 2026-09-03-32b19be-macos.md, 2026-09-03-7120dee-macos.md, 2026-09-03-905628d-macos.md, 2026-09-03-f89c938-macos.md
- docs/verification/2026-09-03-7120dee-macos.md: "Linux test run — **not runnable on this host.** Needs a Linux host or container (AD-0070)."
- scripts/release-gate.sh: `artifacts="/Volumes/Temp/claude/gate/release-${today}-${short_sha}-${run_id}"` and the `uname -s` host-kind switch
- scripts/release-gate.sh: "`check-linux-musl` — not run (OI-0080-001 parked pre-v2)."
- docs/project/open-issues.md OI-0080-001: "OrbStack is installed on this machine and its use is deferred by owner ruling 2026-09-03."
- docs/API_REFERENCE.md: "Windows, macOS and Linux are all first-class native targets (owner directive, 2026-07-17)"
- build.rs: `if target_os == "linux" || target_os == "android" { println!("cargo:rustc-link-lib=dylib=pthread"); }`
- docs/CAPABILITY_MATRIX.md: "no verification run has ever been recorded on Linux"; "Non-UTF-8 entry names on disk | Linux ✅ / macOS ❌"
- docs/USER_MANUAL.md: "- Linux: tested"; docs/GETTING_STARTED.md: "macOS and Linux are tested"
- ticket cb344fde (open; release gate's default artifacts path is machine-specific)
- ticket 595ea346 (open; pages that call Linux tested)

## Remove the legacy `Archive` facade and the `v2-api` feature flag (AD-0053 D2 migration step 4)

- **Type:** 3
- **Verified:** yes — follow-up a design change record (DCR) calls for; checked undone against the tree on 2026-10-18
- **Blocked by:** Ticket 7dd69d12 (five `Archive` methods with no v2 counterpart: add them to the v2 handles or record that each is deliberately not carried over), and a released version (0.5.0 per the CHANGELOG) that ships the `#[deprecated]` attributes first, since the deprecation and the removal must not ride one release.
- **Sources:** ticgit:3eb4c5dc-ae44-447e-8d1c-d1cd34aaad49, docs/records/DCR-004-oi-0076-004-v2-api-parity-and-drop-ownership.md (Migration / Follow-up), docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md (D2 migration step 4)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-25

### Description

AD-0053's plan for splitting the old monolithic `Archive` ends with removing the `Archive` facade, the `v2-api` feature flag and the internal `ArchiveMode` dispatch, leaving the typed `v2::ReadArchive`, `v2::WriteArchive` and `v2::ModifyArchive` handles as the only surface. The structural work that made removal possible landed on 2026-09-10, and 65 of `Archive`'s 70 public methods now carry `#[deprecated]`, but the removal itself has not been done. Five methods have no v2 counterpart (ticket 7dd69d12), and the deprecations have not shipped in any release yet. The ticket that tracked this remainder, 9448d81e, was closed as resolved with its removal criterion explicitly not done. At the owner's direction the 2026-11-18 /reopen run filed a new open ticket for the removal (the first ticket under Sources), filed blocked on the two prerequisites below; DCR-004 still names the closed ticket, which ticket 31869aec tracks.

### Background

AD-0053 (architecture decision record "Review 0068 Group D — design baseline for the remaining architectural pass") planned D2, the split of the monolithic `Archive` into `ReadArchive`, `WriteArchive` and `ModifyArchive`, in four migration steps; step 4 reads "In 0.4.0: remove `v2-api` feature flag; remove `Archive` enum; clean up internal mode dispatch (`ArchiveMode` enum can go too)." DCR-004 (design change record "v2-api typed-handle full parity + unified Drop ownership") added in its Migration / Follow-up section that the facade's best-effort Drop-finalize "is slated for removal with the facade in v0.4". Version 0.4.0 was released (tag v0.4.0; CHANGELOG entry dated 2026-08-17) with the facade, the flag and `ArchiveMode` intact, and the 2026-09-03 amendments to both DCR-004 and AD-0053 record that step 4 was not done and could not be done as written, because the v2 handles were then built by wrapping `Archive`. Step 3, turning `v2-api` on by default, landed on 2026-09-03. On 2026-09-10 ticket 9448d81e delivered the prerequisite structure: commit 5d1d6c7 split the backend enum into `ReadArchiveBackend` and `WriteArchiveBackend`, commit 015ad6c moved the implementation onto the crate-private `ArchiveState` so that `Archive` became `pub struct Archive { state: ArchiveState }` with one-line forwarders, and commit a4c51db deprecated 65 of the 70 methods (`since = "0.5.0"`), each naming its v2 replacement. That ticket's fourth criterion — "Only AFTER a deprecation cycle: remove `Archive` and the `v2-api` flag. Do not bundle the deprecation and the removal into one release." — was not done, and the ticket was closed as resolved with a final comment reading "REMAINING: criterion 4 only - remove Archive and the v2-api flag, after a deprecation cycle, and gated on 7dd69d. Out of scope by this ticket's own terms." Ticket 7dd69d12 (open) lists the five methods with no v2 counterpart — `open_sfx_with_limits`, `open_at_offset_with_limits`, `open_with_sfx_progress_and_limits`, `payload_access` and `commit_changes_with_warnings` — and states that 9448d81e's criterion 4 "cannot be honoured while five of Archive's methods are the only way to do something"; `src/archive/mode_split.rs` still has none of the five. The deprecations sit in the CHANGELOG's Unreleased section, which opens "This will be 0.5.0"; `Cargo.toml` still reads 0.4.0 and the newest tag is v0.4.0, so no released version carries them yet and the removal cannot land before the release after 0.5.0. Removing the flag is no longer a pure deletion: since AD-0058's feature split, `Cargo.toml` defines `v2-api = ["read", "integrity", "create", "modify"]` and the read-only release-gate profiles build without it, so making the v2 module unconditional would mean gating each handle on its own operation feature instead. The Cargo.toml comments were corrected on 2026-10-19 in 9dd4453: they now describe direct ArchiveState ownership, 65 deprecated facade methods, and the five methods without typed replacements. AD-0053's dated 2026-09-10 amendment still preserves the earlier statement that the facade carried no deprecations; that was overtaken later that day and is historical, rather than the current source state. Test, example and bench targets call the facade deliberately while it is supported, each behind an `#[allow(deprecated)]` (67 sites under `tests/`, `examples/` and `benches/` at 4c0705c, one more than at 4cadcef, and the count moves whenever a new test reaches a facade-only method) that would move or go with it. While the item stays open, the crate ships two public surfaces for every operation and keeps `ArchiveMode`, the facade's Drop-finalize and the flag alive, and AD-0053 keeps step 4 in its governed remainder, while the record itself still points at the closed ticket rather than the open one. It is type 3 because both prerequisites lie outside this item: ticket 7dd69d12 needs an owner decision (the backlog files it as type 2), and the deprecation release has to ship first. Done means `Archive`, the `v2-api` flag and `ArchiveMode` are removed in a breaking release that follows one carrying the deprecations, with AD-0053 and DCR-004 amended to record it.

### Options

- **Wait for both prerequisites, then remove in the next breaking release** (source: ticket 9448d81e, criterion 4; ticket 7dd69d12; AD-0053's 2026-09-10 amendment). The owner answers 7dd69d12 and cuts 0.5.0; the removal lands in the following breaking release (the timeline in `src/options.rs` already names 0.6.0 as its next removal stop). Work at that point: delete the facade and its forwarders, `ArchiveMode`, the facade Drop-finalize, the flag and its cfg sites, and migrate or remove the facade callers and their now-unnecessary `#[allow(deprecated)]` attributes; amend AD-0053 and DCR-004.
- **Remove the facade but keep `v2-api` as a feature** (proposed by reopen). Same prerequisites and timing, but avoids making the v2 module unconditional, which step 4 assumed was free and AD-0058's profiles made costly. Needs an AD-0053 amendment recording the narrower step 4.
- **Work around 7dd69d12 by shrinking the facade** (proposed by reopen). After 0.5.0 ships, remove the 65 deprecated forwarders and keep `Archive` only for the five methods that have no v2 spelling. Not blocked on 7dd69d12, still blocked on the release; leaves a second, much smaller surface and keeps `ArchiveState` construction paths for it. Needs an AD-0053 amendment.
- **Descope: keep the facade as a permanent deprecated compatibility layer** (proposed by reopen). An AD-0053 amendment withdrawing step 4; no code now and no dependency on either prerequisite. Cost: two public surfaces indefinitely, deprecation warnings with no removal behind them, and `ArchiveMode` and the facade Drop-finalize stay. Reversible by a later amendment.

Clearing it here is not available: removal cannot precede a released deprecation (ticket 9448d81e's own rule), and five methods would lose their only spelling.

### Evidence

- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md D2 step 4: "In 0.4.0: remove `v2-api` feature flag; remove `Archive` enum; clean up internal mode dispatch (`ArchiveMode` enum can go too)."
- AD-0053 2026-09-10 amendment: "Step 4 is now *possible* and is deliberately not taken here: `Archive` carries no `#[deprecated]` yet, and the ticket is explicit that the deprecation and the removal must not ride one release."
- docs/records/DCR-004-oi-0076-004-v2-api-parity-and-drop-ownership.md Migration / Follow-up: "slated for removal with the facade in v0.4"; 2026-09-03 amendment: "v0.4.0 shipped ... with the facade and its best-effort `Drop`-finalize intact."
- src/archive/facade.rs module doc: "Sixty-five of the seventy methods carry `#[deprecated]` naming the v2 handle and method that replaces them. **Five do not**"
- src/archive/facade.rs: `#[deprecated(since = "0.5.0", ...)]` on 65 methods; `pub struct Archive { state: ArchiveState }`
- src/archive/mode_split.rs: no payload_access, no *_with_limits constructors, no commit_changes_with_warnings
- src/archive.rs: `pub(crate) enum ArchiveMode` still present
- src/lib.rs: `pub use archive::Archive;` and `pub mod v2 { pub use crate::archive::mode_split::{ModifyArchive, ReadArchive, WriteArchive}; }`
- Cargo.toml: `version = "0.4.0"`; `v2-api = ["read", "integrity", "create", "modify"]`; comment "Removing it remains a separate migration decision."
- CHANGELOG.md: "## [Unreleased]" — "**This will be 0.5.0, and the bump is forced.**"; "### Deprecated" lists the 65 deprecations; newest git tag v0.4.0
- src/options.rs encapsulation timeline: "**0.6.0** — [`Self::new`] is removed"
- commits 5d1d6c7 (backend split), 015ad6c (ArchiveState extraction), a4c51db (deprecations), all 2026-09-10
- `#[allow(deprecated)]` under tests/, examples/, benches/: 66 occurrences at 4cadcef, 67 at 4c0705c (tests/consumed_volumes_test.rs added one for `payload_access`)
- ticket 9448d81e (closed resolved 2026-09-10; criterion 4, the removal, not done)
- ticket 7dd69d12 (open; the five methods with no v2 counterpart)

## Run the Windows output-identity check for archive creation on a Windows host

- **Type:** 3
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Blocked by:** An owner-invoked release-gate run on a Windows host, recorded under docs/verification/ per AD-0070, which the owner has deferred along with all non-macOS work; a full-feature run additionally waits on ticket 0fa86dc7 and OI-0065-001.
- **Sources:** ticgit:3b7bf0f4-e9aa-465e-9938-0f23e29fbabd, docs/project/open-issues.md#OI-0081-005 (Verification box)
- **First seen:** 2026-10-18
- **Last seen:** 2026-11-25

### Description

On Windows, archive creation recognises its own output file by the volume serial number and 64-bit file index that `GetFileInformationByHandle` reports, so that the output is refused as an input even under another name. That code, the `cfg(windows)` arm of `same_file_as_output` in `src/creation.rs`, has been in the tree since 2026-07-19 and has never been compiled or run anywhere. OI-0081-005's single Verification box — "Windows hard-link alias to the output is rejected (tested on Windows)" — needs a Windows test and a release-gate run on a Windows host recorded under `docs/verification/`, and the owner has deferred all Windows work.

### Background

OI-0081-005 ("Windows self-ingestion file identity") is an open-issues entry (OI) in `docs/project/open-issues.md`, from Review 0081 finding R0081-0032, about the guard that stops a create operation from reading the archive it is writing. Its Status reads "RESOLVED 2026-07-19 (implementation; runtime verification pending a recorded run on a Windows host under `docs/verification/` — OI-0065-001, AD-0070)", and ticket a2a683ee, which carried the implementation, is closed. The Windows arm declares its own `BY_HANDLE_FILE_INFORMATION` struct and a function-local `extern "system"` block for kernel32's `GetFileInformationByHandle`, mirroring the existing `rename_noclobber` pattern; the struct layout has to match Win32 exactly, and neither the layout nor the behaviour has been observed. The arm can be compiled from the macOS host: release-gate lane L6 (`check-windows-cfg`, a `cargo check --target x86_64-pc-windows-msvc` with the `read,zip-read,create,zip-write,external-rar-create` features) includes `create`, so it would type-check this code. L6 is off by default and owner-invoked only under the 2026-09-01 hold, and all four records in `docs/verification/` report it not run. Running the code needs a Windows host: AD-0070 ("CI means recorded per-platform verification, not a hosted service") makes an observing host one of its four conditions for coverage, and the project adopts no hosted CI. The wider Windows state is that the default-feature Windows build does not type-check (ticket 0fa86dc7, in the libarchive writer, a feature L6 does not enable), and that how libarchive is found on Windows is undecided (OI-0065-001, ticket 1340e934, blocked); OI-0065-001's Required Action 4 is the recorded Windows release-gate run this box would ride on. No Windows test for the behaviour exists either; the Unix analogue is missing too and is a separate, ready item in this backlog. The owner's standing instruction of 2026-09-03 is to leave Linux- and Windows-dependent issues until the owner calls for them, and the owner does not run cargo for platforms other than macOS on this host. The 2026-10-09 re-check (ticket d8f6b11a) left the box deliberately unticked as "unsatisfiable here". This is type 3 because the only thing that can satisfy the box is a run on a machine this project does not use without the owner. Done means a `#[cfg(windows)]` test that hard-links the output and asserts the refusal, run in a recorded Windows release-gate run (`docs/verification/<date>-<sha>-windows.md`), the box ticked with that record named, and OI-0081-005 moved to the archive.

### Options

- **Wait for the owner's Windows run** (source: OI-0081-005's Status; AD-0070; owner instruction of 2026-09-03). Prerequisite for a full gate run: ticket 0fa86dc7 and OI-0065-001. Effort now: none. Nothing changes; reversible.
- **Run only the compile lane** (source: OI-0065-001's 2026-09-03 update and `scripts/release-gate.sh` L6). Shows the arm type-checks, not that it works, so it does not satisfy the box; it is owner-invoked only and an agent must not enable it.
- **Narrow the Windows run to a feature profile without libarchive** (proposed by reopen). A Windows `cargo test` on `read,zip-read,create,zip-write` would exercise `same_file_as_output` without waiting for ticket 0fa86dc7 or OI-0065-001, since neither touches that profile. Still needs the owner and a Windows host; effort small once those exist; the recorded run would cover less than OI-0065-001's Required Action 4.
- **Descope** (proposed by reopen): restate the box as compile-only. It conflicts with the owner's directive that Windows is a first-class target, and the register's 2026-08-12 note calls the box load-bearing, so it is listed only for completeness.

### Evidence

- docs/project/open-issues.md — OI-0081-005 box: "- [ ] Windows hard-link alias to the output is rejected (tested on Windows)" with "Deliberately unticked 2026-08-12: load-bearing, not bookkeeping"
- docs/project/open-issues.md — OI-0081-005 Status: "all four records under `docs/verification/` report `check-windows-cfg` — not run, so the arm has still never been compiled anywhere"
- src/creation.rs — `#[cfg(windows)] fn same_file_as_output` with `#[link(name = "kernel32")] unsafe extern "system" { fn GetFileInformationByHandle(...) }`
- scripts/release-gate.sh — L6: `cargo check --target x86_64-pc-windows-msvc --no-default-features --features read,zip-read,create,zip-write,external-rar-create`, "OWNER-INVOKED ONLY"
- docs/verification/2026-09-03-905628d-macos.md — "`check-windows-cfg` — not run (owner-invoked only; 2026-09-01 hold)." and "Windows test run — **not runnable on this host.**"
- docs/records/AD-0070-ci-means-recorded-per-platform-verification.md — "Adopt no hosted CI."
- ticket a2a683ee (resolved) — "runtime verification pending Windows CI (OI-0065-001)"
- ticket 1340e934 (blocked) — Windows libarchive discovery (OI-0065-001)
- ticket 0fa86dc7 (new) — Windows build is broken in `src/ffi/libarchive_wrapper/writer.rs`

## Windows: RAR members with the read-only attribute fail to extract (OI-0002-001)

- **Current implementation:** Rust now keeps the writable staging handle open throughout decoding and installation. The path reopen described below was the one reviewed in September. The Windows read-only attribute and opt-out still need native verification.
- **Type:** 3
- **Verified:** yes — Review 0002 finding (R0002-0027), gate-accepted, user-routed track
- **Blocked by:** Platform and owner instruction: the defect is in a `cfg(not(unix))` branch that can be neither observed nor tested on the macOS host, and the owner's standing instruction defers non-macOS work (Windows platform work deferred 2026-09-05). It clears when the owner calls Windows work back in and a Windows host is available.
- **Sources:** ticgit:dbe6adc0-51c1-4d0f-815d-3aeda9c341de, docs/project/open-issues.md#OI-0002-001
- **First seen:** 2026-09-09
- **Last seen:** 2026-11-25

### Description

When the RAR backend extracts a member, `finalize_staged_file` in `src/ffi/wrapper.rs` reopens the staging file for reading and writing after UnRAR has written it. On Unix it first forces a writable mode and puts the archived mode back only when the caller asked to preserve permissions. The non-Unix branch does neither and ignores `preserve_permissions`, so on Windows a member whose archived attributes include read-only cannot be reopened, and the extraction fails after decompression has already succeeded. Turning `preserve_permissions` off does not help, because UnRAR applies the attribute before this function runs.

### Background

OI-0002-001 is an entry in `docs/project/open-issues.md` from Review 0002 (finding R0002-0027), filed on 2026-09-09 and routed by the owner as "track"; ticket dbe6adc0 carries it. It is the Windows counterpart of R0002-0026, which was fixed for Unix on 2026-09-09: same function, same cause, but only the Unix half could be observed on the macOS host where both were found. In the tree, the `#[cfg(unix)]` branch of `finalize_staged_file` captures the mode UnRAR applied, sets `0o600`, reopens, and reapplies `if preserve_permissions { applied } else { 0o600 }` through the handle before `sync_all`. The `#[cfg(not(unix))]` branch does `let _ = preserve_permissions;` and opens the file for read and write directly. The reopen exists so the function can stamp the current time when `preserve_times` is off and can flush data and metadata with `sync_all` before the caller renames the staging file into place. The register's impact statement: the extraction fails at `open_staged` with a permission-style I/O error that does not name the archived attribute, while the same archive extracts on Unix. Its Required Actions are to clear `FILE_ATTRIBUTE_READONLY` before the reopen (the staging file is a just-created temporary the crate owns), to restore it only under `preserve_permissions` so both platforms honour the opt-out the same way, to decide whether the restore goes before or after `sync_all` (the Windows attribute API works on paths, while the Unix mode is applied through the descriptor), and to add Windows coverage. Coverage has a fixture problem: `rar` must be able to read a file to archive it, so the Unix fixture `tests/fixtures/test_mode000.rar` was built by clearing the mode bits while granting read through an ACL (access control list) (`scripts/generate-rar-fixtures.sh`), and a Windows equivalent needs the read-only attribute set without blocking the archiver, which may need a different trick or a hand-built header. Nothing on the macOS host can exercise the non-Unix branch, observe the failure or run a test of the fix. The item is held by the owner's standing instruction to defer work that needs a non-macOS host and by the 2026-09-05 Windows deferral; OI-0065-001's libarchive hold is a different backend and does not cover this path. Windows remains a first-class target in the product sense (AD-0046), which is why the defect stays recorded rather than dropped. It is type 3 because both the platform and the owner's instruction stand between it and any change that could be verified. Done means the three Verification boxes of OI-0002-001: a read-only member extracts on Windows with `preserve_permissions(true)`; the same member extracts with `preserve_permissions(false)` and the installed file does not carry the attribute; and a Windows fixture exists with its construction recorded in `scripts/generate-rar-fixtures.sh`.

### Options

- **Wait for the owner to call Windows work back in** (source: ticket dbe6adc0; OI-0002-001 Status). No effort and no record. Windows users extracting such members keep getting a failure.
- **Clear it here without a Windows run** (source: OI-0002-001 Required Actions 1-3; the specific API is proposed by reopen). The change is confined to the `#[cfg(not(unix))]` branch of one function, for example clearing the read-only flag through `std::fs::Permissions::set_readonly(false)` before the reopen and restoring it under `preserve_permissions`. It could at most be type-checked here, and only through Windows-target work the owner has deferred; Required Action 4 (coverage) still needs a Windows host and a new fixture. Small and reversible, no record, but it runs against the standing instruction.
- **Document it and close for now** (proposed by reopen). Record the limitation in `Limitations.md` and close OI-0002-001 until Windows returns. Effort: small; reversible by re-opening. It leaves a known extraction failure on a target AD-0046 calls first-class.

### Evidence

- src/ffi/wrapper.rs `finalize_staged_file`: `#[cfg(not(unix))] let _ = preserve_permissions;` followed by `std::fs::OpenOptions::new().read(true).write(true).open(temp_path)`
- src/ffi/wrapper.rs `finalize_staged_file`, Unix branch: `if preserve_permissions { applied } else { 0o600 }`
- docs/project/open-issues.md#OI-0002-001 Status: "OPEN — Windows-only, and untestable on the machine this was found on."; three Verification boxes unticked
- tests/fixtures/test_mode000.rar and scripts/generate-rar-fixtures.sh (the Unix fixture, built through an ACL)
- ticket dbe6adc0 (state new): "Windows-only; filed rather than fixed per the standing instruction to defer non-macOS-dependent work."

## External WinRAR creator: staged output, an archive path-layout policy, and a layout test (OI-0076-006 remainder)

- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Blocked by:** The owner's 2026-09-01 ruling that both remaining items stay deferred while present exposure is zero, plus the standing owner deferral of Windows-dependent work. Either lifting clears it. The module also compiles on nothing on the macOS dev host, so the work could not be built or tested here in any case.
- **Sources:** ticgit:e69bb2e8-7fb9-4d1d-8d50-efcff1fb7e5d, docs/project/open-issues.md#OI-0076-006
- **First seen:** 2026-08-04
- **Last seen:** 2026-11-25

### Description

`RarCreator`, the optional Windows-only creator that drives an installed WinRAR `rar` binary, still lacks the three things OI-0076-006 requires. Required Action 1, how the output file is produced and installed, is not implemented; the comment at the install site says it is still owed, and the details are in OI-0076-006. It has no policy for which paths end up inside the archive, so stored names follow however the caller spelled its input paths. The Windows layout test the register names does not exist. The shell-out hardening delivered by ticket 642488a0 is in place; these three items are what remain, and the owner has deferred them.

### Background

OI-0076-006 is an entry in `docs/project/open-issues.md` raised by Review 0076 as findings R0076-0072 (how the output file is produced) and R0076-0073 (which paths end up in the archive), against `RarCreator` in `src/external/rar.rs` and its helper modules under `src/external/rar/`. The module is compiled only under `cfg(all(target_os = "windows", feature = "external-rar-create"))`; the feature is off by default, is excluded from the `full` aggregate by AD-0058 (architecture decision record 0058, the Cargo feature split), and nothing inside the crate calls it, so nothing on the macOS dev host compiles it. RAR creation is not part of `Archive::create`; this is an opt-in escape hatch that shells out to a separately installed binary. Ticket 642488a0, resolved on 2026-08-21, hardened that shell-out: arguments are a `Vec<OsString>` with a `--` sentinel and leading-dash paths re-rooted, arguments that cannot cross the process boundary are refused before spawning, passwords are redacted in every diagnostic, exit codes map to typed errors with an unknown code treated as failure, `BinaryNotFound` is distinct from the version errors, and `tests/external_rar_cli_contract.rs` drives a stub runner so none of this needs the proprietary binary. That ticket's acceptance criteria were quoting, exit codes and absence or version detection, so it never covered the register's two design items, which is why OI-0076-006 stayed OPEN, "narrowed 2026-08-21". Required Action 1 covers how the output file is produced and installed; the comment in `create_archive` (`src/external/rar/session.rs`) says it is still owed and calls it "the remaining half of OI-0076-006", and the register carries the detail. A 2026-08-27 analysis, now in `docs/backlog-archive.md`, recorded a constraint on building it: `rar` writes companion files for `-v`, `-rv` and `-rr`, so a single-file install would be wrong if any of those were ever emitted (`argv.rs` emits none today). Required Action 2 asks for a documented path-shaping policy; the request struct `AddArgv` in `src/external/rar/argv.rs` carries only `compression_flag`, `password`, `recurse`, `output` and `entries`, no `-ep` or `-ep1` switch is emitted, and no working directory is chosen. The same analysis found that `-ep1` would store paths relative to the named base, matching the native creator, with the caveat that WinRAR documents `-ep1` as ignored when a path contains wildcards. Required Action 3 asks for `tests/integration/external_rar_layout.rs`, a Windows-gated layout test, which does not exist; the contract test is binary-free by design and cannot observe layout, and the module's own test module does not compile yet (ticket 883f0f6a). On 2026-09-01 the owner ruled both design items deferred at unchanged priority because present exposure is zero, and the owner's later deferral of all Windows-dependent work holds them too. The register entry still reads OPEN with all three Verification boxes unticked and does not record that ruling in its own body; only the register's 2026-09-02 preamble says the holes are open "by an owner deferral ruling rather than by oversight". Its earlier ticket is resolved; at the owner's direction the 2026-11-18 /reopen run filed a new open ticket for the remaining work (the first ticket under Sources), filed blocked on the deferral below. OI-0076-006 itself does not name that ticket yet, which ticket 3d5ebbb6 tracks. Done means the three OI-0076-006 boxes are ticked: output staging and installation in place, a documented layout policy, and a layout regression test on a Windows run with a real `rar`.

### Options

- **Wait for the owner to lift the deferral** (source: owner ruling of 2026-09-01, recorded in `docs/backlog-archive.md`; the standing deferral of Windows work). No effort and nothing else changes. The register keeps an OPEN entry whose only named ticket is closed.
- **Clear it here** (source: OI-0076-006 Required Actions 1-3; specifics from the 2026-08-27 analysis). Required Action 1: implement the output staging and installation the register describes, keeping the analysis's constraint about `-v`/`-rv`/`-rr` companion files. Required Action 2: emit `-ep1` (two argument-vector elements, no type change) and write the layout promise down, either as a dated note on OI-0076-006 or as a record. Required Action 3: a Windows-gated test that needs a real `rar`. Blast radius is confined to `src/external/rar/` and its tests. But none of it can be compiled or run on the macOS host, new tests in the module wait on ticket 883f0f6a, and it runs against the 2026-09-01 ruling and the Windows deferral.
- **Record the deferral and park it** (proposed by reopen). Add a dated update to OI-0076-006 recording the 2026-09-01 ruling, and optionally that both items are accepted while `external-rar-create` stays off by default and the crate is unpublished. Effort: one register edit; reversible; no code change. It makes the register say why the item is open without closing it.

### Evidence

- docs/project/open-issues.md#OI-0076-006 Status: "OPEN, narrowed 2026-08-21" — "neither of the two holes this entry names is closed"; all three Verification boxes unticked
- src/external/rar/session.rs `create_archive`: comment naming the output-install step as "tracked as the remaining half of OI-0076-006"
- src/external/rar/argv.rs: `pub struct AddArgv<'a>` with fields `compression_flag`, `password`, `recurse`, `output`, `entries`; no `-ep`/`-ep1` anywhere under src/external/
- tests/integration/external_rar_layout.rs: absent; tests/external_rar_cli_contract.rs: the stub-runner contract lane
- src/lib.rs: `#[cfg(all(target_os = "windows", feature = "external-rar-create"))] pub mod external;`
- Cargo.toml: `external-rar-create = ["create"]`, absent from `default` and from `full`
- ticket 642488a0 (resolved), closing comment 2026-08-20: "Hardened and closed 2026-08-21, fallback included."
- docs/backlog-archive.md, entry "External RAR creator design hardening — partial": "Owner ruling, 2026-09-01 — both remaining items stay deferred, priority unchanged"
- docs/project/implementation-slice-checklists.md, Slice 3: "Two design holes remain tracked as OI-0076-006; the **code path** shipped."

## Windows: a real file identity for the read-handle binding, or a recorded decision to keep length only

- **Type:** 3
- **Verified:** yes — 2026-09-13, from the ticket
- **Blocked by:** Stable `std` exposes no Windows file-identity accessor (`windows_by_handle` is still unstable), and the owner deferred Windows-target work on 2026-09-01, to be triggered explicitly by the owner.
- **Sources:** ticgit:101349cb-dff1-4709-8011-5074287d8bf0, docs/project/open-issues.md#OI-0001-002
- **First seen:** 2026-09-13
- **Last seen:** 2026-11-25

### Description

The read-handle identity binding that landed for OI-0001-002 uses device, inode and length on Unix but only the file length on other platforms, so on Windows it is weaker than on Unix. What is owed is either a real Windows file identity or a recorded decision that length is as far as it goes, and why. Details are in the ticket.

### Background

The binding is `FileIdentity` in `src/fs_identity.rs`, introduced for OI-0001-002 (the open-issues entry on listing-drift guards) under DCR-014, the design change record that binds a read handle to the archive file's identity. Off Unix it is the same degradation the older open-time guard `ReadFileIdentity` in `src/archive.rs` already documents, and the RAR backend previously had no such check there at all, so the binding is a net improvement rather than a regression. Windows is a first-class target for this crate (AD-0046), which is why the gap is tracked rather than left as a rustdoc note. Stable `std` has no inode equivalent on Windows: `volume_serial_number()` and `file_index()`, which together are the identity wanted, are still behind the unstable `windows_by_handle` feature. The owner deferred Windows-target work on 2026-09-01 and will trigger it explicitly, and the ticket is filed to be picked up with the Windows lane rather than to force it open. Done means one of the ticket's two acceptance routes, with the rustdoc in `src/fs_identity.rs` matching the code.

_Held at its pre-2026-10-16 level of detail under the owner's security ruling; the ticket carries the rest._

### Options

- **Wait for stable `std`** (source: the previous entry's blocker). Cleared when `windows_by_handle` stabilises; it is still unstable in the stable toolchain on the dev host (rustc 1.99.1). No effort, no record.
- **A real Windows identity now, through a direct OS call** (source: ticket 101349cb). It needs a new dependency and new unsafe code on a target the owner has deferred, and a Windows run to verify it, including that an untouched archive is not refused. Moderate effort; reversible.
- **Record a decision that length is accepted off Unix** (source: ticket 101349cb). A record under `docs/records/`, registered in `index.yaml`, naming what remains as the defence, plus `FileIdentity`'s rustdoc changed from "not yet" to "accepted". Small effort, can be written on macOS, reversible by a later record; the call is the owner's.

### Evidence

- src/fs_identity.rs, `FileIdentity` rustdoc, "What it is, and where it degrades": Unix `(dev, ino)` plus length; elsewhere the byte length alone
- docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md (index status active)
- local stable toolchain std source (rustc 1.99.1, 2026-10-13), `std/src/os/windows/fs.rs`: `#[unstable(feature = "windows_by_handle", issue = "63010")] fn volume_serial_number` and `fn file_index`
- ticket 101349cb (state blocked): "Owner ruling 2026-09-01: Windows-target work stays deferred and the owner will trigger it explicitly."

## Overwriting extraction on Windows reports failure after the file is already installed

- **Type:** 3
- **Verified:** no — un-gated finding R0003-0005 in reviews/0003.md (Review 0003, a static review completed 2026-10-25; indy-review-gate has not processed it)
- **Blocked by:** the owner's standing hold on Windows and Linux work (Windows work on hold since 2026-09-01; non-macOS work deferred 2026-09-03), and a Windows host on which to reproduce the failure and verify the fix
- **Sources:** ticgit:14ae521e-deab-4c16-96c3-19764d587243, reviews/0003.md#R0003-0005
- **First seen:** 2026-11-18
- **Last seen:** 2026-11-25

### Description

When extraction is asked to overwrite an existing destination file, the shared atomic writer (`AtomicOutputFile::commit` in `src/ffi/common.rs`) renames its temporary file over the destination and then calls `TempPath::keep()` on the temporary path to stop the temp file's delete-on-drop. After the rename, that temporary path no longer exists. On Windows the `tempfile` crate's `keep` runs `SetFileAttributesW` on the path it was given, which fails for a missing file. The caller therefore gets an `ArchiveError::io("keep", ...)` for an extraction that has in fact replaced the destination. On Unix `keep` does nothing platform-specific, so the sequence works there.

### Background

Review 0003 (a static review of the working tree, finished 2026-10-25; nothing in it was executed) raised this as R0003-0005. The sequence it criticises was introduced to close an earlier finding, R0002-0060, which replaced `std::mem::forget(temp_path)` with `temp_path.keep()` because `forget` leaked the path buffer once per overwritten entry. The code comment at the call site records that reasoning and says `wrapper.rs` already used `keep` for the same ownership transfer. The overwrite branch exists because the crate wants an atomic replace: on Unix `std::fs::rename` replaces atomically, and on Windows the crate's own `rename_with_overwrite` calls `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING`, so the destination is never deleted first. The non-overwrite branch uses `persist_noclobber` and is not affected.

The failure is a property of the locked dependency, not of this repository's own Windows code. `Cargo.lock` pins `tempfile` 3.23.0; the Windows implementation in the installed 3.27.0 source (`src/file/imp/windows.rs`) defines `keep(path)` as one `SetFileAttributesW(path, FILE_ATTRIBUTE_NORMAL)` call that returns the OS error on failure, and the review reports the same for 3.23.0. The same file's `persist(old_path, new_path, overwrite)` does the attribute change on the old path first and then the move, as one operation, which is why the reviewer proposes `persist`. The reviewer's patch for this finding (`reviews/0003.patch`, unapplied and unvalidated) touches `src/ffi/common.rs` only.

What stays broken while this is open: on Windows, any ZIP (and other backend) extraction that overwrites an existing file replaces the destination and then returns an error, so a caller that treats the error as "nothing happened" is wrong, and one that retries repeats the replacement. The parent-directory sync after the install is also skipped, because the function returns before it. Nothing on macOS or Linux is affected, which is also why the existing tests, run on macOS, cannot see it.

This is type 3 because the work is blocked from outside the code. The owner has put Windows work on hold (since 2026-09-01) and deferred all non-macOS-dependent work (2026-09-03), and the failure only appears in tempfile's Windows `keep` path, so it cannot be reproduced or the fix verified on the macOS development host. The project treats Windows, macOS and Linux as first-class targets (no cross-compilation before v2), so the finding is real work, only not workable now.

"Done" means: an overwrite extraction on Windows returns `Ok`, leaves exactly one file at the destination with the new bytes, leaves no temporary file behind on success or on failure of the rename, and a regression test that runs on Windows covers an overwrite of an existing file. Whatever replaces `rename_with_overwrite` plus `keep` must keep the property recorded in the code comment: a failure of the install must not leave a still-armed `TempPath` that would later unlink the destination.

### Options

- **Wait for the owner to lift the hold (proposed by reopen).** Who clears it: the owner, by calling Windows and Linux work back in. Effort now: none. Blast radius: none. Reversibility: not applicable. Record needed: none. Cost: Windows overwrite extraction stays wrong for as long as the hold lasts; the finding is dated 2026-10-25 and the hold has no stated end.
- **Land the platform-neutral code change on macOS and record the Windows verification as a residue (proposed by reopen, built on the review's recommendation).** Replace `rename_with_overwrite` followed by `keep` with `TempPath::persist(final_path)` (or the equivalent `NamedTempFile::persist`), keeping the overwrite semantics and the parent-sync that follows. This can be written and the Unix behaviour tested on macOS today; the Windows behaviour is unverified and is recorded as an open residue until a Windows host runs the overwrite test. Effort: one function in `src/ffi/common.rs` plus a test. Blast radius: the Unix path changes too, since `persist` replaces `rename`, and the crate's own `MoveFileExW` wrapper and its `WRITE_THROUGH` flag would no longer be used by this caller; whether `persist` keeps that write-through guarantee on Windows is not established. Reversibility: a single-commit revert. Record needed: likely an amendment to the note that replaced `mem::forget` (R0002-0060), possibly none. This conflicts with the owner's rule against Windows work unless the owner treats a macOS-tested change as outside the hold.
- **Descope the Windows part (proposed by reopen).** Record the Windows overwrite behaviour as a known limitation until Windows work resumes, and close the finding as tracked. Effort: documentation only. Blast radius: none in code. Reversibility: full. Record needed: a note in the platform-support documentation. Cost: a known incorrect error stays in the code.

The question to answer, by the owner: does the hold on Windows work cover a change that is written and unit-tested on macOS but only reasoned about for Windows?

### Evidence

- `src/ffi/common.rs`, `AtomicOutputFile::commit`: `let temp_path = inner.into_temp_path(); rename_with_overwrite(&temp_path, &final_path)?;` followed by `temp_path.keep().map_err(|e| ArchiveError::io("keep", final_path.clone(), e.error))?;`
- `src/ffi/common.rs`, `rename_with_overwrite` (Windows variant): `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`.
- `Cargo.lock`: `name = "tempfile"`, `version = "3.23.0"`.
- tempfile `src/file/imp/windows.rs` (3.27.0 read locally): `pub fn keep(path: &Path)` calls `SetFileAttributesW(path_w.as_ptr(), FILE_ATTRIBUTE_NORMAL)`; `pub fn persist(old_path, new_path, overwrite)` sets the attribute on the old path and then moves.
- Earlier finding: R0002-0060 (`mem::forget` replaced by `keep`), cited in the code comment.
- Owner holds: Windows work on hold since 2026-09-01; non-macOS work deferred 2026-09-03.

## RAR passwords with non-ASCII characters may be misread on Windows

- **Type:** 3
- **Verified:** no — un-gated finding R0003-0025 in reviews/0003.md (Review 0003, a static review completed 2026-10-25; indy-review-gate has not processed it)
- **Blocked by:** the owner's standing hold on Windows and Linux work (Windows work on hold since 2026-09-01; non-macOS work deferred 2026-09-03), and a Windows host on which to reproduce and verify
- **Sources:** ticgit:7cedc05d-dabf-489b-b644-44155fef2d3e, reviews/0003.md#R0003-0025
- **First seen:** 2026-11-18
- **Last seen:** 2026-11-25

### Description

The crate stores RAR passwords as UTF-8 and hands them to UnRAR, the vendored RAR library, as narrow (byte-string) C strings: `RARSetPassword` after open, and the `UCM_NEEDPASSWORD` callback during open. On Windows, UnRAR turns such a byte string into wide characters with `MultiByteToWideChar(CP_ACP, ...)`, the system's ANSI code page, which is not UTF-8 on most installations. The bytes of a character like `é` are then read as two characters of the ANSI page, the derived key is wrong, and a correct password is rejected. The wide-password callback `UCM_NEEDPASSWORDW` is deliberately left unanswered, so the correct UTF-16 route is unused.

### Background

Review 0003 is a static review of the working tree completed 2026-10-25; nothing in it was executed and `indy-review-gate` has not processed it, so this finding has no ticket. It records that decision AD-0042 (an architecture decision record: `password_as_str` returns a `Result` and rejects non-UTF-8 passwords) fixed UTF-8 as the public password contract, and says the finding preserves that contract: the fault is the assumption that UnRAR's narrow API consumes UTF-8. `open_with_password` in `src/ffi/wrapper.rs` passes the password to `RAROpenArchiveEx` through the handle callback, so header-encrypted archives work, and then calls `RARSetPassword(archive.handle, c_password.as_ptr())` for data-only-encrypted archives. In the vendored `src/ffi/native/unrar/dll.cpp`, `RARSetPassword` calls `CharToWide`, and in `unicode.cpp` that function uses `MultiByteToWideChar(CP_ACP, ...)` on Windows. The callback's own comment explains why the wide request is declined: the SDK asks wide-first, falls through to the narrow request when the wide buffer is empty, and the trampoline avoids `wchar_t` width differences between platforms (two bytes on Windows, four elsewhere). That choice routes every password through the narrow conversion. On macOS, `CharToWide` uses `UtfToWide`, so UTF-8 is read correctly, which is why the host the crate is developed on does not show the problem. Linux uses `mbsrtowcs` under the process locale, and the crate never calls `setlocale` (a comment in the same file says so), so whether a UTF-8 password survives there depends on the host program's locale; that is a separate, untested question, and the finding is about Windows only. The owner's hold on Windows work (since 2026-09-01) and the deferral of non-macOS work (2026-09-03) apply, and the fix cannot be observed without a Windows host and a RAR archive made with a non-ASCII password under a non-UTF-8 ANSI code page; those are the reasons this item is Type 3. Done means a non-ASCII password opens an encrypted RAR on Windows under a non-UTF-8 ANSI page (for example CP1252), shown by a test that runs there, with the macOS and Linux behaviour unchanged.

### Options

1. Wait (source: owner holds). The owner lifts the Windows hold, or a Windows host becomes available. Cost: none now; until then non-ASCII passwords can fail on Windows machines with a non-UTF-8 ANSI page. Reversible; no record needed.
2. Answer the wide callback with UTF-16 on Windows, keep the narrow path elsewhere (source: reviews/0003.md#R0003-0025 recommendation). In `unrar_handle_callback`, answer `UCM_NEEDPASSWORDW` with the password converted to UTF-16 and NUL-terminated, within the buffer size the SDK passes in, and stop calling the narrow `RARSetPassword` on Windows (it would set an incompatible value); non-Windows builds keep today's behaviour. Touches `wrapper.rs` (`open_with_password`, the callback, the password field in the context) behind `cfg(windows)`. Unknown until tested: whether the data-only-encrypted case, which today relies on `RARSetPassword`, can be served through the callback, since the SDK may not ask for a password for it before extraction; this needs a Windows run.
3. Work around in the library's public layer (proposed by reopen). Convert the password to the ANSI page's bytes on Windows with the Windows API before the narrow call. It keeps the C interface, but fails for passwords whose characters the ANSI page cannot represent, which the UTF-16 route handles.
4. Descope (proposed by reopen). Document on the password option that non-ASCII RAR passwords are unsupported on Windows hosts whose ANSI page is not UTF-8, and leave the fix for when Windows work resumes. No code risk; the limitation stays.
5. Clear it here (proposed by reopen). Not available on the macOS host: neither the build nor the conversion function runs here, and a change could be type-checked only by building with the Windows target, which the project has ruled out before version 2 (no cross-compilation).

An open point for the owner when Windows work resumes: whether to give the Linux locale question the same treatment.

### Evidence

- `src/ffi/wrapper.rs`, `open_with_password`: `RARSetPassword(archive.handle, c_password.as_ptr());` after `CString::new(password)`; `unrar_handle_callback`: the `UCM_NEEDPASSWORD` branch copying `password.as_bytes_with_nul()` into the narrow buffer, and the comment "`UCM_NEEDPASSWORDW` is deliberately not answered".
- `src/ffi/native/unrar/dll.cpp`, `RARSetPassword`: `CharToWide(Password,PasswordW,ASIZE(PasswordW));`.
- `src/ffi/native/unrar/unicode.cpp`, `CharToWide`: `#ifdef _WIN_ALL ... MultiByteToWideChar(CP_ACP,0,Src,-1,Dest,(int)DestSize)`, `#elif defined(_APPLE) UtfToWide(...)`, `#elif defined(MBFUNCTIONS) ... mbsrtowcs`.
- `src/ffi/native/unrar/arcread.cpp`, `RequestArcPassword`: asks `UCM_NEEDPASSWORDW`, then `UCM_NEEDPASSWORD` and `CharToWide` when the wide buffer is empty.
- `docs/records/AD-0042-password-as-str-returns-result-on-non-utf8.md` (UTF-8 public contract).
- `reviews/0003.md`, R0003-0025.
