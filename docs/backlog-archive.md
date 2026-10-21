---
type: Reference
title: "Backlog — Archive"
description: "Discharged backlog entries moved verbatim out of docs/backlog.md, kept for audit and historical context."
tags: [project-control]
generated:
  by: codex/gpt-6
  at: 2026-10-21T20:37:53Z
status: deprecated
---

# Backlog — Archive

Discharged entries moved verbatim from [`backlog.md`](backlog.md) on 2026-09-13. Bodies are unchanged.

`backlog.md` had grown a `## Closed since the previous run` section holding 43 entries in
3087 lines — 81% of the file. That section was never part of `/reopen`'s contract, which
specifies only upsert and remove; it was invented to work around `open-issues.md`'s "entries stay"
header, which made the removal condition unsatisfiable. With that header replaced, discharged
entries have somewhere to go.

**11 entries did not come here.** They were owned by still-open TicGit tickets and were
restored to the live `## Type N` sections instead — being filed under "Closed" was a mis-filing, and
archiving them would have turned it into a disappearance.

One thing was promoted out of this archive rather than into it: the 2026-09-05 owner ruling that
`docs/investigation/` staleness is permanently out of scan scope. That is a standing instruction for
future `/reopen` runs, not history, so it lives in the repo `CLAUDE.md`. Its originating entry is
below, unchanged.

Do not add open work here.

---

### `ArchiveEntryBuilder` can violate entry-kind invariants (OI-0001-005)
- **Type:** 3
- **Verified:** yes — Review 0001 finding (R0001-0043), gate-accepted, user-routed track
- **Blocked by:** the v0.4 breaking-change window — this is the same public surface as OI-0076-005
  and OI-0081-002 (ticgit `165103b8`), and three separate passes over it would be three separate
  breaking changes
- **Blocker corrected 2026-09-02 — the line above is kept as written and is now false.** The v0.4
  breaking-change window **closed**: 0.4.0 released 2026-08-17 (`CHANGELOG.md`). The **0.5.0 window
  is open and in use** — `CHANGELOG.md`'s `[Unreleased]` opens "This will be 0.5.0, and the bump is
  forced", `Cargo.toml` is still at 0.4.0, and five `!` commits landed into that window in the last
  two days (`d952c59`, `804c005`, `8c2d982`, `246c131`, `5a0c035`). This entry was waiting for a
  window that had closed while missing one that is open. The sequencing half of the blocker is dead
  too, and by events rather than by re-reading: OI-0081-002 / `165103b8` closed 2026-08-21 and
  OI-0076-005 / `479aa5b8` closed 2026-09-01, both without the builder, so "land all three together"
  can no longer happen. Most of the work has meanwhile landed additively: `build_checked()` and
  `entry_kind_violation` in `src/entry.rs` enforce empty-path, Directory-carries-no-size /
  compressed_size / link_target, Symlink and HardLink must carry a link target, and File carries
  none — the second branch of this entry's own acceptance criterion — and the kind-specific `file` /
  `dir_at` / `symlink_at` / `hardlink_at` entry points plus their fallible `try_*` forms all exist,
  with `[Unreleased]` already advertising `.build_checked()` as the migration. **Not covered:** the
  CRC invariant this entry and Required Action 1 both name — `entry_kind_violation` never inspects
  `crc32`, so `dir_at(..).crc32(x).build_checked()` still succeeds — and plain `build()` remains
  deliberately unchecked behind roughly 101 call sites. So what survives is a scope question, not a
  calendar one; ticket `deff990a`'s acceptance criteria still read "landed alongside OI-0076-005 and
  OI-0081-002" and cannot be met as written. Re-filing this entry out of Type 3 is deliberately not
  done here — that is the owner's call, and it is recorded so the next pass does not re-derive it.
- **Sources:** docs/project/open-issues.md#OI-0001-005, reviews/reviewed/0001.md#R0001-0043, ticgit:deff990a
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-17
- **Description:** Every setter is available for every entry kind and `build` performs no
  validation, so the advertised builder API returns a `Directory` carrying a payload size and CRC,
  or a `File` carrying a link target. Wanted: kind-specific builders, or a fallible `build`.
- **Background:** Medium severity. The builder (R0075-0078) enforces only the
  `permissions & !0o7777 == 0` mask (R0075-0079). Downstream code that matches on `entry_type` and
  trusts the kind-appropriate fields can be handed a contradiction by a caller who did nothing
  unusual.

- **Re-typed 2026-09-04 — Type 3 to Type 2.** The blocker named above is not what is holding this;
  a decision is. Both remaining items are breaking changes to `src/entry.rs` and both are
  scheduled to ride the same pass as ticgit `c1296744`'s field demotion, whose sequencing note
  forbids moving the same construction sites twice. That is a coupling to be decided, not an
  external prerequisite to wait on.

---


- **RULED 2026-09-05 by the owner — make it fallible. Now Type 1.** `ArchiveEntryBuilder::build()`
  becomes `-> Result<ArchiveEntry>`, in the owner's words: "a large job, but worth doing." The
  decision-free half rides along — `entry_kind_violation` is extended to reject a `crc32` on kinds
  that cannot carry one, Directory at minimum. Consequences accepted with the ruling: roughly 104
  `.build()` call sites must handle the `Result`, and
  `build_stays_unchecked_so_existing_call_sites_keep_behaving` pins the old behaviour and has to
  be rewritten rather than kept. The sequencing note on ticgit `c1296744` still governs — this
  rides the same pass as the field demotion so the construction sites move once, not twice.

- **Re-filed 2026-09-10 — Type 3 to Type 1, and the ticket to work is `c1296744`, not `deff990a`.**
  The `- **Type:** 3` line above and the 2026-09-04 re-typing to Type 2 are both left as written and
  are both superseded. Nothing here is blocked and nothing is undecided: the 2026-09-05 ruling
  settled the one open question. The entry's own ticket `deff990a` is **closed as a duplicate** —
  the 2026-09-03 owner ruling folded its remainder into `c1296744` rather than take a second
  breaking pass over `src/entry.rs` in one release, so an agent that claims `deff990a` claims a
  closed ticket and an agent that reads only this entry's `Sources:` line never reaches the open
  one. Work it as `c1296744`, whose sequencing note governs the order: the entry-kind work lands in
  the same pass as the field demotion, because the demotion already moves every construction site
  and a separate fallible-`build()` commit would move many of them twice.



- **DISCHARGED 2026-09-10 — implemented, and OI-0076-005 closes with it.** Four commits under
  ticgit `c1296744`, in the order the sequencing note required. `ArchiveEntryBuilder::build()`
  returns `Result<ArchiveEntry, ArchiveError>` and `entry_kind_violation` refuses a `crc32` on a
  `Directory` — Required Action 1's own criterion, and the one rule the additive `build_checked`
  never carried. The interim `build_checked` is gone, folded into `build`; both spellings lived
  inside the same unreleased window, so no shipped name changed.

  **Scoped narrower than the entry reads, deliberately.** The `crc32` rule applies to `Directory`
  and no other kind: ZIP stores a symlink's target as the entry's content and records a real CRC32
  over those bytes, so refusing one on a `Symlink` would reject a faithful description of an
  ordinary archive.

  **Listing is unaffected, and that is a decision rather than an omission.** The four backend parse
  paths construct `ArchiveEntry::file(path, 0)` and then overwrite `entry_type`, `size`,
  `link_target` and the rest from the archive's metadata, so checking the half-built `File` asserts
  nothing about what ships. They finish through a `pub(crate) build_unchecked()`. Validating the
  *finished* listing entry would be wrong rather than merely expensive: TAR writes directory members
  with an explicit zero size, so a faithful listing carries `Some(0)` and the Directory rule would
  refuse to surface a real entry.

  The field demotion this entry was told to ride landed in the same pass: all eight structs carry
  non-`pub` fields, proved from outside the crate by `scripts/encapsulation-probe.sh` (15 probes,
  14 expecting `E0616` and one `E0639`, the harness itself checked against a probe that should
  compile). Two tests that pinned the reversed contract were rewritten rather than deleted quietly:
  `build_stays_unchecked_so_existing_call_sites_keep_behaving` and `test_entry_with_empty_path`.

  Gate: 2212 passed, 0 failed, 11 ignored, `CARGO_EXIT=0`; clippy `--all-targets --all-features`
  exit 0. **Residual:** none owed by this entry. The `manual/` bundle's snippets go stale against
  the renamed setters and the removed field access; that is a `write-diataxis-manual` sync job,
  recorded on OI-0076-005 and not hand-patchable.

### Give the v2 handles a real backend (ticgit `9448d8`, AD-0053 D2 remainder)
- **Type:** 1
- **Verified:** yes — 2026-09-10, from the ticket; `grep` for `ReadArchiveBackend` /
  `WriteArchiveBackend` finds neither in `src/`
- **Sources:** ticgit:9448d8, AD-0053 (D2), src/v2/, src/backend.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** `ReadArchive`, `WriteArchive` and `ModifyArchive` wrap `Archive` — each holds it
  as an `inner` field and roughly thirty `ReadArchive` methods delegate straight to it — so the
  migration's step 4, "remove the `v2-api` flag and the legacy facade", would delete the thing the
  replacement is built out of. AD-0053's D2 called for the backend enum to split into
  `ReadArchiveBackend` and `WriteArchiveBackend`; neither exists.
- **Background:** Type 1 because AD-0053 already decided the shape and the public v2 surface is
  already clean — `Archive` leaks only through two private helpers, so this is an implementation
  change, not an API redesign. Multi-week, and the largest item in this section.
- **NARROWED 2026-09-10 — criteria 1 and 2 are done; only the deprecation remains.** Three commits:
  the D2 backend split (`5d1d6c7`), the state extraction (`015ad6c`), and the writer-less-profile
  fixes the second feature lane exposed (`8914b5e`).

  `ArchiveBackend` is now the sum of `ReadArchiveBackend` and `WriteArchiveBackend`, exactly as D2
  specified, and the asymmetry says something the flat enum could not: no `Unrar` write arm (RAR
  creation is an external CLI, never a backend here) and no `SevenZ` write arm (7z *creation* goes
  through libarchive). `ArchiveState` is crate-private and carries the thirteen fields, the `Drop`
  impl and all seventy method bodies; `Archive` is seventy one-line forwarders in
  `src/archive/facade.rs`; the v2 handles hold an `ArchiveState`. The ticket's acceptance grep for
  `inner: Archive` is empty, and empty because the dependency is gone — the handles' field is
  `state`, so it cannot pass on a substring either.

  **D2's letter was diverged from, and AD-0053 says so rather than the divergence being silent**
  (the ticket's criterion 2 asks for exactly that). D2 framed the god object as the backend enum; it
  was not only that, because the handles wrapped an `Archive`, and splitting the enum alone would
  have left them holding it. What shipped is D2's split *plus* a state extraction D2 did not name.

  **Three defects the split surfaced**, all cases the flat enum had collapsed: `extract_file` served
  both modes of a libarchive handle through the reader, so a write handle failed inside the reader
  instead of returning `write_mode_only`; `bound_read_identity` answered a write handle's question
  from its reader; and five read dispatches carried one write arm per writer, which made them
  non-exhaustive in `read-minimal`, where no writer is compiled and `WriteArchiveBackend` is
  uninhabited. That last one was found only by running the second feature profile the ticket's
  verification names — the full-feature lane cannot see it.

  **Still owed: criterion 3**, `#[deprecated]` on `Archive` naming the v2 replacement per method.
  Deliberately not taken here — the owner chose the structural work and not the deprecation when
  asked, and the ticket is explicit that the deprecation and the removal (criterion 4) must not ride
  one release. Nothing blocks it: because the crate no longer uses `Archive` internally, the
  `#[allow(deprecated)]` sweep the ticket warned would be underestimated is now nearly empty — what
  remains is `tests/` and `examples/`.

  Verification, both profiles the ticket asks for: `--all-features` 2231 passed / 0 failed / 11
  ignored, exit 0; `read,zip-read` 1146 passed / 0 failed / 5 ignored, exit 0; clippy `-D warnings`
  clean on both. `tests/v2_api_test.rs` passed unchanged throughout, which is the ticket's own
  stated signal that the public surface did not move.

- **DISCHARGED 2026-09-10 — criterion 3 landed too, and my deferral of it was a misreading.** I had
  left the deprecation out on the reading that the ticket forbade it in this pass. It does not: what
  it forbids is bundling the deprecation with the **removal** (criterion 4), which is still not
  done. Corrected the same day (`a4c51db`).

  65 of `Archive`'s 70 methods carry `#[deprecated(since = "0.5.0")]` naming the v2 handle and
  method that replaces them, with the mode named rather than guessed for the seven that exist on
  more than one handle. The type itself is not deprecated: a type-level attribute cannot name a
  per-method replacement, which is what the criterion asks for.

  **Five methods carry no deprecation, and that is this pass's finding.** `open_sfx_with_limits`,
  `open_at_offset_with_limits` and `open_with_sfx_progress_and_limits` have no limits-accepting v2
  form, so nothing in v2 can bound the AD 0040 staging copy; `payload_access` has no v2 equivalent
  at all and is what answers whether that ceiling bound; and `commit_changes_with_warnings` has
  none either, because both of `ModifyArchive`'s commit methods return `Result<()>` — so a modify
  rewrite's warnings, `SkippedUnsupportedEntry` among them, have nowhere to surface. DCR-004 already
  called the typed handles a *curated subset*; these five are what that costs, and they block the
  **removal** rather than the deprecation. Filed as ticgit `7dd69d`.

  **The part the ticket predicted would be underestimated was nothing.** It expected an
  `#[allow(deprecated)]` sweep "throughout src"; `src/` needed none, because the state extraction in
  the same pass had already moved the implementation off `Archive`. All 69 suppressions sit on test
  and example target roots, which keep calling the facade deliberately — something has to test it
  while it is still supported.

  Criterion 4 (removal) is out of scope by the ticket's own terms and is gated on `7dd69d`.

  Verification: clippy `-D warnings` clean on `--all-features`, `read,zip-read` and `full`;
  `--all-features` 2231 passed / 0 failed / 11 ignored, `CARGO_EXIT=0`.

### Extend SC-010's measurement past ZIP (ticgit `19bf87`)
- **Type:** 1
- **Verified:** yes — 2026-09-10; `benches/extraction_ratio.rs` builds ZIP fixtures only
- **Sources:** ticgit:19bf87, MADR-0033, benches/extraction_ratio.rs, specs/001-unified-archive/research.md
- **First seen:** 2026-09-10 (registered here)
- **Description:** MADR-0033 defined SC-010's measurement and implemented it, for ZIP only, as a
  duration ratio. SC-010 as worded promises "within 20% of native 7zip ... across all supported
  formats (measured by extraction throughput in MB/s)". 7z, RAR and the TAR family are unmeasured,
  and the 1 GB fixture `research.md` prescribes is unbuilt.
- **Background:** Type 1 — MADR-0033 states the extension as open work and owes no further decision;
  the shapes, sampling and promise-versus-ratchet split are already defined and reusable. The
  exploratory 7z figure (~1.7x, mostly blocking wait rather than decoder CPU) is explicitly recorded
  as not-yet-confirmed, so confirming it is part of the work rather than an input to it.

- **DISCHARGED 2026-09-10 — three of four families measured, and the tar lane moved the
  diagnosis.** `benches/extraction_ratio.rs` gains a family axis: `single_large` and `ten_mib`
  repeated for LZMA2 7z and stored TAR, both fixtures built by the baseline archiver rather than by
  this crate — a fixture written by the implementation under test invites the question of whether it
  was written in a shape that suits its own reader.

  Six in-scope lanes, three of them missing the ceiling: `zip/single_large` 1.27x,
  `zip/ten_mib` 1.35x, `7z/single_large` **1.41x**. Meeting it: `7z/ten_mib` 1.11x,
  `tar/single_large` **0.73x**, `tar/ten_mib` 1.09x.

  **The tar lane is the finding, and it points the opposite way from the guess.** Stored TAR has no
  decode, so it isolates the write path — and with the decoder out of the picture this crate is
  *faster than 7-Zip* at one large entry. The atomic staging and the two `F_FULLFSYNC` per entry are
  therefore not what costs the in-scope gap. That narrows ticgit `9a24b8`, which is annotated with
  it, and it leaves `7z/single_large` as the worst in-scope lane with **no known cause** — the tar
  lane rules out the write path and the earlier `-mmt1/2/4/12` sweep rules out a threading gap.

  **RAR stays unmeasured, as a decision.** This crate cannot create a RAR archive, so a lane needs a
  committed fixture, and the RAR fixtures come from a standalone script deliberately outside any
  build, test or bench — and one fixed fixture could not span the entry-size axis the shapes exist
  to cover. Recorded in `tests/common/sc010.rs`, MADR-0033 and `spec.md` rather than left to be
  rediscovered.

  Both smaller halves are done too: absolute MiB/s is printed for each side beside every ratio, so
  SC-010's own "throughput in MB/s" wording is answerable without arithmetic; and the 1 GB fixture
  `research.md` prescribes exists as three lanes behind `SC010_FULL_SCALE`, reported and never
  ratcheted because no value has been recorded at that scale.

  Gate: 2231 passed, 0 failed, 11 ignored, `CARGO_EXIT=0`; bench exit 0 on a second run, so the
  recorded values reproduce.

### Prove (or disprove) that a multi-volume RAR SFX chain resolves in place (ticgit `3fdead`)
- **Type:** 1
- **Verified:** yes — 2026-09-10, from the ticket, DCR-015's 2026-09-02 amendment, and the fixtures
  on disk (`tests/fixtures/test_multivol.part{1,2,3}.rar` exist)
- **Sources:** ticgit:3fdead, DCR-015, src/format/multipart.rs, scripts/generate-rar-fixtures.sh
- **First seen:** 2026-09-10 (registered here; the ticket predates it by three days)
- **Description:** DCR-015 claims in-place opening makes multi-volume RAR SFX chains resolve, where
  the staging path broke them structurally. Nothing tests it, and the record's own amendment already
  downgrades the claim to "plausible consequence, not shipped guarantee". Write the test, or record
  the finding that it does not hold.
- **Background:** Type 1 because nothing is undecided and nothing is blocked — the acceptance
  criterion names the fixtures to use and forbids invoking the `rar` binary from a test, and the
  outcome is allowed to be either answer. The two things that must hold beyond the offset arithmetic
  are named in the ticket: volume-name derivation when the outer file is `installer.exe` rather than
  `archive.part1.rar`, and the executable-extension gate that every in-place arm requires.


- **DISCHARGED 2026-09-10 — measured, and the claim holds with a boundary it did not state.**
  `tests/rar_sfx_multivolume_test.rs`. Volume 1 of the shipped `test_multivol.part*.rar` set wrapped
  in an MZ stub and opened through `Archive::open_at_offset`, with volumes 2 and 3 beside it: named
  `installer.part1.exe` + `installer.part2.rar` + `installer.part3.rar` — WinRAR's own layout for a
  multi-volume SFX set — the handle reports `InPlace`, lists the set's one entry, and extracts a
  payload spanning all three volumes **byte-for-byte identical** to the same set opened as plain
  `.rar`. The comparison is against this crate's own extraction of the plain set, computed in the
  test, not against a size written down once.

  **Two shapes do not resolve, and both are pinned as tests rather than left as folklore.** UnRAR
  derives the next volume's name from the file it opened, arithmetically. A first volume with no
  `.partN.` component gives it nothing to increment, so it increments the *first character of the
  stem* — `installer.exe` makes it ask for `jnstaller.rar`. And from `installer.part1.exe` it asks
  for `installer.part2.rar`, so a set whose later volumes kept `.exe` is not found.

  **The requested names were read, not inferred.** Temporary instrumentation on the
  `UCM_CHANGEVOLUMEW` callback printed them; `jnstaller.rar` was then confirmed by creating that
  file, at which point the SDK asked for `knstaller.rar`. The instrumentation is reverted.

  **The ticket's own risk assessment was wrong, which is worth keeping.** It named
  `parse_volume_name` in `src/format/multipart.rs` as "the half most likely to fail". That parser is
  not involved on this path at all — UnRAR resolves the chain itself, and the half that fails is the
  SDK's arithmetic on the outer filename, which no code in this crate influences. DCR-015 carries
  the amendment; its 2026-09-02 hedge is discharged.

  Gate: 2231 passed, 0 failed, 11 ignored, `CARGO_EXIT=0`.

### Offset-aware encrypted reopen (ticgit `32ae28`, DEF-001)
- **Type:** 1
- **Verified:** yes — 2026-09-10, from the ticket; `reopen_with_password_if_set` is in
  `src/extraction.rs`
- **Sources:** ticgit:32ae28, src/extraction.rs, DEF-001
- **First seen:** 2026-09-10 (registered here)
- **Description:** For the single combination "in-place SFX handle + `ExtractionOptions` password",
  `reopen_with_password_if_set` reopens the OUTER file through `Archive::open_encrypted`, which
  resolves the embedded payload only through the SFX fallback — which stages, and stages under the
  default cap rather than the caller's. The result is correct; the temp-space saving evaporates.
- **Background:** Type 1: the direction is settled by the in-place work that already landed for ZIP,
  RAR and 7z, and this is the one path that did not follow. It also holds a second thing hostage —
  the executable-extension gate has to stay on every in-place arm until this is fixed, which is why
  ticgit `3fdead` names it.


- **DISCHARGED 2026-09-10 — implemented (be3903f).** `reopen_with_password_if_set` takes the handle
  rather than a path and reopens an in-place one at its recorded offset;
  `UnrarArchive::open_at_offset_with_password` and
  `SevenZArchive::open_at_offset_with_password` are the two new constructors, and ZIP needed none
  because its wrapper re-derives the offset from the outer file either way. A decline still falls
  through to the staging reopen, so nothing that worked stops working.

  **The ticket's own acceptance criterion did not work, and the test records why rather than being
  quietly weaker.** It asked for the extraction to succeed under a `max_sfx_payload_size` ceiling
  far below the payload, "which is impossible on the staged path". It is not impossible:
  `Archive::open_encrypted` takes no `ExtractionLimits`, so its staging fallback uses the AD 0040
  *default* cap and never consults the caller's — which is what the ticket's own Problem section
  says. Both paths pass under a tiny ceiling. What separates them is **reach**: SFX detection scans
  the first 1 MiB for a signature while `open_at_offset` is told where the payload is, so a payload
  past a megabyte of stub *failed outright* before this change. Verified in both directions — the
  test was run against the pre-fix code and fails there with exactly that error.

  **Second half of the ticket, the part it warned would be forgotten:** the executable-extension
  gate was re-evaluated and is **kept**. Its recorded reason is discharged; the reason it stays is a
  different one and is now written into `src/archive.rs` and `docs/architecture/mvp-scope.md` so the
  discharge is not read as a licence to delete it. Lifting it widens in-place opening to any
  pathname, which flips `payload_access()` from `Staged` to `InPlace` for those callers and gives up
  the private copy's immunity to a concurrent rewrite — both documented behaviours, so it is a
  decision. Filed as ticgit `b0818b`, and registered in Type 2 below.

  Gate: 2215 passed, 0 failed, 11 ignored, `CARGO_EXIT=0`.

### ZIP extended-timestamp central-record convention (OI-0081-004)
- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0081-004, ticgit:96be20d6
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Emit the full `0x5455` payload locally but an mtime-only payload in the
  central directory (Info-ZIP convention).
- **Background:** One payload carrying mtime+atime+ctime is currently written to both records;
  strict readers may misparse the central block (low impact — most key off `TSize`).
- **Blocked by:** the `zip` 2.4.2 crate API — `FullFileOptions` offers only local+central or
  central-only, no local-only channel. Reassess on crate upgrade or via raw-header emission.
- **Trigger corrected 2026-09-02 — the blocker stands, the "reassess on crate upgrade" half of the
  line above does not.** An upgrade will not lift this, and that was checked at both ends of the
  range available on this machine rather than assumed. `Cargo.lock` still pins `zip` 2.4.2, so no
  upgrade has happened. In 2.4.2, `add_extra_data(id, payload, central_only)` routes to `extra_data`
  or `central_extra_data`, and the central-directory writer emits **both** `file.extra_field` and
  `file.central_extra_field` — so `central_only = false`, which is what `src/ffi/zip_writer.rs`
  passes for the `0x5455` block, means local+central and never local-only. `zip` 8.2.0, the newest
  copy present in `CARGO_HOME` here, has identical semantics in `write_central_directory_header`.
  Neither version has a local-only extra-field channel, so there is no upgrade to wait for. **The
  real trigger is the other escape this line already names:** reassess only if a raw
  central-directory *writer* is built. None exists — `src/ffi/zip_wrapper/raw_directory.rs` is a
  read-side central-directory parser, not a writer — and that writer is the medium-sized
  prerequisite this small change would ride on. Also noted while checking: TicGit has `96be20d6` in
  state `new`, not `blocked`, so an agent running `ti-pick-next` could claim it believing it is
  unblocked work.
- **Re-typed 2026-09-05 — Type 3 to Type 2, and the question changes.** The blocker as written was
  "the `zip` crate has no local-only extra-field channel", which framed this as waiting on
  upstream. Under AD-0072 that is not a blocker but a choice: the question is not *when will the
  dependency grow this* but **which route do we pay for** — a raw central-directory writer of our
  own, or a second ZIP writing dependency that can express it. Neither is scheduled; what changes
  is that nothing external is being waited on, so this is a decision rather than a block.

- **DECIDED 2026-09-06 — NOT PURSUED, recorded as AD-0074. Entry closes.** The 2026-09-05 re-typing
  was right that this is a choice, not a block, and the choice is to decline both routes. A raw
  central-directory writer means owning central-directory emission for every ZIP this crate writes —
  risk concentrated in the exact structure that decides whether an archive is readable at all — and
  a second ZIP writing dependency lands its weight on every consumer, since AD-0072 makes that cost
  affordable only via the feature split, which is unstarted. The entry rates its own impact low
  (most readers key off `TSize`), and it has been re-triaged at least four times, which has already
  cost more than the fix would once a prerequisite exists.

  Re-verified in the crate source rather than taken from the earlier note: `add_extra_data` routes
  on `central_only`, and the central-directory header writer emits **both** `file.extra_field` and
  `file.central_extra_field` — so `central_only = false` is local+central, and the mtime-only
  payload cannot be confined to one record. Emitting a second `0x5455` centrally would be a
  duplicate header id; putting mtime-only in `extra_data` would drop atime/ctime from the local
  record, which is worse than today. **Required Action 2's "reassess on crate upgrade" is retired**
  — there is no upgrade coming. One trigger reopens this: a raw central-directory writer built for
  another reason, at which point it is nearly free.

  Correction to an earlier note in this entry: TicGit `96be20d6` was **not** in state `new`. It is
  `blocked`, so the "an agent running `ti-pick-next` could claim it as unblocked work" hazard did
  not exist as described. It is now closed.

### Non-UTF-8 path fidelity round 2 (OI-0076-001)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0076-001, ticgit:f1d3f5fc
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Convert the 12 remaining lossy `to_string_lossy` sites in write/extract paths
  (AD 0064 Option A). The API-design half is decided.
- **Background:** OI-0075-001 closed the listing-side + `add_file_from_path` sites; Review 0076
  found 12 more (recursive ZIP/libarchive create, extract destinations, raw pseudo-entries,
  UnRAR path conversions). The site conversions are mechanical.
- **Decided 2026-09-03 (owner ruling, AD 0064 amendment):** the extract-by-raw-bytes "gap" was not
  one. `Archive::extract_by_ids` / `ReadArchive::extract_by_ids` select positionally and never
  consult the name, so Required Action 5 is satisfied; a `&[u8]` key is rejected because archive
  names are not unique and it would be a second, weaker addressing scheme. Documented and pinned by
  `tests/integration/non_utf8_entry_names.rs`. What remains here is the mechanical site work — plus
  ticgit `81f344`, the one measured residual (no in-memory route to one of two colliding names).


- **RULED 2026-09-05 by the owner — REJECT. Now Type 1.** The open question was how far raw-byte
  path fidelity is carried into the `&str`-keyed write surface, with three answers on the table
  (preserve the bytes, reject the name, or accept the lossy rendering). The owner chose **reject**.
  `add_directory_recursive` must refuse a path component that is not valid UTF-8, the way
  `src/creation.rs` already refuses a non-UTF-8 name on the single-file add path. That removes the
  inconsistency this entry exists for — single-file add rejects today while recursive add silently
  substitutes `U+FFFD` — and it does so without growing any byte-keyed public write surface, which
  is what made the "preserve" option expensive. `DirWalkEntry::archive_path` stays a `String`.
  Whole-tree archiving now fails on one badly named file; that is the accepted cost. AD-0064 gains
  an amendment recording that its write-side question is closed.

- **DISCHARGED 2026-09-06 — implemented.** `walk_directory_tree` refuses a source path component
  that is not valid UTF-8, so all three `add_directory_recursive`s (the facade's and both writer
  backends') are covered by one guard that none of them can bypass. `DirWalkEntry::archive_path`
  stays a `String`, as ruled. AD-0064 carries the amendment. One thing the ruling could not have
  known and the amendment records: a non-UTF-8 *child* name cannot be created on either macOS
  filesystem here — HFS+ rewrites the byte to the literal text `%FF` — so a filesystem-level test of
  that case passes without ever constructing the case it claims to cover. Coverage is split: the
  source root end to end (the walk visits it under the caller's own spelling, so the bytes survive),
  the child case on in-memory paths. Both directions mutation-checked. **The read-side residual
  (ticgit `81f344`) is untouched and still open.**

### 7z error classification and integrity drain (OI-0080-007)
- **Type:** 2
- **Verified:** yes — `classify_decode_error` and `test_integrity` read directly, 2026-08-07
- **Sources:** ticgit:a17daf34, docs/project/open-issues.md (OI-0080-007), R0080-0025, R0080-0026,
  src/ffi/sevenz_wrapper.rs
- **First seen:** 2026-08-07 (recovered by `/indy-review-cleanup`; never routed)
- **Description:** Corruption on an encrypted 7z entry is retyped as `Password`, so callers cannot
  distinguish damaged media from a wrong passphrase; separately, the integrity drain swallows its
  first error and may blame a later entry.
- **Background:** The ambiguity in item 1 is real (7z AES has no auth tag) — the decision is how to
  *express* it, typed or documented. Item 2 needs one upstream fact first: whether
  `sevenz-rust2::for_each_entries` re-syncs the solid cursor after a short callback read.
- **Ruling 1, 2026-09-03 — item 1 is documented, not typed.** The wrong-password / damaged-media
  ambiguity on encrypted 7z is a property of the format (AES-256 with no authentication tag and no
  password-verification value), not a defect in this API, so a typed marker would advertise a
  distinction the format cannot supply. `ArchiveError::Password` now states it, scoped per backend
  because RAR5 and ZIP genuinely do separate the two. `ArchiveError` is `#[non_exhaustive]`, so a
  typed shape stays available later at no cost. **Item 2 is untouched** and still owes one fact, not
  a decision: whether `sevenz_rust2::for_each_entries` re-syncs the solid cursor after a short
  callback read.

- **Re-examined 2026-09-04 — stays Type 2.** A type-1 reading was tried and refuted. Item 1 (the
  deliberately lossy `classify_decode_error` mapping) is landed and documented. Item 2 is not a
  fact question that the upstream `sevenz-rust2` behaviour settles: the proposed "stop treating a
  drain error as EOF" change would reverse a landed ruling, so the ruling is what has to move
  first.


- **RULED 2026-09-05 by the owner — add a new error form. Now Type 1.** The blocker was that the
  obvious fix (abort the walk when the solid-stream drain errors) would have moved a
  corruption-class condition into the abort class, and the crate's two-class taxonomy — per-entry
  corruption is recorded and the walk continues, archive-level I/O failure propagates — has no
  third shape to express "the cursor could not be re-aligned, so every later verdict is
  untrustworthy". The owner authorises adding that error form. With it, the drain-error path
  aborts the walk with an error that says what actually went wrong, instead of continuing and
  blaming healthy later entries. The taxonomy record gains an amendment; the existing test
  asserting corrupt-payload-is-recorded-not-aborted still holds, because the drain-error case is a
  new third branch and not a reclassification of that one.

- **DISCHARGED 2026-09-06 — implemented, and Required Action 3 was finally measured.** The new form
  is `ArchiveError::IntegrityScanAborted { path, entry, reason, failed_before_abort }`, recorded as
  AD-0073; the enum is `#[non_exhaustive]`, so it is not a breaking change. It carries the verdicts
  already reached rather than discarding them. `test_sevenz_integrity_records_corrupt_payload` is
  unchanged and still passes, as the ruling predicted.

  **Required Action 3 — "first verify whether `for_each_entries` re-syncs the solid cursor after a
  short callback read" — had never been done, through two re-examinations. It has now.** It does
  re-sync: with 10 of entry 1's 30,000 bytes consumed, entry 2 still came back complete and
  byte-correct. So the mis-attribution *as the finding described it* is unreachable by that route,
  and AD-0073 says so instead of leaving the original motivation standing. The guard is kept for the
  decode-*error* state, which is a different state and is not observable here — a weaker claim than
  the finding made, and the accurate one.

  Two further things found while implementing, neither of them the ruled work:
  * **Both read loops in `test_integrity` were unbounded.** Now bounded by the declared unpacked
    size (authoritative per R0075-0051), plus one byte so an over-producing decoder is detected
    rather than looped on. Each iteration terminates or advances, so both are provably finite.
  * **A corrupt LZMA2 7z hangs `test_integrity` forever, on unmodified HEAD.** Inside sevenz-rust2's
    decoder, in a single `read` that never returns — an atomic counter at the call site logged
    exactly one entry and never a second; `sample(1)` put every sample at that call. No bound here
    can interrupt a call that does not return, so it is **not fixed**: filed as ticgit `f8c4b2`.
    Whether the extraction paths share it is noted there and not yet measured.

### In-place `open_at_offset` without a tempfile copy is still an unbuilt deferral
- **Type:** 2
- **Verified:** yes — reopen verified 2026-08-16: the SFX open paths in `src/archive.rs` still stage the payload to a tempfile and re-detect on it before opening
- **Sources:** ticgit:5858e17b, docs/architecture/mvp-scope.md (Allowed DEFERRED Placeholders), docs/project/stub-manifest.md (DEF-001), src/archive.rs
- **First seen:** 2026-08-16
- **Last seen:** 2026-08-17
- **Description:** `mvp-scope.md` keeps "In-place `open_at_offset` (no tempfile copy)" as a live
  placeholder, saying that DEF-001 closed with a tempfile-backed implementation and that a true
  offset-aware backend opening "is still a future item". Nothing tracked that future item.
- **Background:** DEF-001 is correctly marked Closed in the stub manifest — `open_at_offset` does
  work for every backend — but it closed by copying the payload out to a temporary file rather
  than by teaching the backends to read from an offset. That copy is why AD 0040 imposes a 16 GiB
  payload ceiling: a large self-extracting archive must be written to disk in full before a single
  entry can be listed, so the ceiling is a consequence of the implementation and not of any format
  limit. `open_at_offset` appears three times in this backlog already, but all three are other
  items — the `max_sfx_payload_size` dead-configuration entry (`1dfb92d6`) and a MADR-0023
  amendment note observing that the method is tempfile-backed — so the deferral itself was
  invisible to both registers. It is type 2 because the first question is whether to pursue it at
  all: ZIP already has an `OffsetReader`, but 7z, RAR, TAR and ISO would each need their own path
  and libarchive would need a callback-based reader, which is a backend-trait-shaped change that
  probably belongs after AD 0053 D1's successors rather than before them. If the ruling is not to
  pursue it, the placeholder should be restated as accepted-permanent and AD 0040's ceiling
  documented as a design consequence rather than a temporary limit — which is a real outcome, not
  a non-answer.
  **Narrowed 2026-08-21: the ZIP half is built, so the Verified line above is stale.** ZIP now opens
  in place — `Archive::open_at_offset` hands the backend the caller's own file with no copy when three
  gates agree: a `PK\x03\x04` local file header sits exactly at `offset`, the `zip` crate's own
  `ZipArchive::offset()` resolves to the same value (built the same way the wrapper builds it, so
  agreement here means agreement there), and the open then succeeds. Any disagreement returns
  `Ok(None)` and the caller falls back to staging, so the strict path cannot silently mis-open.
  `PayloadSource::{InPlace, Staged}` records which happened and `Archive::payload_access()` is its
  public projection, which is how a caller now tells whether the AD 0040 ceiling applied at all.
  `PayloadSource::InPlace` deliberately keeps the `offset` so `payload_size_for_ratio` — the
  compression-ratio denominator — stays on the payload instead of widening to `stub + payload`
  (R0069-0006), which would dilute the zip-bomb gate.
  **What remains is the decision, and it is most of the original scope:** 7z, RAR, TAR and ISO each
  need their own offset-aware path and libarchive needs a callback-based reader, so the ruling asked
  for above is unchanged — pursue it per backend, or restate the placeholder as accepted-permanent
  and document AD 0040's ceiling as a design consequence for the staging backends. AD 0040 already
  carries the amendment saying the ceiling bounds a copy and therefore cannot bind an in-place open,
  so that half of the documentation outcome is done either way.
  Two tickets track this one deferral — `1ddc37ec` (2026-08-20, filed from `mvp-scope.md`) and
  `5858e17b` (2026-08-16) — and they are duplicates of each other. Whoever rules on it should
  collapse them rather than answer twice.

- **Re-examined 2026-09-04 — stays Type 2.** A type-1 reading was tried and refuted. Three of the
  four arms are built (`try_open_zip_in_place`, `try_open_rar_in_place`, `try_open_sevenz_in_place`
  behind the shared executable-extension gate); the libarchive arm is the unbuilt quarter, and it
  is not merely thirteen mechanical FFI declarations — the entry is narrowed rather than ready.
- **Re-typed 2026-09-05 — Type 2 to Type 1, and there is nothing left to build.** The decision this
  entry waited on has been taken, and it went the other way: DCR-015's 2026-09-05 amendment rules
  that **in-place opening is ZIP, RAR and 7z, and libarchive-backed payloads stage** — a decision,
  not a pending item. The affected class is makeself `.run`/`.sh` installers and only those;
  plain-tar and ISO self-extractors cannot be detected at all, so the records' "TAR family, ISO,
  raw streams" framing oversold it. `try_open_in_place` now carries the exclusion as a documented
  arm with its reasoning. **No implementation work remains** — this entry is discharged by ruling
  rather than by code, and the next reconciliation should move it to "Closed since the previous
  run" rather than leave it here.

- **DISCHARGED 2026-09-05 — by ruling, not by code.** DCR-015's 2026-09-05 amendment decided
  *against* the libarchive arm: in-place opening is ZIP, RAR and 7z, and libarchive-backed payloads
  stage a full copy. That is the answer rather than a pending item, so there is nothing left to
  build and the entry is discharged rather than implemented. `try_open_in_place` carries the
  exclusion as a documented fall-through with its reasoning, so the next reader meets a decision
  instead of what looks like an oversight — which is what kept getting it re-filed.
  The affected class is makeself `.run` / `.sh` installers and only those: plain-tar and ISO
  self-extractors cannot be detected at all, because TAR was deliberately removed from the SFX
  signature table and ISO was never in it. The records' "TAR family, ISO, raw streams" framing
  oversold it by naming two things that do not exist, which is a large part of why the item read as
  agonising over nothing. Stated plainly, this is a **performance** difference and not an interface
  one — those files open, list and extract normally; they pay a copy — and it stays reconsiderable
  if that copy ever becomes real for someone.

### Retired 2026-09-05 — `docs/investigation/` staleness is permanently out of scope

### Typed multipart volume parser (OI-0080-004)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0080-004, ticgit:513f99fc
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-21
- **Description:** Replace the name-heuristic `detect_multipart` with a typed volume parser that
  validates sequence continuity and reports gaps; decide the 7z `.001` routing.
- **Background:** This is AD 0013's explicitly-deferred "Option 2." `MultipartLayout::Multi`
  carries no numbering/gap data, so incomplete sets fail late. Needs a decision on the
  `MultipartLayout` API evolution (a v0.4 API change) and whether numeric splits route before
  the `supports_multipart` capability gate. Innovation I3 recommends pairing it with the
  SFX-detection collapse to stop a third heuristic round.
- **Narrowed 2026-08-21 (ticgit `513f99fc`, closed):** the typed model landed as **additive
  public API with no in-crate consumer**, so this entry survives as its unfinished half.
  `src/format/multipart.rs` now holds `VolumeScheme` / `VolumeName` / `Volume` / `VolumeSet`,
  `parse_volume_name`, `parse_volume_set` and `VolumeSetReport::defects() -> &[VolumeSetDefect]` — a
  defect *list*, deliberately, so a caller learns which volume is missing and learns about more than
  one problem per set.
  **Correction 2026-08-22.** An earlier note here said `VolumeSet::defects()`. Wrong type, and the
  note was itself written as a correction, which is the embarrassing part. Walking the impl blocks of
  `src/format/multipart.rs`: `VolumeSet` owns `paths`, `to_layout` and `expected_name`;
  `VolumeSetReport` owns `set`, `defects` and `is_complete`. Both `parse_volume_set` and
  `parse_volume_set_for` return a `VolumeSetReport`, so the chain is
  `parse_volume_set(paths).defects()`. `continuity_defects` remains the private function that
  computes the list. What remains is what the decision was actually about:
  `Archive::detect_multipart` in `src/inspection.rs` still runs its own sibling scan with the old
  string predicates and never calls the parser, so the crate now holds two implementations of "is
  this a volume name"; and the 7z `.001` routing question (R0080-0093) is untouched. Verified by
  grepping all of `src/` for `parse_volume_set`, `continuity_defects` and `VolumeSet`: outside that
  module and its tests child the only hit is an unrelated `VolumeSetSize` local in the vendored
  UnRAR C++ sources. Still type 2 for the same reason as before — migrating `detect_multipart` is a
  `MultipartLayout` API change, and the `.001` routing is a capability-gate decision.
- **Landed 2026-08-29 (the second implementation is gone).** `Archive::detect_multipart` now
  collects the sibling names and hands them to `parse_volume_set_for`, anchored on the archive
  that was opened; the ~270-line matcher — four boundary closures, four hoisted source predicates,
  the bespoke numeric sort — went with it, along with the now-unused `parse_rar_part_suffix` and
  `MAX_VOL_DIGITS` in `src/inspection.rs`. Grepping that file for `.part`, `.z0`, `strip_prefix`,
  `strip_suffix` and `is_ascii_digit` now returns only doc prose and two test paths — no matching
  logic at all, so the crate holds exactly one answer to "is this a volume name", which is what
  this entry was about. `src/archive/mode_split.rs` needed no change — its
  `detect_multipart`/`multipart_layout` are pure delegations and inherit the behaviour.

  Two halves stay open, and this entry stays with them. The **`MultipartLayout` API evolution**
  is untouched: `VolumeSetReport` knows which volume is missing, which files claim the same
  number and which siblings are foreign, and the `(bool, Vec<PathBuf>)` tuple has nowhere to put
  any of it, so the migrated body discards the defects at the boundary. The **7z `.001` routing**
  (R0080-0093) is likewise untouched and was left untouched on purpose: `supports_multipart()` is
  a boolean OR that `detect_multipart` gates on before any scan, `SevenZip` reports
  `multipart_read: None`, and `src/format.rs`'s `test_supports_multipart` pins that value — so
  flipping it inside a migration billed as behaviour-preserving would have changed 7z silently.
  The parser already understands `VolumeScheme::Numeric`, so when the decision is taken it is a
  capability flip plus its own fixtures, not another change to `detect_multipart`.
- **Ruling 8, 2026-09-03 — a new `Archive::volume_set_report()`, and `MultipartLayout` left alone.**
  The question was whether the public multipart surface should be able to report a DEFECTIVE set —
  a hole, a duplicate number, a foreign sibling — or keep answering only "is it multipart, and which
  files". Answer: add a method, do not widen the existing types. `MultipartLayout` is matched on by
  callers and is not `#[non_exhaustive]`, so widening it is a break for people who do not need it;
  the report was already being computed on every `detect_multipart` call and thrown away, so
  exposing it costs nothing and recomputes nothing. `ReadArchive` mirrors it. Pinned by a test that
  stages a set with its middle volume absent and asserts the report carries a defect while
  `detect_multipart` reports two files and cannot say a third is missing — the older shape's
  limitation, asserted rather than described.
- **DISCHARGED 2026-09-05 — the decision was taken and implemented the same day.** The open
  question was how to route a 7z numeric split set, with three live options (flip the capability,
  detect ahead of the gate, or ratify the status quo). The owner ruled: implement it. Establishing
  the fact settled the choice — a 7z volume set is a **plain byte split of one archive**, verified
  on this host by concatenating a `7zz a -v64k` set and `cmp`-ing it byte-identical against the
  same content written unsplit — so the capability flip needed no detection-order trickery and no
  format knowledge at all. `ArchiveFormat::SevenZip.multipart_read` is now `Support::Full`,
  `VolumeChain` presents the members as one source, an incomplete set is refused by name before any
  bytes are read, and `tests/sevenz_multivolume_test.rs` pins listing, extraction, validation and
  that refusal against `test_split_whole.7z` as a differential control. `multipart_write` stays
  `None` — reading a split set and writing one are different jobs.
  **Residual, outside this file's reach:** OI-0080-004's Status block and Verification boxes in
  `docs/project/open-issues.md` still describe the pre-decision state. `/reopen` treats that file as
  read-only, so correcting it belongs to whoever owns the register.


**Owner ruling, 2026-09-05: "이 항목의 stale은 전혀 중요하지 않습니다. 이 항목이 stale되는 것은
항상 무시해주세요."** — the staleness of this snapshot does not matter, and is to be ignored from
now on, always.

This is a standing ruling rather than a one-off disposition, so the entry is retired instead of
discharged: `docs/investigation/` going stale is not a finding, and a future `/reopen` must not
collect it again. The directory is git-ignored, regenerable, and correctly date-stamped as a
point-in-time artifact; a reader who treats it as current is making a mistake the stamp already
warns them about. The `/reopen` source list already excludes `docs/investigation/**` under "Never
reopen"; what this ruling adds is that the *derived* observation "the snapshot has drifted from the
tree" is equally out of scope, however it is noticed.

The entry as it stood is kept below for the record, and nothing in it is owed.

### `docs/investigation/` snapshot is stale against four post-2026-08-20 changes
- **Type:** 2
- **Verified:** yes — read first-hand 2026-09-03 during the full documentation review
- **Sources:** docs/investigation/architecture/*.md, docs/investigation/codebase/*.md
- **Unfiled:** recorded here rather than ticketed — the fix is a regeneration run, not a code change
- **First seen:** 2026-09-03
- **Last seen:** 2026-09-03
- **Description:** All 32 English files under `docs/investigation/` are one generated snapshot
  (`generated.by: codex/gpt-5.6-sol`, `generated.at: 2026-08-20T16:59:47+09:00`). Four changes have
  landed since that stamp, so the snapshot now describes a tree that no longer exists.
- **Background:** The documentation review of 2026-09-03 raised 56 confirmed findings against these
  files, clustering into exactly four claims that were true on 2026-08-20 and are false now:
  (1) `v2-api` "remains opt-in" — it has been a default feature since 2026-09-03;
  (2) SFX/offset opens are "tempfile-backed" — DCR-015 made ZIP, RAR and 7z open in place;
  (3) `ExtractionLimits::reject_unsafe_paths` "is not consulted by the extractor" —
      `src/security.rs` branches on it and blocks pre-extraction;
  (4) `CompressionOptions` "remains the exhaustive exception" — it is `#[non_exhaustive]`, as are
      `ExtractionOptions` and `ArchiveEntry`.
- **Why this is not fixed inline:** the directory is **gitignored**, so hand edits are neither
  shared nor durable, and the files carry a generator stamp — editing them by hand desynchronises
  them from the tool that owns them and destroys the one honest thing about them, which is that
  they say when they were true. They are correctly date-stamped point-in-time artifacts, not
  documents lying about the present. The fix is a regeneration run by their owner.
- **What to do:** re-run the investigation generator against the current tree, or, if that is not
  planned soon, add a short "generated 2026-08-20; see CHANGELOG for changes since" banner so a
  reader reaching one of these files directly is not misled by its `status`/description.

### Discharged 2026-09-04 — eight entries, five of which needed work first

The fourth consecutive pass of this shape, and it found the same thing the first three found. All
23 live entries were re-read **against the tree** by one reader each, and every verdict that would
cause action was then handed to a second reader told to refute it. That second step is what makes
this pass worth recording: **five of the thirteen checked verdicts were refuted**, and every one of
the five was refuted in the same direction — an entry called "discharged" that was really
*narrowed*, because the reader checked the headline claim and stopped. A partial landing reads
exactly like a finished one if you only read the first sentence.

Four of those five refutations turned into work that is now done, and one of them was a live defect
in shipped code:

* **`3b4d15` was not finished.** The entry asked for the split-header fold in `walk_entries` *and
  the two extraction walks*. Only the listing fold had landed, and the committed fixture — one
  logical entry — could not show the difference, so the suite was green over a real bug.
* **Three documentation sites contradicted code that had already moved**: the operator
  build-environment page (two untracked configs described as tracked, plus this machine's absolute
  paths), the progress/cancel manual page (`extract_file` described as ignoring progress, and the
  wrong cancellation label), and `effort-and-risk.md` (still prescribing the ZIP-native migration
  the owner killed).
* **One owner ruling had no record.** The 2026-09-02 ZIP-modification ruling lived in a scope-table
  cell and nowhere else; it is now AD-0071.

The pattern this file has named three times over is therefore sharpened rather than repeated. It is
not only that a resolved entry keeps its old `- **Type:**` line — it is that *the note an entry
writes about itself is a claim like any other*. `sparse-TAR` below had written its own "CLOSED
2026-09-03" paragraph and still sat in the live Type 3 section; `repo-hygiene` had written "the two
tracked-config calls are untouched" three days after the owner untracked them. Both were wrong
about themselves in opposite directions.

### Multi-volume RAR sets cannot be extracted by any public path (ticgit `3b4d15`)
- **Type:** 2
- **Re-filed 2026-09-02 — Type 2 to Type 1.** The `- **Type:** 2` line above is left as written;
  this line supersedes it. What made it ready is that the "decision owed" the Description names has
  no live alternative left. The refuse-with-a-typed-error branch it offers as the other option is
  already what happens today, and the entry's own measurements are the evidence that it is the wrong
  answer: `validate_integrity()` reports `total_entries: 3, validated: 3, failed: []` on a set that
  cannot be extracted by any path, so the crate already tells callers the archive is healthy and then
  refuses it. Checked in the tree on 2026-09-02: the cause is `src/ffi/native/unrar/dll.cpp`
  collapsing continuation headers only under `RAR_OM_LIST` while this crate opens only with
  `RAR_OM_EXTRACT`; `RHDF_SPLITBEFORE` / `RHDF_SPLITAFTER` are exported by the SDK and declared in
  `src/ffi/unrar.rs` but read nowhere in `src/ffi/wrapper.rs`; and `MergeArchive` is already called
  from `ExtractCurrentFile`, so a single extract already spans the volume set. The shape of the work
  is therefore: filter `RHDF_SPLITBEFORE` out of `walk_entries` and the two extraction walks so the
  indices stay aligned, sum `compressed_size` across the coalesced parts, flip `multipart_read` to
  `Support::Full` in `src/format.rs`, and rewrite `tests/rar_multivolume_test.rs`, which currently
  pins the failures as expected. **One residual scope choice, folded in rather than asked for:**
  `extract.cpp` validates CRC only when `!SplitAfter`, so the whole-file hash lives on the *last*
  part while the size lives on the first. The coalesced entry must either look ahead to the last
  part for `crc32` or report `crc32: None`; reporting `None` and recording why is the cheaper answer
  and avoids a second walk.
- **Verified:** yes — 2026-08-26, measured against a complete `unrar t`-verified three-volume fixture set
- **Sources:** ticgit:3b4d15, src/format.rs, src/ffi/wrapper.rs, src/extraction.rs,
  tests/rar_multivolume_test.rs, tests/fixtures/test_multivol.part1.rar
- **First seen:** 2026-08-26
- **Last seen:** 2026-08-26
- **Description:** UnRAR reports the per-volume file header, so a file split across three
  volumes is listed as three entries sharing one path. Every extraction guard then correctly
  rejects it: `extract_all` trips the duplicate-output-path guard, `extract_file` and
  `extract_to_memory` refuse to disambiguate and recommend `extract_by_ids`, and
  `extract_by_ids` — the recommended call — fails with "listing drift: archive ended after 1
  entries but the validated listing holds 3". `validate_integrity()` meanwhile reports
  `total_entries: 3, validated: 3, failed: []`, i.e. fully healthy.
- **Background:** `ArchiveFormat::Rar`/`Rar5` claimed `multipart_read: Support::Full`. That was
  corrected to `Support::Partial` on 2026-08-26, matching the ZIP arm in the same match and its
  stated reason ("extraction across parts is not implemented end-to-end"), but `Partial` still
  flatters it: listing works, extraction does not, at all. **The decision owed** is whether
  multi-volume RAR extraction is in scope. If it is, a split entry has to be coalesced into one
  logical entry that reassembles across volumes. If it is not, the refusal should be one typed
  error naming the limitation, and `extract_by_ids` should stop being recommended for a case
  where it also fails. Distinct from `61660f` (OI-0001-006), which is about `detect_multipart`
  discovering a set from a continuation member — a detection asymmetry, not extraction.

- **DISCHARGED 2026-09-04 — the remainder landed, and it was a real one.** The listing fold
  (`5880b05`) was only half of what this entry asked for; the other half, "filter
  `RHDF_SPLITBEFORE` out of ... the two extraction walks so the indices stay aligned", had not
  landed and the suite was green anyway. `test_multivol.part*.rar` holds ONE logical entry, so
  every walk reaches its target before a continuation header can be miscounted. On a set with a
  split file *followed by another file*, `extract_by_ids(&[1])` and `extract_file` both failed
  with `listing drift at index 1: expected 'tail_marker.txt', found 'volume_payload.bin'` — the
  entry's own surviving Description sentence, still true. Cause: `ProcessFile`'s `RAR_SKIP` branch
  on a non-solid archive calls `MergeArchive(..,'L')` and returns positioned on the next volume's
  header, so skipping a split entry hands the walk a continuation; extracting one does not,
  because `ExtractCurrentFile` merges internally. Fixed in `667dd48`, with
  `test_multivol_tail.part*.rar` (`b26d5fe`) as the fixture that can show it and
  `split_entry_followed_by_another_extracts_by_id_and_name` as the pin. A third walk,
  `test_integrity`, has the same gap on the damaged-archive path only; it is filed as ticgit
  `5c74fd19` rather than fixed, because no fixture exists that can demonstrate it and this project
  does not land unverifiable changes to integrity walks.

### Exact content total silently treats unknown entry sizes as zero (OI-0001-007)
- **Type:** 3
- **Verified:** yes — Review 0001 finding (R0001-0049), gate-accepted, user-routed track
- **Blocked by:** the v0.4 breaking-change window — the honest fix changes the public return type
  (`Option<u64>` or a `(total, complete)` pair)
- **Blocker corrected 2026-09-02 — the line above is kept as written and is now false.** Same dead
  blocker as OI-0001-005 above, found by grepping this whole file for it rather than fixing it
  twice: the v0.4 breaking-change window closed with the 0.4.0 release of 2026-08-17
  (`CHANGELOG.md`), and the 0.5.0 window is open and already carrying five `!` commits from the last
  two days (`d952c59`, `804c005`, `8c2d982`, `246c131`, `5a0c035`), with `Cargo.toml` still at
  0.4.0. There is a live breaking window; this entry was waiting on one that had closed. The defect
  is unchanged and live — `content_multiset_digest_and_size` in `src/inspection.rs` accumulates
  inside `if let Some(size)` and returns a plain `Result<(String, u64)>`, so an entry with
  `size: None` contributes zero with nothing in the return to say so, reached from the public
  `calculate_content_multiset_digest_and_size` and its `calculate_manifest_summary` shim across 18
  call sites. What is left is a return-shape choice, not a wait: `Option<u64>`, a
  `(total, complete: bool)` pair, or a typed struct in the style of `Cap` / `CompressionRatio` /
  `WritableFormat`. Re-filing out of Type 3 is left to the owner rather than done here.
- **LANDED 2026-09-03 (`62129b9`) — the third option was taken.** The return-shape choice is made:
  a typed newtype, `SizedContentTotal` in `src/inspection.rs`, in the style of `Cap` /
  `CompressionRatio` / `WritableFormat` as this entry suggested. It carries the sized byte total
  alongside the sized and unsized entry counts behind private fields, with `sized_bytes()`,
  `exact()`, `is_complete()`, `sized_entries()`, `unsized_entries()` and a `Display` impl, so a
  total computed over incomplete size metadata can no longer be read as exact.
  `calculate_content_multiset_digest_and_size`, the `calculate_manifest_summary` shim and both
  `ReadArchive` mirrors return it. Recorded under CHANGELOG `[Unreleased]` → Breaking, and
  OI-0001-007 is RESOLVED. The prose above is left as written: it is the record of an entry that
  was blocked on a window that had already closed, which is why it was re-examined at all.
- **Sources:** docs/project/open-issues.md#OI-0001-007, reviews/reviewed/0001.md#R0001-0049, ticgit:cc667f89
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-17
- **Description:** The content-total walk adds only `Some(size)` and returns a plain `u64`, so an
  entry whose size the format never declared contributes zero with nothing in the return value to
  say so, and an advertised exact total can be an arbitrary underestimate.
- **Background:** Medium severity. R0001-0014 (landed this run) makes libarchive report unknown
  sizes honestly as `None` instead of `Some(0)` — better internally, and equally invisible at this
  API. Callers comparing two totals as exact quantities can conclude two archives hold the same
  bytes when one has unknown-size members.

- **DISCHARGED 2026-09-04.** Re-checked and not refuted at the exact symbol: the accumulation in
  `content_multiset_digest_and_size` is a total match on `entry.size`, so an entry whose size the
  format never declared is counted as unsized rather than folded in as zero, and the total no
  longer claims to be exact when it is not.

### The sparse-TAR exactness tripwire cannot fire on a bsdtar host
- **Type:** 3
- **Verified:** yes — reopen verified 2026-08-13; a reviewer reproduced bsdtar 3.5.3 writing a
  dense 1,052,160-byte archive from `tar -cSf`, and the test now skips on it
- **Blocked by:** nothing — **CLOSED 2026-09-03** by the committed-fixture route (see the closing
  note at the end of this entry). Formerly: a committed sparse-TAR fixture or a CI job on a
  GNU-tar host.
- **Sources:** docs/records/DCR-011-digest-exactness-for-crc-less-entries.md,
  tests/digest_exactness_test.rs, ticgit:1340e934
- **Unfiled:** recorded here rather than ticketed — it is a coverage gap in an already-landed
  change, and its prerequisite is an existing ticket
- **First seen:** 2026-08-13
- **Last seen:** 2026-08-21
- **Description:** Digest and stream exactness assume libarchive materialises sparse holes as
  zeros. If some reader returned only the stored data blocks, an exact bound would read that as
  truncation and produce a false `Corruption`. DCR-011 names a sparse-TAR test as the tripwire for
  that, but on macOS the tripwire does not arm.
- **Background:** bsdtar accepts `tar -cSf` and exits 0 while documenting `-S` as extract-mode-
  only, so it writes a dense archive; the test keyed its skip on the exit status and therefore ran
  to completion against a non-sparse member, asserting that a mostly-zero TAR entry digests and
  streams exactly. That is true and is not the property DCR-011 claims to be guarding. The test
  now checks the produced archive's size and skips loudly when it is at or above the logical
  member size, naming bsdtar as the cause, so a green run on a Mac can no longer be misread as
  evidence the sparse case is covered — but the risk itself is simply unmitigated on that host. It
  is type 3 rather than 1 because closing it needs something the repository does not have: either
  a committed sparse-TAR fixture, which removes the CLI dependency entirely and is the cleaner
  answer, or a CI job on a GNU-tar host. The second is blocked on there being any CI at all. Low
  urgency — the risk is hypothetical, no real-world variant has tripped it, and the recorded
  response if one ever does is to gate exactness on non-sparse entries rather than ship a false
  `Corruption`.
- **Restated 2026-08-21:** the lane no longer skips at runtime — under OI-0056-010 it is
  `#[ignore]`d with the reason and the exact command line, on the principle that a lane which
  returns early reports success having tested nothing. That is the honest shape, and it does not
  change this entry: the risk is still unmitigated on a bsdtar host, and the two ways to close it are
  still a committed sparse-TAR fixture (the cleaner answer, since it removes the CLI dependency
  entirely) or a CI job on a GNU-tar host, which is blocked on there being any CI at all.
- **Exit list corrected 2026-09-02 — the facts above hold, the list of ways out is incomplete.**
  Re-verified first-hand: this host has only bsdtar 3.5.3, there is no `gtar` / `gnutar` and no
  `/opt/homebrew/opt/gnu-tar`, the lane is `#[ignore]`d in `tests/digest_exactness_test.rs` with the
  reason and the exact `--ignored` command line and hard-asserts a `tar` is present rather than
  skipping, and there is still no CI configuration anywhere in the repository (ticgit `1340e934`),
  so the CI exit is genuinely blocked. What the entry omits is the exit **this repository already
  used, four days before this lane was last restated**: install the tool on the dev host, generate
  the fixture once, and commit the bytes. `scripts/generate-rar-fixtures.sh` is the working
  precedent for exactly that shape — 172 lines driving `/opt/homebrew/bin/rar`, committed in
  `8c9f10a` together with the fixtures it produced. GNU tar is free and one `brew install gnu-tar`
  away, unlike the proprietary `rar` the owner nonetheless installed, so the tool-availability
  framing here is *weaker* than one this repository has already overcome. The generalisable rule,
  which is why this correction is written down rather than just acted on: any entry whose blocker is
  "the tool is not on this machine" must be re-verified by running `which`, not by re-reading the
  entry. The RAR-fixtures entry discharged on 2026-09-02 asserted the `rar` CLI "is not installed
  and cannot be vendored" while it had been at `/opt/homebrew/bin/rar` for a week and the fixtures
  it called impossible were already committed.
- **CLOSED 2026-09-03 — the fixture route was taken, and the lane now runs.**
  `scripts/generate-tar-fixtures.sh` and `tests/fixtures/sparse.tar` (10,240 bytes, typeflag `S`,
  1 MiB logical) are committed, and `sparse_tar_entry_digests_and_streams_to_clean_eof` is a plain
  `#[test]` — no `tar` CLI, no skip, no `#[ignore]`. It ran green in the 2026-09-03 gate
  (`test sparse_tar_entry_digests_and_streams_to_clean_eof ... ok`), so DCR-011's hole-
  materialisation tripwire is armed on every host for the first time. The lane hard-fails if the
  fixture is ever dense or loses its `S` typeflag, so it cannot silently decay back into "a
  mostly-zero member digests exactly". The prose above is left as written — it is the record of a
  blocker that was re-verified rather than re-read, and its generalisable rule is what produced
  this close.

- **DISCHARGED 2026-09-04.** Its own closing note was true and is now confirmed by a second
  reader who re-derived it from the fixture's raw bytes rather than from the note:
  `sparse_tar_entry_digests_and_streams_to_clean_eof` is a bare `#[test]` with no `#[ignore]` and
  no `tar` shell-out, and `tests/fixtures/sparse.tar` is committed. This entry was already
  discharged in its body while its `- **Type:** 3` line and its position in the live Type 3
  section said otherwise — the exact heading-versus-body split this file has now recorded four
  times.

### Discharged 2026-09-02 — nine finished entries and one stale premise, from Type 2 and Type 3

Ten entries, each checked against the tree before being discharged, per this file's rule that an
entry is discharged only when the property it describes is false against the tree. Verdicts and the
evidence they rest on:

- **Libarchive header-status policy split across six read walks (OI-0080-006)** (`12d4310b`,
  closed) — one policy, one call site, and a source-shape test that enforces it.
  `unsafe fn next_header_status` in `src/ffi/libarchive_wrapper/reader.rs` is now the only place
  production code calls `archive_read_next_header`, and all eight read walks go through it; the one
  other hit in `src/` sits inside `src/ffi/libarchive_wrapper.rs`'s `#[cfg(test)] mod tests`, which
  is test code, not a read walk. `ARCHIVE_WARN` is accepted everywhere and its text is no longer
  discarded — it returns as `HeaderStatus::Warned`, reaches callers as
  `ArchiveWarning::BackendAdvisory`, and drains through `Archive::take_backend_warnings`.
  `tests/libarchive_header_policy_test.rs` pins the *shape*, which a behavioural test cannot:
  `every_header_read_goes_through_the_single_policy_helper` asserts exactly one call site and that
  it sits inside the helper, and `no_read_walk_compares_the_warn_status_on_its_own` bounds the
  stray `ARCHIVE_WARN` comparisons; behavioural siblings pin that listing and integrity agree on a
  WARN-producing archive and that the advisory text survives to the caller. **One remainder was real
  and is fixed in this same pass rather than carried:** Required Action 3 —
  `docs/investigation/codebase/ffi-libarchive.md` still asserted the *old* split as current, which
  is a document contradicting the tree rather than merely lagging it.
- **Encapsulate public-field structs (OI-0076-005)** (`479aa5b8`, closed) — the one discharge here
  on a stale premise rather than on finished work, and the distinction is worth keeping. The entry
  exists to collect an "accessor-shape decision"; that decision has been made and written down
  elsewhere, so the entry has nothing left to collect. The `#[non_exhaustive]` half is complete —
  `ExtractionOptions` and `CompressionOptions` both carry it in `src/options.rs`, as do 30-plus
  public types across `src/`. The demotion half, which genuinely cannot land before the missing
  `level` / `progress` setters exist (demoting today would strand both), is now its own OPEN ticket
  `c1296744`, filed 2026-09-01, which is the fuller record: it carries acceptance criteria, scope,
  out-of-scope and verification commands this entry does not, and it already fixes the accessor
  shape — bare name for `Copy` values, `_ref` for references, `has_` for boxed callbacks. The
  entry's third item is a `write-diataxis-manual` handover rather than API work: seven English
  manual pages hold `ExtractionOptions {` literals, and two reference pages are outright false
  against the tree (`options-and-defaults.md` says "All fields are public and the struct is not
  `#[non_exhaustive]`"; `public-api-surface.md` says "Nine public types are marked
  `#[non_exhaustive]`" against 30-plus). Nothing here is owed by the owner. OI-0076-005 itself
  stays OPEN and carries a dated 2026-09-02 update saying where its residual now lives.
- **Manifest-based recursive creation (OI-0080-005)** (`330f3851`, closed) — the entry's own text
  names root-preservation (R0081-0046) as "the whole remaining scope of this entry", and it landed.
  `src/ffi/common.rs` defines `archive_base_for_root()` and `compose_archive_path()` with
  `DEFAULT_ROOT_ARCHIVE_NAME = "rootfs"`, called from `walk_directory_tree()`, which
  `SourceManifest::build` uses — so both writers inherit the behaviour instead of each implementing
  it, which is the point of the manifest model. Five unit tests pin it, including the `/rootfs` →
  `rootfs/rootfs` collision case. Landed in `2832f40` (2026-08-26) and documented as a behaviour
  change in `CHANGELOG.md`. Required Action 4 asked for a choice between synthesising a stable
  archive name and documenting the drop; the first was taken. Reported, not done here: the ruling
  has no `docs/records/` record, unlike the comparable output-shape change that got `DCR-013`.
- **Listing-drift guards compare only entry names (OI-0001-002)** (`f84b31d1`) — discharged from
  Type 2 because the *decision* is made, not because every acceptance criterion is met, and the
  entry already says so in two appended paragraphs. Verified against the tree rather than against
  those paragraphs: `src/fs_identity.rs` defines `FileIdentity` with capture / revalidate and the
  "archive {} identity changed since this handle was opened" refusal; `src/ffi/wrapper.rs` captures
  it and compares in `fresh_handle`, absorbing the old `UnrarFileIdentity` onto the shared type; and
  the 7z, ZIP and libarchive sites and their tests assert `OperationBlocked` carrying "identity
  changed". The choice — bind the handle to the archive **file's** identity rather than build the
  per-entry metadata fingerprint the Required Actions ask for, made on false-positive risk — is the
  owner's and is recorded in `docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md`,
  registered in `docs/records/index.yaml`. Type 2 means a decision is owed; none is. That
  OI-0001-002 stays PARTIALLY LANDED is a register-status fact about the criteria, not an open
  question, and the off-Unix length-only residual is already re-homed to ticket `101349` (filed
  2026-09-01, blocked). Reported, not filed here: DCR-014's own residual — the same-inode,
  same-length in-place rewrite that identity cannot see — has no ticket, unlike the Windows half.
- **ZIP duplicate-collapse guard is neither source-atomic nor applied across the API
  (OI-0001-003)** (`25285d67`, closed) — both halves verified in the tree, including the record half
  that the 2026-08-21 pass recorded as absent. `src/ffi/zip_wrapper/raw_directory.rs` defines
  `RawCentralDirectory` with the `any_undetected` flag and reads through
  `ZipArchive::with_cached_file` — "never a second `File::open`", which is the atomicity fix
  R0001-0026 asked for. All three gates exist in `src/ffi/zip_wrapper.rs` — `reject_if_duplicate`,
  `reject_if_collapsed`, `reject_if_unlocalizable` — wired to `list_files`, `extract_all`,
  `validate_integrity`, `extract_file` and `extract_to_stream`. Required Action 3 is done too:
  `DCR-009` carries a second dated amendment, "Amendment (2026-08-21, OI-0001-003 landed …)",
  committed in `33712ee`. That amendment is exactly what the register's 2026-08-21 box called
  "verified absent"; the dated note stays as written and the correction is appended in
  `docs/project/open-issues.md` instead of replacing it.
- **Recursive creation drops metadata for nonempty directories (OI-0001-010)** (`9cc3d714`, closed)
  — the split the 2026-08-21 pass found is closed on both sides. `src/ffi/zip_writer.rs` defines
  `add_directory_entry_with_metadata(archive_path, mtime, mode)`, applying
  `FileOptions::last_modified_time` from `system_time_to_zip_datetime` and, under `#[cfg(unix)]`,
  `unix_permissions(mode)`; the metadata-free `add_directory_entry` now delegates to it with
  `None, None`. `src/creation/manifest.rs`'s `write_into` passes `entry.mtime` and `entry.mode` on
  the ZIP arm exactly as it does on the libarchive arm, so `ZipWriter` no longer emits mode-less,
  mtime-less directory entries. The round-trip is tested on **both** writers, not one:
  `assert_nonempty_directory_metadata_survives` is driven by
  `test_add_directory_recursive_preserves_nonempty_directory_metadata` (TAR, 1-second tolerance) and
  `test_add_directory_recursive_preserves_nonempty_zip_directory_metadata` (ZIP, 2-second tolerance
  for the DOS timestamp), each asserting the stored directory mtime against the source and the
  `0o750` mode on Unix. Action 3 is done: `docs/records/DCR-013-recursive-creation-emits-directory-metadata.md` exists and is registered in
  `docs/records/index.yaml`.
- **Libarchive integrity cannot separate an operational I/O failure from archive corruption**
  (`cf1474`, closed) — landed as the entry's own appended "Ruled and landed 2026-08-26" note
  describes, and wired into the site that matters rather than merely defined.
  `src/ffi/libarchive_wrapper.rs` defines `OPERATIONAL_FAILURE_MARKERS` — seven I/O verbs, including
  "Error reading", "Can't open" and "Failed to open" — and `is_libarchive_operational_failure`
  beside the existing `is_libarchive_checksum_failure`; `classify_libarchive_error_at` in the reader
  wraps the one classifier, and OI-0080-006's header helper calls that same wrapper, so the crate
  has one classifier rather than two. `test_integrity` calls it and matches on
  `ArchiveError::Password | ArchiveError::Io`, leaving everything else in `failed_files` — so a
  truncated tar is still a listed failed file rather than a walk-ending error, which is precisely
  the regression this entry warned the fix could cause. Two unit tests pin both directions,
  including the case-sensitivity case "error reading", and that the two message discriminators do
  not overlap. Reported, not done here: the owner's ruling has no `docs/records/` record, only the
  code comments and this entry.
- **UnRAR callback answers volume-change with a non-abort code, risking an unbounded retry**
  (`d3cfce`) — read as trampolines rather than as tickets. `unrar_handle_callback`'s
  `UCM_CHANGEVOLUME` / `UCM_CHANGEVOLUMEW` arm returns `1` only when `p2 == RAR_VOL_NOTIFY` and
  otherwise sets `UnrarAbort::MissingVolume` and returns `-1`; the `user_data == 0` prologue makes
  the same discrimination without a context, and `unrar_process_callback` carries the identical
  two-arm policy. No path answers `RAR_VOL_ASK` with a non-negative code — the property this entry
  names — so `DllVolChange`'s `DllVolAborted` disjunct is now true, and because the callback is
  restored after every `RARProcessFile` the listing walk's `RAR_SKIP` no longer meets the SDK's
  no-callback branch. The entry's "Still owed" bullet is false as of today:
  `tests/fixtures/test_multivol.part{1,2,3}.rar` have existed since 2026-08-26, fixture ticket
  `8c29f8` is closed, and `volume_set_missing_its_middle_volume_fails_bounded` in
  `tests/rar_multivolume_test.rs` stages part 1 plus part 3, asserts the call
  returns, asserts the message contains "next volume" and "VolumeSetReport", and asserts it does
  *not* contain "ERAR_EOPEN". Five unit tests pin both arms. Both of `d3cfce`'s Expected bullets are
  satisfied; the ticket is open only because nobody closed it. The "refuse up front from
  `VolumeSetReport`" option this entry floats is subsumed by `3b4d15`, now in Type 1.
- **Old-style RAR continuation volumes cannot discover their set (OI-0001-006)** (`61660f`, closed)
  — landed and pinned, not merely claimed. `src/format/multipart.rs` is the typed parser from
  `4a791fc`; `VolumeScheme::RarOldStyle` is documented as "base.rar, base.r00, base.r01 … rolling
  into base.s00", and `parse_volume_name` derives the base from any member, with no `.rar`-only
  source predicate left — which is exactly the asymmetry this entry described. The acceptance
  criterion is tested literally rather than approximately:
  `src/inspection/tests.rs::test_detect_multipart_old_style_set_is_the_same_from_every_member`
  stages `archive.rar` / `.r00` / `.r01` as byte-copies of `tests/fixtures/test_rar5.rar` and
  asserts the identical `MultipartLayout::Multi { parts: [main, r00, r01] }` from every entry point.
  The entry already carried a "Landed 2026-08-29" paragraph and was simply still filed under
  Type 3.
- **RAR test fixtures: no archive in the repository carries a recovery record** (`8c29f8`, closed)
  — the premise is false in every particular, and the blocker was a tool-availability claim that had
  gone stale. `tests/fixtures/test_recovery.rar` is now 295 bytes with an `RR` service header at
  offset `0x6c`, not the 97-byte byte-for-byte twin of `test.rar` / `test_rar5.rar` this entry
  describes; `tests/fixtures/test_encrypted_recovery.rar` (668 B, `-hptest123 -rr5p`) and
  `tests/fixtures/test_encrypted_data_recovery.rar` (422 B, `-ptest123 -rr5p`) both exist, closing
  both the "no fixture that is both encrypted and recovery-bearing" claim and R0001-0089's residual
  gap, and `tests/recovery_percentage_edge_cases.rs` asserts `(true, Some(5))` against them, so the
  positive branch of the contract has a live fixture at last. **The blocker is corrected here rather
  than in the entry, because the entry travels verbatim:** "the proprietary `rar` CLI … is not
  installed and cannot be vendored" is false — `/opt/homebrew/bin/rar` is a Homebrew cask symlink
  present since at least 2026-08-26, and `scripts/generate-rar-fixtures.sh` (172 lines, committed in
  `8c9f10a`) drives it to generate exactly the fixtures this entry called impossible. The blocker
  dissolved a week before the entry was last read, and nothing but running `which` was needed to
  find that out. The one true residual it spawned — header-encrypted archives reporting no recovery
  record (`3f8790`) — is its own entry and already records "Landed 2026-08-26".

Two things this pass reports rather than does, because they are outside what a backlog edit may
touch. First, TicGit: `d3cfce` is the one discharged entry above whose ticket is still open, and it
is open only for want of a close — both of its Expected bullets are satisfied in the tree. Two
further tickets have drifted the other way and are worth a look before anyone runs `ti-pick-next`:
`ffccd4` (cross-compilation) and `96be20d6` (ZIP extended timestamp) are both in state `new` while
this file files them under Type 3, so an agent could claim either believing it is unblocked work.

Second, `DCR-015`'s "Gained" section asserts that multi-volume RAR SFX chains now resolve, while no
test in `tests/` pairs a multi-volume set with an SFX stub — `tests/rar_multivolume_test.rs` has no
SFX case. That was going to be filed here for the record owner, since record bodies are
content-immutable. It turns out not to need filing: the working tree already carries an uncommitted
`## Amendment (2026-09-02, backlog re-triage — the multi-volume claim is untested)` on that record,
saying the same thing and naming the two properties that would have to hold beyond the offset
arithmetic. Recorded so the next pass does not file it a second time.

The ten entries as they stood, preserved verbatim rather than summarised, because their dated
verification notes are the record of how each conclusion was reached:

### Libarchive header-status policy split across six read walks (OI-0080-006)
- **Type:** 2
- **Verified:** yes — re-read 2026-08-21: **eight** `archive_read_next_header` call sites in
  `src/ffi/libarchive_wrapper/reader.rs`, not the six counted on 2026-08-07. The asymmetry is
  unchanged and current. Three reject `ARCHIVE_WARN` by testing `result != ARCHIVE_OK`: the
  metadata listing walk (which routes through `classify_libarchive_error`, so a header-encrypted
  archive surfaces as `Password`), `extract_all_with_options` and `extract_file_with_options`
  (both plain `ArchiveError::format`). Five accept it by testing
  `!= ARCHIVE_OK && != ARCHIVE_WARN`: the AD detection probe, the integrity walk and the stream
  walks. So the observable consequence the Description names is live — `validate_integrity()` can
  call an archive clean that `list_files()` refuses.
- **Sources:** ticgit:12d4310b, docs/project/open-issues.md (OI-0080-006), R0080-0018,
  src/ffi/libarchive_wrapper/reader.rs, docs/investigation/codebase/ffi-libarchive.md
- **First seen:** 2026-08-07 (recovered by `/indy-review-cleanup`; never routed at gate time)
- **Description:** `test_integrity` and both stream walks accept `ARCHIVE_WARN`;
  `list_files_metadata_only_uncached`, `extract_all_with_options` and `extract_file_with_options`
  reject it. One archive can therefore be "clean" to integrity and "broken" to listing.
- **Background:** Needs a ruling, not just a sweep — `checked_data_skip` standardised OK/WARN for
  *skips* (OI-0076-007), but accepting WARN on a listing walk is a separate call. The investigation
  doc already asserts the uniform contract that only three sites implement.
- **Ruled and landed 2026-08-26.** Owner ruling: accept everywhere *and* keep the text everywhere.
  All eight call sites now go through one helper, `next_header_status`, which is the only place
  the policy is decided, and each site surfaces libarchive's own message as the new
  `ArchiveWarning::BackendAdvisory`. Adding the variant is not a break — `ArchiveWarning` was
  already `#[non_exhaustive]`.

  The predicted cost did not materialise. Giving seven methods a warning channel would have meant
  changing three `ArchiveBackend` **trait** methods (`test_integrity`,
  `visit_payloads_by_listing_id`, `extract_file`), forcing the ZIP, 7z and UnRAR backends to carry
  a channel for a condition only libarchive produces. A per-handle sink gives the same observable
  outcome with no signature change: `extract_all` drains it into the warning list it already
  returns, and `Archive::take_backend_warnings()` — on the facade, not just the backend — reaches
  the rest. The one property a sink is weaker on is that a caller can ignore it; the extraction
  path, which is where it matters, carries them automatically.

  Verified against an archive that really makes libarchive return `ARCHIVE_WARN` (a tar whose pax
  extended header holds a malformed record; confirmed independently with the system `bsdtar`).
  Both halves proven non-vacuous by injection: rejecting WARN fails the listing/integrity
  agreement test, dropping the text fails the preservation test with `warnings: []`. A
  source-shape guard in `tests/libarchive_header_policy_test.rs` fails if a ninth call site
  appears outside the helper — the divergence class a behavioural test cannot catch — and it was
  proven non-vacuous by injecting one. Landed with cf1474, which it required.

### Encapsulate public-field structs (OI-0076-005)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0076-005, ticgit:479aa5b8
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Finish the encapsulation pass: `ArchiveEntry` (deprecate `new` / `directory`,
  demote public fields) and the `CompressionOptions` deprecation timeline.
- **Background:** `ExtractionLimits` is done — Innovation I1 removed its public fields outright
  (pre-1.0) behind `ExtractionLimitsBuilder`, with typed `Cap` and exact rational
  `CompressionRatio`. The two remaining items are v0.4 breaking changes and need a timing +
  accessor-shape decision, coordinated with the format-specific option builders.
- **Landed 2026-08-29 (the `#[non_exhaustive]` half, five structs of six).**
  `CompressionOptions`, `ModificationOptions`, `ValidationReport`, `ResultWithWarnings<T>` and
  `StreamChecksum` now carry the attribute, joining `ArchiveEntry`. Nine external construction
  sites moved: four in `examples/create_archive.rs` and one in `examples/modify_archive.rs` to
  `CompressionOptions::for_writable(WritableFormat::…)` plus field assignment for a non-default
  `level`/`password`; the `src/lib.rs` crate-doc example and
  `tests/integration/backend_caching_baseline.rs` off `..Default::default()` to the same
  constructor; `tests/review_0068_test.rs` to `ModificationOptions::new().with_backup(".bak")`;
  and `tests/format_compatibility_test.rs`'s `test_validation_report_structure` deleted — it
  fabricated an *output* type and then asserted the four values it had just written, which
  `src/inspection/tests.rs` already covers in-crate and
  `tests/integration/format_compatibility.rs` already covers against a real report. Nothing under
  `src/` needed an edit: `#[non_exhaustive]` never restricts the defining crate.
  **No new constructor was added, for any of the five**, because none was missing: the two
  input-ish types are reachable through `CompressionOptions::for_writable`/`::try_new` and
  `ModificationOptions::new`/`.with_backup`, plus field assignment for the rest (the fields stay
  `pub`); `ResultWithWarnings::ok`/`::with_warnings` between them set both of its fields; and
  `ValidationReport`/`StreamChecksum` are outputs nobody outside builds.
  What the attribute buys is field-addition freedom and nothing else — it enforces no invariant,
  since the fields remain `pub` and assignable. The ticket's premise that "while the fields stay
  public every invariant is advisory" is wrong and was not repeated:
  `CompressionOptions::validate_for_format()` is called by `Archive::create` and twice on the
  modify path, so a loosely-built value is still rejected at the call. What is lost is *type-state*,
  not safety.

  **Three things were left. Item (1) is discharged as of 2026-09-01; this entry stays for the
  other two.**
  (1) **`ExtractionOptions` — DISCHARGED 2026-09-01.** It was split out deliberately, not
  overlooked: 9 public fields, and it is the one type where `..Default::default()` was the
  idiomatic in-tree form, so the attribute there was a larger migration than the other five
  combined and wanted its own decision. It now carries `#[non_exhaustive]`, joining the other six,
  and it gained the constructor the other five did not need: `ExtractionOptions::new(destination)`
  (defaults plus the destination) with consuming setters `.overwrite`, `.preserve_permissions`,
  `.preserve_times`, `.verify_crc32`, `.limits`, `.filter` and `.progress`, chaining off the
  pre-existing `.password`. `.filter` and `.progress` box internally, so callers pass the closure
  or the callback itself. Two shapes stay field assignment and no setter is owed for either: an
  already-boxed `Box<dyn ProgressCallback>`, which does not satisfy `impl ProgressCallback` because
  the trait has no impl for the box (`opts.progress = Some(the_box)`), and clearing an `Option`
  back to `None` (`opts.progress = None`, `opts.filter = None`). `Default` still exists and a bare
  `ExtractionOptions::default()` still compiles outside the crate; only the literal form is gone,
  including `..Default::default()`, which the `E0639` rule refuses by syntax whatever the base
  expression is.

  **The site count this item used to carry was wrong, and is corrected rather than carried
  forward.** It said "44 external construction sites (39 struct literals across `tests/`,
  `examples/` and `benches/`, plus 5 more in `src/` doc examples)". The real figure is **36 + 5 =
  41**. The 39 was a raw grep for `ExtractionOptions {`, and three of its hits are not
  constructions at all: two in `tests/common/mod.rs` — a doc comment that quotes the literal form,
  and the `-> ExtractionOptions {` brace of `default_extraction_options`'s own signature — and one
  in `tests/manual_conformance.rs` (~line 506), which is a **string literal** inside a parser unit
  test, not code that is compiled as a construction. `benches/` contributes **zero** sites despite
  being named in that sentence: the directory came from the grep's argument list, not from a hit.
  (2) **`CompressionOptions` field demotion** (the 0.5.0 bullet in its type docs) — it cannot land
  as-is. No constructor or setter on the type takes a `level` or a `progress`, so demoting the
  fields today would make both unreachable from outside the crate. It needs that setter pair, or a
  full builder, designed first.
  (3) **The manual bundle is now stale and its `--ignored` snippet lane is red.**
  `manual/how-to/user/en/create-an-archive.md`'s "One complete example" is a compiled `rust` fence
  (it is *not* named in `tests/fixtures/manual/unmarked_fragments.txt`) and builds
  `CompressionOptions` with a struct literal, so `cargo test --test manual_snippets -- --ignored`
  will now report `E0639` against it. Prose on at least four pages went stale with it:
  `create-an-archive.md` ("the type is not `#[non_exhaustive]` in 0.3"),
  `options-and-defaults.md` (two claims), and `public-api-surface.md` (the "nine public types"
  count, and `ResultWithWarnings<T>` listed as **not** `#[non_exhaustive]`). None of it was
  hand-fixed on purpose: editing a page body invalidates its `synced_hash`, and both
  `manual/log.md` and the allowlist header require that to ride a `write-diataxis-manual` sync run
  with a log entry rather than a hand-edit — that is what commit `005a9ad` got wrong.

  **Enlarged 2026-09-01 by the `ExtractionOptions` attribute. This sub-block is the handover to
  the next `write-diataxis-manual` sync run — read it before starting one.**
  * **Seven currently-COMPILED fences begin failing `E0639`** in the `--ignored` lane of
    `tests/manual_snippets.rs`: `manual/how-to/user/en/choose-an-extraction-api.md` (**two**
    blocks), `manual/how-to/user/en/stream-a-large-entry.md`,
    `manual/how-to/user/en/extract-multi-part-rar-sets.md`,
    `manual/how-to/user/en/report-progress-and-cancel.md`,
    `manual/how-to/user/en/verify-archive-integrity.md` and
    `manual/tutorials/user/en/getting-started.md`. That is **on top of** the
    `create-an-archive.md` `CompressionOptions` block named above, which the five-struct change
    already turned red.
  * **Allowlisting them is blocked three ways** by `tests/manual_snippets.rs`'s own floors, so the
    usual escape — park the block in `tests/fixtures/manual/unmarked_fragments.txt` — is genuinely
    unavailable, not merely discouraged. It would push allowlist entries to **38** against
    `MAX_UNMARKED_FRAGMENTS` 34, allowlisted blocks to **41** against `MAX_ALLOWLISTED_BLOCKS` 36,
    and drop checked snippets to **24** against `MIN_CHECKED_SNIPPETS` 28. That last floor is
    asserted by `collection_is_not_vacuous`, which runs in the **default** lane, so the workaround
    would turn a plain `cargo test` red rather than keeping the breakage confined to `--ignored`.
    A real sync is the only fix.
  * **Two reference pages now state things that are FALSE, not merely stale.**
    `manual/reference/user/en/options-and-defaults.md` says outright that `ExtractionOptions`'s
    fields are public and that "the struct is not `#[non_exhaustive]`", and goes on to describe
    struct-literal construction as supported. `manual/reference/user/en/public-api-surface.md`
    says **nine** public types are `#[non_exhaustive]` and presents that as the complete set for
    0.4.0 — a claim the five-struct change already made wrong by five, and this one makes wrong by
    six.
  * **Do not launder the pre-existing drift signal.** Two of the affected pages —
    `stream-a-large-entry.md` and `getting-started.md` — are already in `manual/log.md`'s
    pre-existing-drift set, and `getting-started.md` was **deliberately edited without re-hashing**
    on 2026-08-17 in order to preserve that signal. A sync run that re-hashes them while fixing the
    fences would silently erase the record of an older, unrelated problem. Fix the fences and keep
    the drift recorded.
  * **One break the snippet lane cannot see, recorded separately because it is the worse case.**
    The two `ExtractionOptions` literals on
    `manual/how-to/user/en/extract-untrusted-archives-safely.md` sit inside fences that are already
    named in `tests/fixtures/manual/unmarked_fragments.txt`, so they will **not** surface as a
    snippet failure. That page will go on publishing non-compiling code to readers while the lane
    stays green on it. A lane that cannot see a break is worse than one that reports it: nothing
    will remind the next sync run that this page needs the same edit as the seven above.

### Manifest-based recursive creation (OI-0080-005)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0080-005, ticgit:330f3851
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-21
- **Description:** Replace the validate-walk + emit-walk split with a single manifest-driven
  traversal; also define root-preservation semantics (R0081-0046).
- **Background:** Two independent `WalkDir` traversals allow a TOCTOU between validation and
  emission. Needs a design decision on fd-pinning depth (open-at-validation vs path+identity
  revalidation) and couples to the v0.4 backend-trait work.
- **Narrowed 2026-08-21 (ticgit `330f3851`, closed) to Required Action 4 only.** The single-walk
  manifest landed: `src/creation/manifest.rs` builds one `SourceManifest` (path, kind, size, mtime,
  unix mode, and inode identity on Unix), reserves every entry in the write-mode namespace as it
  records it, and is replayed by a backend-agnostic `write_into`, so neither writer re-walks. The
  fd-pinning depth question was decided the cheaper way and documented as such — path + identity
  revalidation immediately before each source reaches the backend, with the module stating plainly
  that the *set* is pinned and the verify-to-open window is narrowed rather than closed. Each drift
  class gets its own error so a caller restoring a backup can tell them apart. **What is left is the
  root-preservation semantics (R0081-0046) — **resolved 2026-08-26, see below:** when the added
  directory is a filesystem root the
  relative path strips to empty and the root entry is skipped, and nothing in `src/creation.rs` or
  `src/creation/manifest.rs` mentions R0081-0046 or a root case — the manifest model inherited the
  behaviour without ruling on it. Synthesize a stable archive name, or document the drop. That is
  the whole remaining scope of this entry.

### Listing-drift guards compare only entry names (OI-0001-002)
- **Type:** 2
- **Verified:** yes — Review 0001 finding (R0001-0020), gate-accepted, user-routed track
- **Sources:** docs/project/open-issues.md#OI-0001-002, reviews/reviewed/0001.md#R0001-0020, ticgit:f84b31d1
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-21
- **Description:** All five backend drift guards validate a positional index by normalised path
  alone; entry type, declared size, CRC and encryption status are in the cached snapshot and never
  compared. An archive rewritten to keep names while replacing payloads passes every guard.
- **Background:** High severity. OI-0081-001 (RESOLVED) names these cross-checks as the mitigation
  for the detect-then-reopen class, so the mitigation is weaker than it reads. Needs decision because
  the mechanism is a design choice across five backends and the failure mode of getting it wrong is
  a hard `OperationBlocked` on legitimate archives — the live walk must normalise every participating
  field exactly as `parse_entry` does, per backend, and that agreement has to be demonstrated rather
  than assumed.
- **Ticket closed, work not landed (2026-08-21).** `f84b31d1` was closed `resolved` with the
  comment "The comparison is widened to the fields that make an entry the same entry". Checked
  first-hand against the tree by reading every guard site, and it is not: libarchive's bulk walk
  compares `listing.get(idx).path` against the normalised walked pathname and nothing else; its four
  single-entry seeks and the streaming search go through `listing_drift_mismatch(index, expected,
  found)`, whose parameters are an index and two **names**; ZIP's `check_listing_drift` compares
  `zip.name_for_index(target_id)` normalised against `validated_path`; 7z's visit-order check and
  both single-entry guards compare the normalised name; UnRAR's `extract_file_core` and bulk walk
  use the same name-only pair. There is no fingerprint helper anywhere in `src/` — no hit for
  `fingerprint` or `entry_matches`, and no guard site reads a cached entry's `size`, `crc32`,
  `entry_type` or encryption flag — which is exactly Required Actions 1 and 3. Neither commit
  message of 2026-08-21 mentions this work. Nothing is half-landed, so there is nothing to revert:
  the entry stands as written and its "Impact if deferred" reading is still the accurate exposure.
  Reopening the ticket, or filing a successor, is its closer's call.
- **Discharged 2026-09-01 — by file identity, NOT by the per-entry fingerprint the criteria ask
  for.** Read the previous note as still true of the tree it described; this note records what
  landed afterwards, and the two do not conflict. Every read backend now binds its handle to the
  archive **file's** identity — `(dev, ino, len)` on Unix, `len` alone off Unix — captured when the
  handle is opened and re-checked at every by-path re-open, refusing with `OperationBlocked`
  carrying "identity changed". libarchive got a bracketed capture at `open` and a bound re-open at
  all six read sites plus the stream reader (`open` keeps the raw opener and brackets it inline,
  being the capture point rather than a comparison point); ZIP captures from an `fstat` of the descriptor every
  later read uses; 7z captures and compares inside `open_reader` with an op label threaded from its
  six callers; UnRAR compares in `fresh_handle` and its pre-existing `UnrarFileIdentity` was
  migrated onto the shared type. All five name and cardinality guards were **kept** — the binding
  is additive.
- **Do not read the Required Actions against the tree and conclude this is unfinished.** The
  acceptance criteria asked for a per-entry metadata fingerprint (type, declared size, CRC,
  encryption) applied at all five guard sites; that approach was **rejected by the owner**, and no
  fingerprint helper exists or is going to. The reason is Action 2 — per-backend normalisation does
  not agree (directory sizes are `None` on ZIP/7z/UnRAR but `Some(0)` on libarchive tar; CRC is
  `None` for the whole tar/ISO/raw family and a placeholder for AE-2 ZIP), so a widened comparison
  is exactly the fail-closed-on-healthy-archives trap the entry's own Background paragraph warns
  about. The choice was made on false-positive risk, **not** on coverage dominance: a fingerprint
  would catch the same-inode same-length in-place rewrite that identity misses, while identity
  catches every replacement primitive a fingerprint would have to be perfect to see. So the
  criteria are formally unmet and deliberately so, and the residual they would have covered stays
  open work. Full reasoning, the residual, the non-Unix degradation, the per-backend asymmetry and
  the UnRAR multi-volume gap: `docs/records/DCR-014-read-handle-bound-to-archive-file-identity.md`.

### ZIP duplicate-collapse guard is neither source-atomic nor applied across the API (OI-0001-003)
- **Type:** 2
- **Verified:** yes — Review 0001 findings (R0001-0026, R0001-0030), gate-accepted, user-routed track
- **Sources:** docs/project/open-issues.md#OI-0001-003, reviews/reviewed/0001.md#R0001-0026,
  reviews/reviewed/0001.md#R0001-0030,
  docs/records/DCR-009-collapse-dual-zip-to-single-zip-crate-backend.md, ticgit:25285d67
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-21
- **Description:** `scan_duplicate_names` reads the central-directory offset from the cached handle
  then opens the path independently (not source-atomic), and `reject_if_duplicate` guards only the
  by-name single-entry paths while listing, counts, by-id and bulk extraction and integrity all
  consume the crate's already-collapsed view. One raw central-directory index consulted by every
  operation fixes both.
- **Background:** High severity. DCR-009 states the intent as collapse-safe behaviour; as
  implemented an ambiguous archive is refused only when asked for an entry by name. Needs decision
  because the fix is a structural change to the ZIP backend plus a DCR amendment, not more guard
  calls. R0001-0027/0028/0029 (landed this run) hardened the scan's error handling and replaced the
  `names.is_empty()` escape hatch with duplicate-record accounting — that makes the guard sound where
  it applies without widening where it applies.
- **Narrowed 2026-08-21 (ticgit `25285d67`, closed) to the record half.** Both code defects are
  closed the way this entry's own analysis prescribed — one index, not more guard calls.
  `ZipArchive` memoises a single `RawCentralDirectory` holding every physically stored record with
  its raw name bytes, the crate-side indices each maps to, the deduped length, the ambiguous-name
  set, and an `any_undetected` flag decided by counting rather than by `duplicate_names.is_empty()`.
  It is read through `with_cached_file`, the descriptor the cached handle already owns, so the second
  `File::open` is gone and the scan and the extractor read one source. Three gates consult it:
  `reject_if_duplicate` (by-name), `reject_if_collapsed` (bulk extraction, integrity, id-addressed
  stream) and `reject_if_unlocalizable` (listing, deliberately the narrow gate, so a localizable
  ambiguity still lists and the refusal text's "address the entry by id" advice stays reachable).
  **What is left is Required Action 3:** `DCR-009` carries exactly one amendment, dated 2026-08-12
  for R0001-0027/0028/0029, whose closing paragraph still says this residual "is untouched by any of
  the above and is tracked as OI-0001-003" — a sentence the code has now falsified.
  **Discharged 2026-08-21.** DCR-009 carries a second dated amendment recording what landed: the one
  memoised index, the three gates and why they differ in width (`reject_if_unlocalizable` is
  deliberately the narrow one, so a localizable ambiguity still lists and the "address the entry by
  id" advice stays actionable), `any_undetected` decided by counting rather than by
  `duplicate_names.is_empty()`, and the second `File::open` gone — the scan reads through
  `with_cached_file` and its own doc says it opens nothing. It also notes that this record predicted
  the mechanism correctly, and where the value layer now lives
  (`src/ffi/zip_wrapper/raw_directory.rs`, moved the same day under AD 0057's D10 seam work).
  The earlier reading here — that content-immutability made this an owner action rather than an
  amendment — was wrong: immutability forbids **rewriting** a body, and the store's README says
  changes are appended as dated `## Amendment` sections. The falsified sentence is untouched and
  still readable; the correction follows it. Append-only, 0 deletions.

### Recursive creation drops metadata for nonempty directories (OI-0001-010)
- **Type:** 2
- **Verified:** yes — Review 0001 finding (R0001-0074), gate-accepted, user-routed track
- **Sources:** docs/project/open-issues.md#OI-0001-010, reviews/reviewed/0001.md#R0001-0074, ticgit:9cc3d714
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-21
- **Description:** Neither writer emits directory entries for nonempty directories, ZIP emits leaf
  directories without source metadata, and the empty-root fallback uses backend defaults — so a
  directory tree does not round-trip its modes or times.
- **Background:** Medium severity. Needs decision because emitting every directory once, before its
  children, with source metadata changes the entry count and byte content of every recursively
  created archive — moving existing test expectations and invalidating consumers' stored checksums.
  The accepted directory-metadata caveat on record covers modification mode, not creation, so
  creation has no covering decision. Pair with a DCR; consider holding for v0.4.
- **Narrowed 2026-08-21 (ticgit `9cc3d714`, closed) — one writer, not both.** Required Action 1
  landed by way of the single-walk manifest: every recorded directory is emitted from the manifest
  in walk order carrying the mtime and unix mode the one walk observed, the empty-root fallback is
  gone, and namespace suppression still fires exactly once per entry. Verified by reading
  `src/creation.rs`: `test_add_directory_recursive_preserves_nonempty_directory_metadata` builds a
  TAR through libarchive and asserts the non-empty directory's mtime within a one-second tolerance
  and its `0o750` mode on Unix. **The ZIP half did not land, and the test that pins ZIP says so in
  its own doc comment:** `ZipWriter` has no metadata-carrying directory emit, so ZIP directory
  entries land with default `FileOptions` — present, but mode-less and mtime-less. The closing
  ticket comment reads as if both writers were covered. Actions 3 (a DCR plus the affected creation
  record) is also outstanding, for a change that alters the entry count and byte content of every
  recursively created archive. Remaining scope: the `ZipWriter` directory-metadata emit, and the
  record.
  **Both landed 2026-08-21, so this entry discharges.** `ZipWriter::add_directory_entry_with_metadata`
  mirrors the libarchive method of the same name, `Manifest::write_into`'s ZIP arm hands it the
  recorded `mtime` and `mode` instead of dropping both, and the metadata-free `add_directory_entry`
  delegates with `None, None` — kept, because a caller who names an *archive* path has no filesystem
  entry to read metadata from, so giving it metadata would mean inventing some.
  The test the previous note pointed at is now two tests over one helper,
  `assert_nonempty_directory_metadata_survives(format, extension, mtime_tolerance_secs)`, so tar and
  ZIP cannot drift apart in what they assert. The tolerances differ — 1s for tar's whole seconds, 2s
  for ZIP's DOS timestamp — and that is a format property, not slack; tightening ZIP to 1s produces
  an intermittent failure that looks like a race.
  **Non-vacuity proven by revert-and-observe:** reverting the manifest's ZIP arm makes the new test
  fail with `stored SystemTime { tv_sec: 315532800 }` — 1980-01-01, the DOS epoch, i.e. the default
  `FileOptions` — against a source stamp of `tv_sec: 1787310585`, while the tar test keeps passing,
  so the revert isolated the ZIP arm. `src/creation/manifest.rs` was then restored and compared
  byte-for-byte.
  Action 3 is done too: **DCR-013** is the covering decision this entry asked for, recording the
  entry-count and byte-content consequences, that a stored checksum over a recursively created
  archive must be recomputed, and one thing found while writing it — each writer still carries its
  own `add_directory_recursive` branching on `is_leaf_dir`, the superseded leaf-only emit, with no
  caller left in the crate.
- **Root-preservation resolved 2026-08-26** (owner ruling: synthesise a stable name). The drop was
  in `walk_directory_tree`, not the manifest: every archive path is made relative to the source's
  *parent*, which is what gives `/home/u/project` its `project/` prefix. A root has no parent, so
  the base fell back to the root itself, `"/".strip_prefix("/")` produced `""`, and the walker's
  `is_empty()` guard skipped it — losing the root's own mtime and mode silently while its children
  were archived unprefixed as `etc/`, `usr/`, …

  A root now gets a synthesised name that behaves like any other source directory's: it is the
  prefix for the whole tree, so `/` yields `rootfs/`, `rootfs/etc/`, … Prefixing rather than merely
  naming the root entry is what makes it coherent — a named-but-unnested root would emit an empty
  `rootfs/` beside `etc/`, worse than the drop — and it makes collision impossible, since a real
  `/rootfs` becomes `rootfs/rootfs`. The name derives from the root's own spelling so it is stable
  and volume-specific: `C:\` gives `C`, `\\srv\share\` gives `srv_share`; Unix `/` has no
  alphanumerics and falls back to `rootfs`. Non-root sources are untouched.

  The decision is two pure functions (`archive_base_for_root`, `compose_archive_path`), so five
  unit tests pin it without walking a real filesystem root. Behaviour change worth noting:
  `add_directory_recursive("/")` now produces `rootfs/etc/…` where it produced `etc/…`; that case
  previously lost data, so there was no correct prior behaviour to preserve.

### Libarchive integrity cannot separate an operational I/O failure from archive corruption
- **Type:** 2
- **Verified:** yes — reopen verified 2026-08-09 during the Review 0001 batch
- **Sources:** ticgit:cf1474f6, src/ffi/libarchive.rs, src/ffi/libarchive_wrapper/reader.rs
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-17
- **Description:** R0001-0056 asked `test_integrity` to classify the first non-OK
  `archive_read_data_block` result and propagate operational failures rather than recording the
  entry as damaged. Only the password half landed; the I/O half has no mechanism to land on.
- **Background:** `classify_libarchive_error` yields exactly `Password` or `Format`, and the
  crate's only other message-level discriminator is `is_libarchive_checksum_failure` (the
  corruption side). Nothing — and no `archive_errno` declaration or errno constants in
  `src/ffi/libarchive.rs` — separates a storage failure ("Error reading ...") from genuine archive
  damage ("Truncated input file", "Damaged tar archive"). Promoting every non-checksum `Format`
  error to a typed abort would REGRESS corruption detection, turning a truncated tar from a listed
  failed file into a hard error, which is why the remaining cases were deliberately left in
  `failed_files`. The decision is the mechanism: declare `archive_errno` and classify on it
  (nonzero errno is OS-level, zero with a format message is archive damage), or add an explicit
  operational-message discriminator. It should agree with OI-0080-006's header-status policy
  rather than growing a second classifier.
- **Ruled and landed 2026-08-26.** Owner chose the explicit operational-message discriminator over
  declaring `archive_errno`. `is_libarchive_operational_failure` sits beside
  `is_libarchive_checksum_failure` over a narrow, case-sensitive marker set, every entry an I/O
  verb — which is the only thing separating the classes in libarchive's text, since it raises
  those through `archive_set_error(a, errno, ...)` after a failed syscall while damage gets
  format-specific wording. `test_integrity` now propagates an operational fault as
  `ArchiveError::Io` instead of recording it in `failed_files`.

  The regression this entry warned about is explicitly avoided: everything that is neither
  operational nor a password failure stays a `failed_files` entry, so a truncated tar is still a
  listed failed file rather than a hard error that ends the walk.

  One classifier, not two, as required: `classify_libarchive_error_at` is a path-aware wrapper
  over the existing `classify_libarchive_error`, and OI-0080-006's header helper calls the same
  wrapper — so the two agree by construction. Two unit tests pin both directions of the split and
  assert the two discriminators cannot both claim one message. Known limit, stated rather than
  hidden: libarchive is linked, not vendored, so this classifies text the library does not promise
  to keep stable; it fails toward "not operational", preserving prior behaviour.

### UnRAR callback answers volume-change with a non-abort code, risking an unbounded retry
- **Exposure closed 2026-08-21; the end-to-end lane is what remains, and it is fixture-blocked.**
  The ticket recorded the retry as *inferred* from the SDK contract plus the return value, "not yet
  reproduced". It is now **confirmed by reading the vendored SDK**, which is stronger than a
  reproduction would have been for this purpose: `src/ffi/native/unrar/volume.cpp`'s
  `DllVolChange` ends `if (DllVolAborted || Cmd->Callback==NULL && Cmd->ChangeVolProc==NULL)`,
  under its own comment "We quit only on 'abort' condition, but not on 'name not changed' ... It is
  legitimate for program to return the same name when waiting for currently non-existent volume."
  We register a callback, returned `1`, and never rewrote the name buffer, so both disjuncts were
  false and `MergeArchive` re-asked for the same name — holding AD 0019's process-wide lock.
  The fix discriminates on the `P2` mode, and that is the part a later reader must not simplify:
  `RAR_VOL_ASK` means the volume is absent, so the trampoline records `UnrarAbort::MissingVolume`
  and returns `-1`; `RAR_VOL_NOTIFY` means the next volume *was* opened, and `-1` there makes
  `DllVolNotify` give up on a valid multi-volume read. An unconditional abort would have traded a
  hang for a regression. `take_abort_error` maps it to `ArchiveError::Corruption` — the same class
  as a central directory that ends mid-record, since the entry's data is truncated at the set
  boundary — naming the archive and pointing at `VolumeSetReport::defects()` for which volume, because
  the callback cannot answer that portably (the `W` message arrives first, carrying a
  platform-width `wchar` buffer).
  Five tests drive the trampoline directly and pin both arms. Non-vacuity was checked in **both**
  directions: restoring the original `return 1` fails the two `RAR_VOL_ASK` tests while the
  `RAR_VOL_NOTIFY` test keeps passing, and applying the plausible wrong fix — abort regardless of
  mode — fails the `RAR_VOL_NOTIFY` test while the others pass. `src/ffi/wrapper.rs` was restored
  byte-for-byte after each.
  **Still owed:** the ticket's second Expected bullet, an integration test that opens a real
  multi-volume RAR set with a middle volume removed and asserts a bounded typed failure. That
  needs a genuine multi-volume fixture; `tests/fixtures/` has none (`test_multi.rar` is one file
  with several entries, not a volume set), and this crate cannot create one — RAR creation is the
  Windows-only external-WinRAR lane. It is therefore blocked behind `8c29f8`, the RAR-fixture
  ticket. Supplying the next volume path rather than aborting stays with `61660f` (OI-0001-006).
- **Type:** 2
- **Verified:** yes — gated manual-review finding, triaged 2026-08-06
- **Sources:** ticgit:d3cfceed, src/ffi/wrapper.rs
- **First seen:** 2026-08-05
- **Last seen:** 2026-08-21
- **Description:** The UnRAR callback answers `UCM_CHANGEVOLUME` with a code that is not an abort,
  so a multipart set with a missing volume can drive the library into a retry loop instead of
  failing.
- **Background:** The correct answer depends on what the crate wants multipart behaviour to be:
  returning the abort code fails fast and loses the ability to prompt for a missing volume, while
  the current code implies a prompt flow the crate does not implement. It interacts with
  OI-0080-004's typed volume-set parser (`513f99fc`), which will know whether a set is complete
  before extraction starts and could therefore refuse up front rather than relying on the
  callback. Priority is moderate because the exposure needs a genuinely incomplete set on disk,
  but an unbounded loop inside an FFI callback is a hang rather than an error, and it happens
  under the process-wide UnRAR mutex (AD-0019), so it would block every other archive operation in
  the process.
- **Dependency update 2026-08-21:** the typed volume-set parser this entry was waiting to lean on
  landed (`513f99fc`, closed) — `VolumeSetReport::defects()` can now say which volume is missing
  before anything is opened. But it landed as additive public API that no open or extract path calls,
  so the "refuse up front rather than rely on the callback" option is available in API form only and
  would still need wiring. The decision this entry owes is unchanged, and its exposure is unchanged:
  an unbounded loop inside an FFI callback is a hang rather than an error, and it happens while the
  process-wide UnRAR mutex is held.

### Old-style RAR continuation volumes cannot discover their set (OI-0001-006)
- **Type:** 3
- **Verified:** yes — Review 0001 finding (R0001-0048), gate-accepted, user-routed track
- **Blocked by:** OI-0080-004 (ticgit `513f99fc`) — the typed `VolumeSet`/`VolumeScheme` parser
  replaces this string matching wholesale, so a fix landed against the current code is work that
  parser deletes. Carry it as an acceptance criterion there.
- **Sources:** docs/project/open-issues.md#OI-0001-006, reviews/reviewed/0001.md#R0001-0048, ticgit:61660fb5
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-17
- **Description:** Old-style `.rNN`/`.sNN` sibling matching is gated on the source filename ending
  in `.rar`, so opening `archive.r00` reports no multipart relationship while opening `archive.rar`
  discovers the whole set. The reported set must be identical whichever member is opened.
- **Background:** Medium severity, low impact, real asymmetry — the caller gets a materially
  different answer for the same archive set depending on entry point.
- **Landed 2026-08-29, with the blocker.** The typed-parser migration of `detect_multipart`
  (OI-0080-004 above) removed the `.rar`-only source gate as a side effect of removing the source
  predicates entirely: a `.rNN`/`.sNN` name derives its base through `parse_volume_name` like any
  other member, and the set is anchored on whichever member was opened. `archive.rar`,
  `archive.r00` and `archive.r01` now all report
  `[archive.rar, archive.r00, archive.r01]`, which is this entry's acceptance criterion stated
  literally. `src/inspection/tests.rs::test_detect_multipart_old_style_set_is_the_same_from_every_member`
  stages the three volumes as byte-copies of `tests/fixtures/test_rar5.rar` — each has to be
  openable, and detection is content-first so the `.r00` name does not block `Archive::open` —
  and asserts one identical `MultipartLayout::Multi` per member. Proven non-vacuous by
  re-injecting the old rejection: the `.rar` member kept passing and `.r00` came back
  `Single { path: ".../archive.r00" }`, which is the asymmetry this entry described.

### RAR test fixtures: no archive in the repository carries a recovery record
- **Type:** 3
- **Verified:** yes — reopen verified 2026-08-09 by hand-decoding the RAR5 main header
- **Blocked by:** the proprietary `rar` CLI is needed to generate `rar a -rr5p` and `rar a -hp…
  -rr5p` fixtures; it is not installed and cannot be vendored
- **Sources:** ticgit:8c29f827, tests/fixtures/, tests/recovery_percentage_edge_cases.rs
- **First seen:** 2026-08-09
- **Last seen:** 2026-08-17
- **Description:** `tests/fixtures/test_recovery.rar` is byte-identical to `test.rar` and
  `test_rar5.rar` (all three 97 bytes, SHA-256 `a6b56dd5…`) and its RAR5 main-header archive-flags
  vint is 0, so `MHFL_RECOVERY` is clear and it carries no recovery record despite its name. There
  is also no fixture that is both encrypted and recovery-bearing.
- **Background:** The consequence is that the positive branch of the recovery-percentage contract
  — flag set, percentage in 1..=100 — has no fixture anywhere in the repository, and
  `parse_recovery_percentage`'s second file open is never exercised against an encrypted archive.
  R0001-0088 and R0001-0090 were therefore fixed against the provable negative (`has_recovery ==
  false`, `percentage == Ok(None)`) with a named constant and explicit failure text, so a real
  fixture forces the table to be updated in the same commit; R0001-0089's residual gap is the
  encrypted-recovery case. Blocked rather than ready because generating either fixture needs the
  proprietary `rar` CLI, which is not present and cannot be vendored.

### Discharged 2026-09-01 — the whole of Type 1

Six entries, each checked against the tree before being discharged. Verdicts and the evidence they
rest on:

- **`docs/API_REFERENCE.md` cites the retired record id "AD 0027"** — the premise was never true.
  The file contains no such citation now, and `git log -S'AD 0027' -- docs/API_REFERENCE.md` returns
  no commit, so it never did; its only `0027` reference is the frontmatter tag `ADR-0027`, which is
  the bundle-wide tag namespace rather than a citation, and `MADR-0027` tags itself the same way.
  The real work — 21 citations retargeted to `MADR-0027` across ten live reference documents on
  2026-08-12 — did land: no dangling `AD 0027` survives in any live document. What survives is four
  kinds of non-citation, checked one by one: two content-immutable record bodies (`MADR-0012` and
  `MADR-0027`, the latter being the record the id resolves *to*), two dated historical documents
  (`decision-review-2026-07-19.md` and the 2026-04-29 deferred-OI plan), this file's own five
  self-references inside the entry describing the defect, and two `manual/` pages whose text is
  *about* the retired id rather than citing it. Ticket `d8262f20` stays open and stays with
  `write-diataxis-manual`.
- **`module-map.md` lists a `pub(crate)` module as an sfx re-export** — document and code agree.
  `src/sfx.rs` reads `pub(crate) mod limits;` and `pub(crate) mod signatures;` and re-exports
  exactly four items; `module-map.md`'s `src/sfx.rs` row says precisely that, names the four items,
  and both `signatures.rs` and `limits.rs` have their own rows, the latter added in the same pass.
  No code change was ever owed — `pub(crate)` was correct. Ticket `0477055a` stays open and stays
  with `write-diataxis-manual`.
- **Header-encrypted RAR archives report no recovery record (`3f8790`)** — landed and reachable.
  `parse_recovery_percentage` short-circuits on `ROADF_ENCHEADERS` before the raw header walk, so
  the walk no longer reads `HEAD_CRYPT` ciphertext as a header and no longer reports `Corruption`
  for an archive `unrar t` calls sound; `tests/recovery_percentage_edge_cases.rs` pins the
  header-encrypted × recovery-record combination.
- **`UnrarAbort::MissingVolume` never reaches a caller (`03ddc6`)** — landed and reachable. The
  variant exists, is *set* inside the volume-change callback rather than merely being
  constructible, and `tests/rar_multivolume_test.rs` pins that a set with its middle volume removed
  now reports the typed diagnostic instead of a generic `Io` / "UnRAR ERAR_EOPEN". This was the
  ticket's whole difficulty: `DllVolChange` maps both an abort and a no-callback case to
  `ERAR_EOPEN`, so a fix can look right while never entering the trampoline.
- **External RAR creator design hardening — partial (`642488`)** — the ordering half is present:
  `create_archive` refuses an occupied destination at step 2, *before* `probe_binary` spawns `rar`
  and waits for its banner at step 3, and checks again at step 4 adjacent to the create. Filed as
  **Type 2** while sitting in the Type 1 section, which is corrected by this move. The two
  remaining items are deferred by owner ruling of 2026-09-01, recorded on the entry itself; a
  caveat worth not rediscovering is that `-ep1`'s documented behaviour is "Ignored if path includes
  wildcards", so the layout fix needs a wildcard-path test when it lands. One honest limit on this
  verification: parts of `src/external/rar.rs` are behind
  `cfg(all(target_os = "windows", feature = "external-rar-create"))` and compile on no host in this
  repo, which is tracked as its own Type 3 entry.
- **AD 0057's D10 half (`095eee`)** — the remainder landed 2026-09-01 and the ticket is closed.
  `src/archive.rs` was the last file in the crate carrying inline `#[cfg(test)]` blocks; its
  `sfx_fallback_error_tests` (11 tests) and `sfx_payload_cap_tests` (5 tests) are now sibling
  children, module paths and test names unchanged, parent 2560 → 2369 lines. Verified that the four
  earlier children exist and hold their tests, and that the three large FFI files now carry only
  `mod tests;`-style declarations. The two AD 0057 seams that were bandwidth-gated rather than
  dependency-gated are present at their claimed sizes (`zip_wrapper/raw_directory.rs` 192 lines,
  `zip_wrapper/aes.rs` 121 lines). What is left of D10 waits on D2's backend-enum reshape, which has
  not landed; D1 is *not* a blocker for it or for anything else — `pub(crate) trait ReadBackend`
  ships with four impls, and D8's `validate()` hook, which AD 0053's 2026-08-04 amendment said had
  never shipped, landed in `4f521e0` on 2026-08-21. AD 0053 carries a 2026-09-01 amendment
  correcting that.

The six entries as they stood, preserved verbatim rather than summarised, because their dated
verification notes are the record of how each conclusion was reached:

### AD 0057's D10 half: large-file refactors and the `#[cfg(test)]` move-out (ticgit `095eee`)
- **Type:** 1
- **Verified:** yes — ticket read first-hand 2026-08-21 (`open` / `new`, priority 3); the owner's
  ruling is recorded on it as "queue and do it" (2026-08-20)
- **Sources:** ticgit:095eee, docs/records/AD-0057-r0068-d10-large-file-refactor-deferred.md,
  docs/architecture/decision-review-2026-07-19.md
- **First seen:** 2026-08-21
- **Last seen:** 2026-08-21
- **Description:** Move the `#[cfg(test)]` modules out of the large production files into sibling
  `tests.rs` children following the `src/inspection.rs` + `src/inspection/tests.rs` precedent, and
  either perform AD 0057's D10 large-file refactors or restate them with a concrete trigger. AD 0057
  is then amended with what was done and what stays deferred.
- **Background:** Type 1 rather than Type 2 because the decision has been made — this is the third
  of the three orphaned deferral targets the retired "Residual AD deferral targets" entry carried,
  and it is the one the owner queued rather than retired. The AD 0052 half was ruled and closed
  (`0a1e54f8`); the AD 0055 half was ruled bookkeeping and discharged by an amendment on that
  record. The ticket's own scale note is the thing to plan around: `src/ffi/wrapper.rs` and
  `src/ffi/zip_wrapper.rs` both carry substantial inline test modules, so the move-out is the bulk
  of the work, and its acceptance criterion is that no test is lost or silently disabled — compare
  test counts before and after, which is the same trap OI-0056-010 was filed for. The current
  baseline to compare against is 38 suites / 1865 passed / 0 failed / 13 ignored (1833 was the pre-change baseline; the
  figure first recorded here was that baseline rather than the observed run).
  **Filed with its work already in flight (2026-08-21):** at the time this entry was written the
  working tree already held untracked `src/ffi/wrapper/{tests.rs,staged_length_tests.rs}` and
  `src/ffi/sevenz_wrapper/tests.rs` with roughly 2,700 lines removed from
  `wrapper.rs` / `sevenz_wrapper.rs` / `zip_wrapper.rs` — i.e. the move-out is being done
  concurrently and is uncommitted. The entry is filed anyway rather than skipped, because the
  ticket is open and an unfiled item is invisible; but it is stated here so this file does not
  repeat the 2026-08-16 mistake of describing as pending something the tree already carries. Whoever
  commits the move-out should discharge this entry in the same pass and record the before/after test
  counts, which is the only part of the acceptance criteria a later reader cannot reconstruct.
  **Landed 2026-08-21, and here are those counts.** The move-out is complete and lossless. Per-module
  totals after, each matching the count in the file it moved to: `ffi::wrapper` 37 (33 in
  `wrapper/tests.rs` plus 4 in `wrapper/staged_length_tests.rs`), `ffi::zip_wrapper` 34
  (`zip_wrapper/tests.rs`), `ffi::sevenz_wrapper` 23 (`sevenz_wrapper/tests.rs`) — 94 tests in four
  new children, no test lost and none silently disabled. Nothing was widened from private to
  `pub(crate)` to make a move compile, which the ticket forbade because it enlarges the internal
  surface by stealth.
  One follow-on the same review caught: the wave that emptied those three FFI files *added* a
  126-line inline `#[cfg(test)]` block to `src/archive.rs` — a named D10 large-file target — on the
  opposite principle. It is now `src/archive/in_place_payload_tests.rs`; `archive::` reports 69
  passed before and after with the same 4 in-place tests, and the excision was 3 lines added and 136
  removed, so nothing else moved with it.
  **What is left of D10 is not uniformly deferred, and the record is precise about which part is
  not.** AD 0057's amendment states the trigger: the two `src/ffi/zip_wrapper.rs` seams "may land
  as soon as a reviewer has bandwidth, since they depend on neither D2 nor D9" — the raw
  central-directory value layer (`RawRecord`, `RawCentralDirectory`, the exact central-directory
  read), which does not touch the `ZipArchive` facade at all, and the AES/CRC-exemption cluster
  (the AES extra-field constants, the vendor-version probe, the CRC exemption predicate, the
  counted CRC drain).
  **Both landed 2026-08-21.** `src/ffi/zip_wrapper/raw_directory.rs` (192 lines) and
  `src/ffi/zip_wrapper/aes.rs` (121 lines); the parent went 1715 → 1445 lines. The `tests` child is
  byte-identical to the previous commit, so no test was added, removed, renamed or re-pathed, and
  `ffi::zip_wrapper` reports the same 34 passed. Nothing became `pub` or `pub(crate)`: fourteen
  items are `pub(super)`, which on a child reaches exactly the `zip_wrapper` subtree a
  module-private item already reached, and five items are now *more* encapsulated than before.
  AD 0057 carries the amendment, including the two things a reference grep got wrong that the
  compiler caught — `raw_len` is called from the sibling `tests` child, not just the parent, and
  the parent's `Read` import went unused once the blocks left.
  Genuinely deferred, and waiting on named work rather than on bandwidth: `src/ffi/wrapper.rs`
  (2496 production LOC, the largest remaining offender, first in the queue once D2 clears) and
  everything else, all of which waits for D2's backend-enum reshape and D9's libarchive wrapper
  split. `src/ffi/sevenz_wrapper.rs` is explicitly **not** to be split mechanically — nearly its
  whole production half is one `impl` block, so the concern boundaries have to be named inside
  that impl first, which is D2/D4 work; splitting on the trailing free functions would produce a
  file that is smaller without being clearer. `src/archive.rs` stays oversized and stays deferred;
  only its test block left.
  The reason the refactors were not mixed into the move-out: a judgement-heavy refactor inside a
  mechanical move makes both unreviewable.

### Header-encrypted RAR archives report no recovery record (ticgit `3f8790`)
- **Type:** 1
- **Verified:** yes — 2026-08-26, first-hand against a fixture built for it. `unrar lt -ptest123 tests/fixtures/test_encrypted_recovery.rar` prints "Details: RAR 5, recovery record, encrypted headers"; `Archive::open_encrypted(path, "test123").has_recovery_record()` returns `false`
- **Sources:** ticgit:3f8790, src/ffi/wrapper.rs, tests/recovery_percentage_edge_cases.rs,
  tests/fixtures/test_encrypted_recovery.rar
- **First seen:** 2026-08-26
- **Last seen:** 2026-08-26
- **Description:** `UnrarArchive::open_with_mode` stores `flags: open_data.flags` from
  `RAROpenArchiveEx`, and `RARSetPassword` is called only afterwards. A `-hp` archive keeps its
  main header inside a HEAD_CRYPT block, so it cannot be decrypted during the open and the
  captured flags word never gains `ROADF_RECOVERY`; nothing revisits it later.
- **Background:** Not recovery-specific — every main-header flag (`ROADF_SOLID`,
  `ROADF_COMMENT`, `ROADF_VOLUME`, …) is lost the same way for header-encrypted archives. The
  fix is to make the password available to the open itself: a `UCM_NEEDPASSWORD` /
  `UCM_NEEDPASSWORDW` callback installed before `RAROpenArchiveEx`, or a re-open once the
  password is known, inside AD 0019's process-wide lock. Type 1 rather than 2 because there is
  no scope question — the answer is simply wrong today.
  `test_recovery_percentage_header_encrypted_recovery_archive` asserts the defective answer on
  purpose, so a fix breaks the test and forces both to move together.
- **Landed 2026-08-26.** The password now reaches `RAROpenArchiveEx` through the SDK's
  `UCM_NEEDPASSWORD` request, so the main header decrypts while the flags word is being derived.
  Registration is conditional on having a password, which the fix had to learn the hard way: a
  callback that *declines* the request makes the SDK proceed as though an empty password had been
  given, which turned the no-password open of a header-encrypted archive from success into
  `ERAR_MISSING_PASSWORD`. That open must keep working — reporting that a file is encrypted is how
  a caller learns which password to ask for — so with no password the open is left byte-for-byte as
  it was and the callback is installed immediately after. `test_is_encrypted_encrypted_rar` caught
  the regression and now documents the invariant.

  The fix exposed a second fault behind it: with the flag correct,
  `recovery_percentage()`'s password-less byte walk became reachable for `-hp` archives for the
  first time and reported `Corruption: "RAR5 header extends past end of archive"` — a false damage
  report on a sound archive. It now short-circuits on `ROADF_ENCHEADERS`, so the answer is
  "the record is there, its size is not knowable here": `true` and `None`, which the documented
  contract already allows.

  Proven non-vacuous: removing the open-time registration puts `has_recovery_record()` back to
  `false` and fails the test with the message written for exactly that.

### External RAR creator design hardening — partial (ticgit `642488`)
- **Type:** 2
- **Verified:** yes — 2026-08-27, read first-hand in `src/external/rar/session.rs`
- **Sources:** ticgit:642488, docs/project/open-issues.md (OI-0076-006),
  src/external/rar/session.rs, src/external/rar/argv.rs, src/ffi/common.rs
- **First seen:** 2026-08-12
- **Last seen:** 2026-08-27
- **Description:** Two residual items on the external RAR creation lane: the destination-occupied
  race, and archive-internal path layout.
- **Landed 2026-08-27 (the ordering half).** `create_archive` checked the destination once, before
  `probe_binary` — which spawns `rar` and waits for its banner — while its comment claimed the check
  ran "immediately before the run". The check now runs twice: once before the probe (so an occupied
  destination still costs no child process, which
  `an_occupied_output_is_refused_without_running_anything` pins on purpose) and once after, adjacent
  to the create. Moving the probe earlier would have closed the same gap but spawned on every
  occupied destination, trading away the property that test protects. Pinned by ordering assertions
  in `tests/external_rar_cli_contract.rs`, proven non-vacuous by deleting the second check.
- **Still open, and both need an owner call:**
  1. *Closing* the race rather than narrowing it — create under an exclusive temporary name and
     install with `ffi::common::rename_noclobber`, which already exists in three cfg arms with unit
     tests. Constraint to record before building it: `rar` writes companion files for `-v` (volumes),
     `-rv` and `-rr`, and a single-file rename is wrong the moment any of those is used. `argv.rs`
     emits none of them today, so this is a forward constraint rather than a present bug. The
     alternative OI-0076-006 floated — a "fail if it already exists" switch — **does not exist** in
     the vendored WinRAR switch table.
  2. *Layout.* `argv.rs` emits no `-ep` switch at all, so `/Users/me/project/src` is stored as
     `Users/me/project/src/main.rs`. `-ep1` stores `src/main.rs`, matching what the native creator
     already promises. Two argv elements, no type change.
- **Owner ruling, 2026-09-01 — both remaining items stay deferred, priority unchanged.** Asked
  whether item 2 in particular should be raised, the answer is no, and the earlier suggestion to
  raise it is withdrawn: present exposure is zero. `pub mod external` is gated on
  `all(target_os = "windows", feature = "external-rar-create")`, that feature is not in `default`,
  nothing inside the crate calls it, and no version of this crate has ever been published to a
  registry. Neither the destination race nor the `-ep1` layout can reach a consumer before the
  Windows lane is picked up deliberately, and both are cheap to do at that point. One caveat to
  carry forward rather than rediscover: `-ep1`'s own documented behaviour is "Exclude base dir from
  names… Ignored if path includes wildcards", so the layout fix is not unconditional and needs a
  wildcard-path test when it does land.

### `UnrarAbort::MissingVolume` never reaches a caller (ticgit `03ddc6`)
- **Type:** 1
- **Verified:** yes — 2026-08-26. Extraction of a set with its middle volume removed reports `ArchiveError::Io` / "UnRAR ERAR_EOPEN"; instrumenting `unrar_process_callback` logged nothing at all for that scenario, so the trampoline is never entered
- **Sources:** ticgit:03ddc6, ticgit:d3cfce, src/ffi/wrapper.rs,
  src/ffi/native/unrar/volume.cpp, tests/rar_multivolume_test.rs
- **First seen:** 2026-08-26
- **Last seen:** 2026-08-26
- **Description:** `d3cfce` added the typed `MissingVolume` abort and a message telling the
  caller to run `parse_volume_set` and read `VolumeSetReport::defects()`. That message cannot
  reach a caller on the extraction path, because this crate registers its UnRAR callback per
  operation — immediately before `RARProcessFile`, since `UnrarExtractContext` borrows caller
  state — and nothing is registered at the moment UnRAR asks for the next volume.
- **Background:** The vendored SDK explains the observable. `DllVolChange` ends with
  `if (DllVolAborted || Cmd->Callback==NULL && Cmd->ChangeVolProc==NULL) { Cmd->DllError=ERAR_EOPEN; return false; }`,
  so an abort and a missing callback are indistinguishable from outside, and the second case
  never calls back. The practical consequence is that **boundedness on this path comes from the
  SDK's own no-callback branch, not from the `d3cfce` fix** — that branch exists, in its author's
  words, "to prevent an infinite loop if no callback is defined". The five callback unit tests in
  `src/ffi/wrapper/tests.rs` remain valid for the paths where a callback *is* installed. Fixing
  the diagnostic needs a handle-owned callback context; the ownership shape is an implementation
  choice, not an owner decision, which is why this is Type 1.
- **Landed 2026-08-26.** The callback context is now boxed on `UnrarArchive` and registered for the
  handle's whole life — through `RAROpenArchiveDataEx` when a password makes that possible, and by
  `RARSetCallback` immediately after the open otherwise. The extract path still installs its own
  context for one `RARProcessFile`, but now **restores** the handle callback instead of clearing it
  to `None`, so the walks between extractions keep answering. Extracting a set with its middle
  volume removed reports the typed `MissingVolume` corruption error with the
  `VolumeSetReport::defects()` advice, and `tests/rar_multivolume_test.rs` asserts both that and
  the absence of `ERAR_EOPEN`.

  Two smaller pieces that the fix required. `shared_abort_error` now holds the wording for the
  abort reasons that need nothing but the archive path, so the extract and handle trampolines
  cannot drift on the recovery advice — which named a non-existent method once already. And
  `UnrarArchive::unrar_error` consults the context before falling back to `map_unrar_error`, at the
  four sites where a walk can meet a volume request: header read, skip, directory extract, and the
  integrity walk.

  Proven non-vacuous: removing the registration fails the multi-volume test. The restore-not-clear
  half has no behavioural test available — a complete volume set cannot be extracted at all
  (ticgit 3b4d15), so a volume request *after* a successful extraction is unreachable — so it is
  pinned by a source guard that rejects any `RARSetCallback(..., None, ...)`, itself proven by
  injecting one.

---


Discharged 2026-08-21 by the reconciliation described in the header. Eighteen entries are removed
from the live sections rather than restated; each verdict below was derived by reading the tree, not
the commit message and not the closing ticket comment. **Every one of these tickets is closed** —
unlike the 2026-08-17 batch, where the backlog item was discharged while the ticket stayed open. Six
further entries were *narrowed* instead of discharged and stay in the sections above with a dated
note, three of them because a closed ticket's claim did not survive checking: `f84b31d1`
(listing-drift), `642488a0` (external RAR) and `9cc3d714` (directory metadata, libarchive only).

Public knobs that were documented, settable, and read by nobody:

- **`ExtractionLimits::max_sfx_payload_size` was dead configuration** (`1dfb92d6`) — wired, and the
  signature question was answered additively rather than by a breaking change. `stage_sfx_payload`
  takes the ceiling as a parameter and three new entry points (`open_sfx_with_limits`,
  `open_with_sfx_progress_and_limits`, `open_at_offset_with_limits`) source it from the caller's
  limits; the three limits-free entry points keep today's default, and
  `default_sfx_cap_matches_extraction_limits_default` pins the default against the `pub(crate)` alias
  that used to be the only thing the gate compared with. The exposure this entry named — only a
  caller who *lowered* the cap was betrayed, silently — is closed.
- **`reject_unsafe_paths` shipped a security setter that enforced nothing** (`0d98ed8c`) — wired, to
  AD 0066's own specification including the error it named. `check_entry_paths_safe` in
  `src/security.rs` is where the flag binds: one pass over the entries about to be materialized,
  before a destination directory exists or a byte is decoded, reporting the offending name rather
  than a laundered one. Default `false` returns `Ok(())` immediately, so the lossy-repair baseline is
  bit-for-bit unchanged — which is why `test_reject_unsafe_paths_default_repairs` keeps passing when
  the strict branch is disabled and `test_reject_unsafe_paths_blocks_unsafe_entries` fails, the
  right shape for a flag test.
- **`CodecUnavailable` and its per-platform install table were never constructed** (`98abe283`) —
  wired at the libarchive write-filter registration site, so a build missing the zstd / lz4 / lzma
  write filter now names the codec instead of surfacing a generic `Format` error. The instruction
  lookup also stopped missing: it matches on an upper-cased key, so libarchive's lower-case filter
  names ("xz", "lzma", "bzip2") reach their real per-platform arm rather than the generic fallback.
  The entry offered "wire it or delete it as dead public surface"; wiring won.
- **Crate-root re-export gaps** (`44d81e5f`) — `RateLimiter`, `ArchiveWarning` and
  `ResultWithWarnings` are re-exported at the crate root, so a caller handling `extract_all`'s
  `ResultWithWarnings` or `check_symlinks`'s `Vec<ArchiveWarning>` no longer imports from
  `unified_archive::error` while every other type in the same signature has a root path. The
  interaction this entry flagged was honoured: `ArchiveWarning` gained its new variant in the *same*
  release, keeping the churn to one breaking window. A gap of the same class was found and closed in
  the follow-up pass — `WritableFormat` was the argument type of a public root constructor without
  being at the root itself.
- **`CompressionOptions::split_size` accepted but ignored (DEF-002)** (`9713ff01`) — discharged
  because the premise was stale, and that is worth recording rather than quietly dropping.
  `CompressionOptions::validate` already refuses a `split_size` with `OperationBlocked` naming
  DEF-002, so the field is not silently accepted; the entry's "silently accepting a size that does
  nothing contradicts the crate's loud-failure posture" no longer describes the code. Nothing was
  implemented and split creation remains unbuilt — the difference is that it now fails loudly, which
  is the outcome the entry asked for as its cheap alternative.

Silent losses made loud, and contracts made true:

- **Modify rewrite silently dropped symlink, hardlink and special entries** (`208978e9`) — resolved
  as **warn**, the owner's ruling, and not as refuse-the-commit or re-emit. `commit_changes` now
  emits `ArchiveWarning::SkippedUnsupportedEntry { path, kind, reason }` per dropped entry instead of
  skipping in silence. This is the one where the record was already ahead of the code: MADR-0005 was
  archived with its ruling recorded as INVERTED because the tree had exactly the behaviour the record
  rejected, and the tree has now moved to where the record was.
- **No `ArchiveWarning` variant for entries skipped because their kind is unsupported**
  (`28d0d2c3`) — resolved, and its shape question answered the way the entry argued for: one variant
  carrying the kind **and** a reason, so "dropped during modify" and "unsupported kind on extract"
  stay distinguishable at a match site rather than being flattened into a link variant that would
  assert something false about a device node to exactly the caller most likely to be auditing it.
  The libarchive and 7z extraction allowlists emit it; the entry's own note that all three backends
  were consistently silent is now false in the good direction.
- **Three API behaviours that contradicted their documented contract** (`9bdf2ca1`) — all three
  closed, each the way it deserved. `ExtractionOptions::progress` is honoured by
  `Archive::extract_file` (it was the one disk-writing entry point that dropped the callback and,
  unlike its in-memory and streaming siblings, did not document the omission). An encrypted ZIP entry
  read with no password now yields `Password`, matching RAR's `ERAR_MISSING_PASSWORD` and 7z's
  `PasswordRequired` and matching what `docs/API_REFERENCE.md` promises — only the
  missing-credential condition moved; a wrong password and a malformed entry keep their variants.
  And the declared-versus-actual length mismatch now goes through one
  `ArchiveError::declared_length_mismatch(path, declared, actual)` on all three commit routes, so
  `match err { Corruption { .. } => … }` finally fires where DCR-011 said it would; detection was
  never the problem, classification was. This one also discharges the residual the 2026-08-17 run
  filed against the AE-2 entry: the password-less AES digest call's `Format`-instead-of-`Password`
  mislabel was this ticket's, and it is gone.

Validator and record-store hygiene:

- **Write-side path validation was host-dependent rather than archive-portable (OI-0001-004)**
  (`9c00264f`) — resolved by making the validator *platform-independent* rather than
  platform-aware, which is not the resolution AD 0044's own revisit trigger anticipated. The root
  cause was the input, not the check: `Path::components()` **eats** interior and trailing `.`
  segments, so the `CurDir` arm only ever fired for a leading `./`, and on Unix it hands back `C:/x`
  as two ordinary segments. The name is now split on `/` after backslash normalisation and judged
  per segment on every host, with `ArchivePathPolicy::Portable` as the default and an explicit
  `Host` opt-out. AD 0044 carries the dated amendment. Two residuals are stated rather than buried:
  no DCR was written for a real behaviour change, and the host opt-in is a process-wide switch that
  two consumers in one process share.
- **`validate_archive_internal_path` did not reject non-leading "." segments** (`f5e91841`) —
  discharged by the same change, and by the harder of the two answers it offered: the validator was
  tightened rather than AD 0044's claim narrowed. `.` is refused in every position, so
  `add_file_from_data("a/./b", …)` no longer passes validation, gets written verbatim, and comes back
  out of this crate's own extractor as `a/b`.
- **Omnibus closure-record form (AD 0067 family)** (`84b43805`) — decided, as **AD 0069**: closure
  is recorded in focused records and `index.yaml`'s `reviews:` arrays are the machine-readable
  routing. The control case the entry named held up — the failure is scale, not the form as such —
  and the evidence is concrete: AD 0067's routing table jumps from R0076-0049 to R0076-0052, with
  R0076-0051 in no row, no `Source` line and no summary count, and the same gap in its `index.yaml`
  `reviews:` array. AD 0069 also states rather than implies the limit: completeness stays
  unverifiable while the review files live outside the repository.
- **Review-command write paths still targeted the retired stores** (`6875469d`) — resolved as the
  project-local mapping rather than by editing user-global command definitions, which would have
  affected every project on the machine. `CLAUDE.md` now records that the review commands live in
  `~/.claude/commands/` and still name `docs/decisions/` and
  `docs/project/design-change-records/`, that both were consolidated into `docs/records/` on
  2026-07-23, and that every new record goes to `docs/records/` and is registered in
  `docs/records/index.yaml` — where a run in this repository reads it first.
- **Stream-checksum module framing (AD 0010, candidate R7)** (`9a50951d`) — the owner's framing call
  was made, and it was neither "narrow it" nor "retire it": the module keeps its purpose and is split
  along the three concerns it was carrying. `digest.rs` holds the I/O-free value and search layer,
  `codec.rs` plus `codec/{gzip,bzip2,xz}.rs` the per-format framing, `detect.rs` the six-byte probe
  and routing; the root keeps the module doc and the re-exports and no logic. Every child is private
  and every public item keeps its historic `stream_crc::…` path, so the split is not observable from
  outside the crate. The substantive decision rides with it: `UnexpectedEof` on a fixed-size framing
  read is `Format` at every layer through one shared `framing_read_error`, reversing the earlier
  "`Io` is the safer direction" — `Io` is the class callers retry, and inviting a retry on a
  permanently short file is the more damaging misreport. AD 0010 carries the amendment. Observable
  change: bzip2 under 4 bytes and xz under 12 bytes now report `Format`.
- **Residual AD deferral targets (AD 0052 / AD 0055 / AD 0057)** (`176503b7`) — discharged as an
  entry because all three halves have moved on, though the ticket itself is still open and blocked.
  **AD 0052:** ruled and closed (`0a1e54f8`) — the deferral is retired, first-operation validation is
  now the official contract, and the cheap probe landed as `validate()` on `ReadBackend`, `Archive`
  and `ReadArchive`, deliberately *not* named `validate_integrity()`. The deferral could be retired
  rather than paid off because AD 0065's frozen listing cache dissolved the redundant-parse cost it
  was deferred for, and the cheapness claim is proven by allocation identity (`validate()` then
  `list_files()` returns the same `Vec` and the same `Arc`), not by timing. **AD 0055:** ruled
  bookkeeping, discharged by a dated amendment on that record naming ticket `84b324d1` as where the
  construction-order residual lives, so a reader stops filing duplicates; the entry for the work
  itself remains in Type 3. **AD 0057:** queued by the owner and filed as its own Type 1 entry
  above (`095eee`).
- **Test lanes that silently self-disabled (OI-0056-010)** (`371828`) — both halves resolved, and
  wider than the entry asked. Library-native fixtures replaced the CLI wherever one could be built
  in process; the lanes that genuinely need an external tool are `#[ignore]`d with the reason **and**
  the exact command, on the stated principle that an `#[ignore]` nobody can run is indistinguishable
  from a deleted test. The perf file was split: the default-lane half asserts the fixture extracts
  completely and byte-exactly, the wall-clock ratio half is `#[ignore]`d with its command, and the print-only
  `UA_PRINT_PERF_BASELINE` opt-in that "asserted nothing, so it could not fail in either direction"
  is gone. Vacuity floors were added where a lane iterates a fixture set. The ignored count rose from
  6 to 13, which is the honest direction — those are lanes that used to pass while skipping.
  **Residual, reported not fixed:** `tests/integration/extraction.rs` still has four silent skips on
  a *missing fixture* ("Skipping {}: fixture not found"). Tracked fixtures, so absence means a broken
  checkout rather than a host difference, but the lane still reports success having tested nothing.
  **Corrected 2026-09-10 (MADR-0033):** this entry and OI-0056-010 both said the *default* lane
  asserted the `<= 1.2` ratio. It did not — that assertion was in the `#[ignore]`d half, and
  `scripts/release-gate.sh` does not pass `--ignored`, so no gate was ever red on it. The ratio
  comparison has since moved to `benches/extraction_ratio.rs`, settling Required Action 2's
  gate-or-demote question as demote: `cargo test` builds at opt-level 0, so the lane had been
  racing an unoptimized build against a release `7zz` and reporting 5.14x for a gap that measures
  1.27x-1.38x.
- **Zstd leading skippable frames undetectable (OI-0080-008)** (`75db9f0f`) — resolved by the
  skip-the-prefix branch, and `Zst` was deliberately **not** added to the extension-fallback set,
  because content-based detection is the policy and that set is small on purpose. `zstd_frame_offset`
  walks the prefix by each frame's stored length — an exact jump, never a scan — with a frame budget
  so a crafted chain cannot loop, and returns `None` when the probe window ends inside the prefix, so
  a short or garbage buffer stays undetected rather than being guessed. Required Action 2 was
  honoured: libarchive 3.8.9's zstd read filter was confirmed to bid on the skippable magic before
  detection promised an extraction. That confirmation is a recorded hand check against one linked
  build, not a lane, and no fixture in the repository carries such a prefix.
- **Typed compression-option builder invariants (OI-0081-002)** (`165103b8`) — resolved with both
  branches the action offered. `WritableFormat` is a newtype whose invariant is
  `inner.can_create() == true`, **derived from `can_create()` rather than hand-listed** — which is
  the constraint this entry attached after the writable set grew on 2026-08-04, and it is enforced by
  tests that fail if any constant or the `ALL` slice stops agreeing. `CompressionOptions` and
  `LibarchiveCompressionOptions` both gained `for_writable` (infallible) and `try_new` (fallible);
  the loose `LibarchiveCompressionOptions::new` is `#[deprecated(since = "0.4.0")]` rather than
  removed. The entry's second action was answered too, in the direction it predicted:
  `CompressionOptions::password` is deprecated because every value it can produce is rejected by
  `Archive::create`, with the deprecation explicitly scheduled to lift when OI-0081-006's opt-in
  ships. Two callers stay on the loose path on purpose, with recorded reasons — one because
  `WritableFormat` cannot express `Rar` at all, so migrating the test would delete its subject.
- **`LICENSE` copyright holder named the project's former identity** (`a095e711`) — resolved by the
  rights holder, which is what this entry said it needed. `LICENSE` now names the actual holder; the
  "7zip-RBinding Contributors" line was left over from a rename `CHANGELOG.md` records as complete,
  not a deliberate retention of a predecessor's attribution.

Completed 2026-08-17, all four filed and resolved in the same run at the owner's direction
("register all of them, then resolve them"). The six entries the previous revision carried for
work that had already landed are removed from the live sections rather than restated: `2c8d2643`
(Review 0001 documentation residue), `c7492400` (the last rustdoc warning, now verified by a clean
`cargo doc` rather than by the source edit alone), `6277386e` and `11bf1524` (both were entries
*about* a ticket outliving its work, so closing the ticket dissolves the entry), `21221c81`
(OI-0080-003's checkbox) and `93272f13` (the perf sentinel, whose `#[ignore]` is now lifted).

- **`calculate_manifest_summary` documented no cost** (`5c597517`) — done. It was the only one of the
  three public digest entry points without a `# Performance` section; its own doc block had just the
  Password and Truncated-entries notes and never used the words cost, decompress or traversal. It now
  states that the call is not metadata-only, that CRC-less formats decompress every payload, that
  OI-0001-009 made that a single traversal so a compressed TAR is decompressed once rather than once
  per member, that it is still a full read, and where the cheap path is. This was not a discovered
  defect: OI-0001-009's third verification box was deliberately left unticked with a dated annotation
  naming exactly this gap, because `src/inspection.rs` sat outside that pass's file ownership. That
  box is now ticked.
- **OI-0001-008 said TicGit `61426550` was "not yet closed"** (`65d90b56`) — done. The sentence was
  true when written and stopped being true a few hours later. It is now dated as superseded rather
  than deleted, in the style the rest of that file uses, and its still-true trailing clause survives.
  Worth keeping in view: in this same session `docs/backlog.md` carried "a new ticket is owed for the
  `src/backend.rs` wiring" for work already in the tree with a passing test, which is the identical
  failure running the other way.
- **DCR-012 Known Risk 4 — the AdvancedDeduplicator cross-repo check** (`26c1a983`) — done, and it
  came back the *opposite* way to what the record feared. That project never calls this crate's
  digest API (no hit for any of the three method names, repo-wide); its stored
  `manifest_index.manifest_digest` is produced by its own pipeline, whose
  `compute_effective_manifest_digest` is hex → sort → join(",") → CRC32 with **no per-path ordinal**
  — exactly what DCR-012 adopted. So the change did not invalidate a store, it *converged* the crate
  onto what the consumer already computed and closed an unrecorded divergence. It also reads only
  `ArchiveEntry::{path, size, entry_type}`, never `crc32` or `permissions`, so the other two 0.4.0
  breaks are invisible to it. The residual is a different one: it depends by **path**, not version, so
  no semver signal gates anything reaching it — the bump DCR-012 prescribed buys that consumer
  nothing. Recorded as a fourth DCR-012 amendment; the other repository was read only, never written.
- **0.4.0 was stamped but untagged** (`804b6c30`) — resolved by tagging. Same pattern as the closed
  `35b03414`, which is why the changelog's release-process list already warns that steps 1-2 have run
  ahead of steps 4-6 before. It mattered more here than for `0.2.0`/`0.3.0` because 0.4.0 carries a
  BREAKING entry, so without a tag there was no ref a consumer could pin to mean "before the break".

Also this run: the two `unverified` manual findings were re-checked and both remain **refuted**
(`d8262f20`, `0477055a`) — comments written, tickets left open for their filer. And one prior finding
was itself refuted: the pass-3 claim that `tests/record_citations_test.rs` fails to cover bare
`AD 00NN` citations is false. Its matcher accepts space as a separator, `AD` is in `KNOWN_SERIES`, and
`docs/project/` is in scope — proven by inserting a prose mis-citation into `docs/project/intake.md`,
watching the gate fail with exit 101 naming the file, line, citation and mismatched record, then
reverting. The gate skips HTML comments only, which is deliberate: comments and waivers quote
historical ids on purpose. No ticket was filed for that phantom gap.

Discharged 2026-08-17 by the reconciliation pass described in the header. Every one of these was
satisfied by code already in the working tree when the 2026-08-16 run restamped it as current;
each verdict below was re-derived here from the tree itself. **All seven TicGit tickets remain
open** — the backlog item is discharged, the ticket is not.

- **AE-2 AES ZIP entries listed with `crc32 = Some(0)`** (`ticgit:04ba4897`, still open) — landed,
  with a consequence the entry did not anticipate. The listing path in `src/ffi/zip_wrapper.rs` now
  reads `if entry.entry_type == EntryType::File && !crc32_check_exempt(&zip_file)`, so an AE-2
  entry lists `crc32: None` instead of the placeholder `Some(0)`; the entry's own recommendation
  (reuse the existing `encrypted() && crc == 0` predicate rather than `crc == 0` alone) is exactly
  what shipped, so AD-0012 is not contradicted. The gate is in fact narrower than the entry
  proposed: `crc32_check_exempt` requires three conjuncts — `encrypted()`, a stored CRC of 0, **and**
  a `0x9901` WinZip-AES extra field whose vendor version reads AE-2 — so an encrypted *empty* file
  keeps `Some(0)` rather than being swept in, which is the AD-0012 seam, pinned by
  `test_zip_wrapper_encrypted_empty_file_without_aes_field_keeps_crc32`.
  **Residual, and it is smaller than this entry first claimed.** Because those entries now carry no
  CRC, `calculate_content_multiset_digest_and_size` streams their payloads, which makes the call
  require the archive's password: without one it returns
  `Format { message: "... Password required to decrypt file" }` where it previously returned `Ok`.
  The precondition itself is no longer undocumented — the method's rustdoc carries a *Password
  required for AE-2 AES ZIP entries* section saying a handle from `Archive::open_encrypted` is
  needed and that the old `Ok` was wrong rather than merely cheaper. **The live residual is the
  error's classification:** `Format` rather than `Password`. That mislabel is pre-existing, is
  tracked as `ticgit:9bdf2c`, is named in the same rustdoc with a "do not pattern-match on `Format`"
  warning, and is not this item's to fix — but it is the one thing here still owed to a ticket, so
  it must not be buried under the corrections below.

  **Correction (2026-08-17, later pass).** This entry previously continued: that
  `ZipArchive::extract_to_stream_by_listing_id` "exists but is **not wired into the `ReadBackend`
  impl for `ZipArchive`** in `src/backend.rs`" with a `cargo check` `never used` warning cited as
  proof, that an AE-2 ZIP holding `sub/a.txt` and `sub\a.txt` therefore returned `OperationBlocked`
  — "the OI-0076-002 defect through a new door" — and that **"a new ticket is owed for the
  `src/backend.rs` wiring"**. **All of that is false against this tree and the ticket is not owed.**
  It was written concurrently with the code pass that wired the forward, and recorded the pre-fix
  state. Re-verified first-hand here by running the commands, not by reading a report: the forwarder
  is present in `impl ReadBackend for ZipArchive` in `src/backend.rs` (delegating to the inherent
  method, under a rustdoc naming DCR-012 and the aliasing it prevents);
  `cargo check --all-features --lib` exits 0 and emits no `never used` warning of any kind — the only
  warnings in its output come from the vendored UnRAR C++ sources; and
  `tests/integration/digest_ae2_duplicate_path.rs`, registered in `tests/integration/mod.rs`, builds
  precisely that `sub/a.txt` + `sub\a.txt` AE-2 archive and asserts through the public facade that the
  digest returns `Ok` with both payloads hashed distinctly.
  `04ba4897` still has no OI entry of its own (re-checked 2026-08-17
  against `open-issues.md` and `open-issues-resolved.md`: the only AE-2 mentions there are in
  OI-0081-006, about *creating* encrypted archives), but it is no longer unheld: OI-0001-008's
  2026-08-17 update note now carries the same AE-2 consequences and the same `9bdf2c` residual, so
  the one live item — `Format` instead of `Password` on a password-less AES digest call — is held by
  `9bdf2c` and cross-referenced from both registers.
- **Record-id to subject check** (`ticgit:dd119253`, still open) — landed as
  `tests/record_citations_test.rs`, which does what the entry asked for and more: it resolves every
  `AD`/`MADR`/`DCR` citation against `docs/records/index.yaml` and `redirects.yaml`, *and* scores
  the citing passage's tokens against the cited record's title and slug so a real-but-wrong id is
  caught, which is precisely the class an existence check cannot see. It is boundary-anchored (so
  `MADR-0027` and the `ADR-NNNN` tag namespace do not read as `AD-0027`), skips YAML frontmatter,
  has vacuity floors, and self-prunes its waivers. **Correction (2026-08-17, later pass).** This
  entry previously recorded a residual reading: "the check ships with 22 `SUBJECT_WAIVERS` and 3
  `DANGLING_WAIVERS` … Twelve of those waivers cover `docs/project/open-issues.md`,
  `open-issues-resolved.md` and `design-baseline.md` … those twelve waiver entries are now stale and
  **must be deleted from `tests/record_citations_test.rs` or `waiver_table_hygiene` fails**." That
  describes a state the file has left, and the predicted red test is green. Re-derived here by
  reading the tables and running the suite:
  `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test record_citations_test --
  --test-threads=4` — 13 passed, 0 failed, `CARGO_EXIT=0`, `waiver_table_hygiene` among them. The
  sweep the residual anticipated has already happened: the tables now hold **2** `SUBJECT_WAIVERS`
  and **3** `DANGLING_WAIVERS` under caps of 3 and 3, and `MAX_SUBJECT_WAIVERS`' own comment records
  that nineteen of the original twenty-two self-pruned. No waiver names `docs/project/open-issues.md`
  or `design-baseline.md` at all; the one that names `open-issues-resolved.md` is the `AD-0007`
  entry, labelled FALSE POSITIVE and re-confirmed live on 2026-08-17, so it is not stale. **Residual,
  as it actually stands:** four genuine wrong citations remain waived because their files belong to
  other agents — `AD-0015` in `manual/explanation/developer/en/sfx-detection-pipeline.md` (must ride
  a `write-diataxis-manual` sync, not a hand-patch), and `AD-0025`, `AD-0048` and `AD-0043` in
  `CHANGELOG.md` — the last two dangling with no record and no redirect, so they need the record
  owner's decision rather than a rename. `docs/backlog.md` itself is whole-file waived in
  `HISTORICAL_DOCUMENTS`,
  precisely because its entries quote wrong ids as evidence.
- **FFI declaration hygiene after the Review 0001 batch** (`ticgit:ecb9ba5e`, still open) — both
  halves landed. `src/ffi/libarchive.rs` is now the single declaration home: it holds the only
  `#[link(name = "archive")]` block in the crate (grep confirms none in `libarchive_wrapper.rs`,
  `reader.rs` or `writer.rs`), the four `_nsec` accessors moved into it, and its module header
  states the rule as absolute with the reason — rustc does not cross-check two `extern` blocks
  declaring the same symbol, so a divergent `c_long` would compile clean and be ABI-wrong on
  Windows. The second half shipped too, under a different name than the entry proposed:
  `finalize_failure` is spelled `finish_failure: Option<String>` on `LibarchiveArchive`, chosen to
  match `ZipWriter::finish_failure` so both writer backends spell the state the same way, and it is
  now separate from `write_poisoned` — which is what used to discard libarchive's own close-failure
  text.
- **RAR5 Unix permissions unpacked with the RAR4 shift** (`ticgit:b75cafb4`, still open) — landed
  as the format-aware `unix_mode_from_file_attr(file_attr, unp_ver)` in `src/ffi/wrapper.rs`, with
  unit coverage pinning both packings (`33188 → Some(0o644)` for RAR5, `0o100644 << 16 → …` for
  RAR4) and the non-Unix-host `None` branch. The consequence the entry predicted also landed: the
  RAR lane of `tests/integration/permissions_contract.rs` no longer sits at presence-only — both
  `permissions_is_unix_bits_only_for_rar` and `permissions_is_unix_bits_only_for_rar5_fixture` now
  pin `Some(0o644)`, matching the ZIP/TAR/7z lanes.
- **No check catches the manual's quoted strings and repo-state claims going stale**
  (`ticgit:c8d771eb`, still open) — landed, and all four checks the entry asked for are present.
  `tests/manual_conformance.rs` carries `quoted_strings_resolve_in_source`, `cited_paths_exist`,
  `record_ids_resolve` (applying the bundle's "a double-quoted id is a mention, not a citation"
  convention), `file_scoped_claims_quote_their_file`, and a `source_drift_census` whose classifier
  is explicitly built to prefer `Unknown` over a guess when the tree is dirty — the honest-under-
  uncommitted-changes behaviour the entry named, rather than mtime-flagging every page.
  `tests/manual_snippets.rs` type-checks fenced Rust against the built rlib with a marker for
  deliberate fragments and a `fragment_allowlist_is_not_stale` guard. Both share
  `tests/common/manual_pages.rs`, and the record half shares `tests/common/records.rs` with
  `record_citations_test.rs`, so the two checkers do not reimplement each other.
- **`docs/project/intake.md` still defers TAR.ZST / TAR.LZ4 / TAR.LZMA creation to v0.4**
  (`ticgit:b07c0ccf`, still open) — landed as the careful rewrite the entry specified, not a
  deletion. The Goal bullet now reads "the TAR.ZST/TAR.LZ4/TAR.LZMA variants are read *and* write
  as of 0.3.1, which wired the libarchive `zstd` / `lz4` / `lzma` write filters and their
  compression levels", and the first half of the same sentence — standalone compressed-file
  creation out of scope per AD 0018 — survived intact, as required.
- **The content-multiset digest depends on duplicate-path grouping (OI-0001-008)**
  (`ticgit:61426550`, still open) — landed as **DCR-012**, which took the first branch of the OI's
  Required Action 1 and overturned `ticgit:2a6e3153`'s encoding clause explicitly while reaffirming
  its id-keyed streaming. `content_digest_element` is now `fn(crc32: u32) -> String` returning
  `format!("{crc32:08x}")`; the `path_occurrences` map is gone and multiplicity is carried by
  repetition. `docs/project/open-issues.md#OI-0001-008` is RESOLVED 2026-08-17 with all three
  verification boxes ticked, one of them reworded (no on-disk *fixture* pair exists; the verified
  coverage is a synthetic-listing pair plus golden values —
  `TMPDIR=/Volumes/Temp/claude cargo test --all-features --lib content_digest -- --test-threads=4`,
  7 passed, exit 0). **Correction (2026-08-17, later pass):** this entry previously recorded a
  residual — that the sibling rewrite OI-0001-009 / `ticgit:82bf8fd4` (single-traversal CRC
  resolution) "did **not** land", that "nothing of it is half-landed", and that its Type 1 entry
  "stands as written". **It did land**, in exactly the three files the residual named as out of
  reach; the residual was written concurrently with the pass that landed them. It is now its own
  closed entry below, and its Type 1 entry has moved here with it.

Discharged 2026-08-17 by the later correctness pass, which re-ran the commands the reconciliation
above had quoted and found two of its verdicts falsified by work that landed while it was writing.
This item was a Type 1 entry until that pass; its ticket is likewise still open:

- **CRC-less compressed-TAR digests recompute from the archive start per entry (OI-0001-009)**
  (`ticgit:82bf8fd4`, still open; first seen 2026-08-09) — landed, and the "did not land" residual
  recorded against `61426550` above is withdrawn.
  `Archive::calculate_content_multiset_digest_and_size` now calls `resolve_crc32_single_pass`
  (`src/inspection.rs`) before its aggregation loop: every `EntryType::File` entry whose listing
  carries no CRC becomes a `PayloadTarget`, and the whole vector goes to
  `ReadBackend::visit_payloads_by_listing_id` — a new trait method in `src/backend.rs` that the
  libarchive backend overrides with a shared-handle single-pass walk, reading each target through
  `BorrowedEntryReader` in `src/ffi/libarchive_wrapper/reader.rs` under the same
  `HardCapReader::exact` / `::ceiling` bound (`src/streaming.rs`) the per-entry route uses, so
  DCR-011's truncation verdict is unchanged. The trait default still returns `NotImplemented`, so
  backends without a one-pass walk (ZIP, whose CRC-less set is the random-access AE-2 entries) keep
  the per-entry resolver and produce the identical digest. The map is keyed on the stable listing
  id, never the path, and a duplicate id abandons the one-pass route rather than collapsing two
  payloads into one slot — which is what keeps DCR-012's ordinal-free encoding honest. The
  constraint this entry named as its one risk holds:
  `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests duplicate_path --
  --test-threads=4` runs 4 passed / 0 failed, exit 0, including
  `duplicate_path_tar_digests_both_payloads_distinctly` (the `2a6e3153` regression) and the three
  AE-2 ZIP cases. `docs/project/open-issues.md#OI-0001-009` is RESOLVED 2026-08-17; see it for which
  verification boxes are ticked and which residual is named. **Residual:**
  `calculate_manifest_summary` is the one public digest method with no `# Performance` heading — it
  inherits the password and truncation notes from the helper by name but not the cost note — and
  `tests/integration/manifest_digest_perf.rs` still carries a module doc describing the per-entry
  re-open as current and is still `#[ignore]`d. Both live in files outside the correcting pass's
  ownership.

Completed 2026-08-16, unblocked by the owner's ruling that no version of this crate has ever
been published publicly:

- **CHANGELOG ordering, and the never-tagged version bumps** (`35b03414`) — done. The file was
  two concatenated changelogs whose release headings ran 0.3.1, 0.1.1, 0.1.0, 0.2.0, 0.1.2;
  they now run newest-first (0.3.1, 0.2.0, 0.1.2, 0.1.1, 0.1.0) under the single existing
  release-process footer, verified by a content-line diff that no prose was lost. The ruling
  settled what the reorder was blocked on: because 0.3.0 never shipped, its changes stay inside
  the 0.3.1 section and no 0.3.0 heading will ever exist, so the scope note stands as written.
  `v0.3.1` is now tagged (annotated, at `005a9ad`'s successor); `0.2.0` and `0.3.0` are left
  untagged on purpose as internal bumps, and a release-status block at the top of the changelog
  says which is which. Two facts surfaced while closing it: `0.1.2` never existed as a
  `Cargo.toml` version at all — the crate went 0.1.1 → 0.2.0 directly, so that heading now
  carries a note — and the `[dependencies] unified-archive = "0.3.1"` snippets in `README.md`,
  `docs/GETTING_STARTED.md`, `docs/USER_MANUAL.md` and the English getting-started tutorial were
  telling readers to resolve a crate that is not on any registry; each now says so.

Completed 2026-08-04/05 (details in `docs/log.md` and `CHANGELOG.md`):

- **Unmaintained advisory-lock dependency (`fs2` → `fs4`)** — done: `Cargo.toml` now depends on
  `fs4 = "1"`, `src/modification.rs` uses `fs4::FileExt::try_lock` (the 1.x API lives at the
  crate root, not in the 0.x `fs_std` module), and the contract is byte-identical — every
  non-acquisition still maps to `OperationBlocked`. Pinned by a new
  `test_second_modify_blocked_by_advisory_lock` regression, which the `fs2` path never had.
  Recorded as the MADR-0009 amendment (2026-08-05), including why the dependency-free
  `std::fs::File::try_lock` route stayed rejected (Rust 1.89 > the then-current 1.85 MSRV floor).
  **That basis is gone as of 2026-09-09**: the floor moved to 1.93 for the `sevenz-rust2` 0.22
  upgrade, so 1.89 is now satisfied and the `fs4` dependency could be dropped for std. MADR-0009
  said "revisit on the next MSRV bump" and carries a dated amendment recording that the trigger
  fired. Not done here — it is a dependency removal, not part of review 0002.
- **Compressed-tar creation filters (zstd / lz4 / lzma)** — done: three `archive_write_add_filter_*`
  externs, three writer format arms, `can_create()` / `capabilities()` flipped, and level plumbing
  for all six compressed tars (with `Store` → zstd level 1, because zstd reads 0 as "library
  default"). A libarchive built without a codec fails loudly at writer construction instead of
  silently falling back to an external program. Round-trip and level tests in
  `tests/integration/creation.rs`; README / API_REFERENCE / USER_MANUAL updated. Closes the
  R0075-0031 creation deferral.
- **Decision-record integrity amendment batch (2026-07-19 review §B residual)** — done: all 22
  records carry dated append-only amendments (AD-0004, AD-0006, AD-0017, AD-0018, AD-0046, AD-0047,
  AD-0049, AD-0050, AD-0051, AD-0052, AD-0053, AD-0055, AD-0064, DCR-002, MADR-0007, MADR-0009,
  MADR-0011, MADR-0012, MADR-0016, MADR-0021, MADR-0022, MADR-0023), plus the central index sync
  (`index.yaml` superseded rows went from 6 to 13; `index.md` suffixes and `AD-0007`'s stale
  frontmatter caught up). Every amendment was adversarially verified against the tree and against
  git history, which corrected seven citation defects in the drafts before they landed. Notable
  findings: MADR-0007's "Implemented" claim never shipped in any commit (pickaxe over all refs), so
  MADR-0022's "regression" framing was a false premise; AD-0050 is genuinely superseded by AD-0051
  (whose title says so) and was reclassified; AD-0051's out-of-repo plan pointer is recorded as
  defunct with its in-repo successors named; AD-0017's racy `path.exists()` premise is already
  atomic `create_new(true)`; MADR-0023's "unimplemented `open_at_offset`" is tempfile-backed and
  shipped; and MADR-0021's "ZIP has no symlink concept" premise is false while its ruling survives
  on security-policy grounds. `docs/records/README.md` gained a "The two `status` fields" section so
  the lifecycle-vs-trust distinction stops generating phantom audit findings.
- **OI-0065-001 stale premise after Innovation I4** — done: the issue is narrowed to its still-open
  half (libarchive discovery host-`cfg` branching, the README half of Required Action 3, and the
  Windows CI job) with a dated update note; the Windows `panic!` and `make lib` premises are gone.
  *(The "Windows CI job" third of that narrowing was itself retired by AD-0070 on 2026-09-03: it is
  a Windows host running the committed gate, not a job. The entry is left as written because it
  records what was done on 2026-08-04.)*
- **SFX coverage measurement close-out** — done: measured with `cargo-llvm-cov` 0.8.7 instead of
  argued from test counts — `src/sfx/` sits at ≈99.4 % lines (detection 99.06, result 100,
  signatures 100, stub_types 98.99; crate total 82.43). Four new tests closed the real gaps; the
  one unreachable arm (Stage-3 `_` fallback) and the consts-only `limits.rs` are documented as
  accepted residuals. All five action items in the report are ticked.
- **`implementation-slice-checklists.md` stale rows** — done: four of the five "Partial / Deferred"
  rows are resolved with citations (external RAR creation, libarchive commit path, unified error
  handling, documentation reconciliation); only DEF-005's ZIP-modify residual stays open, restated
  accurately, and the stale `piz`-as-live-backend row now names `ZipReader`.

Carried over from the 2026-07-19 → 2026-08-04 closure list:

- **Korean translation mirror refresh** — removed from scope by owner directive (2026-08-04):
  translations are handled by the external pipeline exclusively; this backlog never tracks them.
- **Tracker and plan-artifact reconciliation** — done 2026-08-04: ticket `65845f` closed with the
  OI-0080-002 elimination rationale; ticket `1d28fb` verified (32 regenerated English
  investigation files, 0 dangling links, 0 out-of-repo refs, no legacy timestamp keys) and
  closed; ticket `ffccd4` annotated with the I4 partial resolution and tagged `blocked`;
  `docs/superpowers/plans/2026-04-29-deferred-oi-closure.md` retired with an audit banner
  (`status: archived`), its sole live remainder re-pointed at the OI-0069-002 residual.
- **Piz mmap lifetime hardening (OI-0080-002)** — RESOLVED 2026-07-23, eliminated by
  construction: DCR-009 removed the `piz` backend and the `memmap2` dependency, so the
  SIGBUS / silent-mutation hazard has no substrate. Reopen only if the AD 0007 Option C
  opt-in `Cursor<Mmap>` fast path is ever pursued.
- The five 2026-07-19 Type 1 items (entry-count parse budget OI-0080-003, read-side identity
  revalidation OI-0081-001, V7 tar content detection OI-0081-003, Windows self-ingestion
  identity OI-0081-005, id-based digest streaming TicGit `2a6e3153`) — all resolved
  2026-07-19; OI-0081-005's runtime verification still rides on OI-0065-001. **Restated 2026-09-03
  (AD-0070):** on the owner running the committed gate on their Windows machine and recording the
  result, not on a "Windows CI job" — no such job will exist.


## Relocated 2026-10-18 — `backlog.md` as it stood before the entry-layout rewrite

On 2026-10-18 `/reopen` rewrote [`backlog.md`](backlog.md) into the entry layout its command
specifies: three `# Type N` sections, one `## <Topic>` entry per item, each with Description,
Background, Options and Evidence, re-checked against the tree at commit `4c0705c`. The file it
replaced is reproduced below verbatim from its first heading to its end — the run journals of
2026-08-16 to 2026-09-13, every entry body with its dated notes, and the 2026-08-05 intake record —
with each heading moved down two levels so it nests under this one. Nothing else is changed.

Every item those entries describe that is still open has a rewritten entry in `backlog.md`. One
entry left the live file in the rewrite: "`src/external/rar.rs` is compiled by nothing on this host",
whose two tickets (`a5b31ffe`, `642488a0`) are both closed and whose sources lie outside the
registers `/reopen` scans; its open neighbour is ticket `883f0f6a`. The "Split the modification
commit path" entry stays live because ticket `3f7dfa37` and OI-0076-003 still list its item open.

### Backlog

**This file holds live work only.** Discharged entries move verbatim to
[`backlog-archive.md`](backlog-archive.md); they are not retained here.

> **Changed 2026-09-13.** This file had grown a `## Closed since the previous run` section holding
> 43 entries in 3,087 lines — 81% of the file. That section was never part of `/reopen`'s contract,
> which specifies upsert and remove and nothing else; it was invented to work around
> `docs/project/open-issues.md`'s "entries stay in this file" header, which made the removal
> condition unsatisfiable. With that header replaced, discharged entries have somewhere to go.
>
> The section was relocated verbatim, not deleted — but **11 of its entries never belonged there**.
> They were owned by still-open TicGit tickets, and being filed under "Closed" was a mis-filing;
> they are back under their `## Type N` headings. Six further open tickets had no entry in this file
> at all and were filed. All 33 open tickets now carry a live entry, which is what `/reopen` Phase 5
> requires. One standing owner ruling that lived only inside the closed section — the 2026-09-05
> ruling that `docs/investigation/` staleness is permanently out of scan scope — was promoted to
> `CLAUDE.md`, because it governs future runs and an archive is not the reading path.

Persistent record of WIP / not-yet-implemented / deferred work. Sources scanned:
`docs/project/open-issues.md` (canonical open-issues tracker), the TicGit ticket backlog,
`docs/architecture/decision-review-2026-07-19.md` (advisory revert/improve/innovate review),
`docs/project/stub-manifest.md` + `phase-state.yaml` (DEF-* deferrals),
`docs/project/implementation-slice-checklists.md`, `docs/sfx_coverage_report.md`,
`Limitations.md`, `README.md`, and `docs/log.md`.
Regenerated by `/reopen` (last full scan 2026-08-16; last full re-verification 2026-09-04); the Type 1 queue was worked to completion on
2026-08-04/05, so this revision is a closure pass rather than a new scan. Twenty-three tickets filed
after that scan were triaged on 2026-08-06 — ten fixed and closed, three more items landed inside
`aa37c6`, thirteen still open — under "2026-08-05 intake" below. The manual sync review of
2026-08-07 added three further Type 1 items.

**2026-08-16 run.** Both registers were already in agreement — every one of the then-61 entries
carried a `ticgit:<id>` and every open ticket had an entry — so nothing pre-existing needed
filing.
**Correction (2026-08-17):** that "agreement" was ticket-to-entry *coverage* only, and the
sentence reads as a general clearance it never earned. In the same run seven entries were
restamped `Last seen: 2026-08-16` while their present-tense Descriptions had already been
falsified by fixes sitting uncommitted in the working tree. Coverage agreement is not content
agreement, and a `ticgit:<id>` on an entry says nothing about whether the ticket's work has
landed — the seven landed items still carry open tickets. See the 2026-08-17 note below.
Four items new to both registers were found and filed: two stale-deferral rulings owed
on `docs/architecture/mvp-scope.md` (`fdd5f381`, `5858e17b`) and two register-versus-tree
contradictions (`b07c0ccf`, `21221c81`). The three `unverified` manual findings were checked
first-hand: one confirmed, two refuted — and one of those refutations overturns a verification
this file previously recorded as first-hand. This run also restored the `## Type 2` and
`## Type 3` section headers, which had been lost from the file: all 61 entries were correctly
ordered and correctly self-typed, but only the Type 1 header survived, so the grouping a reader
sees first was silently wrong.

**2026-08-17 reconciliation.** Not a scan — a correctness pass over the previous run's output,
run against the *working tree* rather than against the register. Seven entries whose Descriptions
the 2026-08-16 run restamped as current had in fact been satisfied by fixes already present in the
tree (uncommitted, which is why a commit-based check would still miss them). Each was verified
first-hand here — by reading the shipped code, not the changelog and not the closing agent's
report — and moved to "Closed since the previous run" below, with the residual stated where only
part landed. **None of the seven has a closed TicGit ticket:** `04ba4897`, `dd119253`, `ecb9ba5e`,
`b75cafb4`, `c8d771eb`, `b07c0ccf` and `61426550` are all still open, so "closed" here means the
backlog item is discharged, not that the ticket is. Closing them is their filers' call. One finding
that falls outside this file is recorded in the AE-2 entry below because a reader of that entry
meets it immediately: the digest call on an AES ZIP now needs a password, and the error a
password-less handle gets is still classified `Format` rather than `Password` (ticgit `9bdf2c`).

**2026-08-17 correction to the paragraph above.** As first written, that paragraph reported a second
outside finding — that `ZipArchive::extract_to_stream_by_listing_id` "is unwired in
`src/backend.rs`" — and the AE-2 entry below demanded a new ticket for it. **That was false**, and
the demand is withdrawn. The reconciliation ran concurrently with the code pass that wired the
forwarder, so it recorded a state the tree had already left; a report written against a moving tree
is a snapshot, not a verdict. Re-verified first-hand in this pass, by running the commands: the
forwarder is present in `impl ReadBackend for ZipArchive` in `src/backend.rs`,
`cargo check --all-features --lib` exits 0 with **no** `never used` warning of any kind, and
`tests/integration/digest_ae2_duplicate_path.rs` pins the `sub/a.txt` + `sub\a.txt` AE-2 case as
`Ok` through the public facade. The same correction applies to the OI-0001-009 residual recorded
against `61426550` below, which said the single-traversal rewrite "did not land" when it had.
OI-0001-009 is consequently closed here rather than carried as a Type 1 item.

**2026-08-21 reconciliation.** Again not a scan: a pass over both registers against the two commits
of 2026-08-21, with every claim checked by reading the tree rather than the commit message or the
closing ticket comment. Eighteen entries were discharged and moved to "Closed since the previous
run"; six were narrowed in place because only part of the work landed; one new Type 1 entry was
filed for work the owner queued (`095eee`, AD 0057's D10 half). Three closing claims did **not**
survive first-hand checking, and saying so is the point of the pass:

* **`f84b31d1` (listing-drift guards) is closed and the fix is not in the tree.** All five guard
  sites still compare the normalised entry name alone; there is no fingerprint helper anywhere in
  `src/`. Its entry below stays as written.
* **`642488a0` (external RAR) hardened the shell-out without closing either design hole
  OI-0076-006 names** — no output staging, no no-overwrite flag, and no path-shaping policy at all.
* **`9cc3d714` (directory metadata) landed for the libarchive writer only.** `ZipWriter` still has
  no metadata-carrying directory emit, so ZIP directory entries are present but mode-less and
  mtime-less.

Two rules from the previous run were applied deliberately here. First, the 2026-08-16 lesson that a
`ticgit:<id>` says nothing about whether the ticket's work landed generalises the other way too: a
*closed* ticket says no more than an open one, and all three findings above are closed tickets.
Second, an entry is discharged only when the property it describes is false against the tree — not
when a ticket comment, a commit message or a changelog entry says it is.

**2026-09-01 Type 1 reconciliation.** The owner asked for every remaining Type 1 item to be
resolved. Checking the six against the tree first — this file's own rule — the answer is that
**five were already resolved and the section was stale**, and one had a small genuine remainder.
Evidence per entry is in "Closed since the previous run"; the summary is that `AD 0027` never
appeared in `docs/API_REFERENCE.md` at all (`git log -S` finds no commit that ever added it) and no
dangling citation of it survives in any live document; `module-map.md` and `src/sfx.rs` agree;
`3f8790`'s `ROADF_ENCHEADERS` short-circuit, `03ddc6`'s typed `MissingVolume` and `642488`'s
two-checks-around-the-probe ordering are all present and tested. The genuine remainder was in
`095eee`: `src/archive.rs`, a named AD 0057 D10 large-file target, still carried the last two
inline `#[cfg(test)]` blocks in the crate while every other target had been cleared. They are now
`archive/sfx_fallback_error_tests.rs` and `archive/sfx_payload_cap_tests.rs` — 16 tests, module
paths and test names unchanged, parent 2560 → 2369 lines.

Two things this pass corrected rather than carried forward. `642488`'s entry was filed as **Type 2**
but sat in the Type 1 section, so it was invisible to anyone reading either heading; and AD 0053's
2026-08-04 amendment claimed D8's `validate()` hook "never shipped", which was true when written and
was overtaken by `4f521e0` on 2026-08-21 — AD 0052's own amendment had recorded the landing, so the
two records disagreed and only AD 0053 was wrong. AD 0053 now carries a 2026-09-01 amendment saying
so. **Type 1 is empty as of this pass.**

**2026-09-02 Type 2 + Type 3 reconciliation.** The third consecutive pass of this shape, and it
found what the first two found. All 34 remaining entries — 23 Type 2, 11 Type 3 — were checked
**against the tree** rather than against their own text: the named symbols read in `src/`, the named
fixtures listed on disk, the named tests found by name, the named tools resolved with `which`, and
the pinned crate versions read out of `Cargo.lock`. Ten entries were discharged — nine describing
work that is finished, one whose stated premise no longer describes the work it is owed — one was
re-filed out of Type 2 into Type 1 as ready now, and five carried dead blockers or wrong facts that
are corrected in place below. Evidence per discharged entry is in "Closed since the previous run".

**The pattern, named because this is three passes for three.** 2026-08-21 found it, the 2026-09-01
Type 1 pass found it, and this pass finds it again: when an item is resolved the resolution note is
appended to the bottom of its entry, and the entry is then never re-filed. Five of the ten
discharged here already carried their own dated "Landed …" / "Ruled and landed …" paragraph while
the `- **Type:**` line above it still said 2 or 3, so the section headings and the entry bodies
disagreed with each other in the same file. The cost is measurable rather than cosmetic: 10 of 34
live entries were finished work, so **the live sections overstated what is outstanding by roughly a
third**, and a reader who trusted the headings would have been wrong about ten items. An eleventh
cost is worth stating separately because it is the expensive one: multi-volume RAR extraction sat
under "needs decision" with no decision left to take, while being the only ticket at the tracker's
highest live priority that is neither blocked nor discharged by this pass. Mis-filing does not just
inflate a count; it hides the next thing to work on. Appending the note is not discharging the
entry; moving it is. Two rules already in this file were applied again here and still hold: an entry
is discharged only when the property it describes is false against the tree, and a closed ticket is
no more evidence of that than an open one — one of the ten discharged here still has an open ticket
(`d3cfce`), and two entries that stay have closed ones.

**2026-09-04 reconciliation — the first pass to check its own answers.** All 23 live entries were
re-read against the tree, one reader each, and then every verdict that would cause action was handed
to a second reader whose instructions were to refute it. That second step changed the result: **five
of the thirteen checked verdicts were refuted**, all five in the same direction — "discharged" where
the truth was "narrowed". A reader who checks an entry's headline claim and stops will call a
partial landing a finished one every time, which is precisely how this file accumulated the three
previous passes' worth of stale entries.

Eight entries were discharged, and **five of the eight needed work first** — they were not stale
bookkeeping, they were unfinished. One was a live defect in shipped code: `3b4d15`'s fold reached
the listing but not the two extraction walks, and the committed fixture held a single logical entry,
so nothing in the suite could see it. Seven entries were re-typed in place, in both directions.

The generalisable rule this pass adds to the three already in the header: **an entry's own dated
note is a claim like any other, and is wrong about as often as the rest of the entry.** Two entries
here disprove each other's assumptions — `sparse-TAR` had correctly written "CLOSED 2026-09-03"
about itself and was still sitting in the live Type 3 section, while `repo-hygiene` had written that
the two tracked-config calls "are untouched" three days after the owner untracked them. Neither the
heading nor the body can be trusted without the tree.

One verdict in this pass is **unconfirmed and marked as such**: OI-0058-001's promotion to Type 1
came from the one run that was stopped before its verify stage could challenge it.

**2026-09-10 filing pass — no scan, no re-verification: the sections were wrong about themselves.**
The owner asked for the remaining Type 1 work. Reading the headings, there was none — the Type 1
note said "Empty as of 2026-09-07". Reading the entries, there were four, each carrying a dated
2026-09-05/06 owner ruling that promoted it to Type 1, and none of the four had been moved. Two had
since recorded their own implementation (OI-0076-001's UTF-8 guard, OI-0080-007's
`IntegrityScanAborted`) and were still filed under "needs decision"; both were re-checked against
the tree here rather than taken from their own notes — `walk_directory_tree` carries the guard,
`ArchiveError::IntegrityScanAborted` is in `src/error.rs`, AD-0073 is registered — and moved. Two
more entries were finished and unfiled for the same reason: OI-0081-004 (decided NOT PURSUED,
AD-0074) and OI-0058-001 (Stage 1 complete, its one remaining Required Action parked). What is left
is one genuine Type 1 item, the `ArchiveEntry` builder work, and it is worked under ticgit
`c1296744` rather than under its own closed ticket.

Also corrected: a five-line "Ruling 6" bullet had been stranded directly under the `## Type 3`
heading, where it read as a blocked item's preamble. It belongs to the `recovery_percentage()`
entry, which moved to the closed section without it on 2026-09-04. It is rejoined to that entry.

The header's standing rule earned a fourth restatement rather than a new one: appending a dated note
to an entry is not filing it, and the cost is the same each time. Here it hid the only claimable
item in the file behind a heading that said there was none.

**2026-09-10, second pass — the one Type 1 item is implemented.** Ticgit `c1296744`, which the
morning's filing pass identified as the only claimable work in the file, landed in four commits:
the read accessors `ExtractionOptions` never had and the `with_`-prefixed setters that made room for
them; `ArchiveEntryBuilder::build()` made fallible with the `crc32`-on-a-`Directory` rule Required
Action 1 named; the accessor surface completed on the four types that were still missing one; and
the field demotion itself across all eight structs. OI-0001-005 and OI-0076-005 both close.

Two things this pass is careful about, because both are places where "done" could have been claimed
cheaply. The demotion is `pub(crate)`, not private, which no target inside this package can
distinguish from `pub` — so the proof is an external crate, `scripts/encapsulation-probe.sh`, and
the harness was itself checked against a probe that *should* compile before its fifteen passes were
believed. And the backends deliberately do **not** go through the checked builder: a faithful TAR
listing carries `size: Some(0)` on a directory member, so validating listing entries would refuse to
surface real ones. That is written into the code, the record and the entry rather than left as a
gap someone closes later by mistake.

That emptied Type 1 as the register defined it — and then a cross-check against the tracker showed
the register had been blind in the other direction too. **Thirteen open tickets carried no backlog
entry at all**, so `docs/backlog.md` could report an empty Type 1 queue while five ready-to-implement
tickets sat in TicGit unclassified. Coverage was last claimed on 2026-08-16 and the 2026-08-17
correction already narrowed that claim to ticket-to-entry coverage only; nothing has checked the
entry-to-ticket direction since. All thirteen are registered below, verified from their own tickets
and, where the ticket asserts a fact about the tree, against the tree: **five Type 1, five Type 2,
three Type 3.** Two of the five Type 1 items (`05e2de`, `9448d8`) were labelled larger than a
session rather than quietly listed beside the small ones.

**End state of the day: Type 1 is empty, and empty against the entries rather than only against the
heading.** All five went out — `c1296744`, `32ae28`, `3fdead`, `19bf87`, `9448d8` — and each has its
evidence in "Closed since the previous run". Type 2 and Type 3 are *larger* than they were at the
start, at eight and eleven, and that is the thirteen newly registered tickets landing in them rather
than anything regressing; a rising count in a closure pass otherwise reads as a loss.

**Two of the day's own verdicts were corrected the same day, and both corrections are in the
entries.** `05e2de` was registered Type 1 and is not — the classification came from the ticket's
Problem section while its Background says the gate is the obstacle and its fix "deserves its own
review". And `9448d8` was narrowed to its last criterion on a misreading of the ticket, which
forbids bundling the deprecation with the *removal*, not taking the deprecation at all. Both stood
for under a day. Recording them is the point: this file's whole history is verdicts that were
plausible, wrong, and left standing.

Classification:
1. **Not blocked, no prior decision needed** — ready to implement.
2. **Needs decision/discussion next** — a design/product/API choice must be made first.
3. **Blocked** — waiting on another work item, dependency, or environment (reason given).

---

#### Type 1 — ready to implement

**Five entries, all registered 2026-09-10 from tickets this file had never listed.** The one item
this section held before that — the `ArchiveEntry` builder work, filed here that morning after four
days under a heading that said "blocked" — was implemented the same day under ticgit `c1296744` and
is discharged below.

**Empty as of 2026-09-10.** All five entries this section held that day are discharged below:
`c1296744`, `32ae28`, `3fdead`, `19bf87` and `9448d8`.

**One of those discharges corrects me.** `9448d8` was left narrowed to its last criterion — the
`#[deprecated]` pass — on the reading that the ticket forbade taking it in the same session. It does
not; it forbids bundling the deprecation with the *removal*, which is a different criterion and is
still not done. The narrowing stood for about an hour before it was corrected, and the entry below
says so rather than reading as if the work had always been in scope.

**And one correction, made the same day it was filed.** `05e2de` was registered here as Type 1 and
is not — it is re-typed to Type 2 and moved. The verdict came from reading the ticket's Problem and
Expected sections; its Background says the opposite, and `docs/architecture/mvp-scope.md` had
already said so too. (That mvp-scope sentence was itself superseded by DCR-015's 2026-09-05
amendment; see the re-grounding note on the entry.) This file's own header names that failure three times over for entry bodies;
it applies to ticket bodies identically, and a same-day correction is cheaper than the alternative
of an agent claiming a decision-blocked item as ready work.


> **Restored 2026-09-13.** The entries below sat under a `Closed since the previous run` section while their TicGit tickets were still open. They were never discharged; being filed as closed was a mis-filing. Bodies are unchanged.


##### Split the modification commit path into plan / session / swap (OI-0076-003 item 6)

- **Type:** 1
- **Verified:** yes — reopen verified 2026-09-05; split out of OI-0076-003 by the owner's option (c)
  ruling, which settled item 5 and left this half with nothing to wait for
- **Sources:** docs/project/open-issues.md#OI-0076-003 (item 6, R0076-0089), ticgit:3f7dfa37
- **Unfiled:** carried here rather than ticketed — `3f7dfa37` covers items 1/2/5/6 and its `blocked`
  state now fits item 5 alone; re-filing this half is the filer's call
- **First seen:** 2026-09-05
- **Last seen:** 2026-09-05
- **Description:** `commit_changes` in `src/modification.rs` is one long function that plans the
  rewrite, performs it, and swaps the result into place. The work is to split it into three pieces
  with narrow invariants — a commit plan, a rewrite session, and the final swap — each with its own
  tests for the properties that currently have none of their own: backup-noclobber, retained-entry
  replay, duplicate-path handling, and poison.
- **Background:** This was item 6 of OI-0076-003, an entry whose other half (item 5, the staging
  unlink-then-reopen race) genuinely needed a decision. Item 6 never did. It needs no decision, has
  no external prerequisite, and touches no design question — it was simply carried in the same entry
  as its harder sibling and inherited that sibling's blocked status for months. The owner's
  2026-09-05 ruling settled item 5 as accept-and-document, which removes even the appearance of a
  dependency, so it is split out here rather than left to look blocked. Items 1 and 2 of the same
  entry were split out the same way on 2026-09-03, so this follows an established shape rather than
  inventing one. The reason it is worth doing at all is that the properties listed above are today
  asserted only end-to-end through a full commit, which means a failure names the whole operation
  rather than the phase that broke — and the phase boundaries are exactly where the invariants live.

- **DONE 2026-09-05.** `commit_changes_with_warnings` was 544 lines, 440 of them in one
  immediately-invoked closure; it is now `commit_plan` (82) → `commit_session` (304) →
  `commit_swap` (142) composed by a 64-line body. Landed in `1b43c91` (split), `6b3ce99` (tests),
  `16f335b` (a defect the split exposed). The 85 commit-path tests pass and the set is
  byte-identical to the pre-change baseline.
- **The seam moved once, for a real reason.** The obvious cut was at the end of the write loop.
  That would have put the mode carry (R0079-0021 / R0080-0045) at the *start* of `commit_swap`,
  where the natural next tidy-up is to hoist the R0080-0005 identity gate above it — inserting a
  stat and a chmod between the gate and the destructive rename, widening the window the gate
  exists to close. The cut is at the gate instead, so the swap's invariant is one line: the first
  statement is the gate, everything after it is destructive.
- **The closure survives on purpose.** It is a result trap, not a scoping nicety: both phases must
  funnel into one `Result` so the staging-file cleanup runs on either one's failure. Replacing it
  with `?` would have silently dropped that cleanup and both R0075-0005 flag assignments — and
  nothing observes those flags, so no test would have caught half of it.
- **A real defect fell out of the mapping** and is fixed in `16f335b`: R0069-0066 claimed a partial
  backup is always removed, but six `?` sites between `create_new` claiming the path and the copy
  returned with a zero-byte sidecar on disk, so a retry tripped the noclobber gate on a file this
  code had abandoned. Verified by injection, because none of the six can be driven from a test.
- **Tests were written for the plan phase, not just around it** — six, each mutation-checked. The
  one that mattered had no coverage in any form: `backup_suffix` is a `pub` field, so a caller can
  bypass the builder's sanitiser by assignment, and the suffix reaches `backup_path_for`, which
  appends it to the archive path with no separator check before the result is opened `create_new`,
  chmod'ed and possibly unlinked.
- **Residual, stated rather than hidden:** the staging-name `static COUNTER` is not pinned by any
  test. Replacing it with a constant leaves the suite green, which was checked. The name derives
  from `self.path`, so different archives differ regardless and same-path commits are serialized by
  the advisory lock; the counter defends a same-tick collision a test cannot force.


##### `docs/API_REFERENCE.md` cites the retired record id "AD 0027"
- **Type:** 1
- **Verified:** no — refuted by reopen 2026-08-16: `docs/API_REFERENCE.md` contains no `AD 0027` citation, and `git log -S'AD 0027' -- docs/API_REFERENCE.md` returns no commit, so it never did; its only `0027` reference is the frontmatter tag `ADR-0027`, which resolves — `MADR-0027` tags itself the same way, and `ADR-NNNN` is the bundle-wide tag namespace (120 documents, 67 uses in `index.yaml`). The 2026-08-12 verification above was wrong. Kept per the outside-scan-set rule until `write-diataxis-manual` closes ticgit:d8262f20 itself
- **Sources:** ticgit:d8262f20, manual/reference/user/en/errors-and-warnings.md,
  docs/API_REFERENCE.md, docs/records/MADR-0027-reject-encrypted-archive-creation.md
- **First seen:** 2026-08-07
- **Last seen:** 2026-08-17
- **Description:** `AD 0027` resolves to no record. The ruling is `MADR-0027`, renumbered in
  the 2026-07-23 consolidation. `src/` was corrected on 2026-08-06 (`58b58363`) and `manual/`
  on 2026-08-07, leaving `docs/API_REFERENCE.md` as the last hand-maintained document sending
  readers to a record that does not exist.
- **Background:** Low severity — the id dangles rather than resolving to the wrong ruling, so
  a reader notices. Related but distinct from `dd119253`, which owns the dangerous
  real-but-wrong case, where five reused `AD-` numbers are all real records so an existence
  check passes on every wrong citation. Files under `docs/investigation/` carry the same id
  and need no action: that tree is regenerated. **Scope correction (reopen 2026-08-12):** the
  ticket's premise that `docs/API_REFERENCE.md` is the last hand-maintained document with
  this defect is false — ten further English documents still cite the retired id, so closing
  the ticket as filed would leave them. An owner call is owed only on which of those are
  live: `design-baseline.md`, `intake.md`, `open-issues.md` and the architecture
  matrix/surface files read as live reference and clearly need the fix, while
  `decision-review-2026-07-19.md` and the 2026-04-29 deferred-OI plan read as dated
  historical documents that may be intentionally immutable the way records are.
  **Landed 2026-08-12:** 21 citations retargeted to `MADR-0027` across the ten live reference documents, and `config-surface.md`'s stale `Option<SecStr>` corrected in the same pass. Records, the dated historical documents and the regenerable `docs/investigation/` tree were deliberately left. The entry stays until `d8262f20` is closed by its filer, which is `write-diataxis-manual`'s call, not this command's.


##### `module-map.md` lists a `pub(crate)` module as an sfx re-export
- **Type:** 1
- **Verified:** no — refuted by reopen 2026-08-16: the document now says what the claim says it fails to say. `docs/implementation/module-map.md` names `limits` and `signatures` as `pub(crate)` and lists the four re-exported items (`detect_sfx`, `SfxConfidence`, `SfxDetectionResult`, `StubType`), and its `src/sfx/signatures.rs` row adds "none reachable from outside the crate"; `src/sfx.rs` reads `pub(crate) mod signatures;`. Document and code agree. Kept per the outside-scan-set rule until `write-diataxis-manual` closes ticgit:0477055a itself
- **Sources:** ticgit:0477055a, manual/reference/user/en/public-api-surface.md,
  docs/implementation/module-map.md, src/sfx.rs
- **First seen:** 2026-08-07
- **Last seen:** 2026-08-17
- **Description:** The `src/sfx.rs` row reads "Re-exports submodules (`detection`, `result`,
  `signatures`, `stub_types`)". `signatures` is `pub(crate)` and is not re-exported, and what
  the module re-exports is four items (`detect_sfx`, `SfxConfidence`, `SfxDetectionResult`,
  `StubType`), not submodules.
- **Background:** Low severity, but the row is the map a reader uses to decide what is public
  surface, and the manual's public-API reference states the correct split — so the two
  documents disagree.
  **Landed 2026-08-12:** the `src/sfx.rs` row now names the public submodules, states that `limits` and `signatures` are `pub(crate)`, and lists the four re-exported items; `src/sfx/limits.rs` gained the row it never had. No code change — `pub(crate)` is correct. The entry stays until `0477055a` is closed by its filer.


> **Filed 2026-09-13.** The six entries below cover open TicGit tickets that had no backlog entry at all —
> five were only ever discussed inside the retired `Closed since the previous run` section, and
> `ca2ac0` appeared nowhere in this file. `/reopen` Phase 5 requires every open ticket to carry a
> live entry; without these, the next run would have regenerated them from scratch.

##### RAR integrity walk can double-count a split entry after a damaged one (ticgit `5c74fd`)
- **Type:** 1
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:5c74fd19, src/ffi/wrapper.rs, ticgit:3b4d15
- **First seen:** 2026-09-13 (registered here)
- **Description:** `UnrarArchive::test_integrity` is the third walk over a RAR archive's headers,
  alongside `extract_all_with_options` and `extract_file_core`. The other two were taught to fold
  continuation headers (`RHDF_SPLITBEFORE`) into their predecessor so their positional index matches
  the coalesced listing `walk_entries` produces. `test_integrity` was not.
- **Background:** Harmless on the happy path, and verified so — `RARProcessFile(RAR_TEST)` routes
  through `ExtractCurrentFile`, which calls `MergeArchive` internally and consumes every part of a
  split file, so no continuation header is ever seen. The gap is the **damaged** path: on
  `ERAR_BAD_DATA` / `ERAR_BAD_ARCHIVE` the walk records the entry damaged and issues an explicit
  `RARProcessFile(RAR_SKIP)` (the R0075-0060 recovery skip), whose non-solid branch calls
  `MergeArchive(...,'L')` and returns positioned on the **next volume's** header — still carrying
  the continuation flag. Type 1 because the fold is already written twice in this file; no decision
  is owed.

##### RAR: `unrar_lock` is per-call, so concurrent operations swap error codes (ticgit `b61437`)
- **Type:** 1
- **Verified:** yes — 2026-09-13, from the ticket, which carries a measured reproduction
- **Sources:** ticgit:b614375a, src/ffi/wrapper.rs
- **First seen:** 2026-09-13 (registered here)
- **Description:** UnRAR keeps process-global state across the several calls that make up one
  logical operation, but `unrar_lock()` is taken **per call** — `open_with_mode_and_password`,
  `read_header_with_flags`, `skip_entry`, `extract_all_with_options`, `test_integrity` and
  `stream_payload_to_sink_by_listing_id` each acquire and release it around a single FFI call. A
  second thread interleaves its calls between another operation's steps and the two read each
  other's error state.
- **Background:** Reproduced rather than reasoned: `archive::tests::test_open_encrypted_rar` failed
  about one run in three, returning `UnRAR error code: 21` (`ERAR_UNKNOWN`) where the password error
  was expected — the assertion was right and the library returned the wrong code. Measured 1/3
  failures before serializing the tests, 0/10 after. A caller driving two RAR archives from two
  threads sees the same thing, and AD-0019 already establishes the process-wide mutex as the
  mechanism; what is wrong here is its **extent**, not its existence. Type 1: hold the lock across
  the logical operation rather than the call.

#### Type 2 — needs decision

**Empty as of 2026-09-10.** Both entries this section held are discharged and moved below:
OI-0081-004 was decided NOT PURSUED on 2026-09-06 (AD-0074), and OI-0058-001's Stage 1 completed on
2026-09-07 with its only remaining Required Action — the facade crates — parked by the 2026-09-02
owner ruling and unsupported by RA 5's measurements. Neither had a decision left to take.

##### Offset-aware libarchive opening via client callbacks (ticgit `05e2de`, DEF-001)
- **Type:** 1
- **Verified:** yes — 2026-09-10, from the ticket
- **Sources:** ticgit:05e2de, ticgit:5858e1, src/ffi/libarchive_wrapper/, DEF-001
- **First seen:** 2026-09-10 (registered here)
- **Description:** `Archive::open_at_offset` opens ZIP, RAR and 7z SFX payloads in place. The
  libarchive family — the whole TAR family, ISO, and the raw single-file readers — still copies the
  payload tail to a tempfile first. The constituency is specific and real: makeself `.run` / `.sh`
  installers are a stub plus a tar.gz payload, both extensions are already in
  `extension_suggests_executable`, and they are routinely multi-GB.
- **Background:** Type 1 — no decision is owed and nothing external is waited on; the ticket
  estimates about thirteen mechanical FFI declarations (`archive_read_open2` / the `set_*_callback`
  family). It was split out of `5858e1` for size, not for uncertainty. Larger than a session.


- **Re-typed 2026-09-10, same day — Type 1 to Type 2, and the Type 1 line above is wrong.** The
  classification was taken from the ticket's Problem and Expected sections and stopped there; the
  Background says the opposite, in as many words. The FFI is not the obstacle — that half is
  "thirteen mechanical declarations". **The gate is.** ZIP, RAR and 7z each gate on strong magic AT
  the payload offset; the libarchive family has no such anchor — plain tar's `ustar` sits at +257,
  gzip's magic is two bytes, and the raw filter accepts nearly anything — so a cheap gate admits
  garbage. Committing to an in-place open that then fails libarchive's format bidding would need a
  fall-back-to-staging-*after*-a-failed-open path, and `try_open_in_place` deliberately has none:
  every arm decides before the backend is constructed. The ticket's own words for the fix are "new
  policy rather than plumbing and deserves its own review", and its acceptance criteria require
  either a gate that decides before construction or a fall-back path "designed and reviewed
  explicitly rather than bolted on", plus a registered decision record. That is a decision owed, so
  Type 2. `docs/architecture/mvp-scope.md` has said "blocked on gate policy, not on FFI" since
  before this entry existed, and the Type 1 reading contradicted it.

  **Re-grounded 2026-10-09.** The mvp-scope sentence quoted above was superseded on 2026-09-05 by
  DCR-015's amendment, which names that row and rules "in-place opening is for ZIP, RAR and 7z.
  libarchive-backed payloads stage a copy, and that is the answer, not a pending item." So the
  Type 2 typing no longer rests on a pending gate policy — nothing is pending and nobody is waiting
  on a review. What remains open is only whether to build in-place libarchive opening anyway, which
  DCR-015 calls "reconsiderable if the cost becomes real for someone". Its Follow-through adds that
  the ticket "is closed by this decision rather than by implementation; closing it is its filer's
  call", so the disposition of `05e2de` is the owner's, not a verifier's.


##### Decide whether the in-place SFX-shaped-path gate can be lifted (ticgit `b0818b`)
- **Type:** 2
- **Verified:** yes — 2026-09-10, filed from the code as part of `32ae28`'s second half
- **Sources:** ticgit:b0818b, ticgit:32ae28, src/archive.rs (`try_open_in_place`), AD 0040,
  docs/architecture/mvp-scope.md
- **First seen:** 2026-09-10
- **Description:** `try_open_in_place` serves a payload in place only when the outer file is named
  like an executable. The reason recorded for that gate — that a password-bearing extraction could
  not reopen an in-place handle — is discharged as of `32ae28`.
- **Background:** Type 2 because lifting it is a behaviour change for callers the `32ae28` work did
  not otherwise touch. `Archive::payload_access()` starts answering `InPlace` where it answered
  `Staged`, and those callers lose the immunity to a concurrent rewrite of the source that the
  private copy was buying — which `PayloadAccess::InPlace` documents as the trade in-place makes.
  Three options are on the ticket: lift, keep, or narrow to explicit-offset callers only. Nothing is
  blocked on the answer; every SFX-shaped input already opens in place on all three arms.

##### libarchive `extract_to_stream` accepts a short-decoded entry (ticgit `654fad`)
- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket;
  `tests/libarchive_sparse_entry_test.rs` carries the `short_map` builder it names
- **Sources:** ticgit:654fad, src/ffi/libarchive_wrapper/, R0080-0014, R0001-0017
- **First seen:** 2026-09-10 (registered here)
- **Description:** For a libarchive entry whose decoder reaches a clean EOF short of its declared
  size, four public paths report `Corruption` and `extract_to_stream` returns `Ok` with a
  zero-padded full-length buffer. Same archive, same entry, one API of five calls fabricated zeros a
  success.
- **Background:** Type 2 and the ticket says so in as many words — "a real decision, not an obvious
  bug fix". Making streaming refuse it means threading the declared-size check through the reader's
  own EOF handling, and it would newly reject archives that stream successfully today.

##### `operation` labels differ by backend for one public call (ticgit `c9e726`, OI-0001-002)
- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket
- **Sources:** ticgit:c9e726, DCR-014, src/ffi/sevenz_wrapper.rs, tests/listing_identity_test.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** `Archive::extract_all` on a swapped 7z reports `operation: "extract"` where tar
  and RAR report `"extract_all"`; `is_solid()` on 7z borrows `LIST_FILES`; the libarchive
  `extract_all_with_options` guard says `extract_all` even when it is serving a selective call. The
  new tests bake the divergence in rather than catching it.
- **Background:** Type 2 — the fix threads op labels through backend signatures, which the
  OI-0001-002 review already classified as a decision rather than a mechanical edit.

##### ZIP payloads are CRC'd twice, and `verify_crc32 = false` does not mean unverified (ticgit `6576c3`)
- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket and the `zip` 2.4.2 source it cites
- **Sources:** ticgit:6576c3, MADR-0033, src/ffi/zip_wrapper.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** `zip` 2.4.2's `make_reader` always wraps an entry in `Crc32Reader`, so the
  crate's own `crc32fast` pass is a second hash over the same bytes. The documentation defect is the
  larger half: `verify_crc32 = false` reads as "integrity is not checked", and for ZIP it does not
  mean that — a caller who sets it to skip verification gets it anyway, and one who sets it to
  tolerate a bad CRC gets an error. Both readings are wrong.
- **Background:** Type 2 — the ticket offers two directions (drop our pass and take the reader's
  verdict, or keep it and document), and either changes what a documented option means.

##### Entry path validation runs two to three times per entry (ticgit `e33a2c`)
- **Type:** 2
- **Verified:** yes — 2026-09-10, from the ticket; measured at ~27 us/entry
- **Sources:** ticgit:e33a2c, MADR-0033, src/extraction.rs, src/ffi/zip_wrapper.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** `check_overwrite_conflicts` sanitizes every entry path as a preflight,
  `extract_all_with_options` sanitizes again per entry while extracting, and
  `create_parent_dirs_verified` canonicalizes the parent a third time.
- **Background:** Type 2, and the ticket is explicit about why: the duplication may be load-bearing.
  The preflight exists to refuse the whole archive before anything is written; the in-loop call is
  what actually guards the write. Removing the second means trusting the first's result through a
  path-traversal defence, which is a security decision, not a dedup.

##### SC-010's in-scope gap: 1.27x-1.38x against 7-Zip (ticgit `9a24b8`)
- **Type:** 2
- **Verified:** yes — 2026-09-10; the figures are `benches/extraction_ratio.rs`'s own recorded values
- **Sources:** ticgit:9a24b8, MADR-0033, tests/common/sc010.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** On the corrected measurement the two in-scope shapes miss SC-010's 1.2x ceiling —
  1.27x at one 32 MiB entry and 1.38x at ten 1 MiB entries. At one entry there is almost no
  per-entry cost to blame, so the residual is the decode-and-write path itself.
- **Background:** Type 2 rather than Type 1 because no approach is chosen. The two candidates named
  in MADR-0033 are `miniz_oxide`'s inflate against 7-Zip's hand-optimized one, and the two
  `fcntl(F_FULLFSYNC)` calls the baseline never performs — and the second of those is ticgit
  `c4f352`, which is a durability decision the owner has to take.
- **Narrowed 2026-09-10 by the `tar` lanes (ticgit `19bf87`) — one of the two candidates is
  eliminated, and a third lane joins the entry.** Stored TAR has no decode at all, so it isolates
  the write path from the decoder, and with the decoder taken out **this crate is faster than the
  baseline**: 0.73x at one 32 MiB entry, 1.09x at ten. So at these entry counts the atomic staging
  and the two `F_FULLFSYNC` calls are *not* what costs the in-scope gap — `c4f352` remains a real
  cost on the many-entry shapes and is not the cause here. What is left is decode. The entry also
  widens: `7z/single_large` measures **1.41x**, now the worst in-scope lane, and its cause is
  unknown — the `tar` lane rules out the write path and the earlier `-mmt1/2/4/12` sweep rules out
  a threading gap, so `set_thread_count(1)` is not it either.

##### Per-entry double `F_FULLFSYNC` (ticgit `c4f352`)
- **Type:** 2
- **Verified:** yes — 2026-09-10; `AtomicOutputFile::commit` and `sync_parent_dir` are both in
  `src/ffi/common.rs`
- **Sources:** ticgit:c4f352, MADR-0033, R0080-0071, R0075-0037, src/ffi/common.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** Every extracted entry pays two full-barrier syncs — the payload file and its
  parent directory — that `7zz` never performs; `nm -u` shows it imports no `fsync` at all. This
  dominates the out-of-scope many-entry shapes (4.4x at 500 entries, 5.5x at 2000).
- **Background:** Type 2, and the decision is the owner's: relaxing it reverses R0080-0071 and
  R0075-0037. Worth knowing before it is taken — on Apple targets Rust maps both `sync_all` and
  `sync_data` to `F_FULLFSYNC`, so R0080-0071's `sync_all`-over-`sync_data` reasoning is a no-op on
  this platform.



> **Restored 2026-09-13.** The entries below sat under a `Closed since the previous run` section while their TicGit tickets were still open. They were never discharged; being filed as closed was a mis-filing. Bodies are unchanged.


##### Feature-first footprint split and facade crates (OI-0058-001)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0058-001, ticgit:a0503f35
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Split operation families (read / integrity / create / modify) and introduce
  read-only + full facade crates after de-coupling the existing crate (AD 0058).
- **Background:** Large crate-architecture change; needs a decision on structure and timing. The
  2026-07-19 review recommends re-scoping it — commit Stage 1 features *before* the v0.4
  `v2-api` default flip, and downgrade Stage 2 facade crates to "revisit only if measurement
  proves features insufficient." Three months stale with zero progress. Cross-referenced by
  OI-0069-002.
- **Owner ruling 2026-09-02 — Stage 1 accepted, Stage 2 parked.** The 2026-07-19 re-scope is
  accepted: the operation and format features become ordinary queued work, and the facade crates are
  revisited only if measurement proves feature selection insufficient. AD-0058 carries the
  amendment; ticket `a0503f35` is unblocked and carries a recommended first increment (format
  features only, which is where the UnRAR payoff lives and is mechanically checkable). Deliberately
  NOT tied to the `v2-api` default flip, which the 2026-07-19 wording implied — that flip is gated
  on CI existing, and inheriting that block for Stage 1 would buy nothing. **This entry stays in
  Type 2 only until someone re-files it: the decision is made, so it is Type 1 work now.**

- **Re-typed 2026-09-04 — Type 2 to Type 1, then WITHDRAWN the same day.** The promotion below
  was checked by three independent readers and two refuted it, so **this entry stays Type 2**. The
  paragraph that follows is left as written because it is the reasoning that was overturned, and
  because the two facts it rests on are true: the twelve feature names really are AD-0058's own,
  and AD-0070 really did rule the item not blocked. What it got wrong is the leap from "specified"
  to "decided". Six choices inside Stage 1 are unmade, two of them contradictions with records
  written *after* AD-0058's tables — including AD-0071, filed earlier on 2026-09-04, which makes
  `modify` depend on `libarchive` permanently and so breaks both AD-0058's orthogonality premise
  and its standalone `modify` gate profile. All six are enumerated in AD-0058's
  `## Amendment (2026-09-04, ...)`. They are cheap to decide and expensive to discover halfway
  through a large refactor, which is the whole argument for deciding them first.
- **Superseded reasoning, 2026-09-04 — Type 2 to Type 1.** The `- **Type:** 2` line above is left as written;
  this line supersedes it. Nothing here is undecided: AD-0058 specifies Stage 1 concretely, and
  AD-0070 already ruled that its feature matrix "fails condition 1" only — it needs a repeatable
  recipe, not a hosted service, and both sides are observable on this host. What made the entry
  read as undecided is that Stage 2 (facade crates) is **parked, not pending**, and the two stages
  were carried as one item. Stage 1 is ready now and is large: the five operation features and
  seven format/backend features in `Cargo.toml`, `cfg`-gating the backend enum, format routing and
  the public re-exports, gating `build.rs`'s unconditional libarchive probe so a read-only
  consumer does not need it, the six gate profiles in `scripts/release-gate.sh`, and the
  dependency/build-time/binary-size measurement Required Action 5 asks for — with no default flip
  in that increment. **Caveat on this verdict:** it is the one type-1 reading in the 2026-09-04
  pass that was NOT adversarially verified, because that run was stopped before its verify stage.
  Five of the thirteen verdicts that were verified got refuted, so treat this as unconfirmed until
  a second reader checks it.
- **Standing raised 2026-09-05 (still Type 2).** AD-0072 names the feature split as the
  **counterweight** that makes absorbing per-format cost affordable: the crate takes on extra
  dependencies and code to keep the interface uniform, and compile-time selection is what stops
  that landing on every consumer. This is not an optimisation item. Its six open choices are
  unchanged and enumerated in AD-0058's 2026-09-04 amendment; two have since been answered by the
  owner — keep the shipped `rar-support` name and correct AD-0058's table, and delete the one
  clause in the `create` row that makes the dependency tables cyclic.

- **RULED 2026-09-06 — the remaining four choices are made. Now Type 1.** AD-0058 carries a new
  amendment deciding each, with reasoning, so an implementer is not stranded mid-refactor and
  overturning any one of them costs a table edit rather than a re-derivation:
  1. **`modify = ["read", "create", "libarchive"]`.** AD-0071 froze the libarchive binding as
     permanent, so the operation table was wrong as of that ruling. Declaring the dependency is the
     honest option; the alternative breaks ZIP and 7z `commit_changes()` at link time. Consequence
     written down rather than discovered later: **there is no libarchive-free modify profile.**
  2. **`external-rar-create = ["create"]`, not implying `rar`, not in `full`.** It drives an
     external WinRAR CLI and is unrelated to the vendored UnRAR reader, so coupling them would
     force a C++ build on a consumer who only wants to shell out. It stays out of `full` because
     `full` must mean "everything this crate can do from its own code" — an aggregate that needs a
     third-party install, on one platform, cannot be the green test lane constraint 2 leans on. It
     already has its own gate lane.
  3. **The six profiles are defined** as concrete feature sets in the amendment's table.
     `read-minimal` is ZIP-only on purpose: it is the one-format, no-C-toolchain floor, which is the
     footprint claim this record exists to substantiate. A `read`-only profile reads nothing and
     would measure an artefact rather than a product.
  4. **`Support` gains a variant for "compiled out"**, carrying the feature name. `Support::None`
     means "this crate cannot do this", which for a feature-gated format is false in the actionable
     way — the caller can fix it, but only if told. The enum is already `#[non_exhaustive]` and its
     rustdoc anticipates this exact case.

  Plus the framing question that amendment left open: **growing `default` to preserve today's
  behaviour is not a "flip"** under constraint 2. That constraint protects against the default set
  *losing* capability before both profiles are proven; adding names that reproduce the exact current
  capability set changes nothing observable. So Stage 1 is not gated on it.

  Still large, so it lands in increments. Recommended first increment unchanged from the owner's
  2026-09-02 ruling: format features only.

- **First increment LANDED 2026-09-06 — `sevenzip`.** Chosen first because it is a pure-Rust
  dependency, so the gate is a clean `dep:` selection with no C toolchain in the way, and small
  enough to prove the shape before the 505-reference `libarchive` split.

  **The footprint claim is now a measurement, not an assertion.** Dropping the feature removes
  **ten crates** from the dependency graph — `sevenz-rust2`, `lzma-rust2`, `ppmd-rust`, `bzip2`,
  `libbz2-rs-sys`, `sha2`, `aes`, `cbc`, `cipher`, `block-padding` — 154 → 144, attributable to this
  feature alone. That is part of Required Action 5; build-time and binary-size are still owed.

  **Decision 4 was wrong and is corrected in the record.** It assumed a disabled format reports
  `Support::None` from `capabilities()`. It does not — it reports `Full`, and R0001-0063 documents
  that as deliberate, because the matrix describes the *format* and is build-independent by design.
  `BehindFeature` went to a new build-aware `ArchiveFormat::availability()` instead of silently
  reversing that contract.

  **A trap to expect on every remaining format feature:** the mechanical gating pass disabled four
  multi-backend tests wholesale because they *mentioned* a 7z fixture, dropping ZIP and TAR coverage
  from the minimal profile while leaving it green. A green minimal lane is exactly what hides this.
  They now skip only the 7z fixture. A `test-sevenzip-only` gate lane was added for the same reason:
  the existing lanes test both extremes, and a feature wired to nothing passes both.

  Remaining in this item after the second increment: `zip-read` / `zip-write`, `libarchive`, `sfx`,
  and the five operation features — so the six profiles are still definitions rather than selectable
  configurations. `libarchive` is the hard one and inherits the `modify` dependency from decision 1.

- **Second increment LANDED 2026-09-06 — `zip-crypto`, and it is the bigger one.** Not a `dep:` gate
  like `sevenzip`; it toggles the `zip` crate's own `aes-crypto` feature. **Twenty-two crates**
  against `sevenzip`'s ten, so the minimal profile is now **122 crates against 154 for default** —
  a third of the graph gone from two features. Worth carrying forward: the biggest footprint win so
  far came from a *capability* of a format, not a whole backend, so the remaining features should be
  measured rather than assumed cheap or expensive.

  **A real bug surfaced.** With the feature off, reading a WinZip-AES entry produced the `zip`
  crate's own message — *"AES encrypted files cannot be decrypted without the aes-crypto feature"* —
  which is accurate and useless, because `aes-crypto` is not a feature of this crate. A caller would
  search this `Cargo.toml`, find nothing, and have no route to the thing that fixes their build.
  The same "true but not actionable" failure decision 4 was about, arriving from a dependency
  instead of from our own code. It is classified now and names `zip-crypto`, matching on the stable
  half of the upstream sentence so a rewording degrades to the generic error rather than
  mis-classifying.

  Needed a committed fixture, which this project mostly avoids: the test exists to run in a build
  **without** `zip-crypto`, which is exactly a build that cannot write a WinZip-AES archive. Hence
  `scripts/generate-zip-fixtures.sh` and `tests/fixtures/test_aes256.zip`, run by hand and never
  from the build, like the 7z/RAR/TAR scripts. Both directions mutation-checked, end to end.

- **Third increment LANDED 2026-09-06 — `libarchive`, the one the item was written for.** It removes
  **zero crates**, and that is the finding rather than a disappointment: libarchive is a *system C
  library* found by `pkg-config` in `build.rs`, so a dependency-tree diff — the measurement the first
  two increments leaned on — cannot see it at all. What it removes is the build probe that used to
  panic *"libarchive not found. Install it with: brew install libarchive"* on every consumer,
  including one who only ever wanted to read a ZIP. Verified in emitted build-script output, not by
  reading source: the minimal build emits no `rustc-link-lib` and no link-search for archive; the
  default build emits `dylib=archive`. **A read-only ZIP consumer now builds on a host with no
  system C library and no C toolchain.**

  **Decision 1 arrived as a bill, and it is a third of the pass.** **230 tests run with `libarchive`
  and not without it**, measured as the isolation lane (1719 passed) minus the minimal lane (1489)
  rather than counted from the diff; 190 are this pass's gates and the other 40 are the
  `ffi::libarchive_wrapper::*` unit tests riding on the module gate — the two figures reconcile
  exactly, which is the check worth doing.
  **63 of the 190 route through `Archive::modify` / `commit_changes`, and all 63 operate on ZIP** — a
  format whose own backend is compiled in and working. They are gated because AD-0071 puts
  modification on libarchive for every format. Each was checked individually against the over-gating
  audit to confirm this is decision 1 being honest rather than a mechanical mistake. That the ZIP
  share is 63 of 63 rather than a mixture is the point: the minimal profile does not lose *some*
  modify coverage, it loses all of it, for the format that build exists to serve. Worth having in
  hand before the `modify` operation feature is designed.

  **The predicted trap recurred four times, and the audit caught all four.**
  `contract_metadata_consistent_across_formats` and `test_format_capability_check` each had ZIP
  assertions as their substance with one incidental TAR line; both are now split so only the TAR
  half is gated. The other two are the sharp ones: they are in
  `tests/stream_bound_test.rs` — the *same file* where the `sevenzip` increment was caught
  over-gating — and they are two of the very tests that pass repaired, looping over fixtures and
  skipping just the 7z one. The libarchive pass gated them wholesale because they now failed for a
  new reason, leaving the earlier fix intact inside the body of a test that no longer ran. **A
  mechanical pass can silently revert a previous increment's fix for the identical bug.** The audit
  must run against the diff, not on the assumption that a once-fixed file stays fixed; and gating a
  test that contains a fixture loop should be treated as suspect on sight.

  **Two new failure modes, both in the automation rather than the code.** First, the gating loop's
  "already gated" guard matches the string `libarchive` in the characters before a `#[test]`, so it
  read two doc comments that mention libarchive in *prose* as gates and skipped both tests. It should
  match the attribute, not the word.

  Second and worse: the loop ran `cargo test` **without `--no-fail-fast`**, and cargo stops after the
  first failing test *binary*. `format_compatibility_test` sorts early and stayed red because of
  those two skipped tests — so `integration_tests` never ran in any of the eight rounds. Gating them
  by hand let cargo reach the next binary and **43 further failures appeared at once**. Had the two
  been gated at round one, the loop would have exited **green** with 43 tests still ungated in a
  binary it never executed. A mechanical gating pass must use `--no-fail-fast`, because it is
  enumerating failures, not asking for a verdict. AD-0058 carries both, because the next format
  feature runs the same script.

  A `test-libarchive-only` lane joins the other two, for the same reason: L3 and L4 test both
  extremes and a feature wired to nothing passes both.

  Remaining after this increment: `zip-read` / `zip-write`, `sfx`, and the five operation features —
  so the six profiles are still definitions rather than selectable configurations.

- **Required Action 5 COMPLETE 2026-09-07 — and the three metrics disagree with each other.** Binary
  size and build time are now measured across the whole feature matrix, not one feature at a time,
  which is what exposed the problem. Stripped `inspect_archive`, each feature alone against
  `--no-default-features`:

  | feature | crates removed | stripped bytes added | `build.rs` cost |
  | --- | ---: | ---: | --- |
  | `zip-crypto` | **22** | **+17 KB** | none |
  | `sevenzip` | 10 | **+581 KB** | none |
  | `libarchive` | **0** | +197 KB | probe only (~0 s) |
  | `rar-support` | — | +403 KB | **~21 s** vendored C++ |

  Minimal is **891 KB stripped**, everything on is 1,897 KB — 2.13×. That 891 KB is the
  `read-minimal` footprint claim, now a measured number rather than an assertion.

  **`zip-crypto` removes the most crates (22) and the least binary (17 KB); `sevenzip` removes 10
  crates and 581 KB.** By crate count zip-crypto is the biggest win available; by binary size
  sevenzip is thirty-four times more valuable. Crate count is not an incomplete proxy for footprint
  here, it is an actively misleading one. Per-feature deltas also sum to 1,198 KB against a measured
  combined 1,006 KB, so ~16 % is shared — feature costs are not additive and adding them overstates.

  `libarchive` looks least interesting on all three axes (0 crates, middling bytes, no time) and is
  the most important, because its real cost is that without it the crate **does not build at all**
  on a host lacking the system library. A prerequisite is not a quantity, and none of Required
  Action 5's metrics can see it. Recorded so the next selection is made on binary size — with the
  standing exception for build prerequisites and long C/C++ compiles — rather than on crate count.
  On those grounds `zip-read` / `zip-write` / `sfx` should be expected to be cheap in bytes and
  justified on API-surface grounds instead.


- **Fourth increment LANDED 2026-09-07 — `sfx`, the cheapest to write and the most instructive.**
  15 files and 112 insertions against `libarchive`'s 49 and 385, because the interface really is
  narrow: the detection module plus five public entry points. `PayloadWindow` and the backends'
  `payload_offset` field are deliberately left ungated — the field defaults to 0, only the
  offset-open paths set it, and the RAR4 recovery walk uses the window independently, so gating a
  `u64` and a 219-line adapter would buy nothing and force compound cfgs on both backends.

  **Cost: +54 KB stripped** (837 KB → 891 KB), between `zip-crypto` (+17 KB) and `libarchive`
  (+197 KB). Cheap, as the Required Action 5 amendment predicted — and note that 3,334 lines of Rust
  cost 54 KB, so line count is no better a footprint proxy than crate count. **This lowers the
  `read-minimal` floor published one commit earlier from 891 KB to 837 KB**; that figure was right
  when measured, but the headline number moves with every increment and should be read as "the floor
  as of increment N".

  **Three blind spots in the verification method, each found the hard way:**

  1. **Neither extreme lane can see a cross-feature reference.** `first_rar_signature_before` is
     gated on `rar-support` and calls `crate::sfx::signatures`, so RAR-on/SFX-off did not compile.
     All-on compiles; all-off `cfg`s both sides away. Found by sweeping nine feature *combinations*.
     Fixed with compound `cfg(all(...))`, and **every format feature now gets its own isolation
     lane** — this adds `test-sfx-only` and `test-rar-support-only`, since RAR never had one and a
     RAR-only lane is exactly what catches this.
  2. **A failure-driven gating pass cannot see an already-gated test.** Every SFX test already behind
     `libarchive` / `sevenzip` / `target_os` raised no error and was skipped, leaving four files
     partly gated and broken in a `libarchive`-on/`sfx`-off build. Whole-file `#![cfg]` fixes it and
     composes with the inner gates. Rule: prefer a whole-file gate when a file is *about* the feature.
  3. **`cargo check --all-targets` excludes doc tests.** Two doc examples calling the gated API passed
     the entire nine-combination sweep and failed the lane. Now feature-aware rather than `ignore`, so
     they stay compile-checked in the default build.

  **The new `rar-support` lane found 32 failures that had nothing to do with `sfx`.** They were
  pre-existing and invisible, because no build had ever had RAR without everything else. The pattern:
  a multi-format test gated `#[cfg(feature = "rar-support")]` because it *mentions* a `.rar` fixture
  while also opening `test.zip` and `test.7z`. RAR-on/others-off makes it fail loudly; RAR-**off**
  makes it not run at all, silently taking its ZIP coverage out of the minimal profile. Two files
  said so in their own header comments — *"the minimal profile compiles the file to nothing"* — and
  it had been read as a `-D warnings` housekeeping note rather than as lost coverage. A whole
  cross-format compatibility suite and the entire property-test suite were absent from every
  non-RAR build, `read-minimal` included.

  Fixed at the list rather than the test: `common::backend_available(fixture)` filters a fixture list
  to the backends this build compiled in. Gates removed — `format_compatibility.rs` 14 → **0**,
  `property_tests.rs` 12 → **1** (the one genuinely RAR-specific property), `performance_test.rs`
  10 → 4, `integration/extraction.rs` 8 → 3.

  **The lesson outranks the `sfx` work itself.** A feature gate on a test claims the test is *about*
  that feature; when it is about several, the gate is wrong in both directions and only the failing
  direction is ever visible. A per-feature isolation lane converts the invisible direction into the
  visible one — the argument for one lane per feature is now evidence, not symmetry, since it paid
  for itself on its first run against a defect predating every increment in this item.

  Lanes: `--no-default-features` 43 suites / 1294 passed / 0 failed; `--all-features` 43 / 2088 / 0 —
  the full count unchanged from before the increment, which is the check that nothing left the
  default build. `sfx` carries 195 tests (1489 → 1294).

- **STAGE 1 COMPLETE 2026-09-07 — the operation features and the ZIP split landed as one unit.**
  All five operation features (`read`, `integrity`, `create`, `modify`, `full`) plus `zip-read` /
  `zip-write`, exactly as the sequencing ruling below required. **The six profiles are selectable
  configurations now, not definitions** — that is Required Action 4, and with RA 3 and RA 5 already
  done it leaves only RA 6 (facade crates), which stays parked because RA 5's numbers did not make
  the case.

  Ten configurations compile with **zero errors and zero warnings**, `clippy -D warnings` is clean on
  all ten, and all six profile test lanes pass: read-minimal 1137, read-zip 1338, read-all-formats
  1720, create 1487, modify 1611, full 2127 — 0 failed in every one.

  **The footprint claim is now a measured number, and it inverts the split's own premise.**
  `read-minimal` links **578 KB stripped against 1,897 KB for `full` — 3.28×**, with no C toolchain
  and no system library. The operation features alone took **259 KB (31 %)** off the floor
  (837 KB → 578 KB), which is the largest single reduction in the whole split — larger than any
  format feature. The first four increments all gated *formats* on the theory that backends carry the
  weight; combined with the Required Action 5 finding that crate count ranks features nearly
  backwards, the lesson is that **what the crate can *do* costs more than what it can do it *to*.**

  **Four things worth carrying forward:**

  1. **The empty configuration is no longer valid.** Every backend is gated, so selecting none
     leaves `ArchiveBackend` with no variants — and `match` on a reference to an empty enum is
     rejected, which surfaced as a wall of `non-exhaustive patterns` errors pointing at innocent
     code. `lib.rs` now says so via `compile_error!`. **`cargo test --no-default-features` is no
     longer a valid lane**; the six profile lanes replace it, and every per-feature isolation lane
     gains `read,zip-read`.
  2. **The `create` profile cannot be a test lane as AD-0058 defines it.** No reader, so its 236
     failures were all "wrote it, cannot read it back" — the profile behaving correctly. Split into a
     compile-only lane for the exact profile (which is what catches a feature wired to nothing) and a
     test lane with a reader added (the only configuration where the claim is assertable). A profile
     that cannot observe its own effects needs both.
  3. **`integrity` was declared and wired to nothing** — found in this increment's own work, by
     reading the feature table against the source. It gated no code at all, and **would have passed
     every lane**, because a feature that gates nothing never breaks a build. The lanes catch a
     feature wired *incorrectly*; only inspection catches one wired to *nothing*.
  4. **`NamespaceTracker` had to move, and dodging the refactor cost more than doing it.** It is the
     conflict gate shared by both write paths; widening the `modification` module gate to
     `any(create, modify)` to avoid extracting it meant a create-only build compiled 2,726 lines to
     reach 30, and the cascade that followed was the compiler saying so. Now `src/write_namespace.rs`
     (183 lines), with `modification` cleanly `modify`-only.

  Remaining in this item: **nothing in Stage 1.** Stage 2 facade crates stay parked.

- **Follow-up 2026-09-08 — a documentation audit found a code defect the lanes could not.**
  `v2-api` declared `[]` while `src/archive/mode_split.rs` made 56 calls into the
  `create`/`modify`/`integrity` surface, so `--features read,zip-read,rar-support,v2-api` failed with
  34 errors. It surfaced because a README sentence claimed that command as the libarchive-free build
  and the claim was **checked by running it** — no lane compiled that combination, because every
  profile either carries the write operations or omits `v2-api`. Now
  `v2-api = ["read", "integrity", "create", "modify"]`; note the transitive consequence that
  `modify` implies `libarchive`, so **no libarchive-free build can keep `v2-api`** — the README
  claim was impossible, not merely wrong. Declaring it exposed `modify`-without-`zip-write` and
  `create`-without-`zip-write`, both fixed by gating the ZIP-specific sites rather than widening a
  feature. `test-v2-api-only` added.

  **Third instance of the same shape** (after `rar-support`→`crate::sfx` and `sevenzip`/`libarchive`
  7z-write), and the sharpest: the other two were reachable from a single-feature lane, this one
  needed a specific *pair*. A per-feature lane catches a feature wired wrong on its own; it cannot
  catch one that only breaks in combination. The sweep that found it was run by hand and nothing in
  the gate reproduces it.

- **Superseded plan (2026-09-07) — `zip-read` / `zip-write` and the five operation features are one
  unit.** Executed as ruled; kept because the reasoning is what shaped the increment.
  **They are one unit, not two.** Ruled 2026-09-07 (AD-0058 amendment): every profile in the table
  pairs the ZIP features with an operation feature and never selects one without the other, so
  `zip-write` alone is a ZIP writer with no creation API in front of it and `create` alone is a
  creation API whose only always-present format has no writer. Neither is a configuration a consumer
  would pick, and an isolation lane for a combination nobody uses gives up exactly the value the
  lanes proved they have. Measured corroboration: `ZipWriter` is referenced from `modification.rs`
  (11 sites), `archive.rs` (9), `creation.rs` (6) and `libarchive_wrapper/writer.rs` (5), so the
  write path is not cleanly separable at the backend boundary either — against `sfx`, whose entire
  public surface was five methods. That combined increment is Required Action 4: it turns the six
  profiles from definitions into selectable configurations.

- **DISCHARGED 2026-09-10 — filed here, where the 2026-09-06 ruling should have put it.** That
  ruling ended "Now Type 1" and the entry never moved; four days later Stage 1 was finished and it
  still had not. Checked against the tree rather than against its own notes: `Cargo.toml`'s
  `[features]` carries all five operation features and all seven format/backend features, `default`
  reproduces the pre-split capability set, and `modify = ["read", "create", "libarchive"]` records
  AD-0071's consequence in the manifest itself. What remains is Required Action 6, the facade
  crates, which the 2026-09-02 owner ruling parked and which RA 5's own measurements did not argue
  for — so this is a parked *option*, not outstanding work, and it has no trigger anyone is waiting
  on. Ticket `a0503f35` is left open deliberately: closing it is a statement that Stage 2 is never
  revisited, and that is the owner's call, not a filing decision.


##### Residual ZIP-modify caveats (DEF-005)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/stub-manifest.md, ticgit:7318f6ca
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Close or formally accept the three remaining `commit_changes` ZIP caveats:
  ZIP64 >4 GiB boundary coverage, encrypted-ZIP re-encryption, and crash-recovery journaling.
- **Background:** DEF-005 is "DEFERRED (partial)" in the stub manifest and named in
  `Limitations.md` §4 — archive comments and per-entry compression method round-trip since
  Workstream D (2026-04-18), and the 2026-08-04 re-verification confirmed no scenario is
  `#[ignore]`-gated any more. Encrypted-ZIP re-encryption is already "rejected" and now couples
  to OI-0081-006; ZIP64 coverage is a test-scale decision (multi-GiB fixtures); journaling is a
  design commitment. Each needs an explicit accept-or-close ruling rather than more drift.

- **DISCHARGED 2026-09-04.** Re-checked against the tree and not refuted. Ruling 11 is real and
  in-tree — `git show 5246582` carries "RULING 11 — DEF-005 is struck" and its diff modifies
  `Limitations.md` and `docs/project/stub-manifest.md`, so it is not merely a commit message — and
  `stub-manifest.md` now reads DEF-005 as struck/accepted. The ZIP64 caveat is closed in code, not
  in prose: `needs_zip64` in `src/ffi/zip_writer.rs` returns true when the size is unknown or at or
  above the crate's ZIP64 threshold, and every writer entry point feeds it to `large_file(..)`.


##### Repository hygiene: machine-specific tracked config and convention violations
- **Type:** 2
- **Verified:** yes — gated manual-review finding, triaged 2026-08-06
- **Sources:** ticgit:aa37c64f
- **First seen:** 2026-08-05
- **Last seen:** 2026-08-21
- **Description:** A cluster of hygiene items from the 2026-08-05 manual pass: machine-specific
  configuration tracked in git, convention violations against the project's own documented
  standards, and misleading example output. Three of its sub-items landed on 2026-08-06; the rest
  need an owner ruling on what the convention should be.
- **Background:** These were grouped into one ticket because they share a cause rather than a
  location — the repository grew faster than its own conventions were written down. The reason it
  is type 2 and not type 1 is that "hygiene" here means "disagrees with a convention nobody has
  ratified": deciding whether a given tracked file is machine-specific, or whether a given layout
  violation is actually the preferred layout, is a call the owner has to make before anything can
  be moved or deleted. The triage note on the ticket records which sub-items were confirmed, which
  were refuted, and what each is waiting on.
- **One of the three remaining owner calls is discharged 2026-08-21:** `build.rs` no longer emits
  its unconditional Windows `cargo:warning` on builds where the libarchive link actually succeeded,
  so the warning stops firing on working builds instead of being silenced. That is the outcome this
  entry preferred — it said the warning "should probably disappear with OI-0065-001's discovery work
  rather than be silenced first" — and it is a narrowing rather than a closure, since the warning is
  still the discovery block's only signal where the link fails. The two tracked-config calls (the
  `.cargo/config.toml` target-dir pin and the `.unified-archive.toml` temp-dir pin) are untouched
  and remain the owner's.

- **DISCHARGED 2026-09-04, after a residual was found and fixed.** The entry's closing note said
  the two tracked-config calls "are untouched and remain the owner's". That is false against the
  tree: the owner untracked both in `32b19be`, `.gitignore` now ignores `/.cargo/*` and
  `/.unified-archive.toml`, and only the `.example` siblings are tracked. All six of the ticket's
  items are therefore false — including the `build.rs` warning, now guarded by
  `windows_libarchive_link_config_present()`. The residual an adversarial re-read caught: the
  tracked, `status: active` page `manual/reference/operator/en/build-environment.md` still told
  readers the repository ships both files as tracked, quoted this machine's absolute paths as the
  values a clone would get, and gave the Windows `cargo:warning` the condition "Windows host"
  while calling the block "a warning-only no-op". Corrected in `3cfe4d1`; no machine-specific
  absolute path remains on the page.


##### Unreachable arms and guards that document behaviour callers can never observe
- **Type:** 2
- **Verified:** yes — gated manual-review finding, triaged 2026-08-06
- **Sources:** ticgit:9909d449
- **First seen:** 2026-08-05
- **Last seen:** 2026-08-21
- **Description:** A cluster of match arms, guards and error paths that cannot be reached, each of
  which documents behaviour a caller can never observe. Left open because deleting a defensive
  branch and deleting a genuine invariant look identical from the outside.
- **Background:** The reason this is a decision rather than a cleanup is that unreachable code in
  a security-sensitive FFI wrapper is not automatically waste: several of these arms exist because
  the underlying C library's contract permits a state the Rust side then refuses, and removing the
  arm converts a typed refusal into undefined behaviour if the contract is ever violated. The
  distinction has to be made per site, by someone willing to rule on which invariants are
  guaranteed by construction and which are merely believed. The ticket's triage records what was
  confirmed unreachable versus what only appeared so.
- **Partly addressed 2026-08-21, incidentally rather than as this ticket's work.** Two of the
  cluster's members are gone as side effects of other passes: an `assert!(!cfg!(windows))` inside the
  external-RAR `UnsupportedPlatform` arm was `assert!(true)` off Windows and unreachable on it — it
  documented an expectation instead of checking one — and is now expressed as
  `#[cfg(not(windows))]` on the arm, where it cannot rot; and `examples/detect_sfx.rs` dropped a
  "Confirmed" line that could only ever print "No", because the production detector never returns
  `SfxConfidence::Confirmed`. Neither was a ruling on the cluster, and the ticket's central question
  is untouched: which of the remaining arms are guaranteed-by-construction and which are merely
  believed, decided per site. The `src/sfx/` Stage-3 `_` fallback is still an accepted documented
  residual.


---
- **Ruling 10, 2026-09-03 — decided per site: two deleted, two kept, two documented.** The kept
  ones are the point. Deleting a defensive branch and deleting a genuine invariant look identical
  from outside, and `unreachable!()` trades a typed refusal for a panic in an FFI wrapper. Two
  findings from doing it per site rather than sweeping: the `Cancelled` triage was INVERTED —
  `"extract_file"` is emitted today from the facade's own progress samples, and the old rustdoc
  asserted the negative in terms that were right when written and went stale when the facade gained
  polling; and the libarchive ZIP arms are not unreachable from the crate's *public* surface at all,
  since `pub mod ffi` lets an external caller hand `LibarchiveArchive::create` a `Zip` format
  directly. That strengthens the KEEP beyond the ruling's own rationale.

- **DISCHARGED 2026-09-04, after a residual was found and fixed.** All six sites carry Ruling 10's
  per-site outcome in the tree: two deleted (the `Rar | Rar5` modify arm, the `Lzma` arm in
  `promote_to_compound_tar`), two kept with a written rationale (`src/archive.rs`'s stub-size
  check, `src/sfx/limits.rs`), one documented at the libarchive writer's format and
  compression-level arms, and `NotImplemented` confirmed constructed at two `ReadBackend` trait
  defaults with live consumers. The residual: Ruling 10's headline finding was that the
  `Cancelled` triage was INVERTED, and that correction landed only in `src/error.rs`. The ticket's
  Expected clause names *the manual*, and
  `manual/how-to/user/en/report-progress-and-cancel.md` still listed `extract_file` as ignoring
  `progress` and claimed "for every disk-extraction entry point the label is `extract_all`" —
  both false, since `Archive::extract_file` calls `notify_extract_file_progress` at both ends and
  that helper raises `Cancelled { operation: ops::EXTRACT_FILE }`. A caller following the page
  would treat a real cancellation as an unhandled error. Corrected in `fd7bdd8`.


##### ZIP modification still routes through libarchive; the ZIP-native pipeline is unbuilt
- **Type:** 2
- **Verified:** yes — reopen verified 2026-08-16: `src/modification.rs`'s backend selection rejects only `Rar`/`Rar5` and sends every other format, ZIP included, to `LibarchiveArchive::open`
- **Sources:** ticgit:fdd5f381, docs/architecture/mvp-scope.md (Deferred Integrations), src/modification.rs
- **First seen:** 2026-08-16
- **Last seen:** 2026-08-17
- **Description:** `mvp-scope.md` lists a "ZIP-native modify pipeline" as deferred, noting that
  modify-mode uses libarchive for ZIP reads and that the plan is to use the `zip` crate. The
  description is still accurate, so the crate reads a ZIP with one backend and rewrites it with
  another.
- **Background:** DCR-009 collapsed the two ZIP readers (`zip` and `piz`) into the single
  `zip`-crate backend and removed the `memmap2` dependency, but that consolidation covered the
  read path only. The modify path was never migrated, leaving a split that no record explains: a
  reader who has just learned that ZIP has exactly one backend finds `LibarchiveArchive` in the
  commit path. This is distinct from DEF-005 (`7318f6ca`), which enumerates three residual
  caveats of the *current* implementation — ZIP64 above the 4 GiB boundary, encrypted-ZIP
  re-encryption, and crash-recovery journaling — because those are properties of whichever
  pipeline is chosen, and cannot be settled until this is. Neither register tracked it before
  this run: `grep 'ZIP-native' docs/backlog.md` and a title/description search across
  `ti list --all --json` both returned nothing. It is type 2 rather than type 1 because the work
  is not "migrate" until someone rules that migration is wanted; the alternative — accept
  libarchive as the permanent ZIP rewriter and close the deferral — is a legitimate outcome that
  costs nothing to implement. What makes it worth deciding now is that the deferral has outlived
  the architecture it was written against, and a plan nobody has committed to reads as a
  commitment.
- **Owner ruling 2026-09-02 — accepted as permanent; libarchive stays the ZIP rewriter.** The
  mvp-scope row said "Planned: use zip crate for ZIP modification", which nobody had committed to,
  and a plan nobody owns is worse than a documented split because a reader cannot tell whether the
  current shape is a stopgap or the answer. It is the answer. The row is restated. What this does
  NOT settle is DEF-005's three caveats (ZIP64 above 4 GiB, encrypted-ZIP re-encryption,
  crash-recovery journaling); they become a standing caveat list against the libarchive rewriter
  rather than questions awaiting a migration that is now not coming.

- **DISCHARGED 2026-09-04, after two residuals were found and fixed.** The split is real and went
  the ruled way: `Archive::modify` binds its read backend to `LibarchiveArchive` unconditionally,
  while the commit path still dispatches on `ArchiveBackend::ZipWriter`. `mvp-scope.md` records
  the 2026-09-02 owner ruling as accepted-permanent. Two things the ruling never reached.
  (1) `docs/architecture/effort-and-risk.md` — tracked, `status: active`, hand-maintained — still
  gave "Use ZIP-native read/write pipeline" as the Suggested Resolution for a debt row, i.e. still
  prescribed the migration the ruling killed; it survived a commit that edited the row directly
  above it the day after the ruling. (2) Ticket `fdd5f381`'s first acceptance criterion asks for
  "a recorded decision (record or amendment) naming which pipeline owns ZIP modification", and no
  record named it — the ruling lived only in `docs/backlog.md` and one `mvp-scope.md` table cell,
  which this repository's own convention does not accept as a record. Both closed: **AD-0071** now
  records the decision and is registered in `docs/records/index.yaml`, and the debt row is
  restated to cite it.


##### `recovery_percentage()` cannot carry RAR 6.10's extended range (ticgit `7ca208`)
- **Type:** 2
- **Verified:** yes — 2026-08-26, from the vendored SDK's own comment in `arcread.cpp`
- **Sources:** ticgit:7ca208, src/ffi/native/unrar/arcread.cpp, src/ffi/wrapper.rs, src/archive.rs
- **First seen:** 2026-08-26
- **Last seen:** 2026-08-26
- **Description:** The vendored UnRAR reads the recovery percentage as a vint and notes "It is
  stored as a single byte up to RAR 6.02 and as vint since 6.10, where we extended the maximum
  RR size from 99% to 1000%." The public return type is `Option<u8>`, so any record above 255%
  is unrepresentable and reports `None` — which the docs define as "percentage cannot be
  determined", indistinguishable from a record whose percentage genuinely could not be read.
- **Background:** Reachable in practice: `rar a -rr300p` produces such an archive. **The
  decision owed** is whether to widen to `Option<u16>` (a breaking signature change, and the
  0.5.0 window is already open) or to keep `Option<u8>` and add a distinguishable outcome. The
  percentage parse itself is correct as of 2026-08-26 — this is only about the type that carries
  the answer.

- **Ruling 6, 2026-09-03 — widened to `Option<u16>`.** Landed. The old signature did not truncate
  and did not error: `u8::try_from` failed and the caller got `Ok(None)` — "the record is there, its
  percentage cannot be determined" — for a number in plain sight in the header. Bounded rather than
  opened (past `u16::MAX` stays `None`), and RAR4 gains nothing because it stores no percentage
  field at all.

- **DISCHARGED 2026-09-04.** Re-checked and not refuted. The value path was traced end to end
  rather than read off the rustdoc: `rar5_service_recovery_percent` yields the raw vint with no
  upstream clamp, and `parse_rar5_recovery` returns `Result<Option<u16>>`. The public accessor is
  already `Option<u16>` at both altitudes — `tests/v2_api_test.rs` pins
  `let pct: Option<u16> = archive.recovery_percentage()?` through the typed handle. Ticket
  `7ca208`, which describes the type as `Option<u8>`, is describing work that is done; closing it
  is its filer's call, not this file's.


> **Filed 2026-09-13.** The six entries below cover open TicGit tickets that had no backlog entry at all —
> five were only ever discussed inside the retired `Closed since the previous run` section, and
> `ca2ac0` appeared nowhere in this file. `/reopen` Phase 5 requires every open ticket to carry a
> live entry; without these, the next run would have regenerated them from scratch.

##### Five `Archive` methods have no v2 counterpart, and they block removing the facade (ticgit `7dd69d`)
- **Type:** 2
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:7dd69d12, ticgit:9448d8, AD-0053, DCR-004
- **First seen:** 2026-09-13 (registered here)
- **Description:** `Archive` now carries `#[deprecated]` on 65 of its 70 public methods, each naming
  the v2 handle that replaces it. Five carry none, because there is nothing to point them at:
  `open_sfx_with_limits`, `open_at_offset_with_limits`, `open_with_sfx_progress_and_limits`,
  `payload_access`, and the fifth named on the ticket. Deprecating a method with no replacement
  tells a caller to go nowhere.
- **Background:** `v2::ReadArchive` has `open_sfx`, `open_at_offset` and `open_with_sfx_progress` in
  their limits-free forms only, so a caller who needs to bound the AD-0040 staging copy with their
  own `max_sfx_payload_size` has no v2 spelling for it — the sharpest of the gaps, because that
  ceiling exists precisely to bound a disk write driven by user-supplied input. `payload_access` has
  no v2 equivalent at all. Type 2: closing this adds public surface to v2, which is a decision, and
  it gates the facade removal that AD-0053 D2 is sequenced toward.

##### Promote a by-id single-entry read route for colliding non-UTF-8 names (ticgit `81f344`)
- **Type:** 2
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:81f344c0, AD-0064, OI-0076-001, src/extraction.rs, src/backend.rs
- **First seen:** 2026-09-13 (registered here)
- **Description:** AD-0064's 2026-09-03 amendment ruled `extract_by_ids` the supported answer to
  R0076-0083 and declined a by-raw-bytes surface. One measured gap survives that ruling: there is no
  way to obtain the **bytes** of one of two entries whose archived names collide without writing to
  the filesystem. A uniquely named non-UTF-8 entry is fine — its lossy `path` round-trips and
  `extract_to_memory` returns its bytes. A colliding pair is not: `extract_to_memory` refuses and
  directs the caller to `extract_by_ids`, which extracts to disk. `extract_to_stream` has the same
  shape.
- **Background:** This is a promotion decision, not an implementation one — both routes already
  exist as `pub(crate)`: `ValidatedSource::extract_to_stream_by_id` and
  `ReadBackend::extract_to_stream_by_listing_id`. It needs an owner call because it adds public
  surface, which the 2026-09-03 ruling explicitly declined to do as part of closing Required
  Action 5. Type 2 by the ticket's own framing.

##### Three release-gate feature profiles do not pass `clippy -D warnings` (ticgit `ca2ac0`)
- **Type:** 2
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:ca2ac0c8, scripts/release-gate.sh, AD-0058
- **First seen:** 2026-09-13 (registered here)
- **Description:** Three profiles named in `scripts/release-gate.sh` fail. (1) `create,zip-write,
  sevenzip,libarchive` (and its `read,zip-read` variant): `src/write_namespace.rs` — `contains_dir`
  is never used, because it is reachable only from a `modify`-gated path, so a profile with `create`
  and without `modify` compiles it and never calls it. (2) `read,zip-read,rar-support,v2-api`:
  `benches/integrity_validation_bench.rs` — E0425, a hard compile error, not a lint. (3) the third
  profile on the ticket.
- **Background:** All three were confirmed to **predate** ticket `9448d8` by checking out the commit
  before it and re-running, so none is caused by the backend split or the `ArchiveState`
  extraction. Type 2 rather than Type 1 for one reason only: failure (1) is a genuine fork — either
  `contains_dir` belongs behind `#[cfg(feature = "modify")]`, or its `create`-side caller is missing
  and the dead code is the symptom rather than the defect, and the ticket asks for that to be
  decided before it is silenced. Failures (2) and (3) are ready to fix and need no decision.

#### Type 3 — blocked
##### `src/external/rar.rs` is compiled by nothing on this host (ticgit `a5b31f`, residual)
- **Type:** 3
- **Verified:** yes — recorded first-hand in `a5b31f`'s closure comment 2026-08-29, re-read 2026-09-01
- **Sources:** ticgit:a5b31f, ticgit:642488, src/external/rar.rs, tests/external_rar_cli_contract.rs
- **First seen:** 2026-08-29
- **Last seen:** 2026-09-01
- **Description:** `src/external/rar.rs` is `cfg(target_os = "windows")`-gated *and* is not among the
  modules `tests/external_rar_cli_contract.rs` pulls in by `#[path]`. The edits that `6f12f44` and
  `d73f3ef` made to `RarCreator::request()` were therefore compiled by nothing on the macOS dev
  host — not `cargo check`, not clippy, not either test stage. Both edits are mechanical
  substitutions against a sibling `pub mod` in the same file, so the risk is low, but "low risk" is
  not "verified" and the distinction is the whole point of this entry.
- **The one command that would settle it:** `cargo check --target x86_64-pc-windows-msvc
  --no-default-features --features read,zip-read,create,zip-write,external-rar-create` — it skips the vendored UnRAR C++ build, so
  it needs no Windows toolchain beyond the target's std.
- **Blocked by:** owner decision, 2026-09-01 — the Windows lane stays deferred, and the owner will
  invoke this check explicitly rather than let it ride an unrelated change. This is not a capability
  gap: the command is known, available and cheap. The hold is deliberate, and an agent must not
  "just run it once to be sure".

##### ValidatedSource construction order (OI-0069-002 residual, R0069-0063)
- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0069-002, ticgit:84b324d1
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-21
- **Description:** `ValidatedSource` is constructed before the fresh listing, so the type-level
  invariant its name claims is not enforced; migrating the two internal callers
  (`commit_changes`, `entry_crc32_for_digest`) to construct it from `&ReadArchive` is queued for
  v0.4 (same root issue as R0070-0008; couples to the AD 0052/0055/0057 deferral-targets decision).
- **Background:** 8 of 9 Group-B items landed; this is the one that remains. Corrected 2026-08-07:
  this entry previously named R0069-0006 (SFX ratio denominator) as the residual, but OI-0069-002's
  own ledger marks R0069-0006 **Landed 2026-04-30** — `Archive::payload_size_for_ratio()`
  (`src/archive.rs`) returns the staged payload tempfile size for SFX-through-offset opens, closing
  R0070-0011 with it. The same wrong claim in the retired
  `2026-04-29-deferred-oi-closure.md` banner was corrected the same day.
- **Blocked by:** the v0.4 `ReadArchive` threading through `ModifyArchive`'s commit path and the
  manifest-digest helper (OI-0069-002's own sequencing: after AD 0053 D2).
- **Bookkeeping closed 2026-08-21, the work is not.** The umbrella "Residual AD deferral targets"
  entry that used to sit above this one is discharged, and its AD 0055 third was ruled bookkeeping
  rather than a decision: AD 0055 now carries a dated amendment naming **this ticket** as where the
  residual lives, so a reader of that record no longer files a duplicate, and
  `docs/project/open-issues.md#OI-0069-002` carries the same pointer on its status line. Nothing
  about the work or the blocker changed — `84b324d1` was re-verified `open` / `blocked` on
  2026-08-21, and the convergence-versus-retirement choice for the token itself stays an open v0.4
  design question rather than a queued task.

##### Cross-compilation support in build scripts (OI-0080-001)
- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0080-001, ticgit:ffccd4e8
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Fix host-`cfg` target selection in the libarchive discovery block and add a
  cross-compile smoke job.
- **Background:** Partially resolved 2026-07-22 — Innovation I4 fixed the vendored-UnRAR half
  (R0080-0050) by driving `cc` from `CARGO_CFG_TARGET_OS`. The libarchive half (R0080-0049)
  still branches on host `#[cfg(target_os = …)]`, and no smoke job exists.
- **Blocked by:** owner decision — cross-compilation is explicitly out of scope pre-v2; native
  Windows/macOS/Linux only. The libarchive axis is also shared with OI-0065-001.

##### External RAR creator design hardening (OI-0076-006)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0076-006, ticgit:642488a0
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-21
- **Description:** Close two design holes in `RarCreator` (external WinRAR-CLI creation mode).
- **Background:** Design-level fix routed in Review 0076; needs a design decision on the
  corrected contract (including what v0.4 promises about cwd/flag handling) before
  implementation.
- **Narrowed 2026-08-21 — and this is a closed ticket whose entry does NOT discharge.**
  `642488a0` is closed, and what it landed is real: `src/external/rar/` split into argv /
  discovery / version / exit / runner / session / error; arguments assembled as a `Vec<OsString>`
  with a `--` sentinel and leading-dash paths re-rooted, so there is no command string and no
  quoting layer to get wrong; un-passable arguments (interior NUL, an empty password that would make
  `rar` block on a prompt, CR/LF in a password, an empty entry list) refused up front; passwords
  redacted in every diagnostic; exit codes mapped to typed variants with an unrecognised code
  treated as failure; `BinaryNotFound` (carrying the searched paths) kept distinct from
  unsupported-version and `UnsupportedPlatform`; and a stub-runner contract lane that needs no
  proprietary binary. **Neither of the two design holes this entry exists for is closed.**
  Verified by reading `src/external/rar/session.rs` and `argv.rs`: `create_archive` re-checks output
  existence immediately before the spawn and its own comment says that "narrows the window rather
  than closing it (staging to an exclusive tempfile is tracked separately in OI-0076-006)"; and
  `CreateRequest` carries no cwd or base-path field, no `-ep`/`-ep1` switch is emitted, and grepping
  `src/external/` for path-shaping language finds nothing — so R0076-0073's leak of host layout into
  the archive is untouched, and `tests/integration/external_rar_layout.rs` does not exist. Still
  needs the same design decision it always needed: what archive layout does v0.4 promise.

- **Re-typed 2026-09-04 — Type 2 to Type 3, recorded 2026-09-05.** The 2026-09-04 pass reached
  this verdict and then failed to act on it: the note was never written and the entry stayed under
  the Type 2 header for a day. Both Required Actions are untouched, but neither is waiting on a
  decision — they are held by the owner ruling of 2026-09-01, recorded on the sibling entry for
  ticgit `642488`, that both remaining items stay deferred at unchanged priority because present
  exposure is zero. The module is gated on `target_os = "windows"` **and** the non-default
  `external-rar-create` feature, so nothing on this host compiles it. Cleared by the owner lifting
  that ruling.

##### Encrypted-archive creation behind an explicit opt-in (OI-0081-006)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0081-006, ticgit:2c54e53e
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Ship password-protected ZIP (`zip` crate AES) and 7z (`sevenz-rust2` aes256)
  creation behind an explicit, default-off opt-in.
- **Background:** AD 0027's permanent rejection was reversed to a deferral by owner decision
  (AD 0027 amendment, 2026-07-20) because the original premise — no backend owns creation
  crypto — is false today. Needs the design decisions before code: the opt-in surface shape,
  default algorithm (AES-256), AE-1 vs AE-2 exposure for ZIP, and the interop-caveat
  documentation. The record chain is no longer an obstacle: the 2026-08-04 amendment batch
  reconciled it end to end (MADR-0007 and MADR-0022 are now `superseded` by MADR-0027-as-amended,
  and git archaeology established that MADR-0007's "Implemented" claim never shipped — so the
  opt-in is greenfield work, not a regression repair).
- **Hold recorded 2026-09-02.** The owner put this on hold on 2026-09-01 and the ruling lived only
  in conversation. MADR-0027 now carries a dated amendment and ticket `2c54e5` carries a comment and
  is state `blocked`. This matters beyond bookkeeping: three live items — OI-0081-002's Required
  Action 2 (the 7z password setter), a `#[deprecated]` whose lift is "explicitly scheduled to lift
  when OI-0081-006's opt-in ships", and DEF-005's encrypted-ZIP caveat — all read as waiting for
  *scheduled* work when they are waiting for *paused* work. None was wrong about the dependency; all
  three were wrong about its state.

- **Re-typed 2026-09-04 — Type 2 to Type 3, recorded 2026-09-05.** Same omission as the entry
  above: the verdict was reached and never written down. The design questions this entry lists
  (the shape of the opt-in surface, AES-256 as the default algorithm, AE-1 versus AE-2 exposure
  for ZIP) are real, but they are not live — they sit behind the owner hold placed 2026-09-01.
  Verified in the tree: ticgit `2c54e53e` is state `blocked` carrying the 2026-09-02 hold comment,
  and MADR-0027 carries a matching `## Amendment (2026-09-02 …) — the opt-in work is PAUSED`.
  While the work is paused there is nothing to choose, which is what makes this 3 rather than 2.
  Cleared by the owner lifting the hold.

##### OKF v0.2 documentation migration continuation
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md, ticgit:2fe44544
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Continue the staged OKF v0.2 migration beyond batches C1–C4.
- **Background:** TicGit `2fe445` is in-progress: the read-only inventory found 143 in-scope
  concepts, 7 missing frontmatter, 132 legacy timestamps, no `generated`/`verified`/`sources`
  fields and 92 broken internal links (89 of which were repaired on 2026-08-04). Four records
  (AD-0003, AD-0009, AD-0014, AD-0040) have been migrated to draft v0.2 frontmatter with
  `unknown/unknown` legacy provenance; `docs/project/taxonomy.md` is itself `status: draft`. By
  design each batch requires explicit owner approval before it is applied, so progress is
  decision-gated, not merely unfinished. One concrete item is now queued for it: the 48 legacy
  `DD-`/`IG-` record files still carry the v0.1 profile (`timestamp:` key, `status: active`)
  while `index.yaml` records 47 of them as `archived` and `IG-020-003` as `superseded`. That
  divergence is documented in `docs/records/README.md` ("The two `status` fields") so audits
  stop re-raising it, but only the migration batch should rewrite those frontmatter blocks —
  the trust-status reset and the lifecycle status collide in one field.

- **Re-typed 2026-09-04 — Type 2 to Type 3 (external).** The per-batch approval gate this entry
  cites as its decision was settled by the 2026-09-03 owner ruling on ticgit `2fe44544`, which
  moved ownership of the whole migration to an external (codex) effort. So there is no decision
  owed here and no work this repository can start: the blocker is ownership sitting outside it.
  What remains in-repo is one line of bookkeeping — the entry is filed under "needs decision" with
  no external-tracking label, which contradicts the ticket comment that says it already carries
  one.

---

##### Windows libarchive discovery (vcpkg) (OI-0065-001)
- **Type:** 2
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0065-001, ticgit:1340e934
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Implement Windows libarchive discovery in `build.rs`, and verify it on a
  Windows host.
- **Background:** libarchive-backed formats (TAR family, ISO) and the ZIP source-read side of
  `commit_changes()` cannot link on Windows: the discovery block is a warning-only no-op there.
  Needs an approach decision — vcpkg-root autodetect (`VCPKG_ROOT`) vs explicit
  `LIBARCHIVE_LIB_DIR` / `_INCLUDE_DIR` env vars vs vendoring. High priority given the
  first-class Windows directive (2026-07-17). The UnRAR half is done (Innovation I4).
- **Restated 2026-09-03 (AD-0070).** This entry used to demand "a Windows CI job" and cite "the
  repository still contains no CI configuration at all" as what kept the issue open. AD-0070
  retires that framing: no hosted CI will ever exist here, so worded that way the item could never
  close. Under AD-0070's four conditions the approach decision is host-independent and the
  `cfg(windows)` arms compile here (owner-invoked only, per the 2026-09-01 hold) — what genuinely
  needs a different machine is libarchive *linking* and the Windows tests *running*. **This is the
  one blocker of the four that is really blocked**, and on a host, not a service. The owner's
  Windows machine is that host; README's "present but not release-verified" wording stays accurate
  until a record under `docs/verification/` says otherwise (AD 0046 amendment, 2026-08-04), and
  OI-0081-005's Windows arm stays unverified for the same reason.


- **RULED 2026-09-05 by the owner — Windows platform support is DEFERRED.** This entry kept a
  Type 2 half on the reasoning that the discovery-mechanism choice (vcpkg autodetect versus
  explicit `LIBARCHIVE_LIB_DIR` versus vendoring) is host-independent and therefore decidable on
  macOS. The owner has deferred the platform, which defers the choice with it: there is nothing to
  decide until Windows is back in scope. Moved to Type 3, blocked on that deferral rather than on
  a missing machine. This does not change the product position recorded in AD-0046 — Windows
  remains a first-class target — only the working priority.

---

##### Readonly RAR members cannot be finalized on Windows (OI-0002-001)
- **Type:** 3
- **Verified:** yes — Review 0002 finding (R0002-0027), gate-accepted, user-routed track
- **Blocked by:** platform. The defect is in `finalize_staged_file`'s `cfg(not(unix))` branch and
  cannot be observed, fixed or tested on the macOS host this was found on. Held under the standing
  instruction to defer non-macOS-dependent work until called for.
- **Sources:** ticgit:dbe6adc0-51c1-4d0f-815d-3aeda9c341de, docs/project/open-issues.md (OI-0002-001), src/ffi/wrapper.rs, reviews/0002.md
- **First seen:** 2026-09-09
- **Last seen:** 2026-09-09
- **Description:** The Unix branch forces `0o600` before reopening the RAR staging file read+write
  and restores the archived mode only when preservation was requested. The non-Unix branch discards
  `preserve_permissions` and opens read+write directly, but UnRAR may already have applied
  `FILE_ATTRIBUTE_READONLY` from the archived attributes — and a readonly file cannot be opened for
  writing on Windows, so the reopen fails after the decompression has already succeeded.
  `preserve_permissions(false)` does not avoid it: the SDK set the attribute before this function
  runs. The Unix counterpart (R0002-0026) was fixed 2026-09-09 in `c304e83`; this is the same
  function and the same cause on the platform that could not be verified.
- **Next step:** clear the readonly attribute before the reopen, restore it only under
  `preserve_permissions`, and decide the ordering against the following `sync_all` (the Unix mode
  is applied to the descriptor; the Windows attribute API is path-based). Required Actions and the
  fixture problem are written out in OI-0002-001.

##### Windows build is broken: `libc::_open_osfhandle` / `libc::_close` do not exist (ticgit `0fa86d`)
- **Type:** 3
- **Verified:** yes — 2026-09-10, against the vendored source of libc 0.2.186, which declares
  `open_osfhandle` and `close` without the leading underscore
- **Sources:** ticgit:0fa86d, src/ffi/libarchive_wrapper/writer.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** The `cfg(windows)` arm of the libarchive writer calls two symbols the `libc`
  crate does not export under those names, so the crate does not compile for
  `x86_64-pc-windows-msvc`. Two `E0425`s.
- **Blocked by:** the standing owner instruction to defer non-macOS-dependent work until called for.
  Filed, not fixed. The fix itself looks like dropping two underscores, but nothing here can build
  or run the result, and OI-0065-001 already records that the Windows libarchive build is deferred.

##### `external-rar`: unbounded child-output capture, and `@` entry args (ticgit `e0c748`)
- **Type:** 3
- **Verified:** yes — 2026-09-10, by reading the code and the vendored SDK, not by running it
- **Sources:** ticgit:e0c748, R0002-0040, R0002-0041, src/external/rar/runner.rs
- **First seen:** 2026-09-10 (registered here)
- **Description:** `SystemRunner` uses `Command::output()` with both pipes piped, so the child's
  complete stdout and stderr are retained until it exits; `OUTPUT_EXCERPT_LIMIT` caps only what is
  displayed afterwards. Separately, an entry name beginning `@` is read by `rar` as a list file.
- **Blocked by:** the same standing instruction — `src/external/rar/` is
  `cfg(all(target_os = "windows", feature = "external-rar-create"))` and compiles on nothing here.

##### `external-rar`: `rar.rs`'s test module has never compiled (ticgit `883f0f`)
- **Type:** 3
- **Verified:** yes — 2026-09-09, by lifting the cfg gate locally and reading the three `E0277`s
- **Sources:** ticgit:883f0f, src/external/rar.rs
- **First seen:** 2026-09-09
- **Description:** `Result::expect_err` requires `T: Debug` and `RarCreator` has none, so three
  tests written to check construction-time refusals have never run anywhere — including on Windows.
- **Blocked by:** the standing instruction, *and* a choice the ticket enumerates as (a)/(b)/(c):
  deriving `Debug` is blocked by the non-`Debug` `CommandRunner` behind a `Box<dyn>`, a manual impl
  must also elide `password: Option<Password>`, and the third option leaves a type that cannot be
  logged. Type 3 rather than Type 2 only because the platform gate comes first.



> **Restored 2026-09-13.** The entries below sat under a `Closed since the previous run` section while their TicGit tickets were still open. They were never discharged; being filed as closed was a mis-filing. Bodies are unchanged.


##### Security & durability boundary refactors (OI-0076-003, items 5/6)
- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/open-issues.md#OI-0076-003, ticgit:3f7dfa37
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-21
- **Description:** Two remaining hardening items: staging unlink→reopen-by-name race
  (R0076-0045); `commit_changes` phase split (R0076-0089).
- **Background:** 4 of 6 landed — ZIP-creation durability and extract-file staging (2026-06-06),
  then items 1 and 2 on 2026-09-03.
- **Items 1 and 2 landed 2026-09-03** (`8517e56`, `8d86fa5`; ticgit `5ebf46`, closed). Item 1's
  recorded blocker had already dissolved, as the 2026-08-21 note below anticipated. Item 2's
  recorded blocker ("needs a Unix `libc` dep") turned out to cover only the *evolution* to a
  native `O_NOFOLLOW`, not the call-site wiring, which needed nothing new — the helper had sat
  in `src/ffi/common.rs` with zero callers and an `#[expect(dead_code)]` since R0070-0021.
  Item 1 narrows the TOCTOU window rather than closing it; closing it needs `openat`-relative
  writes, which is not filed as work because nothing currently asks for it.
- **Blocked by:** item 1 couples to the AD 0066 v0.4 strict-path flag; item 2 needs a Unix
  `libc` dependency; item 5 needs an owned-fd / libarchive-callback design (AD 0009) — and
  Innovation I6 established that `archive_read_open_fd` cannot deliver it, because libarchive's
  read handle is iterator-shaped and shared fd offsets would corrupt concurrent readers;
  item 6 couples to the AD 0053 D2 `ModifyArchive` handle.
- **Blocker dissolved for item 1 (2026-08-21):** its recorded coupling was "the AD 0066 v0.4
  strict-path flag", and that flag shipped — `ExtractionLimits::reject_unsafe_paths` is now enforced
  by `check_entry_paths_safe` in `src/security.rs`, which refuses a hostile archive before a
  destination directory is created or a byte is decoded, with the default `false` returning
  immediately so the lossy-repair baseline pays nothing. The parent-creation race / re-canonicalise
  work (R0076-0005) is therefore no longer waiting on a decision elsewhere; nothing of item 1 itself
  landed. Items 2, 5 and 6 are blocked exactly as before, so the entry stays type 3.

- **Re-typed 2026-09-04 — Type 3 to Type 2.** Items 1 and 2 landed; what is left is item 5's
  staging approach (the unlink-then-reopen-by-name staging in the libarchive reader) and item 6,
  and neither is blocked on anything external. They are waiting on a choice of approach, which is
  a type 2.
- **Re-typed 2026-09-05 — Type 2 to Type 1. The decision was taken: option (c).** The owner ruled
  the staging unlink-then-reopen-by-name race **accepted and documented**, explicitly declining to
  design against this attacker: it can disrupt Unified-Archiver's behaviour but there is no
  economic gain in doing so, and the staging file lives in the caller's own destination directory,
  so the exposure is exactly that directory's — unwinnable by anyone who cannot already create
  names there. What is owed is therefore documentation, not defence, and two specific corrections
  rather than a general note. **(1)** `build_staging_path`'s own comment overstates the defence: it
  says winning the race "requires ... guessing that exact filename", but the placeholder is created
  and *visible* before it is deleted, so an attacker who can write to the directory can also list
  it — the name is observed, not guessed, and the six random characters only defeat pre-planting.
  **(2)** A second window is documented nowhere: after libarchive finishes writing and before the
  rename, an attacker can replace the staging file with their own, and the crate then renames
  attacker content into place. That window is **wider** than the one item 5 names.
  **Item 6 needs no decision and never did** — splitting the commit function into plan / session /
  swap with per-phase tests is ordinary work held behind item 5 for no reason, and should be split
  out as its own entry.




**Refilled 2026-09-02 by one entry moved out of Type 2.** Multi-volume RAR extraction (`3b4d15`)
was filed Type 2 on the belief that a scope question was open — "is multi-volume RAR extraction in
scope at all?" That question is not what is blocking it, and the reason is that the cause is now
pinned to a specific line of vendored C++ rather than to a design choice.
`src/ffi/native/unrar/dll.cpp` collapses continuation headers **only** under `RAR_OM_LIST`; this
crate opens exclusively with `RAR_OM_EXTRACT`, and `RAR_OM_LIST` is declared in `src/ffi/unrar.rs`
and never used — which is exactly the three-entries-sharing-one-path listing shape the ticket
measured. The information needed
to fix it is already present and already unread: `dll.cpp` exports `RHDF_SPLITBEFORE` /
`RHDF_SPLITAFTER` on every header, `src/ffi/unrar.rs` declares both constants, and
`src/ffi/wrapper.rs` consumes only `RHDF_DIRECTORY` and `RHDF_ENCRYPTED`. Reassembly is likewise
already the SDK's job — `MergeArchive` is called from inside `ExtractCurrentFile` — which is *why*
`extract_by_ids(&[0])` reported "archive ended after 1 entries but the validated listing holds 3":
the single extract had already consumed all three volumes. So what is owed is a known filter and a
known sum, not a ruling. It is also priority 2 — the tracker's highest live priority — and, of the
five open tickets at that priority, the only one that is neither in state `blocked` nor discharged
by the 2026-09-02 pass.
One residual scope choice is cheap enough to fold into the implementation rather than be asked for
separately, and is stated in the entry.

A correction that belongs with the entry rather than buried in a cross-reference: `DCR-015`'s
"multi-volume RAR SFX chains now resolve" is about SFX sibling-volume *reach* only and does not bear
on this defect. Nothing in `5a0c035` touches the listing shape.

- **DISCHARGED 2026-09-05 — both halves are now elsewhere, and nothing is left in this entry.**
  Items 1 and 2 were split out on 2026-09-03. Item 5 was ruled option (c) by the owner — accept the
  staging unlink-then-reopen race and document it — and that documentation landed in `74a6714`,
  correcting two things the old comment had wrong: the staging name is **observed, not guessed**
  (the placeholder is visible in the directory before it is deleted, so `tempfile`'s random suffix
  defeats pre-planting a name and not a watcher), and there is a **second, wider window** between
  libarchive closing the staging file and the rename, which nothing had recorded. Item 6 needed no
  decision and never did; it is now its own Type 1 entry rather than inheriting its sibling's
  blocked status.
  **Residuals, both outside this file's reach:** OI-0076-003's status line and Verification boxes in
  `docs/project/open-issues.md` still describe items 5 and 6 as open — `/reopen` treats that file as
  read-only — and ticgit `3f7dfa37`, whose `blocked` state covered items 1/2/5/6, now covers
  nothing; closing or re-scoping it is its filer's call.


##### True bounded-memory streaming for non-libarchive backends (DEF-004)
- **Type:** 3
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** docs/project/stub-manifest.md, ticgit:a4071277
- **First seen:** 2026-08-04
- **Last seen:** 2026-08-17
- **Description:** Give the `zip`, `sevenz` and UnRAR backends real streaming readers instead of
  materialising the entry and wrapping the buffer in a `Cursor`. **Re-scoped 2026-08-12:** the first
  step (deriving the backend materialisation cap from `StreamBound`) has landed; what remains is the
  incremental-reader work itself.
- **Background:** Only libarchive actually streams; the others call `extract_to_memory()` and
  hand back `StreamingExtractor::from_buffer`, so memory is O(entry size), not O(window). The
  caveat is documented in `Limitations.md` §4 and the streaming rustdoc. The piz row of this
  deferral disappeared with DCR-009. **Narrowed 2026-08-12 (R0001-0011):** the first
  step landed — the backend materialisation budget is now derived from `StreamBound`
  (`min(bound, max_file_size, max_total_size)`) and ZIP/7z gained
  `extract_to_stream_with_limit` overrides, so the buffer is bounded by the caller's chosen
  bound and an over-budget entry is refused before materialisation. What remains is genuine
  incremental streaming: bounding the buffer is not the same as not having one. R0001-0011 (2026-08-12) landed the bound-derived budget:
  `extract_to_stream_impl` now passes `min(bound, max_file_size, max_total_size)` to
  `extract_to_stream_with_limit`, and ZIP/7z gained overrides that reject an over-budget declared size
  before buffering (RAR already had one), so `Cap(1024)` on a multi-GiB entry no longer materialises
  the entry — it fails at the call. Carried by DCR-006 Amendment 3. Ticket `a4071277` should be
  re-scoped rather than closed; `6277386e`'s framing is fully absorbed by that amendment.
- **Blocked by:** upstream — `sevenz-rust2` exposes no owned entry-level `Read` (AD 0035,
  re-verified at 0.19.4) — and, for the remaining backends, a `StreamingExtractor`
  handle-lifetime ownership design that lets the reader outlive the call without holding the
  archive handle hostage.
- **Version corrected 2026-09-02 — the conclusion is unaffected.** The line above cites a
  re-verification "at 0.19.4", a version this project does not build against: `Cargo.lock` pins
  `sevenz-rust2` **0.19.3**. Both source trees present on this machine were compared and the
  relevant reader API is identical in each — `BlockDecoder<'a, R: Read + Seek>` and
  `SharedBoundedReader<'a, R>` are lifetime-borrowed in both — so there is still no owned
  entry-level `Read` and the blocker holds at the version actually pinned. Recorded rather than
  quietly fixed because a blocker verified against a version the lockfile does not name is not
  verified, and the next reader would have had to redo the comparison to find that out.

- **Re-typed 2026-09-04 — Type 3 to Type 2.** No external prerequisite is unmet. All three
  backends still materialise before `StreamingExtractor::from_bytes` — ZIP and 7z to a `Vec<u8>`,
  RAR to a staging tempfile — and what is owed first is the scope/design decision about what
  "bounded" means per backend, not a dependency or a host.
- **Re-typed 2026-09-05 — Type 2 to Type 1, and the exit criterion is rewritten.** Both decisions
  this entry was waiting on are made. The scope question ("re-scope to ZIP+RAR, or keep it as an
  all-three item that cannot close") dissolves: it was created by an exit criterion demanding
  *owned entry-level readers* for all three, which 7z's dependency does not offer and may never.
  The owner has since defined this library's streaming narrowly — **deliver an entry's payload
  without writing it to disk, processed in memory, mainly for checksum and integrity** — and
  accepted a **caller-supplied sink** as the API shape. Under that definition nothing is blocked
  upstream: 7z and ZIP already decode incrementally inside `test_integrity`, and RAR's
  `UCM_PROCESSDATA` callback already receives the decoded buffer whose pointer the crate currently
  ignores. AD-0035's amendment retains "disproportionate" as the verdict on the two pull-shaped
  options it priced and withdraws it as the verdict on the gap. What is owed is implementation: a
  push-shaped backend method implemented by all four backends, and the digest/integrity walk moved
  onto it so no backend buffers a whole entry or stages one to disk.

- **DONE 2026-09-05 — implemented, tested and green.** The sink route
  (`stream_payload_to_sink_by_listing_id`) is on all four backends and the content-multiset digest
  walks it, falling back to the buffering route only where a backend has none. Landed in `1f657bc`
  (implementation) and `2a95b6f` (tests).
  The exit criterion this entry inherited from AD-0035 — owned entry-level `Read`ers from every
  backend — was never satisfiable, because `sevenz-rust2` does not offer one. It was replaced
  rather than met: the owner's definition of streaming here is *deliver a payload without writing
  it to disk*, which is a hasher being fed bytes, i.e. a push. AD-0035 had priced two ways to
  manufacture a pull reader from a push source and called both disproportionate; it never
  considered not manufacturing one.
  The RAR half is the substance. `UCM_PROCESSDATA` had been handing the crate the decoded block all
  along and the code used the length and discarded the pointer, which is the whole reason RAR wrote
  entries to a real file before anything could read them. The operation is `RAR_TEST`, not
  `RAR_EXTRACT`, so the decoder runs and the callback fires while nothing is written.
  **Two findings came out of testing it**, both recorded rather than folded in silently: the digest
  is a CRC32 over sorted CRC32 elements (8 hex chars, not a cryptographic hash), and adding
  concurrent RAR tests exposed that `unrar_lock()` is per-call, so concurrent RAR operations can
  read each other's error state — filed as ticgit `b614375`, mitigated in tests by `c26fee5`.


> **Filed 2026-09-13.** The six entries below cover open TicGit tickets that had no backlog entry at all —
> five were only ever discussed inside the retired `Closed since the previous run` section, and
> `ca2ac0` appeared nowhere in this file. `/reopen` Phase 5 requires every open ticket to carry a
> live entry; without these, the next run would have regenerated them from scratch.

##### Windows needs a stronger read-handle identity than length alone (ticgit `101349`)
- **Type:** 3
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:101349cb, OI-0001-002, src/archive.rs, DCR-014
- **First seen:** 2026-09-13 (registered here)
- **Description:** The read-handle identity binding landed for OI-0001-002 is `(dev, ino, len)` on
  Unix and **`len` alone** off Unix. A Windows replacement that changes the archive's length is
  refused; a same-length replacement is not caught at all. Not a regression — it is the same
  degradation the pre-existing open-time guard (`ReadFileIdentity`) already documents, and off Unix
  the RAR backend previously had no check whatsoever, so the binding is a net improvement there.
- **Background:** Windows is a first-class target for this crate, and "first-class" and "identity is
  a byte count" do not sit together. What is owed is either a Windows identity that is actually an
  identity, or a recorded decision that length is as far as this goes, and why.
- **Blocked by:** stable `std` has no inode analogue on Windows — `volume_serial_number()` and
  `file_index()` are exactly NTFS's (volume, file id) pair and are exactly what is wanted, but both
  sit behind the nightly `windows_by_handle` feature and cannot be reached from stable. Also
  deferred by the standing rule that non-macOS-dependent work waits for an owner call.

#### 2026-08-05 intake — triaged 2026-08-06

Twenty-three tickets tagged `finding,manual` were filed by the manual-writing pass on 2026-08-05,
after the scan that produced the classification above. All were triaged against the tree on
2026-08-06; the ten text-only ones were fixed and closed the same day, and three items inside
`aa37c6` landed too (see `docs/log.md`). The thirteen below stayed open at that point, each annotated
on its ticket with what was confirmed, what was refuted, and what it is waiting on. Live list:
`ti list --open` (plain `ti list` truncates to terminal rows — that truncation is why the first
triage pass saw only twenty of the twenty-three).

**Update 2026-08-21 — ten of the thirteen are now closed, so this list is kept as the intake
record rather than as a live queue.** Closed and discharged (each has a bullet under "Closed since
the previous run"): `9bdf2c`, `04ba48`, `627738`, `208978`, `11bf15`, `f5e918`, `0d98ed`, `1dfb92`,
`98abe2`, `44d81e`. **Still open: three** — `d3cfce` (the UnRAR volume-change callback), `9909d4`
(the unreachable-arms cluster, two of its members removed incidentally, the ruling still owed) and
`aa37c6` (repository hygiene, one of its three remaining owner calls discharged). Each of those
three keeps its own entry in the sections above, carrying a dated 2026-08-21 note. The two items
the batch surfaced rather than decided are closed as well: `a095e711` (LICENSE attribution,
resolved by the rights holder naming himself) and `dd119253` (the record-id-to-subject check,
resolved as `tests/record_citations_test.rs`, which is the gate this very pass runs).

**Type 1-shaped but behaviour-changing** (tagged `code-behaviour` — no design choice pending, but
each changes what the code does, so none was in the hygiene batch):

- `9bdf2c` — three API behaviours contradict their documented contract: `extract_file` silently
  drops `options.progress`; the ZIP no-password read path reports a missing password as `Format`
  where UnRAR and 7z report `Password`; and the declared-vs-actual length mismatch is detected on
  every commit route but never as `Corruption`. Each is fix-the-code or fix-the-contract.
- `04ba48` — AE-2 AES ZIP entries list `crc32 = Some(0)`, which collapses content digests. Decide
  together with the AD 0012 `Some(0)`-is-valid seam that AD 0047's amendment names.
- `d3cfce` — the UnRAR volume-change callback answers with a non-abort code, risking an unbounded
  retry while the process-wide lock (AD 0019) is held.
- `627738` — the streaming path never sends the per-entry byte cap to the backend. AD 0050's
  amendment now states the surrounding contract precisely, so the baseline is unambiguous.

**Needs a ruling first** (tagged `needs-decision`):

**Reconciled against `ti show` on 2026-08-21: nine of the eleven ids this block listed are now
closed/resolved.** They are struck below rather than deleted, because this file is what
`ti-pick-next` reads and a bare deletion loses the fact that the question was answered — but do not
re-open them, and do not treat them as available work.

- `9909d4` — six confirmed-unreachable arms and guards. Delete, keep as defensive guards, or make
  them explicit `unreachable!`. **Still open, still needs the ruling.**
- `aa37c6` — repository hygiene, and now down to two owner calls, not three. The `mod.rs`
  convention violation, the two misleading examples, and the unconditional Windows `cargo:warning`
  in `build.rs` are all fixed — the last of those now fires only on builds where the link did not
  succeed. What remains is the tracked `.cargo/config.toml` build target-dir pin (observation only
  by the ticket's own scope) and the tracked `.unified-archive.toml` temp-dir pin
  (test-harness-only, with an env override and a system fallback, pinned to this owner's scratch
  volume). **Still open.**

Ruled and shipped, no longer decisions:

- ~~`208978`~~ modify rewrite drops symlink/hardlink/special entries — ruled **warn**, not refuse
  and not re-emit; `ArchiveWarning::SkippedUnsupportedEntry` carries the path, kind and reason.
- ~~`11bf15`~~ `MAX_COMMENT_SIZE` enforced nothing while `SECURITY.md` claimed it was applied.
- ~~`f5e918`~~ `validate_archive_internal_path` accepted `dir/./file.txt` — ruled **reject in every
  position**; the root cause was `Path::components()` eating interior and trailing `.`, so the
  validator now splits on `/` itself. AD 0044 carries the dated amendment.
- ~~`0d98ed`~~ `reject_unsafe_paths` — ruled **wire it**, to AD 0066's own specification including
  the error it named; `check_entry_paths_safe` is where it binds, and the `false` default keeps the
  lossy baseline bit-for-bit.
- ~~`1dfb92`~~ `max_sfx_payload_size` dead configuration — ruled **wire it additively**;
  `stage_sfx_payload` takes the ceiling and three `*_with_limits` entry points source it from the
  caller, so the limits-free entry points are unchanged.
- ~~`98abe2`~~ `CodecUnavailable` and its install table were never constructed — now raised at the
  write-filter registration site, and the table lookup upper-cases its key so libarchive's
  lower-case filter names reach their real per-platform arm.
- ~~`44d81e`~~ crate-root re-export gaps — `RateLimiter`, `ArchiveWarning`, `ResultWithWarnings` and
  `WritableFormat` are all at the root now.
- ~~`a095e711`~~ LICENSE copyright attribution.
- ~~`dd119253`~~ record-id ↔ subject check.

All nine are described in `CHANGELOG.md`'s `[Unreleased]` section, which is the migration-facing
account of what changed and in which direction.


# Resolved 2026-10-19 — record index summaries

Ticket `a275d846-685b-4923-8752-e97dea4a7fff` resolved in `52e601c`; the entry below is preserved verbatim after its Type 2 to Type 1 reassessment.

## Bring four docs/index.md record summaries up to date where the records' own descriptions lag their amendments

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:a275d846-685b-4923-8752-e97dea4a7fff
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

docs/index.md is the repository-wide documentation index, and each line in it carries a short summary that is supposed to copy the target document's frontmatter 'description:' field. Four of those summaries still describe a decision record as it stood before its own later amendments. AD-0049 is summarised as 'Closed' although the catalogue lists it as active. AD-0053 is summarised as 'Design baseline.' although most of its sub-phases have shipped. AD-0064 is summarised as being implemented in a plan that has been removed from the repository. MADR-0027 is summarised as 'Implemented.' with no mention that its permanent rejection was reversed into a deferred opt-in. For three of the four, the usual fix of copying the record's description does not work, because the description is itself older than the record's latest amendment.

### Background

The finding comes from the 2026-09-14 run of the reconcile-docs command, which compared every docs/index.md summary with its target's frontmatter description and filed thirteen that disagreed. docs/index.md follows OKF (the project's documentation-metadata format), in which an index line's summary normally copies the target's 'description:' field. Records under docs/records/ are content-immutable. They change by appending dated '## Amendment' sections, and docs/records/index.yaml is the catalogue whose 'status:' field gives each decision's lifecycle (active, superseded, archived). On 2026-09-20 commit 06424d3 refreshed eight of the thirteen lines, and the docs/design-notes/index.md sibling now agrees with docs/index.md. A ninth, DCR-009, turned out to be a truncation of the current description rather than stale text. The same commit refused to mirror AD-0049, AD-0053 and AD-0064, and recorded the reason in its message and in a comment on this ticket. Each of those records was amended again after its description was last written, so copying the description would put outdated text into the index. AD-0049's description says to revisit 'when the OI-0065-001 Windows CI job lands', but its 2026-09-03 amendment says that job 'will never land', because architecture decision AD-0070 adopts no hosted CI. AD-0053's description says D2 landed 'additively behind v2-api', but its 2026-09-10 amendment says the reshape itself has landed. AD-0064's description stops before its 2026-09-06 owner ruling on the write side. MADR-0027 was held back that day by a run-level block on anything touching project scope, which docs/log.md later judged over-broad. Its description ('Implemented; amended 2026-07-20 — reversed to deferred opt-in.') still matches the record, whose 2026-09-02 amendment is a pause, not a second reversal. The root cause named in 06424d3 is structural. docs/records/README.md keeps a record's description in step only when a successor record supersedes it, so an amendment inside the record itself creates no sync duty. As a result, the descriptions drift, and so does everything that mirrors them. AD-0053 is over the store's 400-line cap (512 lines, four amendments) and pinned in scripts/doc-hygiene.sh, so it cannot take a further amendment. A precedent exists: the 2026-10-16 record AD-0076 corrected DCR-012 through a new focused record and deliberately left DCR-012's outdated description in place. While these four lines stand, a reader browsing the index sees the wrong lifecycle for four decisions, including one ('Closed') that contradicts the catalogue. Re-evaluated 2026-10-19 as type 1: the selected route maintains explicit index summaries from the governing amendments, with dated markers identifying the deliberate departure from stale frontmatter. Done means each of the four lines states the record's current position, by whichever route was chosen.

### Options

**Selected 2026-10-19:** Option B, with dated amendment markers on all four current summaries and a corrected hand-maintenance description in the citation waiver. This fixes the local drift without changing immutable record bodies or introducing a new supersession schema. The comparison below records the alternatives considered.

Option A — refresh the lagging descriptions, then mirror (proposed by reopen). Rewrite the frontmatter 'description:' of AD-0049 and AD-0064 to summarise their latest amendments, then copy them into docs/index.md, as was done for AD-0064 on 2026-09-03 when an amendment and a description refresh landed together. Effort is small and the change is reversible. The blast radius is the two record files' frontmatter plus the index. No new record is needed if a frontmatter refresh is accepted as outside the content-immutability rule; the README is silent on non-supersession refreshes. AD-0053 is the hard case. It is pinned over the cap, and the AD-0076 precedent left a pinned record's stale description alone and wrote a focused successor record instead. So under this option AD-0053 needs either an explicit decision that a frontmatter refresh is not an amendment, or a new focused record. Option B — hand-write the glosses (source: the 2026-09-08 commit c419c69, which wrote status glosses by hand for DCR-012 to DCR-015 and others). Write each of the three index lines to state the record's latest amendment, and leave the record descriptions untouched. Effort is smallest and no file under docs/records/ is touched. The cost is that index and description then disagree on purpose, and the next mirror pass will flag them again unless the departure is marked. Option C — fix the cause (source: 06424d3's message, 'A structured supersession relation is a design change and belongs in a DCR'). Add a design change record defining how a record's own amendments propagate to its description, or a structured superseded-by field, then mirror. This has the largest effort and blast radius (every record and the reconcile tooling) and needs a new record. It is the only option that stops recurrence. In every option the MADR-0027 line is mirrored directly, because its description is accurate. The DCR-009 truncation needs nothing. The waiver in tests/record_citations_test.rs that calls docs/index.md 'regenerated rather than hand-edited' can be reworded alongside. The selected route does not require changing pinned frontmatter.

### Evidence

- docs/index.md: '* [AD: Reject R0065-0017 — Windows rename locked-file retry test](records/AD-0049-reject-r0065-windows-rename-retry-test.md) - Closed'
- docs/index.md: AD-0053 entry ends '- Design baseline.'; AD-0064 entry ends '- Implementation in deferred-OI-closure plan Phase 1.'; MADR-0027 entry ('AD: This Library Does Not Produce Encrypted Archives') ends '- Implemented.'
- docs/records/AD-0049-reject-r0065-windows-rename-retry-test.md description: 'still active — revisit when the OI-0065-001 Windows CI job lands (amended 2026-08-04, §B)'; its '## Amendment (2026-09-03, AD-0070 — the trigger is a recorded Windows run, not a CI job)' says that trigger 'names something that will never land'
- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md description: 'D2 additively behind v2-api'; '## Amendment (2026-09-10, … D2's reshape landed, and it needed a second half D2 did not name)'; 512 lines, 4 amendments, pinned in scripts/doc-hygiene.sh
- docs/records/AD-0064-r0075-non-utf8-path-policy-option-a.md: description ends at the 2026-09-03 ruling; '## Amendment (2026-09-06, owner ruling — the write side rejects, and the two add paths now agree)'
- docs/records/MADR-0027-reject-encrypted-archive-creation.md description: 'Implemented; amended 2026-07-20 — reversed to deferred opt-in.'; 2026-09-02 amendment: 'This is a pause, not a second reversal.'
- docs/records/index.yaml: AD-0049, AD-0053, AD-0064, MADR-0027 all status: active
- commit 06424d3 (2026-09-20) mirrored 8 of the 13 lines and withheld AD-0049, AD-0053, AD-0064; commit 588d64e (2026-09-13) removed the deferred-OI-closure plan
- commit f36a41b (2026-10-16): AD-0076 corrects DCR-012 by a focused record and leaves DCR-012's description as is
- tests/record_citations_test.rs HISTORICAL_DOCUMENTS waiver for docs/index.md: 'it is regenerated rather than hand-edited'
- ticket a275d846 and its 2026-09-20 comment



# Resolved 2026-10-19 — RAR integrity recovery

Tickets `6830d822-5e56-4bcd-acd8-ae5a78f5790d` and `5c74fd19-6ad7-4e89-8b4c-0014a81be591` resolved in `07e38cf`; the entries below are preserved verbatim.

## RAR integrity check aborts at the first damaged file instead of reporting it and testing the rest

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:6830d822-5e56-4bcd-acd8-ae5a78f5790d
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Archive::validate_integrity, and the RAR backend's test_integrity underneath it, is meant to return a report that names every damaged file and confirms the others. For RAR archives it never does: as soon as one file fails its checksum, the walk tries to step past it, that step fails, and the whole call returns an OperationBlocked error listing only the damaged files found so far. The cause sits in the vendored UnRAR library, which keeps one process-wide error code that only opening an archive resets, so every later call repeats the failure; and the step the crate uses to move on would also skip the file after the damaged one.

### Background

This item came from a source trace of how the crate's RAR wrapper uses the vendored UnRAR 7.13 library, written up on 2026-10-16 as docs/architecture/insight/unrar-file-bridge.md (finding F1) and filed as TicGit ticket 6830d822; TicGit is the repository's local ticket tracker. The first reader worked from source only; a second reader reproduced it on 2026-10-18 with a probe program built against commit 4cadcef and archives made with the RARLAB rar 7.23 command-line tool. UnRAR is RARLAB's C++ decompression library, compiled by this crate from src/ffi/native/unrar/ and called through a foreign function interface (FFI): Rust declarations of UnRAR's C entry points in src/ffi/unrar.rs, wrapped by the UnrarArchive type in src/ffi/wrapper.rs. UnRAR reports failures through one global object, ErrHandler, whose exit code only ever gets worse: ErrorHandler::SetErrorCode raises it and never lowers it, and the only reset a library caller can reach is 'ErrHandler.Clean()' at the start of RAROpenArchiveEx, the open call. RARReadHeaderEx (read the next file header) and RARProcessFile (test, extract or skip the current file) both end with 'return Data->Cmd.DllError!=0 ? Data->Cmd.DllError : RarErrorToDll(ErrHandler.GetErrorCode());', so after one checksum failure they keep returning ERAR_BAD_DATA (code 12), and the per-handle DllError field the failure sets is cleared only by the next RARProcessFile. The crate's test_integrity records a file as damaged when RAR_TEST returns ERAR_BAD_DATA, then calls RARProcessFile with RAR_SKIP to move on (a recovery added for review finding R0075-0060), and returns OperationBlocked if that skip fails (review finding R0080-0020). The probe showed the skip always fails after a checksum failure: on a three-file archive whose second file had one damaged byte, test_integrity and validate_integrity both returned OperationBlocked naming only b.txt, for stored and compressed data alike, while the unrar t command reported one bad file and two good ones. It also showed the skip is mispositioned even when it succeeds: after testing a file UnRAR has already read the next file's header, so RAR_SKIP jumps over that next file; on a healthy archive, testing a.txt and then skipping landed on c.txt. AD-0073, the architecture decision record (ADR) that defines integrity-scan outcomes, says per-file corruption is recorded and the walk continues, so RAR breaks the crate-wide contract; the integrity tests use only healthy RAR fixtures, which is why the suite never noticed. AD-0019, the record behind the process-wide UNRAR_LOCK mutex, describes the global state it protects as 'file-pointer registries and codec scratch buffers' and calls each FFI call 'self-contained'; the vendored tree has no such registry (File::RemoveCreated is declared in file.hpp and defined nowhere), and the sticky error code is exactly the cross-call state that record says does not exist. Two neighbouring tickets share the root cause but not the fix: b614375a covers other threads swapping error codes between the per-call lock acquisitions, and 5c74fd19 covers this same recovery skip double-counting a damaged file that spans volumes; this item reproduces on a single thread, so an operation-wide lock would not change it. It is classed as ready work (type 1) because the done-state is a testable report and a route exists that changes only wrapper.rs; the AD-0019 amendment is an owner's call that does not gate the code. Done looks like a committed damaged-payload fixture on which validate_integrity returns Ok, naming exactly the damaged file and testing every other file once.

### Options

Route A (proposed by reopen): reopen instead of skipping. After RAR_TEST reports damage, record the file, drop the handle, take a new one with fresh_handle (which revalidates the file identity and calls RAROpenArchiveEx, the one call that resets ErrHandler, and starts with DllError at 0), walk it forward by listing position to the file after the damaged one, folding continuation headers the way extract_file_core already does, and resume testing. On a non-solid archive RAR_SKIP only seeks, so the cost is one open and a header walk per damaged file. On a solid archive RAR_SKIP decodes everything before its target, so the cost grows with the number of damaged files, and whether later files in a damaged solid stream can be trusted is open; AD-0073's IntegrityScanAborted error is the existing class for 'the scan cannot trust the rest', and the ticket scopes the fix to non-solid archives. Route B (proposed by reopen): patch the vendored dll.cpp so RARReadHeaderEx and ProcessFile reset ErrHandler, and RARReadHeaderEx resets DllError, before working. That removes the stickiness for every caller, but the misplaced RAR_SKIP still has to go; the vendored tree carries no local code changes today, every UnRAR upgrade would have to re-apply the patch, and the hermetic-build record AD-0039 would have to say the tree is patched. Neither route fixes the cross-thread case, which stays with ticket b614375a. For either, build the fixture first (non-solid RAR5, three or more files, one flipped data byte in file 2, generated with rar as scripts/generate-rar-fixtures.sh does for the other RAR fixtures), add the failing test, then change the walk; RAR tests keep their file_serial(rar) attribute. Separately (source: ticket acceptance criteria), the owner decides whether AD-0019 takes a dated amendment naming the real global state (ErrHandler, the Rijndael and RAR3 decode tables built on first use, and the further process-wide effects that ticket 9b933d97 describes; details are in that ticket) and stating that the lock serialises calls but does not isolate error state; ticket 9b933d97 asks for its decisions to be recorded in the same place, so one amendment could serve both.

### Evidence

- src/ffi/native/unrar/errhnd.cpp ErrorHandler::SetErrorCode: 'case RARX_CRC: if (ExitCode!=RARX_BADPWD) ExitCode=Code;'; ErrorHandler::Throw calls SetErrorCode(Code) before 'throw Code'
- src/ffi/native/unrar/dll.cpp: 'ErrHandler.Clean();' appears only in RAROpenArchiveEx; 'Data->Cmd.DllError=0;' only in RAROpenArchiveEx and ProcessFile
- src/ffi/native/unrar/dll.cpp RARReadHeaderEx and ProcessFile: 'return Data->Cmd.DllError!=0 ? Data->Cmd.DllError : RarErrorToDll(ErrHandler.GetErrorCode());'
- src/ffi/native/unrar/extract.cpp, checksum failure: 'ErrHandler.SetErrorCode(RARX_CRC);' and 'Cmd->DllError=ERAR_BAD_DATA;'
- src/ffi/wrapper.rs UnrarArchive::test_integrity: recovery 'RARProcessFile(fresh.handle, RAR_SKIP, ...)' and the message 'RAR integrity walk could not advance past a damaged entry'
- Second-reader probe 2026-10-18 at commit 4cadcef: damaged three-file RAR5 (stored and compressed) gave OperationBlocked from both test_integrity and validate_integrity, 'damaged files found so far: [b.txt]'
- Second-reader raw FFI probe 2026-10-18: healthy archive, RAR_TEST a.txt then RAR_SKIP, next header c.txt; damaged archive, RAR_TEST b.txt 12, RAR_SKIP 12, next read end of archive; a healthy handle opened earlier returned 12 until another archive was opened
- docs/records/AD-0019-unrar-process-wide-mutex.md: 'process-global mutable state (file-pointer registries and codec scratch buffers)'; 'each FFI call is self-contained'
- src/ffi/native/unrar/file.hpp: 'static bool RemoveCreated();' declared and defined nowhere
- docs/records/AD-0073-integrity-scan-aborted-is-a-third-class.md: 'Per-entry corruption is recorded, and the walk continues.'
- docs/architecture/insight/unrar-file-bridge.md, finding F1 (commit e63a0f8, 2026-10-16)
- ticket b614375a (cross-thread error-code swapping), ticket 5c74fd19 (double count of a damaged split entry), ticket 9b933d97 (other process-wide UnRAR effects; details in that ticket)


## Make the RAR integrity walk skip split-file continuation headers, so a damaged file spanning volumes is reported once

- **Type:** 1
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:5c74fd19-6ad7-4e89-8b4c-0014a81be591
- **First seen:** 2026-09-13
- **Last seen:** 2026-10-19

### Description

`UnrarArchive::test_integrity` in `src/ffi/wrapper.rs` is the walk behind `validate_integrity()` for RAR. Unlike `walk_entries`, `extract_all_with_options`, `extract_file_core` and `stream_payload_to_sink_by_listing_id` in the same file, it does not skip continuation headers (`RHDF_SPLITBEFORE`, the flag on the part of a split file that begins in a later volume). On a healthy archive this does no harm. The UnRAR source suggests that after a damaged split file, the walk's recovery skip can stop on the next volume's continuation header. The walk would then test that header as if it were a new file and could report the same path again. No fixture exists that can show the behaviour, and landing the three-line fix needs one.

### Background

In a RAR (Roshal archive) multi-volume set a file can span volumes, and every later part starts with a header flagged `RHDF_SPLITBEFORE`. Ticket 3b4d1574 (resolved) fixed multi-volume extraction by folding those headers into their predecessor, first in `walk_entries` (the listing) and then in the extraction walks, so positional indexes match the coalesced listing. Each of those walks reads headers with `read_header_with_flags()` and acts on `flags & RHDF_SPLITBEFORE != 0`: the listing folds the header into the entry it collected last (`let Some(prev) = entries.last_mut()`), and the three extraction and streaming walks skip it when `entry_idx > 0`. `test_integrity` reads headers with `read_header()`, which discards the flags, and has no such guard. That ticket never named it, because on the happy path `RARProcessFile(RAR_TEST)` goes through UnRAR's `ExtractCurrentFile`, which merges the volumes itself, so no continuation header is ever seen. The damaged path differs. On `ERAR_BAD_DATA` or `ERAR_BAD_ARCHIVE` the walk records the file and issues an explicit `RAR_SKIP` (the recovery skip added for review finding R0075-0060). In the vendored `src/ffi/native/unrar/dll.cpp`, `ProcessFile`'s skip branch for a non-solid archive calls `MergeArchive(Data->Arc,NULL,false,'L')` and can return positioned on the next volume's header. `validate_integrity` in `src/inspection.rs` sets `validated` to the regular-file count minus `failed.len()`, and returns a `Corruption` error when `failed.len()` exceeds the file count (the over-saturation guard from review finding R0070-0063). So a duplicate would show up either as a repeated path with too few files counted as validated, or as that error in place of a report. The ticket deliberately left the walk alone, because the project has refused fixes with no test behind them before. `tests/fixtures` holds only valid multi-volume sets (`test_multivol.part1.rar` to `part3`, `test_multivol_tail.*`, and the `test_multivol_boundary` pair added on 2026-10-18) and no damaged RAR. `scripts/generate-rar-fixtures.sh` builds valid archives with the RARLAB `rar` tool, so a damaged fixture means hand-editing bytes in a committed binary and pinning how the library classifies the result. A later source trace, section F1 of `docs/architecture/insight/unrar-file-bridge.md`, and ticket 6830d822 predict something else. They say UnRAR's process-global error code stays set after a CRC (cyclic redundancy check) failure, so the next header read on any handle reports failure too, and the walk would more likely end in an error before anything could be counted twice. Both predictions come from reading source, not from running code. The same damaged fixture serves both tickets, and its first run will show which behaviour is real. It is Type 1 because the fix copies a guard the other walks already carry and nothing external blocks it. Done means a committed damaged multi-volume fixture, a regression test that shows the damaged file listed once with `validated + failed.len()` equal to the regular-file count, and the fold in `test_integrity`.

### Options

Method, in order (source: ticket 5c74fd19's acceptance criteria; step 2 proposed by reopen):
1. Build the fixture: a non-solid multi-volume RAR whose split file has a corrupted payload byte, so `RAR_TEST` returns `ERAR_BAD_DATA` while the headers still parse. Commit it next to the existing `test_multivol*` sets, and record how it was made, because the generator script only makes valid archives.
2. Run `validate_integrity()` on it before any code change and record what happens: a double count (this ticket's model) or an error caused by the sticky error code (ticket 6830d822's model).
3. Switch `test_integrity` to `read_header_with_flags()` and add the same `flags & RHDF_SPLITBEFORE != 0 && entry_idx > 0` skip the extraction and streaming walks use.
4. Pin the result: the damaged file appears once in `failed`, and `validated + failed.len()` equals the regular-file count.

There are two genuine routes. One lands this ticket alone (source: ticket 5c74fd19). The other (proposed by reopen) does it together with ticket 6830d822 against the same fixture; if step 2 shows the sticky-code abort, the double count cannot be observed until 6830d822's behaviour is handled. Landing the fold without the fixture is ruled out by the ticket's own acceptance criteria.

### Evidence

- src/ffi/wrapper.rs `test_integrity`: `while let Some(entry) = fresh.read_header()? {` with no `RHDF_SPLITBEFORE` check
- src/ffi/wrapper.rs `test_integrity`: `ERAR_BAD_DATA | ERAR_BAD_ARCHIVE => { failed_files.push(entry.path.clone()); }` followed by `RARProcessFile(fresh.handle, RAR_SKIP, ...)`
- src/ffi/wrapper.rs `extract_all_with_options`, `extract_file_core`, `stream_payload_to_sink_by_listing_id`: `if flags & RHDF_SPLITBEFORE != 0 && entry_idx > 0 {`
- src/ffi/wrapper.rs `walk_entries`: `if flags & RHDF_SPLITBEFORE != 0 && let Some(prev) = entries.last_mut()`
- src/ffi/native/unrar/dll.cpp `ProcessFile`: `Operation==RAR_SKIP && !Data->Arc.Solid)` ... `if (MergeArchive(Data->Arc,NULL,false,'L'))`
- src/inspection.rs `validate_integrity`: `let validated = file_count - failed.len();` and the over-saturation `Corruption` guard
- tests/fixtures: test_multivol.part1.rar..part3.rar, test_multivol_tail.part1.rar..part3.rar, test_multivol_boundary.part1.rar..part2.rar (added 2026-10-18); all valid, no damaged RAR fixture
- docs/architecture/insight/unrar-file-bridge.md section F1 (advisory, not executed)
- ticket 6830d822 (sticky UnRAR error code in test_integrity, state new)
- ticket 3b4d1574 (multi-volume fold, state resolved)


# Resolved 2026-10-19 — already satisfied documentation findings

Tickets `d8262f20-17ae-406c-aa78-4ce5c0567b2b` and `0477055a-3d4f-4d48-82a7-c9db515c8ba7` were rechecked and closed as already satisfied; no source change was needed. Their prior entries are preserved below.

## Close the refuted finding that docs/API_REFERENCE.md cites the retired record id "AD 0027"

- **Type:** 1
- **Verified:** no — refuted by reopen 2026-08-16: `docs/API_REFERENCE.md` contains no `AD 0027` citation, and `git log -S'AD 0027' -- docs/API_REFERENCE.md` returns no commit, so it never did; its only `0027` reference is the frontmatter tag `ADR-0027`, which resolves — `MADR-0027` tags itself the same way, and `ADR-NNNN` is the bundle-wide tag namespace (120 documents, 67 uses in `index.yaml`). The 2026-08-12 verification above was wrong. Kept per the outside-scan-set rule until `write-diataxis-manual` closes ticgit:d8262f20 itself
- **Sources:** ticgit:d8262f20-17ae-406c-aa78-4ce5c0567b2b
- **First seen:** 2026-08-07
- **Last seen:** 2026-10-19

### Description

Ticket d8262f20 says `docs/API_REFERENCE.md` still sends readers to "AD 0027", a record id that no longer exists. At HEAD that is not true. The file contains neither "AD 0027" nor "AD-0027", its one reference to the encrypted-creation ruling reads "MADR-0027, amended 2026-07-20", and `git log -S'AD 0027' -- docs/API_REFERENCE.md` finds no commit. Apart from that current id and the unrelated finding id R0081-0027, the only other "0027" in the file is the frontmatter tag `ADR-0027`, which is the record's own tag. The document needs no change. The ticket is still open, and closing it is the filer's call; the claim is refuted.

### Background

The ticket was filed on 2026-08-06 by a `write-diataxis-manual` run (the skill that keeps `manual/` in step with the code and files what it finds as tickets tagged `finding` and `manual`). Its premise: the ruling that encrypted-archive creation is refused lives at `docs/records/MADR-0027-reject-encrypted-archive-creation.md` (MADR = Markdown architecture decision record). That id replaced "AD 0027" (AD = architecture decision record) in the 2026-07-23 record-store consolidation, and the ticket held that `docs/API_REFERENCE.md` was the last hand-maintained document citing the old id. A reopen verdict of 2026-08-10 confirmed the claim and widened its scope, and a follow-up of 2026-08-12 reported 21 citations retargeted across ten documents. Three later reopen verdicts (2026-08-16, 2026-08-17 and 2026-09-03) refuted it against the file itself: it has no prose citation, and the ten "documents" carried the frontmatter tag `ADR-0027`, not a citation. `ADR-NNNN` is the docs bundle's tag namespace, and MADR-0027 tags itself `ADR-0027`, so renaming that tag elsewhere would break the link to the record. At HEAD the old prose id survives only where it belongs: in the content-immutable record bodies `MADR-0012` and `MADR-0027`, the dated `docs/architecture/decision-review-2026-07-19.md`, the backlog and its archive, `manual/log.md`, `manual/explanation/user/en/one-api-many-backends.md`, which names the old number on purpose to explain the renumbering, and two test files, `tests/record_citations_test.rs` and `tests/manual_conformance.rs`, which use the string as a fixture for the citation gate and the manual-conformance check. The general problem, a renumbered id that resolves to the wrong record, was owned by ticket dd119253, which is closed. Its citation gate, `tests/record_citations_test.rs`, treats `ADR-NNNN` as a tag and would fail on a real prose citation. Nothing in the tree depends on this item, and nothing is wrong while it stays open. It is Type 1 because no decision is owed; it is kept only because its ticket is open and this command does not close another skill's findings. Done means ticket d8262f20 is closed by its filer, after which this entry is discharged.

### Options

Method, in order (source: the reopen verdicts on ticket d8262f20, "Left open for write-diataxis-manual to re-check and close"):
1. The filer (`write-diataxis-manual`) runs `grep -nE '\bAD[ -]0027\b' docs/API_REFERENCE.md` and expects no hits, then runs `tests/record_citations_test.rs`.
2. The filer closes ticket d8262f20 as already satisfied.
3. This entry is discharged.

The evidence rules out the alternatives. There is nothing in `docs/API_REFERENCE.md` to edit. Renaming the `ADR-0027` frontmatter tags would break their link to the record's own tag. The prose mentions in `decision-review-2026-07-19.md` sit in a dated historical document, which is an owner call outside this ticket.

### Evidence

- `grep -nE 'AD[ -]0027' docs/API_REFERENCE.md` returns nothing
- docs/API_REFERENCE.md: "encryption is deferred behind an opt-in that has not shipped (MADR-0027, amended 2026-07-20)"
- docs/API_REFERENCE.md frontmatter: `tags: [reference, ADR-0001, ..., ADR-0027, ...]`
- `git log -S'AD 0027' -- docs/API_REFERENCE.md` returns no commit
- docs/records/MADR-0027-reject-encrypted-archive-creation.md exists; no docs/records/AD-0027-* file
- tests/record_citations_test.rs (citation gate from ticket dd119253, closed)
- ticket d8262f20: refuted by reopen verdicts dated 2026-08-16, 2026-08-17 and 2026-09-03


## Close the refuted finding that module-map.md lists the crate-private `signatures` module as an SFX re-export

- **Type:** 1
- **Verified:** no — refuted by reopen 2026-08-16: the document now says what the claim says it fails to say. `docs/implementation/module-map.md` names `limits` and `signatures` as `pub(crate)` and lists the four re-exported items (`detect_sfx`, `SfxConfidence`, `SfxDetectionResult`, `StubType`), and its `src/sfx/signatures.rs` row adds "none reachable from outside the crate"; `src/sfx.rs` reads `pub(crate) mod signatures;`. Document and code agree. Kept per the outside-scan-set rule until `write-diataxis-manual` closes ticgit:0477055a itself
- **Sources:** ticgit:0477055a-3d4f-4d48-82a7-c9db515c8ba7
- **First seen:** 2026-08-07
- **Last seen:** 2026-10-19

### Description

Ticket 0477055a says the `src/sfx.rs` row of `docs/implementation/module-map.md` lists `signatures`, a `pub(crate)` module, as a re-export, and calls the re-exports "submodules". At HEAD the row says the opposite: "Public submodules `detection`, `result`, `stub_types`; `limits` and `signatures` are `pub(crate)`. Re-exports four items, not submodules: `detect_sfx`, `SfxConfidence`, `SfxDetectionResult`, `StubType`". That matches `src/sfx.rs` exactly. Nothing needs fixing: the claim is refuted. The ticket is still open, and closing it is the filer's call.

### Background

The ticket was filed on 2026-08-06 by a `write-diataxis-manual` run (the skill that keeps `manual/` in step with the code and files findings as tickets tagged `finding` and `manual`). `docs/implementation/module-map.md` is the table a reader uses to tell which modules are public surface, and `manual/reference/user/en/public-api-surface.md` gives the public split for users. SFX means self-extracting archive, and `src/sfx.rs` is the root of the detection code for such files. When filed, the row described `signatures` as re-exported, which disagreed with the code and with the manual. A reopen verdict of 2026-08-10 confirmed that, and the row was rewritten on 2026-08-12. The rewrite also gave `src/sfx/limits.rs` a row and marked `src/sfx/signatures.rs` as `pub(crate)` with "none reachable from outside the crate". Verdicts of 2026-08-16, 2026-08-17 and 2026-09-03 then found the document and the code in agreement and refuted the ticket. At HEAD `src/sfx.rs` declares `pub mod detection; pub(crate) mod limits; pub mod result; pub(crate) mod signatures; pub mod stub_types;` and re-exports `detect_sfx`, `SfxConfidence`, `SfxDetectionResult` and `StubType`, which is exactly what the row says. No code change was ever warranted, because `pub(crate)` is the correct visibility for `signatures`. It is Type 1 because no decision is owed; it is kept only because its ticket is open and this command does not close another skill's findings. Done means ticket 0477055a is closed by its filer, after which this entry is discharged.

### Options

Method, in order (source: the reopen verdicts on ticket 0477055a, "Left open for write-diataxis-manual to re-check and close"):
1. The filer (`write-diataxis-manual`) compares the `src/sfx.rs`, `src/sfx/signatures.rs` and `src/sfx/limits.rs` rows of `docs/implementation/module-map.md` against the `mod` and `pub use` lines of `src/sfx.rs`.
2. The filer closes ticket 0477055a as already satisfied.
3. This entry is discharged.

The evidence rules out the alternatives. The row is already correct, and changing `signatures` to `pub` would widen the public API for no caller. The other "Re-exports submodules" rows in the same table were never audited, but that is a separate question that no ticket raises.

### Evidence

- docs/implementation/module-map.md, `src/sfx.rs` row: "Public submodules `detection`, `result`, `stub_types`; `limits` and `signatures` are `pub(crate)`. Re-exports four items, not submodules: `detect_sfx`, `SfxConfidence`, `SfxDetectionResult`, `StubType`"
- docs/implementation/module-map.md, `src/sfx/signatures.rs` row: "none reachable from outside the crate"
- src/sfx.rs: `pub(crate) mod signatures;` and `pub use detection::detect_sfx; pub use result::{SfxConfidence, SfxDetectionResult}; pub use stub_types::StubType;`
- ticket 0477055a: refuted by reopen verdicts dated 2026-08-16, 2026-08-17 and 2026-09-03


# Resolved 2026-10-19 — unreachable-branch review

Ticket `9909d449-46bb-45a6-bf84-590e8c38e5b8` resolved in `ea26f7d`: original Ruling 10 outcomes rechecked and the AD-0071 CRC follow-up documented in the same ticket. Prior entry preserved below.

## Decide whether the unreachable-branch review is finished with Ruling 10, and where the further never-firing check named in AD-0071's amendment gets decided

- **Type:** 1
- **Verified:** yes — gated manual-review finding, triaged 2026-08-06
- **Sources:** ticgit:9909d449-46bb-45a6-bf84-590e8c38e5b8
- **First seen:** 2026-08-05
- **Last seen:** 2026-10-19

### Description

In August 2026 a manual-writing pass found six places where a match arm, a guard or a documented error could not be reached from any public call, so the documentation described behaviour no caller could see. The owner ruled on each site separately on 2026-09-03: two branches were deleted, two kept with a written reason, and two documented. Every outcome is now in the tree, together with the matching manual and record corrections, but the ticket is still open with its 'needs decision' label. What remains is deciding whether it is finished or should also take in one more never-firing check that a later record pointed out.

### Background

Ticket 9909d449 was filed by the `write-diataxis-manual` bootstrap run on 2026-08-05 and triaged on 2026-08-06, when all six unreachability claims were confirmed and the question was put to the owner: delete each dead branch, keep it as a defensive guard, or turn it into an explicit `unreachable!()`. The reason this needed a ruling rather than a sweep is that, in code wrapping C libraries, deleting a defensive branch and deleting a genuine invariant look the same from outside, and `unreachable!()` turns a typed error into a panic. Ruling 10, recorded in commit 62129b9 on 2026-09-03, decided each site. Deleted: the `Rar | Rar5` arm in `Archive::modify` (`src/modification.rs`), which the shared capability gate already refuses, and the `Lzma` arm in `promote_to_compound_tar` (`src/format.rs`), since format detection never returns LZMA. Kept with a written reason: the 50 MiB stub-size check in `Archive::extract_stub` (`src/archive.rs`) and its constant `MAX_STUB_SIZE` in `src/sfx/limits.rs`, whose rustdoc now says it is redundant only because of a property of another function and must not be deleted while that holds; and the ZIP arms in the libarchive writer (`src/ffi/libarchive_wrapper/writer.rs`), which turned out to be reachable through the public `ffi` module and carry a comment saying so. Documented: the `ArchiveError::Cancelled` rustdoc in `src/error.rs`, where the triage had been inverted because `"extract_file"` is in fact emitted from the facade's own progress samples, and `ArchiveError::NotImplemented`, now described as an internal signal produced by three `ReadBackend` trait defaults and always caught before it reaches a caller. AD-0013 (the architecture decision record on plumbing compression levels to backends) gained the dated amendment the ticket asked for about its libarchive-ZIP bullet. The user manual was brought in line too: `manual/how-to/user/en/report-progress-and-cancel.md` now says `extract_file` reports `"extract_file"`, and on 2026-10-14 the format-support matrix page dropped its LZMA promotion row (commit 7bb0c67). No scanned register lists the item. Separately, AD-0071's 2026-09-05 amendment names one more check of the same kind, in the ZIP modify path's listing cross-check, and asks that it be fixed or documented as unreachable; it was never one of this ticket's six sites and no ticket tracks it. The item was type 2 because the per-site ruling was owed; done means ticket 9909d449 closed, and that extra check either folded in or given its own ticket.

### Options

- **Close the ticket on Ruling 10** (proposed by reopen). All six sites carry their ruled outcome, AD-0013 has its amendment and the manual pages are corrected. Effort: one ticket closure citing commit 62129b9. No record needed. The check AD-0071 names stays untracked unless filed separately.
- **Close it and file the AD-0071 check as its own ticket** (proposed by reopen). Same closure, plus a new ticket for the modify-path cross-check, to be decided per site the way Ruling 10 decided the others (fix it, keep it documented as unreachable, or delete it). One extra ticket; keeps this ticket's scope as filed.
- **Fold the AD-0071 check into this ticket before closing** (proposed by reopen). Treat it as a seventh site under the same ruling question; the owner rules on it and the code or its doc comment changes accordingly, then the ticket closes. Small code or comment change in `src/modification.rs`; widens a ticket whose six sites are otherwise finished.

Open question for the owner: is the ticket finished with Ruling 10, and where does the further check named in AD-0071's amendment get decided?

### Evidence

- commit 62129b9 (2026-09-03): "RULING 10 ... decided per site, not swept. Two deleted, two kept, two documented."
- src/modification.rs: "The `Rar | Rar5` arm that used to sit here returning \"RAR archives are read-only\" was unreachable dispatch"
- src/format.rs `promote_to_compound_tar`: arms for Gzip, Bzip2, Xz, Zst and Lz4 only, then `_ => detected` (no Lzma arm)
- src/sfx/limits.rs `MAX_STUB_SIZE`: "**Reviewed and deliberately retained** (ti-9909d449, 2026-09-03)."
- src/ffi/libarchive_wrapper/writer.rs: "**Deliberately not the ZIP writer** (AD-0013 amendment 2026-09-03, ti-9909d449)." before `crate::ArchiveFormat::Zip => archive_write_set_format_zip(archive)`
- src/error.rs `Cancelled` rustdoc: "`\"extract_file\"` — the single-entry disk path."; `NotImplemented` rustdoc: "**An internal signalling variant — no public call path returns it** (verified 2026-09-03, ti-9909d449; producer list re-checked 2026-10-14)."
- docs/records/AD-0013-plumb-compression-levels-to-backends.md: "## Amendment (2026-09-03, ti-9909d449 — the \"Libarchive ZIP\" bullet documents a path nobody takes)"
- manual/how-to/user/en/report-progress-and-cancel.md: "`extract_file` is the exception and reports `\"extract_file\"`"
- ticket 9909d449 comment 2026-10-14: "the manual half of the promote_to_compound_tar Lzma item is done in 7bb0c67"
- docs/records/AD-0071-libarchive-owns-zip-modification.md, 2026-09-05 amendment: "the dead CRC arm in `cross_check_source_listing` should be either fixed or documented as unreachable."

---

# Resolved 2026-10-19 — current API and architecture documentation

Nine Type 1 corrections resolved in `c284ad2`; verified against current source, document hygiene, table shape, and commit format/lint gates. Entry bodies below are preserved verbatim.

## Align the status page's allowed-parallel-slices line with the machine-readable phase state

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:9d21b5e1-f321-4ff1-a724-e585515c6ab9
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Two project-tracking files disagree about which implementation slices may run in parallel. The machine-readable phase-state file records an empty list, while the human-readable status page says "all (implementation done)". Today this changes nothing, because no design change is open and nothing is blocked, but the two files should say the same thing before the next design change makes the field matter.

### Background

The repository follows the design-first-architecture workflow, which keeps a machine-readable project state in docs/project/phase-state.yaml and a human-readable mirror of it in docs/project/status.md. A "slice" in that workflow is a unit of implementation work, usually named by a scenario identifier, and a design change record (DCR), the workflow's record of a material change to the approved design, can block slices or release them to continue in parallel while the change is worked. The workflow's own rules say the implementation.allowed_parallel_slices key holds the slices a DCR names, copied in by that record's author, and that implementation may continue on a slice during an open change only if the DCR, phase-state and the implementation impact report all list it. phase-state.yaml records allowed_parallel_slices as an empty list, next to an empty open_change_records list and an empty blocked_slices list. status.md's Implementation Track section says "Allowed parallel slices: all (implementation done)", and the body of DCR-001 (the 2026-04-13 in-flight gap remediation record) says "Allowed parallel slices: All." With no open change record and no blocked slice there is nothing for the list to release, so the empty list and "all" describe the same effective state, and nothing is blocked by the mismatch. It will matter the moment a future change record blocks a slice: a reader would then see "no slice cleared" in one file and "every slice cleared" in the other. A first reader running the reconcile-docs command filed this as TicGit ticket 9d21b5e1 on 2026-09-14 (TicGit is the repository's local ticket tracker), explicitly as bookkeeping rather than a blocker. Commit af4caf0 (2026-10-09) reconciled three other status.md mirrors with phase-state, calling phase-state.yaml the source of truth and status.md the lagging mirror, but did not touch this line, and the second-reader check on 2026-10-18 found it unchanged. DCR-001's body is a record under docs/records/, whose bodies are content-immutable, so it is history and not a correction target. This is type 1 because the authority is settled by the workflow's definition of the key and by the af4caf0 precedent, and the fix is one line in status.md. Done means status.md and phase-state.yaml say the same thing about allowed parallel slices.

### Options

Edit status.md in place with the dated correction convention used for its sibling lines: replace "all (implementation done)" with a statement that no slices are listed because no change record is open and nothing is blocked, pointing at phase-state.yaml. No change to phase-state.yaml or DCR-001. (proposed by reopen, following commit af4caf0)
Give phase-state.yaml a value meaning "all" instead. Differs in touching the machine-readable file and in needing a sentinel value the workflow's schema does not define (the key holds a list of slice identifiers copied from a change record), so the design track would also have to define that sentinel. (source: ticket 9d21b5e1)
The ticket leaves to the owner whether the edit carries its own change record or rides the next design-track update; af4caf0 made the equivalent status.md corrections without one, so either vehicle ends in the same file edit. (source: ticket 9d21b5e1)

### Evidence

- docs/project/phase-state.yaml: 'allowed_parallel_slices: []', 'blocked_slices: []', 'open_change_records: []'
- docs/project/status.md, Implementation Track: 'Allowed parallel slices: all (implementation done)'
- docs/records/DCR-001-in-flight-gap-remediation.md: 'Allowed parallel slices: All.'
- design-first-architecture skill, references/phase-state-writes.md: allowed_parallel_slices is written by 'whichever track authored the DCR that names them, copied from its Impacted slices section'
- design-first-architecture skill, references/change-control-and-resync.md: 'Implementation may continue on unaffected slices only if all of the following are true' - the DCR lists them, phase-state.yaml records them under implementation.allowed_parallel_slices, and the implementation impact report explains why they are safe
- commit af4caf0 (2026-10-09): 'reconcile the three project-state mirrors with phase-state'
- ticket 9d21b5e1


## Correct the project intake's description of the split-archive size option

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:dae55e78-926c-4d26-a980-85a6451d4470
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The project intake document lists split-archive creation as an explicit non-goal and says the option that would control it, the split_size field of CompressionOptions, "exists but is unused". That no longer matches the code or the other design documents. The library refuses any non-empty split_size through a validation guard, and since the September 2026 field demotion a caller outside the crate cannot set the value at all, because the field is crate-private and has no setter. The intake line needs restating so it says what is true today.

### Background

docs/project/intake.md is the retroactive Minimum Viable Product (MVP) intake record for the unified-archive crate; its frontmatter marks it status active, and it is one of the project-control documents the design-first-architecture workflow keeps current. Its "Explicit Non-Goals" list carries the line "Split archive creation (`split_size` field exists but is unused — IG-005-08)". IG-005-08 is a legacy review disposition (an "ignore" record from Review 0005, dated 2025-01-07, now catalogued as archived in docs/records/index.yaml) that recorded "CompressionOptions.split_size is defined but ignored by archive creation", which was true in January 2025 and has not been true for a long time. The crate later added a guard: CompressionOptions::validate_for_format in src/options.rs returns an ArchiveError::OperationBlocked error ("split_size is not supported by any backend yet (DEF-002); leave it None") whenever split_size holds a value, and both Archive::create in src/creation.rs and the modify commit path in src/modification.rs call it. DEF-002 is the row in docs/project/stub-manifest.md (the register of deferred, not-yet-functional features) that tracks split-archive creation as deferred. Three architecture documents, docs/architecture/mvp-scope.md, docs/architecture/rough-schema.md and docs/architecture/config-surface.md, say the field is "rejected, not ignored", in bold, precisely against the "unused" reading: rough-schema's wording is at least as old as the 2026-08-20 repository reconstruction (ticket 9713ff01's closing comment dates it to 2026-08-09), and mvp-scope and config-surface gained theirs in commit 5b42c55 on 2026-09-03; the intake never received that correction. A first reader running the reconcile-docs command filed this as TicGit ticket dae55e78 on 2026-09-14 (TicGit is the repository's local, git-backed ticket tracker), and a comment on it notes the same stale premise had already been adjudicated once under ticket 9713ff01. The second-reader check on 2026-10-18 found the intake line unchanged, and the guard and its unit test, split_size_is_rejected_for_every_writable_format, still in place and passing. It also found something the ticket did not account for: commit db66e9f (2026-09-10) demoted every CompressionOptions field to pub(crate) on a #[non_exhaustive] struct, split_size has only a read accessor, no setter exists, and every public constructor sets it to None, so no caller outside the crate can set it and the rejection is unreachable from the public interface. Copying the "rejected, not ignored" phrase into the intake would therefore swap one caller-misleading description for another; the accurate statement is that the field is reserved, crate-private and always empty for callers, with an internal guard under DEF-002 that refuses a non-empty value. While this stays open, a reader of the intake sees the option described as a harmless inert knob, citing an archived record, in disagreement with three sibling documents. This is type 1: the code decides the facts, the intake is edited in place, and the repository already made exactly this kind of edit to three other intake non-goals in commit 32c59a8 (2026-10-09) without a design change record. Done means the intake line states the current behaviour, cites DEF-002, and no longer says "unused".

### Options

- Edit the non-goal line in place using the repository's dated correction convention (strike the old parenthetical, add a dated note): state that split_size is a reserved, crate-private CompressionOptions field with no setter (field demotion, commit db66e9f), that callers therefore cannot request split creation, and that an internal guard refuses any non-empty value with OperationBlocked (DEF-002). Keep IG-005-08 only as history. This follows commit 32c59a8, which narrowed three intake non-goals the same way without a design change record. (proposed by reopen)
- Route the same one-line change through a design change record (DCR) registered in docs/records/index.yaml, adopting the "rejected, not ignored" phrasing. Differs from the first in carrying a record and in its wording: the phrase it adopts describes behaviour a caller can no longer trigger, so it would need the same caller-visibility qualification to be accurate. (source: ticket dae55e78)
- Treat the intake as right and make the field inert again by deleting the guard and its unit test. The evidence rules this out as the fix: it contradicts DEF-002's recorded design, the bold wording in three architecture documents, and the deliberate demotion in db66e9f. (source: ticket dae55e78)

### Evidence

- docs/project/intake.md, Explicit Non-Goals: 'Split archive creation (`split_size` field exists but is unused — IG-005-08)'
- docs/architecture/mvp-scope.md, Out-of-Scope table: '`split_size` exists but is **rejected, not ignored** — `Some(_)` returns `OperationBlocked` for every format (DEF-002)'
- docs/architecture/rough-schema.md: 'DEFERRED (DEF-002): rejected with `OperationBlocked` for every format, not silently ignored'
- docs/architecture/config-surface.md: '`split_size` exists but is **rejected**, not ignored'
- commit 5b42c55 (2026-09-03): the 'not ignored' wording arrives in mvp-scope.md and config-surface.md; rough-schema.md's wording is already present at the 2026-08-20 reconstruction (2c7f349)
- src/options.rs, CompressionOptions::validate_for_format: 'split_size is not supported by any backend yet (DEF-002); leave it None'
- src/options.rs: 'pub(crate) split_size: Option<u64>' with rustdoc 'No setter replaces it'; public accessor 'pub fn split_size(&self) -> Option<u64>'
- src/creation.rs and src/modification.rs call validate_for_format before writing
- cargo test --lib split_size: options::tests::split_size_is_rejected_for_every_writable_format passed (2026-10-18)
- commit db66e9f (2026-09-10): demote the eight encapsulated structs' fields
- commit 32c59a8 (2026-10-09): in-place narrowing of three intake non-goals, no change record
- docs/records/IG-005-08-split-size-unused.md (archived legacy disposition, 2025-01-07)
- ticket dae55e78; ticket 9713ff01 (closed 2026-08-21)


## Correct the UnRAR staging-directory naming row in the persistence-and-files temporary-file table

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:49f9aa8f-a559-4f66-81b0-4a091f0b6077
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The architecture document on file handling says the temporary directory used when a RAR entry is extracted into memory is named from the process id and a timestamp, with a low but real chance of two calls colliding. The code instead asks the tempfile crate for a directory with a fixed prefix and a random suffix, created exclusively, so there is no collision window. The architecture overview and two other sections of the same document already describe the tempfile form; only this naming row is stale.

### Background

docs/architecture/persistence-and-files.md is the live architecture document for the crate's file lifecycle, and its Temporary File Naming table lists the name pattern and collision risk of each temporary artifact. Its row for the UnRAR extract-to-memory path - UnRAR being the vendored RARLAB library the crate uses to read RAR archives, and extract-to-memory the operation that returns one entry's bytes as an in-memory buffer - gives the pattern 'unrar_mem_{pid}_{timestamp}' and grades the risk 'Low (PID + timestamp)'. A process-id-plus-timestamp name is computed rather than random, so two calls in one process within one clock tick would produce the same name, which is why the row says Low rather than none. The code does not build such a name: src/ffi/wrapper.rs calls tempfile::Builder::new().prefix("unrar_mem_").tempdir(), so unrar_mem_ is only a prefix, the tempfile crate appends random characters, creates the directory exclusively, and the directory tree is removed when the TempDir value is dropped. A search of src/ for unrar_mem finds that one call and nothing else, with no process id or timestamp anywhere. The architecture overview, docs/architecture/README.md, already gets it right in its temp-artifact ownership table: 'Collision-free name; the whole tree is removed when the call returns and the TempDir drops (R0069-0028 / R0069-0029)', where R0069-0028 and R0069-0029 are Review 0069 finding identifiers whose fix moved this staging to tempfile and which AD-0059 (an architecture decision record) records. The same persistence-and-files document is also inconsistent with itself, because its File Types table and its Cleanup Guarantees list both name tempfile::TempDir for this directory while the naming table still shows the older scheme. The reconcile-docs command filed the disagreement on 2026-09-14; the document has not changed since, and the only later commit to src/ffi/wrapper.rs, 4c0705c of 2026-10-18 (volume reporting), left the staging call as quoted. While the row stands, a reader assessing temporary-file safety is told there is a small collision window that does not exist, and is given a name format that will not match any leftover directory. The filer's alternative - that a deterministic name is wanted so an operator can attribute a leftover directory to a process - would deliberately weaken an exclusive-create property, and nothing in the records asks for it. This is type 1 because the code, the README and the rest of the document agree, the change to tempfile is already recorded, and the fix is a single table row. Done means the naming row shows the prefix-plus-random-suffix form and a collision grade that matches the README.

### Options

Type 1. Rewrite the row so the Naming Pattern cell reads unrar_mem_ followed by a random suffix chosen by tempfile, in the OS temp directory, and the Collision Risk cell reads collision-free (random suffix, exclusive create, retried on a clash), citing R0069-0028 / R0069-0029 or AD-0059 as the README does (source: ticket 49f9aa8f, route for 'the code is right'). While there, confirm the Detailed File Flows step 'Create temp directory with unique name' still reads correctly (it does) so the table and the flow match (proposed by reopen). The other route - change the code to a pid-and-timestamp name so leftovers can be attributed to a process - is ruled out by the evidence: it would reintroduce a collision window that AD-0059 and the README record as deliberately removed, and would need a design record before any code moved (source: ticket 49f9aa8f).

### Evidence

- docs/architecture/persistence-and-files.md, Temporary File Naming: '| UnRAR extract-to-memory | `unrar_mem_{pid}_{timestamp}` | Low (PID + timestamp) |'
- docs/architecture/README.md, temp-artifact table: '| UnRAR extract-to-memory staging directory | `tempfile::TempDir` (`src/ffi/wrapper.rs`) | Collision-free name; the whole tree is removed when the call returns and the `TempDir` drops (R0069-0028 / R0069-0029) |'
- src/ffi/wrapper.rs: '// Owned, collision-free staging tree. Drops on success and error alike via `TempDir`'s Drop impl.' followed by 'tempfile::Builder::new().prefix("unrar_mem_").tempdir()'
- grep -rn unrar_mem src/ docs/ (translation mirrors excluded): only the wrapper.rs prefix call and the persistence-and-files row.
- docs/architecture/persistence-and-files.md, File Types row 'Temp dir (extract-to-memory, UnRAR)': 'RAII via `tempfile::TempDir`'s `Drop` (whole tree removed)'
- docs/records/AD-0059-r0069-wide-modular-design-closure.md: UnRAR extract_to_memory uses tempfile::TempDir for the staging directory (R0069-0028 / R0069-0029).
- TicGit ticket 49f9aa8f (reconcile-docs finding, 2026-09-14).


## Describe the internal backend type as the two-level read/write split it has been since September 2026

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:a898acc3-a780-40c8-9080-3e5474ee0ca7
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Two architecture documents, the rough schema and the terminology dictionary, describe the internal ArchiveBackend type as one flat list of backend variants, and their two lists do not agree with each other (one includes the ZIP writer, the other omits it). Since September 2026 the type has two variants, Read and Write, each wrapping its own enum of backends. Both entries need rewriting to the shape the code has.

### Background

ArchiveBackend is the crate-private type in src/archive.rs that holds the native backend an open archive handle uses: UnRAR (the RAR decompression library, reached through the foreign function interface, FFI), sevenz-rust2 for 7z, the zip crate's reader or writer, or libarchive. Commit 5d1d6c7 (2026-09-10, "split ArchiveBackend into read and write halves per AD-0053 D2") changed it from one flat enum into "ArchiveBackend { Read(ReadArchiveBackend), Write(WriteArchiveBackend) }", where AD-0053 D2 is decision 2 of architecture decision record 0053, the typed-handle migration. ReadArchiveBackend has the Unrar, SevenZ, ZipReader and Libarchive arms, WriteArchiveBackend has ZipWriter and Libarchive, and every arm is gated on a Cargo feature. The rustdoc explains why the split is load-bearing: a read-mode handle "cannot be carrying a `ZipWriter`, and that is now a statement the type system makes rather than a comment", and Libarchive appears on both sides because the single LibarchiveArchive type has a read constructor and a write constructor. docs/architecture/rough-schema.md's Archive field table still describes the backend field as "Unrar (behind `rar-support`), SevenZ, ZipReader, ZipWriter, Libarchive variants", five flat variants. docs/architecture/dictionary.md's ArchiveBackend term still says "Internal enum dispatching operations to the correct native library (UnRAR, SevenZ, Libarchive, ZipReader)", four flat variants without ZipWriter. A reader following either document would write a path such as ArchiveBackend::ZipReader, which does not compile; the real path is ArchiveBackend::Read(ReadArchiveBackend::ZipReader(..)). A first reader running the reconcile-docs command filed this as TicGit ticket a898acc3 on 2026-09-14; both documents had last changed a week before the split. The only later commit to either document, 3c943a5 (2026-10-09), changed other lines, and the second-reader check on 2026-10-18 found both entries unchanged. This is type 1: the code and AD-0053's 2026-09-10 amendment already record the split, so no decision or record is needed, only an edit of two live documents. Fixing one document alone would leave the two disagreeing, and the rough-schema row shares a table with the separate ArchiveState item (ticket 309836d6), so the edits should land together. Done means both entries describe ArchiveBackend as Read and Write variants with the right arms under each.

### Options

In one change, rewrite rough-schema's backend row to name the two variants and the arms of each (read: Unrar, SevenZ, ZipReader, Libarchive; write: ZipWriter, Libarchive; all feature-gated), and rewrite dictionary.md's ArchiveBackend term the same way, optionally adding ReadArchiveBackend and WriteArchiveBackend as terms. Coordinate with the ArchiveState preamble fix for ticket 309836d6, which edits the same table. (proposed by reopen)
Collapse the enum back to a flat list in code. Ruled out as a documentation fix: it undoes 5d1d6c7 and removes the type-level guarantee the rustdoc describes, a reversal of AD-0053 D2. (source: ticket a898acc3)

### Evidence

- docs/architecture/rough-schema.md, Archive table, backend row: 'Unrar (behind `rar-support`), SevenZ, ZipReader, ZipWriter, Libarchive variants'
- docs/architecture/dictionary.md, ArchiveBackend term: 'Internal enum dispatching operations to the correct native library (UnRAR, SevenZ, Libarchive, ZipReader)'
- src/archive.rs: 'pub(crate) enum ArchiveBackend { Read(ReadArchiveBackend), Write(WriteArchiveBackend), }'
- src/archive.rs: ReadArchiveBackend arms Unrar, SevenZ, ZipReader, Libarchive; WriteArchiveBackend arms ZipWriter, Libarchive
- src/archive.rs rustdoc: 'a `Read`-mode handle cannot be carrying a `ZipWriter`, and that is now a statement the type system makes rather than a comment'
- commit 5d1d6c7 (2026-09-10): split ArchiveBackend into read and write halves per AD-0053 D2
- ticket a898acc3; related ticket 309836d6 (the ArchiveState row in the same rough-schema table)


## Make the rough schema's Archive section say its fields belong to the crate-private ArchiveState

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:309836d6-57bb-4a99-9cb1-b4d4f03758f4
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The rough schema, the architecture document that lists the library's in-memory entities and their fields, describes the public Archive handle with a field table and a preamble saying Archive "also carries" staging and locking state. In the code, Archive has a single field holding an ArchiveState value, and every listed field lives on that crate-private type. A later fix rewrote the section's "Owned by" line to name ArchiveState, so the section now contradicts itself; the preamble and table framing still need to match it.

### Background

docs/architecture/rough-schema.md is the live structural document describing the crate's in-memory entities (the library has no database), and the design track owns it. Its "Archive" section has a preamble ("Selected fields. `Archive` also carries staging/locking state — the payload source backing an SFX open, the advisory lock file, and the write-poisoned / finalized flags …", where SFX means self-extracting archive) and a field table listing backend, entry_cache, format, path and mode. On 2026-09-10, commit 015ad6c moved Archive's implementation into a crate-private type, ArchiveState, as part of AD-0053 D2 (decision 2 of architecture decision record 0053, the typed-handle migration), and AD-0053's 2026-09-10 amendment records that ArchiveState now carries the fields. Since then src/archive/facade.rs defines the public handle as "pub struct Archive { state: ArchiveState }", and src/archive.rs holds every tabled field, and the staging and locking fields the preamble mentions, as pub(crate) fields of ArchiveState. A first reader running the reconcile-docs command filed TicGit ticket 309836d6 on 2026-09-14, saying the table describes ArchiveState rather than Archive and that no structural document names ArchiveState at all. Commit 3c943a5 (2026-10-09, made for a related ticket about which file defines Archive) fixed the second half: it changed the section's "Owned by" line to "`archive.rs`, as the crate-private `ArchiveState`; the public `Archive` handle is defined in `archive/facade.rs` and holds one", and added ArchiveState to the architecture README, the module map and the workspace topology. That Owned-by wording is in effect the ticket's suggested shape (b): keep "Archive" as the caller-facing entity and say that its state lives in ArchiveState. What 3c943a5 did not change is the section's opening: the preamble still says Archive "also carries" the extra state and the table is still framed as Archive's fields, so a reader who stops before the Owned-by line still gets the wrong type. The terminology dictionary, docs/architecture/dictionary.md, still has no ArchiveState term, although it lists the equally crate-private ArchiveBackend. The same table's backend row is the subject of a separate item (ticket a898acc3, the ArchiveBackend read/write split), so the two edits touch the same lines. This is type 1 because 3c943a5 already chose the shape and the remaining edit only brings the preamble into line with it. Done means the section's preamble, table framing and Owned-by line all say the same thing about where the fields live.

### Options

Complete the shape 3c943a5 adopted: reword the preamble to say the table lists selected fields of the crate-private ArchiveState that the public Archive handle wraps, and that ArchiveState also carries the staging and locking state; leave the "Archive" heading and the Owned-by line as they are. Optionally add an ArchiveState term to dictionary.md pointing at src/archive.rs. Land it together with the backend-row fix for ticket a898acc3. (proposed by reopen)
Rename the section to ArchiveState and add a short separate Archive section recording the one-field facade (the ticket's shape a). Differs in restructuring the document and in replacing the shape 3c943a5 already put in place, so it is a reversal rather than a completion. (source: ticket 309836d6)
Fold the fields back onto Archive in code. Ruled out as a documentation fix: it reverses AD-0053 D2 as shipped. (source: ticket 309836d6)

### Evidence

- docs/architecture/rough-schema.md, Archive section preamble: 'Selected fields. `Archive` also carries staging/locking state'
- docs/architecture/rough-schema.md, Archive section: 'Owned by: `archive.rs`, as the crate-private `ArchiveState`; the public `Archive` handle is defined in `archive/facade.rs` and holds one' (rewritten by 3c943a5)
- src/archive/facade.rs: 'pub struct Archive { state: ArchiveState }'
- src/archive.rs: 'pub(crate) struct ArchiveState' holding backend, path, mode, format, entry_cache, _backing_tempfile, _lock_file, write_poisoned, finalized and others
- docs/architecture/README.md, docs/implementation/module-map.md, docs/implementation/workspace-topology.md now name ArchiveState (3c943a5)
- docs/architecture/dictionary.md: no ArchiveState term
- commit 015ad6c (2026-09-10): move Archive's implementation to a crate-private ArchiveState
- ticket 309836d6; ticket ede3c139 (resolved; the item commit 3c943a5 was made for)


## Qualify the project intake's claim that the zip crate handles every ZIP read

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:66ad78e4-db57-4b09-81f8-70a34d61a829
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The intake document's integrations table says the zip crate's reader "reads, lists, and extracts all ZIP archives". That holds for ordinary reading, extraction and creation, but not for modification: when a ZIP archive is opened for modification the library reads it through libarchive instead, under an owner ruling (AD-0071) whose operative half still stands even though its 2026-09-05 amendment made the permanence of that split conditional. The row needs a mode qualifier so that someone auditing which library touches a ZIP file is sent to the right one.

### Background

docs/project/intake.md is the retroactive Minimum Viable Product (MVP) intake record for the crate, marked status active, and its "Integrations" table names each external library the crate depends on and what it is used for. The zip-crate row says the crate is the "Sole ZIP backend: `ZipArchive` reads, lists, and extracts all ZIP archives (encrypted and unencrypted) with CRC32 metadata; `ZipWriter` handles ZIP creation." "Sole ZIP backend" is the standing idiom from DCR-009 (design change record 009, which collapsed two ZIP backends into the single zip-crate backend), and docs/architecture/mvp-scope.md uses the same label, so the label itself is not the problem. The universal "all ZIP archives" is: Archive::modify in src/modification.rs opens every modifiable format, ZIP included, through LibarchiveArchive (this crate's wrapper around the libarchive C library) with no per-format branch, and a build without the libarchive Cargo feature refuses to modify at all. AD-0071 (architecture decision record 0071, "libarchive owns ZIP modification; the zip crate owns everything else ZIP") records the 2026-09-02 owner ruling behind that binding. Its 2026-09-05 amendment (commit 19d2494) keeps the operative ruling - modify reads ZIP through libarchive, and no document may carry an unowned "planned" migration - but withdraws the permanence: the migration is "not planned work while DEF-004's ZIP streaming reader is open" and "becomes reconsiderable when that lands", where DEF-004 is the stub-manifest deferral for true streaming on the non-libarchive backends; the scope document's stale "permanent" wording is tracked separately as ticket c651c52a. The zip crate still takes part in a modification in two narrower ways: the commit path opens a second zip-crate reader (load_zip_source_extras) to recover central-directory metadata that libarchive does not expose - the archive comment and each entry's name, CRC, size and compression method - and the modified archive is written by the zip crate's writer. Listing and reading entries on a handle opened for modification, however, go through libarchive. The intake's libarchive row is silent about this role as well: it lists TAR-family and ISO reads, 7z and TAR creation ("not ZIP"), and raw-stream reads, and never says that libarchive reads ZIP input for modification. A first reader running the reconcile-docs command filed this as TicGit ticket 66ad78e4 on 2026-09-14, and the second-reader check on 2026-10-18 found both rows unchanged after three later intake commits. While it is open, anyone investigating ZIP behaviour in modify mode, for example a defect that only appears when modifying a ZIP, is pointed at the wrong dependency. This is type 1: the authority is an accepted owner ruling whose operative half the amendment left standing, the fix is a qualifier rather than a scope change, and the intake is edited in place, as commit 32c59a8 did on 2026-10-09 when it narrowed four scope statements across docs/project/design-baseline.md and docs/project/intake.md. Done means the zip row confines its "reads, lists, and extracts" claim to the read, extract and create paths, and the intake names libarchive as the modify-mode reader for ZIP with a pointer to AD-0071, without calling the split permanent.

### Options

- Edit both rows in place with a dated note: on the zip row, say that the "reads, lists, and extracts" claim covers the read, extract and create paths, and that in modify mode the archive is read through libarchive per AD-0071, with the zip crate supplying only central-directory metadata and writing the result; on the libarchive row, add the modify-mode ZIP read. Word the pointer as AD-0071's ruling, not as "permanent", because the 2026-09-05 amendment made permanence conditional on DEF-004. Leave "Sole ZIP backend" untouched, since mvp-scope uses that label itself. (proposed by reopen)
- Route the qualifier through a design change record registered in docs/records/index.yaml, citing AD-0071. Differs only in carrying a record; the 2026-10-09 intake corrections in commits 32c59a8 and 9a27f0a were made without one. (source: ticket 66ad78e4)
- Treat the intake as right and build a ZIP-native modify pipeline. Ruled out as a documentation fix by the evidence: AD-0071's operative ruling that modify reads ZIP through libarchive stands, and its amendment makes the migration reconsiderable only when DEF-004's ZIP streaming reader lands, which it has not (ticket a4071277 is still open). (source: ticket 66ad78e4)

### Evidence

- docs/project/intake.md, Integrations table, zip crate row: 'Sole ZIP backend: `ZipArchive` reads, lists, and extracts all ZIP archives (encrypted and unencrypted) with CRC32 metadata; `ZipWriter` handles ZIP creation.'
- docs/project/intake.md, Integrations table, libarchive row: 'TAR family (.tar.gz, .tar.bz2, .tar.xz), ISO read, archive creation (7z/TAR — not ZIP), and direct read/extract of standalone `.gz` / `.bz2` / `.xz` streams'
- docs/architecture/mvp-scope.md, Deferred Integrations: 'ZIP-native modify pipeline | **Accepted as permanent, owner ruling 2026-09-02** … Modify mode reads ZIP through libarchive and will keep doing so.'
- docs/architecture/mvp-scope.md: 'ZipReader is the sole ZIP backend (DCR-009)'
- src/modification.rs, Archive modify open: 'let archive = LibarchiveArchive::open(&path_buf)?; ArchiveBackend::Read(ReadArchiveBackend::Libarchive(Box::new(archive)))' under the comment 'AD-0071 makes this binding permanent for every modifiable format'; the libarchive-free build returns 'modification is implemented on the libarchive backend for every format (AD 0071), which is disabled in this build'
- src/modification.rs, load_zip_source_extras: 'Opens a second, independent `zip`-crate reader on the same file to recover central-directory metadata libarchive does not surface'; it records archive_comment and, per entry, name, crc32, size and compression
- docs/records/AD-0071-libarchive-owns-zip-modification.md, '## The decision': 'Modify mode reads ZIP through libarchive, permanently.'; '## Amendment (2026-09-05, the stated reasons were wrong; the real one is a precondition)': 'The operative ruling stands, and stands for a better reason.' and 'Permanence becomes conditional. The migration is not planned work while DEF-004's ZIP streaming reader is open.' (commit 19d2494)
- ticket 66ad78e4; precedent commits 32c59a8 and 9a27f0a (2026-10-09); related ticket c651c52a (scope-document wording) and ticket a4071277 (DEF-004, still open)


## Remove the stray seventh cell from the backup-archive row of the persistence-and-files File Types table

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:0b595d0e-9d90-448c-ad1d-763627d1b033
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The architecture document that describes how the library handles files on disk has a File Types table with six columns, but its row for the backup copy made before an archive is modified has seven cells. GitHub-flavoured Markdown silently drops any cell beyond the header's count, so the seventh cell - a note about the backup and metadata-preservation options - exists in the source file but never appears on the rendered page. The hidden note is also older and narrower than the equivalent sentence in the architecture overview and than the code, so it cannot simply be made visible.

### Background

The document is docs/architecture/persistence-and-files.md, a live (status: active) architecture document recording the crate's file lifecycle: which files it reads, writes, stages in temporary locations and cleans up. Its File Types table declares six columns - File Type, Ingress, Canonical Storage, Generated Outputs, Cleanup / Retention and Owner Module - and has eight data rows. The 'Backup archive (modification)' row carries a seventh cell saying that commit_changes() honours the create_backup and backup_suffix options through modify_with_options(), and that preserve_metadata 'preserves modification time and Unix permissions via metadata-aware add helpers'. That cell cites OI-025-002 and OI-025-003, which are open-issue register identifiers in the short form used in April 2026 (the canonical form is OI-0025-002), and AD 0020, the architecture decision that added these modification options. In GitHub-flavoured Markdown (GFM), a table row with more cells than the header is cut to the header's width, so the seventh cell renders nowhere and a reader of the page never learns it exists. The reconcile-docs command, which files tickets where two documents or a document and the code disagree, found this on 2026-09-14, and the table has not been edited since the repository reconstruction commit of 2026-08-20. The same information already renders, in a fuller and more current form, in the Persistence Overview of docs/architecture/README.md: 'preserve_metadata preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries ... per OI-0065-002'. The code agrees with that README sentence rather than with the hidden cell: the rustdoc on ModificationOptions::preserve_metadata in src/modification.rs says commit_changes() re-emits modified, accessed and created times where the source listing exposes them, plus Unix permissions, for regular-file entries only. Restoring the hidden cell as written would therefore publish an understatement (modification time only) under an older identifier. Widening the table to seven columns was considered by the filer and rejected, because the other seven rows have nothing to put in a Notes column. While this stays open, the source and the rendered document say different things, and an editor reading the source can believe the table documents the backup options when no reader ever sees that text. This is type 1: no decision changes, nothing in src/ is wrong, and the authority for the content - the README sentence and the code - is not in dispute. Done means the row has exactly six cells, the table renders everything its source contains, and any backup-option detail left in this document agrees with the README and the code.

### Options

Type 1, one method with two equivalent finishes. First, delete the seventh cell so the row keeps its existing six cells, and rely on the README's 'Backup archive creation during modification' sentence, which already renders and matches the code (source: ticket 0b595d0e, route 1; the ticket calls this the cheapest correct fix). Alternatively, fold a short pointer into the row's Cleanup / Retention cell - for example that the backup is written only when create_backup is set, named with backup_suffix, with metadata preservation described in docs/architecture/README.md - so this document still mentions the options without restating them (source: ticket 0b595d0e, route 1 variant). The two differ only in whether this document keeps any mention of the options; both leave a six-cell row. Adding a seventh Notes column is ruled out by the evidence that the other seven rows would leave it empty and the only cell to fill it duplicates the README in a narrower form (source: ticket 0b595d0e, route 2, rejected there). In either finish, do not reuse the hidden cell's 'modification time and Unix permissions' wording, because the code also preserves accessed and created times (proposed by reopen).

### Evidence

- docs/architecture/persistence-and-files.md, File Types header: '| File Type | Ingress | Canonical Storage | Generated Outputs | Cleanup / Retention | Owner Module |'
- Same file, row starting '| Backup archive (modification) |', seventh cell: '`commit_changes()` honors `create_backup` + `backup_suffix` via `modify_with_options()` (OI-025-003 resolved, AD 0020). `preserve_metadata` preserves modification time and Unix permissions via metadata-aware add helpers (OI-025-002 resolved 2026-04-14).'
- Cell count from the ticket's awk command: 6 for every table row except the backup-archive row, which has 7.
- docs/architecture/README.md, Persistence Overview: 'preserve_metadata preserves modified, accessed, and created timestamps plus Unix permissions on retained regular-file entries (where the backend supports the timestamp), per OI-0065-002.'
- src/modification.rs, rustdoc on ModificationOptions::preserve_metadata: 're-emits modified, accessed, created (where the source listing exposes them) and Unix permissions' and 'Applies to regular file entries only.'
- git log -- docs/architecture/persistence-and-files.md: last change 2c7f349 (2026-08-20); no commit after the ticket was filed.
- TicGit ticket 0b595d0e (reconcile-docs finding, 2026-09-14).


## Respell the ZIP backend path in the inspection walkthrough after the read/write backend split

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:f672f8b5-9b98-4256-87e9-58616c43e47e
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The architecture walkthrough for listing a ZIP archive's contents names the backend as ArchiveBackend::ZipReader. Since September 2026 that path does not exist: the ZIP reader is an arm of ReadArchiveBackend, reached as ArchiveBackend::Read(ReadArchiveBackend::ZipReader). The step's meaning is still right; only the spelling is stale.

### Background

docs/architecture/walkthroughs.md is a live architecture document that walks through each core scenario step by step; its first walkthrough covers SCN-INS-01 (the scenario for inspecting an archive), opening a ZIP file and listing its entries. Its step 3 reads "Backend selection: ZIP -> `ArchiveBackend::ZipReader` (the sole ZIP backend since DCR-009)", where DCR-009 is the design change record that made the zip crate the only ZIP backend. ArchiveBackend is the crate-private type in src/archive.rs that holds an open handle's native backend. Commit 5d1d6c7 (2026-09-10) split it into two variants, Read(ReadArchiveBackend) and Write(WriteArchiveBackend), under AD-0053 D2 (decision 2 of architecture decision record 0053), so the ZIP reader became an arm of ReadArchiveBackend and the code now builds it as ArchiveBackend::Read(ReadArchiveBackend::ZipReader(Box::new(zip))). The walkthrough's path therefore names a variant that no longer exists, although its substance, that ZIP reads go to the zip-crate reader and that it has been the only ZIP backend since DCR-009, is still correct. The walkthrough was last changed on 2026-09-01, nine days before the split, and has not been touched since. A first reader running the reconcile-docs command filed this as TicGit ticket f672f8b5 on 2026-09-14, and the second-reader check on 2026-10-18 found the step unchanged. Two decision records carry the same pre-split flat spelling: AD-0002 (hybrid backend selection) writes ArchiveBackend::ZipReader inside its dated 2026-07-23 amendment, and AD-0071 (libarchive owns ZIP modification) writes the sibling path ArchiveBackend::ZipWriter in its body and again in its 2026-09-05 amendment; all three predate the split, and record bodies under docs/records/ are content-immutable, so those are history and not part of this fix. The same document's SCN-EXT-01 extraction walkthrough names a method, ArchiveBackend::extract_all_with_options, that ArchiveBackend does not have (the method lives on the individual backend wrapper types, and dispatch goes through the ReadBackend trait); that is a separate and older drift noticed during this check. The related item a898acc3 covers the same split in the rough schema and the dictionary. This is type 1: the authority is the code and AD-0053, the change is a respelling, and no decision or record is required. Done means step 3 spells the path the way the code does.

### Options

Edit step 3 in place to read ArchiveBackend::Read(ReadArchiveBackend::ZipReader), keeping the DCR-009 note. If the owner wants the neighbouring stale name fixed at the same time, also correct the SCN-EXT-01 backend-dispatch step to describe dispatch through the ReadBackend trait instead of ArchiveBackend::extract_all_with_options; that widens the edit beyond this item. (proposed by reopen)
Restore a flat ArchiveBackend::ZipReader path in code. Ruled out as a documentation fix: it reverses the AD-0053 D2 split. (source: ticket f672f8b5)

### Evidence

- docs/architecture/walkthroughs.md, SCN-INS-01 step 3: 'Backend selection: ZIP -> `ArchiveBackend::ZipReader` (the sole ZIP backend since DCR-009)'
- src/archive.rs: 'pub(crate) enum ArchiveBackend { Read(ReadArchiveBackend), Write(WriteArchiveBackend), }'
- src/archive.rs: 'ArchiveBackend::Read(ReadArchiveBackend::ZipReader(Box::new(zip)))'
- commit 5d1d6c7 (2026-09-10): split ArchiveBackend into read and write halves per AD-0053 D2
- walkthroughs.md last changed in 804c005 (2026-09-01)
- docs/records/AD-0002-hybrid-backend-selection.md, 2026-07-23 amendment: '`Archive::open` on a ZIP builds `ArchiveBackend::ZipReader`'; docs/records/AD-0071-libarchive-owns-zip-modification.md, body and 2026-09-05 amendment: 'dispatches on `ArchiveBackend::ZipWriter`'
- docs/architecture/walkthroughs.md, SCN-EXT-01: '`ArchiveBackend::extract_all_with_options` routes to correct backend' (no such method on ArchiveBackend)
- ticket f672f8b5


## Stop the API reference telling callers to use the deprecated Archive facade for everything

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:da508515-2345-49b5-8753-28c37b39ac5f
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The API reference's section on internal types ends by telling callers to "use the `Archive` facade for all archive operations". On the current master branch, 65 of the facade's 70 methods are marked deprecated in favour of the typed handles ReadArchive, WriteArchive and ModifyArchive, so a caller following that sentence would be steered onto deprecated methods and see a warning on almost every call. The sentence needs to point at the typed handles, keeping the facade only for the five methods that have no typed replacement.

### Background

docs/API_REFERENCE.md is the crate's live reference for its public interface, marked status active. Its "Internal types" section lists the backend wrapper types (the UnRAR, libarchive, zip and 7z wrappers) that are public only because their parent module is public, and closes with "These types are exposed for crate-internal composition and may change without notice. Use the `Archive` facade for all archive operations; backend selection is automatic." The sentence is meant to steer callers away from the backend wrappers, but its wording names the Archive facade as the surface for every operation. AD-0053 (architecture decision record 0053, the typed-handle migration) planned for three typed handles, ReadArchive, WriteArchive and ModifyArchive in the crate's v2 module, to replace the single Archive facade, with deprecation of Archive as one step on the way. Commit a4c51db (2026-09-10) took that step: src/archive/facade.rs now carries #[deprecated(since = "0.5.0", …)] on 65 of its 70 public methods, each naming the handle and method that replaces it, and CHANGELOG.md lists the change under "Deprecated" in its Unreleased section. The facade's own module documentation explains why five methods are not deprecated: open_sfx_with_limits, open_at_offset_with_limits, open_with_sfx_progress_and_limits, payload_access and commit_changes_with_warnings have no typed-handle equivalent, so for those the facade is still the only route. The API reference itself already calls Archive "the legacy `Archive` facade" in its typed-handle section, so the document is inconsistent with itself as well as with the code. A first reader running the reconcile-docs command filed this as TicGit ticket da508515 on 2026-09-14 and deliberately limited it to this one sentence: the earlier statement that the supported public surface is the Archive facade stays true, because a deprecated interface is still a supported one. The API reference had last changed eleven hours before the deprecation commit, and no commit since has touched this sentence; the second-reader check on 2026-10-18 found it unchanged. While it stays, the reference gives the opposite advice to the compiler's deprecation warnings. This is type 1: the deprecation is a shipped and recorded step of AD-0053's plan, so the reference follows the code, and the five-method exception is already spelled out in the facade's documentation. Done means the sentence recommends the typed handles, names the five facade-only methods, and still warns callers off the internal backend types.

### Options

Edit the closing sentence of the Internal types section in place: direct callers to the v2 typed handles (ReadArchive, WriteArchive, ModifyArchive) rather than the internal backend types; say that the Archive facade's methods are deprecated since 0.5.0 except the five without a typed counterpart; and name those five or link to the facade's deprecation note. Leave the supported-surface sentence earlier in the section untouched. (proposed by reopen)
Pair the same edit with a design change record if the owner treats the public-surface recommendation as a contract change. Differs only in carrying a record; the deprecation itself is already recorded in the CHANGELOG and implements AD-0053's plan. If a record-side correction to AD-0053 is ever wanted it has to be a new record registered in docs/records/index.yaml, because AD-0053 is over the 400-line amendment cap set in docs/records/README.md. (source: ticket da508515)
Withdraw or narrow the 65 deprecations so the sentence becomes true. Ruled out as a documentation fix: it reverses a4c51db and AD-0053's migration plan. (source: ticket da508515)

### Evidence

- docs/API_REFERENCE.md, Internal types: 'Use the `Archive` facade for all archive operations; backend selection is automatic.'
- src/archive/facade.rs module doc, Deprecation (0.5.0): 'Sixty-five of the seventy methods carry `#[deprecated]` naming the v2 handle and method that replaces them.'
- src/archive/facade.rs: 65 '#[deprecated(since = "0.5.0", …)]' attributes against 70 'pub fn'
- CHANGELOG.md, Unreleased, Deprecated: 'Archive's methods are deprecated in favour of the v2 handles — 65 of 70, each naming its replacement'
- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md migration plan: 'deprecate `Archive` construction methods'
- docs/API_REFERENCE.md, Typed Handle API section: 'legacy `Archive` facade'
- commit a4c51db (2026-09-10): deprecate Archive's methods in favour of the v2 handles
- ticket da508515

---

# Resolved 2026-10-19 — migrated references and completion chronology

Four tickets resolved in `53d5548`. Type 2 items `4ad2c177` and `b9d85d42` became ready after method comparison: a shared DCR amendment and an index-only summary following its existing policy. Original entry bodies below retain their pre-resolution classifications.

## State that three-digit open-issue ids like OI-025-003 are the same issues as the four-digit register ids like OI-0025-003

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:7a5b478b-26be-4b13-b83e-b5ab6ae369c6
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Sixteen documents under docs/ still cite open issues from the April 2026 batch with a three-digit review number, for example 'OI-025-003'. The registers that hold those issues spell them with four digits, 'OI-0025-003'. Searching a register for the id as cited therefore finds nothing, and no document says the two spellings name the same issue. Only DCR-001, whose own amendment now maps its ids explicitly, is already covered.

### Background

Open issues (OI entries) are this project's tracked defects and gaps. Each id combines the review that found it and a sequence number, so OI-0025-003 is the third issue from Review 0025. Early documents wrote the review number with three digits (OI-025-003). When the ledger was cleaned up on 2026-04-16, resolved entries moved from the old reviews/Open_Issues.md file to docs/project/open-issues-resolved.md under four-digit headings. That file now holds the April batch as one-line-per-entry headings such as '## OI-0025-003: CompressionOptions.progress and ModificationOptions are dead API'. Design change record DCR-001 cites five of these ids in three-digit form in its list of impacted files. The reconcile-docs run of 2026-09-20 filed this ticket about that mismatch, noting that no crosswalk existed and that 17 documents used the three-digit form. On 2026-10-09 commit 6bab013 appended an amendment to DCR-001 that names the four-digit entries for its ids and records that OI-0026-004 has no entry in any register, so the DCR-001 part is now settled. The wider part is unchanged. Sixteen non-record documents under docs/ still use seven distinct three-digit ids: architecture documents such as effort-and-risk.md, mvp-scope.md and verification-matrix.md, and project documents such as design-baseline.md, implementation-impact-report.md, status.md, stub-manifest.md, intake.md and phase-state.yaml. So do the historical specs/ tree and two test files (tests/creation_progress_test.rs and tests/modification_options_test.rs). Six of the seven resolve by adding a zero (OI-0026-004 resolves only through DCR-001 and AD-0019, as the register's 'Gap recorded' note says). Nothing in the registers' preambles, docs/records/README.md or elsewhere states that rule, so a reader who greps the cited id gets no hit and may conclude the issue was lost. This is type 1 because the four-digit spelling is clearly authoritative and the mapping is mechanical. Done means a reader can get from any three-digit citation to its register entry by a rule written down where the entries live.

### Options

Method (proposed by reopen): add one or two sentences to the preamble of docs/project/open-issues-resolved.md, where six of the seven ids resolve to headings and the seventh, OI-0026-004, resolves through the file's own 'Gap recorded' note to AD-0019 and DCR-001. They should say that documents written before the 2026-04-16 ledger cleanup cite this batch with a three-digit review number (OI-025-003), that this is the same id as the four-digit heading (OI-0025-003), and that a search should use the four-digit form. This must come first because it is the only fix that reaches sources that cannot or should not be rewritten: the body of DCR-001 (content-immutable), the historical specs/ tree, and the two test files. A second step is optional and genuinely separate: rewrite the three-digit ids to four digits in the sixteen live, hand-maintained documents under docs/ (about 50 lines). That makes direct searches work, but it is a wide sweep through retrospective documents, several of which keep struck-through historical text where the old spelling is part of the quotation. Doing only the sweep, without the note, is ruled out by the immutable sources. No record needs an amendment, because DCR-001's own ids are already mapped by its 2026-10-09 amendment.

### Evidence

- docs/records/DCR-001-in-flight-gap-remediation.md, Impacted artifacts row: 'OI-026-004 and OI-027-001 → RESOLVED; OI-025-003 → RESOLVED (2026-04-13) for wiring portion; OI-025-001/OI-025-002 → RESOLVED (2026-04-14)'
- docs/records/DCR-001-in-flight-gap-remediation.md, '## Amendment (2026-10-09, … the open-issues row's register, and the missing OI-0026-004 entry)': 'Four of the five are there, condensed one line per entry: OI-0025-001, OI-0025-002, OI-0025-003 and OI-0027-001.' (commit 6bab013)
- docs/project/open-issues-resolved.md headings: '## OI-0010-001', '## OI-0025-001', '## OI-0025-002', '## OI-0025-003', '## OI-0026-003', '## OI-0027-001'; preamble: 'Resolved entries moved from `Open_Issues.md` on 2026-04-16 during ledger cleanup.' and 'Gap recorded 2026-10-09 … `OI-0026-004` (RAR concurrent-call serialization) has no entry here'
- grep -rlE 'OI-0[0-9]{2}-[0-9]{3}\b' docs (excluding *.ko.md and docs/investigation): 17 files, DCR-001 plus 16 under docs/architecture/ and docs/project/; 51 matching lines across the 16; seven distinct ids
- Outside docs/: 14 tracked files under specs/001-unified-archive/, tests/creation_progress_test.rs, tests/modification_options_test.rs
- No register preamble or README states the three-digit to four-digit equivalence (searches for 'three-digit', 'four-digit', 'zero-pad', 'crosswalk' return none)
- ticket 7a5b478b


## Change record DCR-001 names its three new decision records by filenames that no longer exist

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:e9fe0f07-c9c5-4a93-9c53-93aaaa716a81
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

DCR-001, the project's first design change record (it covers the April 2026 remediation of in-flight gaps), lists its impacted files in a table. One row names the three decision records it created as 'docs/records/0019-…/0020-…/0021-…'. That spelling joins today's directory to the old numeric filenames, and no file in docs/records/ carries such a name; the bare numbers could also mean either the architecture-decision or the review-gate series. The records meant are AD-0019, AD-0020 and AD-0021, as the same DCR states a few paragraphs earlier.

### Background

Design change records (DCRs) in this repository are short records that say what a design change touched and point at the architecture decisions (ADs) that carry the substance; DCR-001 is dated 2026-04-13 and its Decision line reads Approved. Its 'Classification' section says three new ADs were required and names them by their current filenames: AD-0019-unrar-process-wide-mutex.md, AD-0020-additive-modification-options-extension.md and AD-0021-per-entry-creation-progress.md. Its 'Impacted artifacts' table, a two-column list of every file the change touched, has a row whose first cell is 'docs/records/0019-…/0020-…/0021-…'. On 2026-07-23 four record stores were consolidated into docs/records/, and the migration rewrote directory prefixes but left this cell's numeric stems, which matched the old docs/architecture/decisions/ filenames, in place. In the consolidated store every architecture decision is prefixed AD- and every former gate decision is prefixed MADR-, and docs/records/redirects.yaml shows that old files numbered 0019, 0020 and 0021 exist in both series, so the bare numbers are ambiguous as well as unresolvable. The catalogue docs/records/index.yaml already records the link correctly as 'mentions: [AD-0019, AD-0020, AD-0021]', so tools that read the catalogue are unaffected; only a human reading the table meets the dead spelling. Record bodies in docs/records/ are content-immutable, so the cell cannot be edited; a correction must be a dated Amendment section appended to DCR-001. docs/records/README.md caps that channel at five amendments or 400 lines, after which the next correction must be a new focused record. DCR-001 took three amendments on 2026-10-09 (its closure status, a void impact-report checkbox, and the register its open-issues row names) and now has 161 lines, so two slots remain. Two other open tickets, 4ad2c177 and 7a5b478b, describe defects in the same table and section, so spending one slot on each would exhaust the cap. The /reconcile-docs command filed this on 2026-09-20, and an independent reviewer narrowed it to a stale spelling rather than a missed re-sync. While it stays open the harm is small, because the correct names sit in the same record, but the table is the part a reviewer scans when tracing what a change touched. This is type 1 because the intended targets are not in doubt and the amendment route is open. Done means DCR-001 carries a dated note resolving the row to the three AD files, without editing the row itself.

### Options

- Append one amendment covering this row alone (proposed by reopen): add '## Amendment (<date>, naming note)' to DCR-001 stating that the Impacted artifacts row 'docs/records/0019-…/0020-…/0021-…' means AD-0019, AD-0020 and AD-0021, as the Classification section and index.yaml already say. Smallest change; uses the fourth of five amendment slots, leaving one for the two sibling tickets.
- Append one combined amendment for all three open findings on this table (proposed by reopen): resolve this row, the docs/records/README.md row (ticket 4ad2c177) and the three-digit open-issues (OI) id spelling (ticket 7a5b478b) in a single dated section. Uses one slot instead of up to three and keeps the last slot free, at the cost of waiting until all three findings are confirmed.
- Close without an edit (proposed by reopen): treat the Classification section and the index.yaml mentions: link as sufficient disambiguation. No change and no slot spent; the dead spelling stays in the table for readers who do not look elsewhere in the record.

### Evidence

- docs/records/DCR-001-in-flight-gap-remediation.md Impacted artifacts row: '| `docs/records/0019-…/0020-…/0021-…` | New ADRs |'
- same record, Classification: '`AD-0019-unrar-process-wide-mutex.md`', '`AD-0020-additive-modification-options-extension.md`', '`AD-0021-per-entry-creation-progress.md`'
- ls docs/records/ | grep -c '^0019' -> 0
- docs/records/redirects.yaml: docs/architecture/decisions/0019-unrar-process-wide-mutex.md -> AD-0019-unrar-process-wide-mutex.md; docs/decisions/0019-r0003-raw-format-verification-and-entry-name-normalization.md -> MADR-0019-r0003-...
- docs/records/index.yaml DCR-001 entry: 'mentions: [AD-0019, AD-0020, AD-0021]'
- DCR-001 amendments added by commits 7dcbbc5, 858f9e5, 6bab013 (2026-10-09); none addresses this row
- docs/records/README.md: 'A record at five ## Amendment sections, or over 400 lines, takes no further amendment.'
- TicGit tickets e9fe0f07-c9c5-4a93-9c53-93aaaa716a81, 4ad2c177, 7a5b478b


## Point DCR-001's 'index entries' row at the real record catalogue instead of the records README

- **Type:** 2
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:4ad2c177-cc80-40d5-8bb0-a2f49329a5d9
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Design change record DCR-001 lists, among the files it changed, 'docs/records/README.md' as the place where index entries for three new architecture decisions (AD-0019, AD-0020 and AD-0021) were added. That README holds no per-record index at all. The entries live in docs/records/index.md, the human-readable list, and docs/records/index.yaml, the authoritative catalogue. A reader following the row finds nothing.

### Background

DCR-001, 'In-flight gap remediation', is the project's first design change record, a record of a change made to an approved design. It was written on 2026-04-13 and closed on 2026-04-14. Its 'Impacted artifacts' table lists every file the change touched. When it was written, decision records lived in docs/architecture/decisions/, and that directory's README.md was the index, so the row read 'docs/architecture/decisions/README.md'. On 2026-07-23 four record stores were consolidated into docs/records/. The migration rewrote paths inside records mechanically (docs/records/README.md says 'only IDs/paths were changed by the 2026-07-23 migration'), and the old README path became docs/records/README.md. But the index did not move into that README. The new README explains the record types and rules, and the per-record list went to index.md and index.yaml. So the rewritten row now names the one file in the store that holds no entries. Records are content-immutable: a body is corrected only by appending a dated '## Amendment' section, and a record with five amendments or over 400 lines takes no more. On 2026-10-09 three amendments were added to DCR-001. One of them (commit 6bab013) fixed exactly this kind of migration slip for another row in the same table, the one naming the open-issues register, but left this row alone. DCR-001 now has three amendments and two slots left. A sibling ticket, e9fe0f07, reports that the row directly above uses pre-consolidation numeric filenames for the same three records. The reconcile-docs run of 2026-09-20 filed this finding after an independent reviewer re-checked it. The practical harm is small: a reader can find the entries by searching index.md. But the record misdirects, and the cap makes each correction cost a slot. It is type 2 because the fix needs someone to decide whether this slip deserves an amendment at all and, if so, whether to spend the slot together with e9fe0f07. Done means a reader of DCR-001 is told, by an amendment or by a store-wide note, where the AD-0019 to AD-0021 index entries really are.

### Options

Option A — amend DCR-001 once for both rows (source for the route: the 2026-10-09 amendment in commit 6bab013, which corrected the open-issues row the same way). Append one dated amendment saying that the 'docs/records/README.md' row should be read as docs/records/index.md and docs/records/index.yaml, and that the 'docs/records/0019-…/0020-…/0021-…' row (ticket e9fe0f07) should be read as the AD-0019, AD-0020 and AD-0021 files. Effort is small, the edit is precise and additive, and no new record is needed. The cost is one of DCR-001's two remaining amendment slots, leaving one before the cap. Doing the two tickets separately would use both slots. Option B — one general note (proposed by reopen). Add a paragraph to docs/records/README.md saying that paths in records written before 2026-07-23 were rewritten mechanically, and that a rewritten path to a store README means the catalogue (index.md and index.yaml). No record is touched and the note covers any other record with the same slip. It is less precise, though: DCR-001's row stays wrong in place, and the reader must know to look at the README. Option C — leave it (proposed by reopen). The table is a historical inventory of a closed change, and the index entries are easy to find. It costs nothing, but the finding will likely be re-filed by later reconcile passes unless the decision is written down. Question for the owner: should DCR-001's migration-rewritten paths be corrected by an amendment that uses one of its two remaining slots (A), by a store-wide note (B), or not at all (C)?

### Evidence

- docs/records/DCR-001-in-flight-gap-remediation.md, Impacted artifacts: '| `docs/records/README.md` | Index entries for ADRs 0019–0021 |'
- docs/records/README.md: no line matches 0019, 0020 or 0021 and no '- [AD-' entry; it says index.yaml 'is the authoritative machine-readable catalogue'
- docs/records/index.md: '- [AD-0019](AD-0019-unrar-process-wide-mutex.md)', '- [AD-0020](...)', '- [AD-0021](...)'; docs/records/index.yaml: '  - id: AD-0019', '  - id: AD-0020', '  - id: AD-0021'
- git show 7dda2d8: the row read '| `docs/architecture/decisions/README.md` | Index entries for ADRs 0019–0021 |'
- commit 6bab013 (2026-10-09): DCR-001 amendment 'the open-issues row's register, and the missing OI-0026-004 entry', the same migration-artifact fix applied to another row
- DCR-001: 161 lines, 3 '## Amendment' sections, not pinned in scripts/doc-hygiene.sh
- ticket 4ad2c177; sibling ticket e9fe0f07


## Documentation index says all five footprint-split actions were complete on a date the record itself later corrected

- **Type:** 2
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:b9d85d42-12dd-45b0-8e54-e9959782b147
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The bundle-wide documentation index (docs/index.md) summarises AD-0058, the architecture decision that split the crate's dependencies behind Cargo features, as 'Stage 1 implemented 2026-09-07 (Required Actions 1–5 complete; ...)'. The record's own top-of-body Status line says the same. But the record's last amendment, dated 2026-09-09, says that on 2026-09-07 only half of Required Action 3 had been done: the zip crate was still a mandatory dependency in every build, and it was made optional on 2026-09-09. The index therefore misdates the completion of Stage 1, and the obvious repair, copying the record's shorter frontmatter description into the index, keeps the wrong date while discarding the rest of the summary.

### Background

AD-0058 (an architecture decision record in docs/records/, 'Feature-first footprint split and facade crates') planned to make each archive backend an optional Cargo feature so that a consumer who needs only some formats compiles less code; its Stage 1 carried five Required Actions, numbered actions the record says must all land for the stage to be done. Required Action 3 reads 'Make backend dependencies optional and gate build.rs native probes/builds by the corresponding feature'. A 2026-09-07 amendment recorded Stage 1 as complete, and on 2026-09-08 commit c419c69 propagated that state across 34 documents, writing both the index bullet and the record's head Status line, 'Stage 1 implemented (2026-09-07) — Required Actions 1–5 complete'. On 2026-09-09 an independent review (finding R0002-0059) found that the zip crate carried no optional = true flag, so every build, including the smallest 'read-minimal' profile, still pulled in zip and flate2; the record's fourteenth amendment, titled 'zip was never actually optional — RA 3 was half-done', records the defect and its fix. Neither the index bullet nor the head Status line was revisited, so both still date full completion to 2026-09-07. Records in docs/records/ are content-immutable: corrections are appended as dated Amendment sections, and docs/records/README.md says the head Status line is flipped only when a successor record supersedes the decision. AD-0058 is also over the store's size cap (README: a record at five amendments or over 400 lines takes no further amendment), and scripts/doc-hygiene.sh pins it at 14 amendments and 1,262 lines, shrink-only, so its next correction has to be a new, focused record. The index, by contrast, is not a record, and a 2026-09-20 commit (06424d3) adopted a convention of making index bullets equal their target's frontmatter description, while explicitly refusing to do so where an amendment had falsified the description. AD-0058's description, 'Stage 1 implemented 2026-09-07; Stage 2 (facade crates) parked', carries the same 2026-09-07 date, so mirroring it removes the false 'Required Actions 1–5 complete' parenthetical but keeps the misdating. The /reconcile-docs command filed this on 2026-09-20 and an independent reviewer narrowed but upheld it. While it stays open, a reader of the index believes the dependency split was finished two days earlier than it was, which matters for anyone reconciling build-size or dependency measurements taken between those dates. This is type 2 because the fix depends on which source governs the index bullet when a record's head is contradicted by its own capped-out amendment, and the same question is open more broadly in ticket a275d846. Done means the AD 0058 index bullet no longer says or implies that all five Required Actions were complete on 2026-09-07.

### Options

Write the index bullet from the amendment (proposed by reopen): change the bullet to say Stage 1 landed 2026-09-07 and Required Action 3 was completed 2026-09-09 when zip became optional, keeping the feature, lane and floor figures. One-line edit to docs/index.md, trivially reversible, no record needed; it makes this bullet deliberately differ from AD-0058's frontmatter description, against the 06424d3 mirror convention, and tests/record_citations_test.rs describes docs/index.md as 'a generated mirror of record titles ... regenerated rather than hand-edited', so a later regeneration or mirror pass would overwrite it unless told to skip it.
Mirror the frontmatter description (source: the 06424d3 convention; the ticket calls this the wrong direction): replace the bullet with 'Stage 1 implemented 2026-09-07; Stage 2 (facade crates) parked'. Smallest change and keeps the convention, but it keeps the misdating and deletes the features, lanes and floor summary that the description lacks.
Correct the record's head through a new focused record (source: docs/records/README.md cap rule, 'its next correction is a new focused record, registered in index.yaml with a mentions: link back to the parent'): file a short AD-, MADR- or DCR- record stating that AD-0058's Stage 1 completed on 2026-09-09, register it in docs/records/index.yaml, then point the index bullet at the corrected date. Largest blast radius (new record, catalogue entry, index line) and the most durable, but README says the parent's description and Status line are not rewritten by this route, so the parent's head would still read 2026-09-07.
Leave the bullet and rely on the record's amendment (proposed by reopen): treat the 2026-09-09 amendment as the correction of record and close the ticket with no edit. No effort and no blast radius, but the index keeps a statement the record itself says is wrong.
Question to answer, for the documentation owner: when a record's head is contradicted by its own capped-out amendment, does its docs/index.md bullet follow the amendment, the frontmatter description, or a new correcting record? The answer also governs ticket a275d846.

### Evidence

- docs/index.md AD 0058 bullet: 'Stage 1 implemented 2026-09-07 (Required Actions 1–5 complete; twelve features, six release-gate profile lanes, 577,784-byte read-minimal floor). Stage 2 facade crates parked by the 2026-09-02 owner ruling.'
- docs/records/AD-0058-feature-first-footprint-split-and-facade-crates.md frontmatter description: 'Stage 1 implemented 2026-09-07; Stage 2 (facade crates) parked'
- same record, head Status line: 'Status: Stage 1 implemented (2026-09-07) — Required Actions 1–5 complete; Stage 2 (facade crates) parked by the 2026-09-02 owner ruling.'
- same record, '## Amendment (2026-09-09, `zip` was never actually optional — RA 3 was half-done)': 'The 2026-09-07 amendment recorded Required Actions 1–5 complete. Only the second half of RA 3 was done.'
- commit c419c69 (2026-09-08) wrote both the index bullet and the Status line; commit 5f2b81e (2026-09-09) added the RA 3 correction
- commit 06424d3 (2026-09-20) adopted mirroring index bullets to target descriptions and refused seven where an amendment falsified the description
- scripts/doc-hygiene.sh pin: 'AD-0058-feature-first-footprint-split-and-facade-crates.md 14 1262'
- docs/records/README.md: 'A record at five ## Amendment sections, or over 400 lines, takes no further amendment.'
- tests/record_citations_test.rs waiver for docs/index.md: 'a generated mirror of record titles. The ids inside it are quotations of content-immutable record headings, and it is regenerated rather than hand-edited.'
- ticket b9d85d42 (this item); related ticket a275d846 (the wider index-versus-description question)

---

# Resolved 2026-10-19 — accepted ZIP modification caveats

Ticket `7318f6ca` was promoted from Type 2 using the existing owner ruling, then resolved in `248e862` after the required preservation inventory was checked against code and six modification-fidelity tests passed. The promoted entry below is preserved verbatim.

## Close out the three leftover caveats of ZIP archive modification now that the owner has accepted them

- **Type:** 1
- **Verified:** yes — gated register (indy-review-gate route or approved design baseline); reopen re-confirmed the source still lists it 2026-08-12
- **Sources:** ticgit:7318f6ca-e05a-4d64-8e30-f4efec8113fc, docs/project/stub-manifest.md#DEF-005, docs/project/implementation-slice-checklists.md (Slice 4)
- **First seen:** 2026-08-04
- **Last seen:** 2026-10-19

### Description

Modifying a ZIP archive (adding, removing or replacing entries and committing) had three known gaps recorded as deferral DEF-005: no test at the 4 GiB ZIP64 boundary, no re-encryption of encrypted archives, and no crash-recovery journal. The owner ruled on all three on 2026-09-03 and the stub manifest now shows DEF-005 struck and closed, but the ticket still sits blocked on the original 'needs decision' question and the implementation checklist still shows the item as an open partial box. Separately, the ticket's first acceptance criterion, a list of what a ZIP rewrite preserves checked against the code, is not met: several documents still say directory metadata is reset to defaults, which the code no longer does.

### Background

DEF-005 is a row in `docs/project/stub-manifest.md`, the register of features the project shipped partially or deferred on purpose (each row is a DEF-nnn id with an exit criterion). It covers `commit_changes` for ZIP, the copy-on-write rewrite behind `Archive::modify`: on 2026-04-18 (Workstream D) the archive comment and per-entry compression method began to round-trip, leaving three caveats with the exit criterion "All remaining caveats closed or formally accepted". Ticket 7318f6ca was filed for it on 2026-08-12 and blocked with the question whether the residual is acceptable as shipped or a gap to close before DEF-005 can be struck. The owner answered on 2026-09-03 (ruling 11 in commit 5246582): encrypted-ZIP re-encryption stays rejected, `Archive::modify` refusing encrypted archives up front; journaling is settled by the design, a temporary file plus atomic rename with no journal; and ZIP64 behaviour above 4 GiB is an accepted permanent caveat because multi-GiB fixtures are slow, awkward to keep in a suite and too large to commit. `Limitations.md` section 2 states all three to callers, and the stub manifest marks DEF-005 "~~DEFERRED~~ **Accepted 2026-09-03**" and closed. The ZIP writer does opt into ZIP64 (`needs_zip64` in `src/ffi/zip_writer.rs` returns true for an unknown size or one at the threshold), so the accepted caveat is untested boundary behaviour, not a missing code path. AD-0071 (architecture decision record 0071, which keeps libarchive as the reader for ZIP modification) confirms in its 2026-09-05 amendment that the three caveats are backend-independent, so the separate question in ticket fdd5f381 about which library reads ZIP for modification does not reopen them. Two trackers were never updated after the ruling: the ticket is still blocked with only its 2026-08-12 comment, and the Slice 4 (Modification) section of `docs/project/implementation-slice-checklists.md` still carries an unticked "**Partial:** residual ZIP-modify caveats (DEF-005)" box and the status line "DEF-005 caveats tracked". The ticket's first acceptance criterion also asks for an enumerated preservation list checked against the code, and the existing lists disagree with it: since commit 47b9acf (review finding R0002-0028) a rewrite with `preserve_metadata` keeps directory mtime and mode, yet `README.md`, `docs/API_REFERENCE.md`, `docs/USER_MANUAL.md`, `docs/project/design-baseline.md` and the `preserve_metadata` rustdoc in `src/modification.rs` still say directory metadata uses backend defaults. Encrypted-archive re-encryption is also linked to OI-0081-006 (the open-issues entry for opt-in encrypted archive creation); if that lands, modification of encrypted archives becomes a fresh question rather than part of this one. It stays type 2 only in the narrow sense that someone must say whether the ruling alone closes the ticket or the preservation-list criterion must be met first; done means the ticket closed, the Slice 4 box resolved, and every published preservation list matching the code.

### Options

- **Close on the ruling as it stands** (proposed by reopen). Close ticket 7318f6ca citing the 2026-09-03 ruling and the stub-manifest row; tick the Slice 4 box and restate its status line. Documents only, minutes of effort, no record needed (the ruling is already in the stub manifest and `Limitations.md`). Leaves the ticket's first criterion, and the directory-metadata wording that contradicts the code, unaddressed.
- **Check the preservation list against the code, then close** (source: ticket 7318f6ca acceptance criteria). Walk `src/modification.rs`'s replay and write `Limitations.md` section 2's "Current behavior" / "Current caveats" from it; correct the directory-metadata sentence in README.md, docs/API_REFERENCE.md, docs/USER_MANUAL.md, docs/project/design-baseline.md and the `preserve_metadata` rustdoc; then close the ticket and resolve the Slice 4 box. Small-to-moderate documentation effort across five files plus one doc comment; no record needed; fully reversible.
- **Cover the ZIP64 boundary instead of accepting it** (source: ticket 7318f6ca, "Each item either fixed or recorded as an accepted caveat"). Add an opt-in test that streams a multi-GiB entry through a modify commit and re-reads it, run only when an environment variable is set, as the SC-010 bench does for its 1 GiB lanes. Moderate effort and needs several GiB of scratch space per run; it reverses the 2026-09-03 owner ruling, so it needs the owner's agreement and a stub-manifest note.

Open question for the owner: does the 2026-09-03 ruling close ticket 7318f6ca as it stands, or must the preservation list be checked against the code (or the ZIP64 boundary covered) first?

**Reassessment 2026-10-19 — promoted to Type 1.** The existing 2026-09-03 owner ruling answers the original block. The selected route is the code-checked preservation inventory followed by closure, which meets all acceptance criteria without reopening accepted caveats. Immediate closure would omit criterion 1; new multi-GiB boundary tests would reverse the accepted scope. The earlier decision question above is discharged by this selection.

### Evidence

- docs/project/stub-manifest.md, DEF-005: "~~DEFERRED~~ **Accepted 2026-09-03**" and "**Closed (2026-09-03, owner ruling)** — the three remaining caveats are now *decided* rather than pending"
- commit 5246582 (2026-09-03): "RULING 11 — DEF-005 is struck."; diff touches Limitations.md and docs/project/stub-manifest.md
- Limitations.md section 2: "ZIP64 boundary cases are not covered by dedicated large-fixture tests. **This is an accepted permanent caveat as of 2026-09-03 (owner ruling), not a gap awaiting work.**" and "there is no crash-recovery journal; the operation is temporary-file + atomic-rename based"
- docs/project/implementation-slice-checklists.md, Slice 4: "- [ ] **Partial:** residual ZIP-modify caveats (DEF-005) — ... the open remainder is exactly DEF-005's three caveats" and "**Status:** Shipped for the ZIP/7z scope; DEF-005 caveats tracked"
- ticket 7318f6ca (blocked), only comment 2026-08-12: "Needs decision: Is the residual acceptable as shipped, or a gap to close before the DEF-005 marker can be struck through"
- docs/records/AD-0071-libarchive-owns-zip-modification.md, 2026-09-05 amendment: "DEF-005's three caveats are backend-independent"
- src/ffi/zip_writer.rs: `fn needs_zip64(known_size: Option<u64>) -> bool`, test "unknown size must opt into ZIP64"
- src/modification.rs replay: "// R0002-0028: a retained directory carries mtime and mode like a retained file does" then `add_directory_entry_with_metadata(&entry.path, entry.modified, entry.permissions)` when `preserve`
- src/modification.rs `preserve_metadata` rustdoc: "Retained directory entries are re-emitted with backend-default permissions ... regardless of this flag (R0071-0021)"
- README.md: "directory metadata still uses backend defaults"; same wording in docs/API_REFERENCE.md, docs/USER_MANUAL.md, docs/project/design-baseline.md

# Discharged 2026-10-19 — TLZ coverage and seven documentation corrections

Closed after aaa1e2a and b6040fa. Entry bodies below are preserved verbatim.

## Add an end-to-end test that opens, lists and extracts a real `.tlz` archive

- **Type:** 1
- **Verified:** yes — follow-up a design change record (DCR) calls for; checked undone against the tree on 2026-10-18
- **Sources:** ticgit:4f625fa9-c4c1-4b87-bf45-9c2cd16f0f1f, docs/records/DCR-003-review-0078-lzma-extension-fallback.md (Migration / Follow-up)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`.tlz` is a documented name for an lzma-compressed TAR, and because raw LZMA has no reliable magic bytes the crate opens it purely on the strength of its file extension. No test opens a real `.tlz` file: the existing coverage checks only that the name maps to `TarLzma` and that the modify-side detector accepts a 16-byte placeholder. DCR-003 said full `.tlz` open/list/extract coverage was tracked elsewhere, but the tracker it named closed with `.lzma` and `.tar.lzma` fixtures only. The work is one integration test that drives a genuine `.tlz` archive through the public open, list and extract path.

### Background

DCR-003 (design change record "Extend `Archive::open` extension-fallback set to LZMA / TAR.LZMA", 2026-05-04, Review 0078) widened the post-magic fallback in `ArchiveFormat::detect` from `.tar` and `.iso` to also accept `.lzma`, `.tar.lzma` and `.tlz`, "because raw LZMA streams have no stable short magic marker". Its Migration / Follow-up section says: "full open/list/extract fixtures for `.lzma` / `.tar.lzma` / `.tlz` are tracked in OI-0078-001". OI-0078-001 (an open-issues entry, "Fixture coverage for read-only ZST/LZ4/LZMA formats") was resolved on 2026-07-06 with six fixtures — `test.txt.{zst,lz4,lzma}` and `test.tar.{zst,lz4,lzma}` — and `tests/integration/readonly_codec_formats.rs`; its required actions never named `.tlz`, so the third extension DCR-003 handed it was never covered. A search of `tests/` and `src/` finds `.tlz` in only two tests: `tests/format_compatibility_test.rs` asserts `format_from_extension(Path::new("foo.tlz"))` is `Some(ArchiveFormat::TarLzma)`, and `test_detect_format_from_locked_lzma_family_extension_fallback` in `src/modification/tests.rs` writes 16 bytes of `0xAA` to `magicless.tlz` and checks the modify-path detector's answer. Neither opens a real archive through `Archive::open` or `v2::ReadArchive::open`, so the route from a `.tlz` name through detection, the libarchive backend, listing and extraction is unexercised. The route is reachable and documented: `format_from_extension` in `src/format.rs` maps `name.ends_with(".tar.lzma") || name.ends_with(".tlz")` to `TarLzma`, `ArchiveFormat::TarLzma`'s extensions are `["tar.lzma", "tlz"]`, and the `Archive::open` rustdoc and `manual/reference/user/en/format-support-matrix.md` both list `.tlz`. The `.tar.lzma` fixture already passes the same path end to end in `test_lzma_standalone_and_tar`, so the only untested difference for `.tlz` is the extension routing in front of it. A regression there — the `.tlz` suffix dropped from the fallback list, or the compound check reordered below the bare-extension match — would make `.tlz` files fail to open with no test noticing. It is type 1 because the behaviour is already specified and the fixture to reuse already exists. Done means a test that opens a genuine `.tlz` archive, asserts its format is `TarLzma`, lists the member and extracts the known payload, passing in the default libarchive-enabled lane.

### Options

**Method** (proposed by reopen):
1. In `tests/integration/readonly_codec_formats.rs` (gated `#![cfg(feature = "libarchive")]`), copy the committed `tests/fixtures/test.tar.lzma` to a temporary path named `….tlz` and run the existing `assert_tar_codec` checks against it, expecting `ArchiveFormat::TarLzma`.
2. Run `TMPDIR=<project temp dir> cargo test --test integration_tests readonly_codec_formats -- --test-threads=2` and record the native exit status.
3. Optionally append a dated amendment to DCR-003 (its body is content-immutable) recording that the `.tlz` share of its follow-up is discharged, since OI-0078-001 never covered it.

Two genuine routes for the fixture: copying the `.tar.lzma` fixture at test time, which adds no file and proves the extension alone routes it; or committing a separate `test.tlz` fixture with its generation command in `tests/fixtures/README.md`, which mirrors how OI-0078-001 added the others but duplicates bytes the repository already has. `assert_tar_codec` currently takes a fixture name and resolves it through `common::fixture`, so the copy route needs a small path-taking variant of that helper.

### Evidence

- docs/records/DCR-003-review-0078-lzma-extension-fallback.md: "full open/list/extract fixtures for `.lzma` / `.tar.lzma` / `.tlz` are tracked in OI-0078-001"
- docs/project/open-issues-archive.md OI-0078-001: "six committed fixtures under `tests/fixtures/` (`test.txt.{zst,lz4,lzma}` standalone streams, `test.tar.{zst,lz4,lzma}` single-member ustar tars"
- tests/fixtures/: test.tar.lzma and test.txt.lzma present; no .tlz fixture
- tests/format_compatibility_test.rs: `format_from_extension(Path::new("foo.tlz"))` == `Some(ArchiveFormat::TarLzma)` (name mapping only)
- src/modification/tests.rs test_detect_format_from_locked_lzma_family_extension_fallback: `("magicless.tlz", ArchiveFormat::TarLzma)` over `[0xAAu8; 16]` (detector only)
- tests/integration/readonly_codec_formats.rs test_lzma_standalone_and_tar: `assert_tar_codec("test.tar.lzma", ArchiveFormat::TarLzma)`
- src/format.rs format_from_extension: `if name.ends_with(".tar.lzma") || name.ends_with(".tlz") { return Some(ArchiveFormat::TarLzma); }`
- src/format.rs: `ArchiveFormat::TarLzma => &["tar.lzma", "tlz"]`
- src/archive/facade.rs Archive::open rustdoc: "a narrow extension fallback covers `.tar`, `.iso`, and the raw LZMA family (`.lzma`, `.tar.lzma`, `.tlz`)"
- manual/reference/user/en/format-support-matrix.md: "| `.tar.lzma`, `.tlz` | `TarLzma` |"
- grep of tests/ and src/ for 'tlz': no test calls Archive::open or v2::ReadArchive::open on a .tlz file

## Amend AD-0066 so its verification evidence names tests that exist

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:a24bbe71-93c1-4b1b-8e1c-0610cddb373a
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

AD-0066, the decision to keep repairing unsafe paths inside archives rather than rejecting them, cites an integration test file as proof that the repair behaviour is tested. That file has never existed in the repository. The repair behaviour is in fact tested, but by unit tests inside src/security.rs, so the record needs a dated amendment that points at the real tests.

### Background

When an archive entry's path contains '..', a leading '/', or '.', extracting it naively could write outside the destination directory, which is the classic path-traversal attack. This crate's src/security.rs handles such paths in normalize_entry_components, and by default it repairs them - it drops the unsafe components and writes the entry under the destination - instead of refusing the entry. AD-0066 (an architecture decision record, file docs/records/AD-0066-r0076-sanitize-vs-reject-policy-deferred.md, status active) ratified that 'lossy repair' behaviour as the baseline on 2026-05-01, answering Review 0076's finding R0076-0004, and queued a strict-reject option. Its Verification section offers as evidence that 'tests/integration/path_traversal_extract.rs already exercises the lossy-repair branch and asserts entries land under the destination, never above it'. That file does not exist, git log across every ref finds no commit that ever contained it, and no tracked file anywhere has a similar name. No test outside the crate exercises the repair branch through an extraction either; the one out-of-crate test that names a traversal path, contract_invalid_path_error_for_path_traversal in tests/contract/errors_contract.rs, asks extract_to_memory for a '../../etc/passwd' name and expects a typed refusal, which is a different code path. The behaviour is covered by unit tests compiled into the crate: test_sanitize_path_traversal checks that '../../etc/passwd' lands at destination/etc/passwd, test_sanitize_absolute_path covers a leading slash, and test_reject_unsafe_paths_default_repairs drives the repair policy directly. So the record's substance holds and its locator is false, and the tier it implies (an end-to-end integration test) is not what exists. The reconcile-docs command filed this on 2026-09-14; the record has three amendments (2026-07-22, 2026-08-21 and 2026-09-03), none of which touches this bullet, and no commit has changed the record or src/security.rs since. The same section also promised a strict-reject regression test at tests/integration/strict_path_rejection.rs; the 2026-09-03 amendment says the reject_unsafe_paths flag is now enforced, but that file was never written either, and strict rejection is pinned by the unit test test_reject_unsafe_paths_blocks_unsafe_entries. While this stays open, a reviewer checking the security baseline follows the record to a file that is not there and may conclude the repair behaviour is untested. This is type 1: records in docs/records/ are content-immutable and corrected by dated amendment, AD-0066 is 253 lines with three amendments and so under the five-amendment / 400-line cap, and naming the existing tests needs no decision. Done means AD-0066 carries an amendment that names tests which exist, and every test file the record presents as existing is real.

### Options

Type 1. Append a dated '## Amendment' to AD-0066 that says tests/integration/path_traversal_extract.rs never existed and names the actual witnesses of the lossy-repair branch - the src/security.rs unit tests test_sanitize_path_traversal, test_sanitize_absolute_path and test_reject_unsafe_paths_default_repairs - stating plainly that they are in-crate unit tests, not integration tests (source: ticket a24bbe71, route 2). In the same amendment, record that the strict-reject regression test the Verification section promised as tests/integration/strict_path_rejection.rs was not written as a file, and that strict rejection is pinned by the unit test test_reject_unsafe_paths_blocks_unsafe_entries (proposed by reopen). A second, independent route is to add tests/integration/path_traversal_extract.rs: build an archive with a '../../etc/passwd' entry, extract it to a scratch directory under the default policy, and assert the file lands inside the destination; wire it into tests/integration/mod.rs (source: ticket a24bbe71, route 1). The two differ in cost and in what they prove - the amendment is a documentation change that makes the record true about today's coverage, the new test adds end-to-end coverage through the extraction pipeline - and neither has to be chosen before the other; doing the test alone would still leave the record's 'already exercises' claim having been false, which only an amendment can say.

### Evidence

- docs/records/AD-0066-r0076-sanitize-vs-reject-policy-deferred.md, '## Verification': '`tests/integration/path_traversal_extract.rs` already exercises the lossy-repair branch and asserts entries land *under* the destination, never above it.'
- Same section: 'v0.4 work will add a strict-reject regression test (`tests/integration/strict_path_rejection.rs`) when the flag lands.'
- ls tests/integration/path_traversal_extract.rs -> 'No such file or directory'; git log --all --oneline -- tests/integration/path_traversal_extract.rs -> 0 commits; the same for tests/integration/strict_path_rejection.rs.
- src/security.rs: 'fn normalize_entry_components(entry_path: &str, policy: UnsafePathPolicy) -> Result<PathBuf>'
- src/security.rs unit test test_sanitize_path_traversal: 'sanitize_entry_path("../../etc/passwd", &dest)' asserted equal to 'dest.join("etc/passwd")'
- src/security.rs unit tests test_sanitize_absolute_path, test_reject_unsafe_paths_default_repairs, test_reject_unsafe_paths_blocks_unsafe_entries.
- tests/contract/errors_contract.rs, contract_invalid_path_error_for_path_traversal: extract_to_memory("../../etc/passwd") must return OperationBlocked naming extract_to_memory
- AD-0066 amendment (2026-09-03): '`reject_unsafe_paths` is enforced.'
- docs/records/README.md caps: five amendments or 400 lines; AD-0066 has 253 lines and three amendments.
- ticket a24bbe71 (reconcile-docs finding, 2026-09-14)

## Amend MADR-0015 so it stops naming open_at_offset as the blocker for confirmed SFX detection

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:4c1f76ab-78f4-4922-8c47-e925dea2a594
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

MADR-0015, the decision record listing three ways the self-extracting-archive detector could confirm a payload rather than only call it probable, says the first and main way is blocked on the ability to open an archive at a byte offset. That ability shipped on 2026-04-18. A later amendment, dated 2026-07-22, repeated the blocker as current. The patterns really are still unimplemented; only the reason the record gives for waiting is false, and a dated amendment is needed to say so.

### Background

SFX means a self-extracting archive: an executable stub with an archive payload appended, which this crate's detector in src/sfx/ recognises. The detector reports a tri-state verdict, SfxConfidence, whose values are NotSfx, Probable and Confirmed; today the production pipeline only ever returns NotSfx or Probable. MADR-0015 (a Markdown architecture decision record, file docs/records/MADR-0015-r0002-sfx-confirmed-detection-patterns.md, status active) documents three patterns that would justify Confirmed. Pattern 1, which the record calls the canonical one, is to open the archive backend at the detected payload offset and list at least one entry, and the record body says it 'is blocked on DEF-001 (open_at_offset)'. DEF-001 is the stub-manifest entry for opening an archive at an offset inside a larger file, and docs/project/stub-manifest.md shows it closed on 2026-04-18. The code confirms it: Archive::open_at_offset(path, offset) is public in src/archive/facade.rs, and since later tickets ZIP, RAR and 7z payloads are even read in place without a copy. The detector's entry point, detect_sfx, takes a file path, so a path-and-offset open is exactly what a Pattern 1 implementation would call. The body was written on 2026-04-16, two days before DEF-001 closed, so its sentence was true when written; records here are content-immutable, so it stays. The problem is the amendment dated 2026-07-22 (from review item R0081 I3, which replaced a floating-point confidence with the enum): it says implementation 'remains deferred (still blocked on open_at_offset for Pattern 1)', three months after that blocker was gone. The reconcile-docs command filed this on 2026-09-14 and no commit has touched the record since. Other documents - the API reference, the schema notes and the rustdoc in src/sfx/result.rs - say the patterns are deferred without naming a blocker, so only MADR-0015 carries the false reason. While it stands, anyone planning the confirmed-detection work is told to wait for something that already exists, and may not start work that has no prerequisite left. This is type 1: the fact is settled by code and manifest, and docs/records/README.md fixes the channel, because a record with fewer than five amendments and under 400 lines takes a dated amendment rather than a new record. Done means MADR-0015 carries a new dated amendment that records DEF-001's closure and states that the patterns are deferred for want of implementation, with the deferral itself unchanged.

### Options

Type 1. Append a dated '## Amendment (2026-MM-DD, ...)' section to MADR-0015 that (1) records DEF-001 closed on 2026-04-18 and names Archive::open_at_offset as the shipped capability Pattern 1 needs; (2) states that the confirmed-detection patterns remain deferred because nobody has implemented them, not because a capability is missing; (3) leaves the body and the 2026-07-22 amendment untouched, as the content-immutability rule requires (source: ticket 4c1f76ab, route 'if the code is right'). MADR-0015 is 98 lines with one amendment, well under the five-amendment / 400-line cap in docs/records/README.md, so the alternative of a new focused record is not the rule's branch here. The same amendment may also note that Pattern 1's backend list still names piz, a ZIP reader removed by DCR-009 (a design change record; the zip crate is the only ZIP backend now), so a future implementer is not sent to a dependency that no longer exists (proposed by reopen). The other route - that Pattern 1 really is blocked on an offset-open the shipped API cannot provide - is ruled out by the evidence: detect_sfx works on a path and open_at_offset takes exactly a path and an offset.

### Evidence

- docs/records/MADR-0015-r0002-sfx-confirmed-detection-patterns.md, Pattern 1: 'This is the canonical confirmation path and is blocked on **DEF-001** (`open_at_offset`).'
- Same record, '## Amendment (2026-07-22, R0081 I3)': 'Implementation of the confirmed-detection patterns remains **deferred** (still blocked on `open_at_offset` for Pattern 1)'
- docs/project/stub-manifest.md, DEF-001 status cell: '**Closed 2026-04-18** (Workstream C of pre-v0.1 gap closure)'
- src/archive/facade.rs: 'pub fn open_at_offset(path: impl AsRef<Path>, offset: u64) -> Result<Self> {'
- src/sfx/detection.rs: 'pub fn detect_sfx<P: AsRef<Path>>(path: P) -> Result<SfxDetectionResult>'
- src/sfx/result.rs: 'Today the production pipeline never returns a [`Confirmed`](SfxConfidence::Confirmed) result'
- docs/records/README.md: 'A record at five `## Amendment` sections, or over 400 lines, takes no further amendment.' MADR-0015 has 98 lines and one amendment.
- TicGit ticket 4c1f76ab (reconcile-docs finding, 2026-09-14).

## Correct the capability matrix's claim that an encrypted SFX payload always stages to a temporary copy

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:1082b0b1-26fc-40b9-a841-e57239f8e2f7
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The capability matrix says that when a self-extracting archive's payload is encrypted, the library always copies the payload to a temporary file, even for the formats it can otherwise read in place. Since 2026-09-10 that is no longer always true: if the archive was opened in place and the password is supplied at extraction time, the library reopens the payload at its offset with the password and copies nothing. Opening the outer file with open_encrypted still copies. The bullet needs to say which case does which.

### Background

SFX means a self-extracting archive, an executable stub with an archive payload appended; 'staging' is this crate's term for copying that payload into a temporary file so a backend can open it as an ordinary archive. Since tickets in August and September 2026, ZIP, RAR and 7z payloads are instead opened in place - the backend reads from the payload's byte offset inside the original file - when the outer file has an executable extension and a few other conditions hold. docs/CAPABILITY_MATRIX.md, which declares itself canonical over the README, the crate rustdoc and Limitations.md, lists the conditions for in-place opening and includes the bullet 'An encrypted payload always stages, even for the three formats that otherwise open in place, and under the built-in 16 GiB ceiling rather than any caller limit'. That was true when the matrix was written on 2026-09-05: extracting from an in-place handle with a password reopened the outer file through Archive::open_encrypted, whose SFX fallback stages the payload under the default 16 GiB ceiling of AD 0040 (the architecture decision record that set the SFX payload-size ceiling). Commit be3903f on 2026-09-10 (ticket 32ae28fe, offset-aware encrypted reopen) changed reopen_with_password_if_set in src/extraction.rs so that, when the handle carries an in-place payload offset, it first calls try_reopen_in_place_with_password, which opens the payload at that offset with the password and stages nothing. Only if that declines does it fall back to the old staging reopen, so no input that worked before stops working. The regression test tests/integration/sfx_in_place_encrypted_reopen.rs pins the new behaviour; it places the payload more than one mebibyte into the stub, beyond the detector's scan reach, so the extraction can only succeed through the offset reopen, and it passes on the current tree. Archive::open_encrypted called directly on the outer SFX file still always stages, through open_sfx_payload_for_encrypted with the default ceiling, and the user manual already says so accurately. So the matrix's universal 'always' is wrong for one common route - open in place, then extract with a password in ExtractionOptions - while the ceiling remark is still right for the routes that do stage. The reconcile-docs command filed this on 2026-09-14; be3903f did not touch the matrix, and the only commit to the matrix since 2026-09-08 is 4c0705c of 2026-10-18, which rewrote its volume-set paragraphs and left this bullet as quoted. No other document repeats the 'always stages' wording, so the fix does not need to propagate, though the README and Limitations.md should be checked when editing. While it stands, a caller handling multi-gigabyte encrypted installers is told to budget temp space that the in-place-then-extract route does not use, and may pick open_encrypted, which does stage, believing there is no difference. This is type 1 because the code, its passing test and the closed ticket settle the behaviour, and the change is one bullet in a document that is not a record. Done means the bullet states both cases and nothing in the matrix claims encryption always forces a copy.

### Options

Type 1. Replace the bullet with a conditional statement: an encrypted ZIP, RAR or 7z payload that was opened in place is reopened at its offset with the password when extraction supplies one through ExtractionOptions, with no copy; Archive::open_encrypted on the outer SFX file, and any offset reopen that declines, still stage the payload under the built-in 16 GiB ceiling (AD 0040) rather than a caller limit (source: ticket 1082b0b1, route 2, extended by reopen to name open_encrypted's behaviour explicitly). While editing, grep the README, Limitations.md and the manual for the same claim; the current tree has none, and the manual's open_encrypted sentence is already correct (proposed by reopen). Reverting the offset-aware reopen to make 'always' true again is ruled out by the evidence: it would undo a closed fix (ticket 32ae28fe) that restores the in-place saving and makes payloads beyond the detector's one-mebibyte scan reach extractable with a password, and would need a design record first (source: ticket 1082b0b1, route 1).

### Evidence

- docs/CAPABILITY_MATRIX.md, SFX section: '- **An encrypted payload always stages**, even for the three formats that otherwise open in place, and under the built-in 16 GiB ceiling rather than any caller limit.'
- src/extraction.rs, reopen_with_password_if_set: 'if let Some(offset) = handle.in_place_payload_offset() && let Some(reopened) = ArchiveState::try_reopen_in_place_with_password(handle.path(), offset, pw.as_str())?'
- src/archive.rs, rustdoc on the in-place password reopen: 'Reopen an in-place payload with a password, without staging'
- src/archive.rs, open_sfx_payload_for_encrypted: 'Stage an SFX payload to a tempfile and open it via [`Archive::open_encrypted`]' using DEFAULT_SFX_PAYLOAD_CAP.
- Commit be3903f (2026-09-10) 'fix(sfx): reopen an in-place handle at its offset when a password is supplied' - does not touch docs/CAPABILITY_MATRIX.md.
- Commit 4c0705c (2026-10-18) edits docs/CAPABILITY_MATRIX.md's volume-set paragraphs only; the 'always stages' bullet is unchanged.
- tests/integration/sfx_in_place_encrypted_reopen.rs; cargo test --test integration_tests sfx_in_place_encrypted_reopen -- --test-threads=2 on 2026-10-18: 3 passed, 0 failed, exit 0 (run twice, by the drafter and the second reader).
- manual/reference/user/en/options-and-defaults.md: 'The `open_encrypted` fallback stages every SFX payload, ZIP, RAR and 7z included.'
- ticket 32ae28fe (closed): 'Offset-aware encrypted reopen, so a password-bearing extraction stops re-staging an in-place handle'; ticket 1082b0b1 (reconcile-docs finding, 2026-09-14).

## Correct the out-of-date SFX open risk note in the effort-and-risk architecture document

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:aa5a825b-e4fe-4b25-8d8f-0a180cb8b664
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The effort-and-risk document's section on self-extracting archive (SFX) detection still says, in the present tense, that opening an archive embedded at a byte offset always copies the embedded payload into a temporary file first, and that opening it in place is a future goal. This was true once but is not any more. Three lines above, the same section says ZIP, RAR and 7z payloads are opened where they lie, without a copy. The debt table at the bottom of the file says the same, and so does the code. A reader who stops at the risk note will think every SFX open needs as much free temporary space as the payload is large.

### Background

The file is docs/architecture/effort-and-risk.md, a hand-maintained architecture document with frontmatter 'status: active'. It lists the project's implementation slices in dependency order, each with a status and risk notes. Its banner says the slices are retrospective and that the risk notes 'reflect actual outcomes', so it claims to be current rather than frozen at a date. The block concerned is 'Slice 6: SFX Detection (Phase 7)'; the reconcile-docs ticket that reported it called it Slice 4 by mistake. An SFX is an executable stub (a small program) with an archive appended to it, and Archive::open_at_offset is the public method that opens the archive starting at a given byte offset inside such a file. Originally it copied everything after the offset into a temporary file and opened that copy, subject to a 16 GiB ceiling set by architecture decision AD-0040. Design change record DCR-015 (a record of a change to the design, kept under docs/records/) replaced the copy for three formats. ZIP and RAR find their own start inside the larger file, and 7z is read through a PayloadWindow, a view that makes the payload's first byte look like byte zero. Only payloads handled by libarchive, the C library behind the tar family, still get copied. DCR-015's 2026-09-05 amendment made that remaining copy a deliberate decision rather than a gap, and the code in src/archive.rs (try_open_in_place) carries the same ruling in a comment. The September 2026 reconciliation commit 5b42c55 rewrote this block's Status line and the debt table row to match, but missed the risk note, which still carries text from April 2026. The risk note also cites IG-005-01, a legacy 'ignored finding' record titled 'SFX open_at_offset unimplemented', which docs/records/index.yaml now marks archived. While the note stands, the document contradicts itself, and anyone budgeting disk space or planning work from the risk notes gets the old picture. This is type 1 because every authority already agrees and only the prose lags behind. Done means the risk note describes in-place opening for ZIP, RAR and 7z and decided staging for libarchive, and no longer presents in-place opening as a future target.

### Options

Method (proposed by reopen): rewrite the single risk-note bullet in the Slice 6 block of docs/architecture/effort-and-risk.md so that it agrees with the block's own Status line. It should say that ZIP, RAR and 7z payloads open in place per DCR-015, and that libarchive-backed payloads stage a tempfile copy under the AD-0040 16 GiB ceiling by decision (DCR-015's 2026-09-05 amendment). Then decide what to do with the IG-005-01 citation: drop it, or say that the record is archived, since an archived 'unimplemented' finding is no longer a live deferral. In the same edit, reword the 'Suggested Resolution' cell of the debt-table row 'libarchive-backed open_at_offset still stages a tempfile copy'. It currently proposes 'Add an offset-aware open for the libarchive backend', which the 2026-09-05 amendment rules out as pending work. Name the decision instead, and say the copy can be reconsidered if its cost becomes real. Nothing calls for a new record: the document is not a record, and the ruling it must reflect is already recorded in DCR-015. Adding a fifth amendment to DCR-015 is not available anyway, because it is over the 400-line cap and pinned in scripts/doc-hygiene.sh, and nothing in DCR-015 needs correcting. The alternative of keeping the old wording behind the retrospective banner does not hold up. The banner promises the risk notes reflect actual outcomes, and the reconciliation pass already edited this block.

### Evidence

- docs/architecture/effort-and-risk.md, Slice 6 risk note: '`open_at_offset` currently copies the payload tail to a tempfile before handing off to the backend; true in-place offset-aware opening remains the architectural target — IG-005-01'
- docs/architecture/effort-and-risk.md, Slice 6 Status line: 'Archive::open_at_offset() opens ZIP, RAR and 7z payloads **in place** (DCR-015 ...). The tempfile slice with the 16 GiB ceiling (AD 0040) is now the fallback'
- docs/architecture/effort-and-risk.md, debt table row: 'libarchive-backed `open_at_offset` still stages a tempfile copy ... | Add an offset-aware open for the libarchive backend, the one remaining staging path'
- docs/architecture/effort-and-risk.md banner: 'Retrospective — all slices landed with tracked gaps; risk notes reflect actual outcomes.'
- src/archive/facade.rs: 'pub fn open_at_offset(path: impl AsRef<Path>, offset: u64) -> Result<Self>'; src/archive.rs, try_open_in_place: ZIP, RAR and 7z arms, then '// That is DECIDED, not pending (DCR-015 amendment 2026-09-05).'
- docs/records/DCR-015-in-place-offset-opens-for-rar-and-sevenz.md, '## Amendment (2026-09-05, the libarchive arm is decided, not deferred)'; 487 lines, four amendments, pinned in scripts/doc-hygiene.sh
- docs/records/index.yaml: IG-005-01 'SFX open_at_offset unimplemented', status: archived
- git: risk-note line last carried by 2c7f349 (2026-08-20); file last changed by 727b4eb (2026-09-05); Status line and debt row written by 5b42c55 (2026-09-03)
- ticket aa5a825b

## Fix the stub-detection code comment that still promises unknown stubs reach the archive-signature scan

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:b1b775ce-d555-4b90-b2eb-36c021c58a21
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

A code comment in the SFX stub classifier says an unrecognised executable header is classified as 'Unknown' so that later 'unknown-stub handling' can run in Stage 2, the archive-signature scan. The only caller does the opposite. It treats an Unknown classification as 'not an SFX' and returns before Stage 2 starts. The comment describes behaviour that was deliberately removed, and it sits where a maintainer would look when deciding what Unknown is for.

### Background

SFX here means a self-extracting archive: an executable stub (a Windows PE program, a Linux ELF or macOS Mach-O binary, or a shell script) with an archive appended. The crate's detector, detect_sfx in src/sfx/detection.rs, works in stages. Stage 1 classifies the first 4 KiB as a stub type with StubType::detect in src/sfx/stub_types.rs, and Stage 2 scans up to 1 MiB for archive signatures. In an earlier design, recorded as the since-resolved open issue OI-0027-001 ('Unknown-stub SFX scanning behavior'), an unrecognised stub still went on to the signature scan. Review finding R0070-0076, applied in August 2026, reversed that. Arbitrary binaries that happened to contain archive magic bytes were being reported as SFX, so detect_sfx now returns 'not an SFX' as soon as the stub is Unknown. A unit test, test_detect_sfx_unknown_stub_with_zip_payload_is_rejected, builds an unrecognised header followed by a ZIP signature and asserts it is not reported as an SFX. Review finding R0079-0010 later rewrote StubType::detect to classify executables from header bytes only. The comment it added ends with the pre-R0070-0076 rationale that Unknown exists 'so unknown-stub handling can run in Stage 2'. The reconcile-docs run on 2026-09-14 reported this together with the same stale wording in docs/project/intake.md; the intake row was corrected on 2026-10-09 (commit 9a27f0a), but the source comment was not. While it stays, the comment invites someone to 'restore' a fall-through to Stage 2 and reopen the false-positive class that R0070-0076 closed. This is type 1: the behaviour is settled and tested, and the fix is to the comment only. Done means the comment describes what the caller actually does with Unknown.

### Options

Method (proposed by reopen): edit only the closing sentence of the R0079-0010 comment block inside StubType::detect in src/sfx/stub_types.rs. It should say that unrecognised headers map to StubType::Unknown and that detect_sfx rejects Unknown before the Stage 2 signature scan, citing R0070-0076. It may point at test_detect_sfx_unknown_stub_with_zip_payload_is_rejected as the pin. The ticket also names a second route: treat the comment as correct and let Unknown reach Stage 2. That is a behaviour change, not a documentation fix. It would retire the pinning test, reopen the false-positive class R0070-0076 closed, and need a design record first. Nothing in the repository argues for it, so it is not a competing option for this item. No document needs to change, because docs/project/intake.md is already corrected.

### Evidence

- src/sfx/stub_types.rs, StubType::detect comment: 'Anything unrecognized // maps to StubType::Unknown so unknown-stub handling can run in // Stage 2.'
- src/sfx/detection.rs, detect_sfx: 'Unknown stubs are rejected before Stage 2 signature scanning; only recognized native/script stubs proceed to archive-signature checks.'
- src/sfx/detection.rs, R0070-0076 guard: 'if stub_type == StubType::Unknown { return Ok(SfxDetectionResult::not_sfx()); }'
- src/sfx/detection.rs test test_detect_sfx_unknown_stub_with_zip_payload_is_rejected: 'unknown-stub payload should not be classified as SFX (R0070-0076)'
- docs/project/intake.md row SCN-SFX-08: 'Superseded 2026-08-16 (R0070-0076): an Unknown stub is rejected at Stage 1' (commit 9a27f0a, 2026-10-09)
- ticket b1b775ce

## Module map says the extraction module owns no types, but it defines the crate-internal ValidatedSource token

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:53d8201a-6306-4f6e-a7e6-101056b9c8b3
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/implementation/module-map.md` is the design-phase table of which source module owns which structural pieces. Its row for `src/extraction.rs` says the module has "no owned types". In fact `src/extraction.rs` defines `ValidatedSource<'a>`, a crate-private (`pub(crate)`) token type, and two active architecture decision records place the type there. The row has to name the type.

### Background

The module map (`docs/implementation/module-map.md`) is one of the repository's design-phase documents. Its table has a column headed "Owns Entities / DTOs / Repos / Caches / Config" that says which module owns which types. The row for `src/extraction.rs`, the module that runs extraction across the format backends, fills that column with "(no owned types — orchestrates backends)". That has been wrong for the whole of the current history: `src/extraction.rs` defines `pub(crate) struct ValidatedSource<'a>`, and the struct and the row both arrived in the same repository-reconstruction commit, 2c7f349 of 2026-08-20. `ValidatedSource` is a token that internal callers must hold before they call the single-entry extraction helpers. It is the type-level gate in front of the older `_unchecked` helpers, which carried their safety condition only in a doc comment and which stay as crate-private forwarding helpers (`extract_to_stream_unchecked` is still in `src/extraction.rs`). It was introduced by architecture decision record (AD) AD-0055, "ValidatedSource token replaces _unchecked extraction". That record's Decision Outcome says to "introduce ValidatedSource<'a> in src/extraction.rs", and its 2026-08-04 amendment repeats the location. AD-0053, the record that set the baseline for that architectural pass, also says "ValidatedSource lives in src/extraction.rs" in the D3 bullet of its own 2026-08-04 amendment. Both records are catalogued `active` in `docs/records/index.yaml`, the authoritative record catalogue. They agree with the code on where the type lives, so the module map is the only stale side. The map lists crate-private types elsewhere: the `src/archive.rs` row names `ArchiveState` marked `pub(crate)`, and the `src/write_namespace.rs` row names the crate-private `NamespaceTracker`. Visibility is therefore no reason to leave the token out. The finding was filed on 2026-09-20 by `reconcile-docs`, a documentation-coherence command, and an independent reviewer upheld it. A re-check on 2026-10-18 found the row unchanged. The only later commit to the map was 3c943a5 (2026-10-09), which rewrote the archive rows and did not touch this one. While the row is wrong, a contributor looking for the token, or deciding where a new extraction type belongs, is told that the module owns nothing. Any ownership check that compares the module map against the records will also keep flagging the row. This is type 1 (ready): code and records agree, nothing needs deciding, and the edit is one table cell. A related fact is outside this item. Both records say the token wraps `&Archive`, but since the 2026-09-10 facade split the code wraps `&ArchiveState`. That drift is in the records, which are never edited in place and take dated amendments instead; it is not in the module map. The item is done when the `src/extraction.rs` row names `ValidatedSource` and no longer says the module owns no types.

### Options

Type 1 method (proposed by reopen; route from ticket 53d8201a's resolution routes, document side stale): (1) Run `grep -nE '^\s*(pub(\(crate\))? )?(struct|enum|trait) ' src/extraction.rs` and set aside matches inside the `#[cfg(test)]` modules. Today the only remaining type is `ValidatedSource`. (2) Replace the row's Owns cell with the type list, written the way the `src/archive.rs` row writes `ArchiveState`, e.g. "`ValidatedSource<'a>` (`pub(crate)` — the validated-extraction token, AD-0055)". Leave the Responsibility cell as it is. (3) Do not describe the wrapped field in the cell. That keeps the cell independent of the separate `&Archive`/`&ArchiveState` record drift. Editing the records instead is ruled out because they match the code. Moving the struct out of `src/extraction.rs` is also ruled out: it would reverse AD-0055's placement and would need a design change record (DCR) for no stated reason.

### Evidence

- docs/implementation/module-map.md, src/extraction.rs row: '(no owned types — orchestrates backends)' (git blame 2c7f349, 2026-08-20)
- src/extraction.rs: 'pub(crate) struct ValidatedSource<'a> { archive: &'a ArchiveState }' (outside #[cfg(test)]); 'pub(crate) fn extract_to_stream_unchecked' is still present as a forwarding helper
- docs/records/AD-0055-r0068-d3-validated-source-token.md Decision Outcome: 'ACCEPT: introduce `ValidatedSource<'a>` in `src/extraction.rs`'
- docs/records/AD-0055-r0068-d3-validated-source-token.md, Amendment (2026-08-04): '`ValidatedSource<'a>` (`src/extraction.rs`) stores only ...'; body: 'The `_unchecked` variants stay as forwarding helpers during the migration window'
- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md, D3 bullet of the 2026-08-04 amendment: '`ValidatedSource` lives in `src/extraction.rs`'
- docs/records/index.yaml: AD-0055 and AD-0053 both status: active
- docs/implementation/module-map.md, src/write_namespace.rs row lists the crate-private NamespaceTracker; src/archive.rs row lists ArchiveState (pub(crate))
- git log -- docs/implementation/module-map.md: the only commit since filing is 3c943a5 (2026-10-09), which rewrote the archive rows and left this one alone
- ticket 53d8201a

## Stop the API reference presenting CompressionOptions' fields, split_size included, as public

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:9af70b15-b7cb-4b35-90ab-009e1cc6d114
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The hand-written API reference prints the CompressionOptions struct - the options bag passed when creating an archive - with all five fields marked pub, as if a caller could read or assign them. Since commit db66e9f (2026-09-10), the encapsulation change the rustdoc labels as the 0.5.0 break (the crate's manifest still reads 0.4.0 and the CHANGELOG's Unreleased section says the next release will be 0.5.0), every one of those fields is visible only inside the crate, so code written from the reference fails to compile. The ticket names split_size, the field reserved for splitting an archive into volumes; it is the clearest case because the reference never mentions its replacement accessor, but the same is true of the other four fields.

### Background

docs/API_REFERENCE.md is the hand-maintained reference for the crate's public API, published with the repository. Its CompressionOptions section shows the struct as '#[non_exhaustive] pub struct CompressionOptions' with the fields 'pub format', 'pub level', 'pub password', 'pub split_size' and 'pub progress'. In src/options.rs all five fields are declared pub(crate), meaning code outside the crate cannot read or assign them; an attempt fails with Rust compile error E0616 (private field). The change was made by commit db66e9f on 2026-09-10, titled 'demote the eight encapsulated structs' fields, and prove it from outside the crate', which closed open issue OI-0076-005 - the encapsulation work item for these option and entry types. The field rustdoc labels the change 'Becomes non-pub in 0.5.0': that is the version the CHANGELOG's Unreleased section says the next release will be, while Cargo.toml still reads 0.4.0, so the demotion is in the tree today but no release carries it yet. That commit also edited docs/API_REFERENCE.md in 18 lines, mostly examples, but left this struct block alone; git blame still dates four of its field lines to 2026-04-14. For split_size the gap is sharpest: the reference never mentions the read accessor CompressionOptions::split_size(), and the field's rustdoc says 'No setter replaces it', because DEF-002 - the deferral of split-archive creation - makes any Some value invalid for every format. A reader following the reference would write opts.split_size = Some(n) expecting the documented runtime OperationBlocked refusal, and get a compile error instead. The other four fields have public replacements the reference only partly documents: format(), level(), password_ref() and has_progress() to read, and with_level(), password(), with_progress() and with_boxed_progress() to set. The repository's encapsulation probe, scripts/encapsulation-probe.sh, compiles field access from a dependent crate to prove demotions, but for this type it only probes format and level, so it does not witness split_size. The reconcile-docs command filed this on 2026-09-14; the two later commits to the reference did not touch the block. A broader sweep filed the same defect for five sibling struct blocks in the same document (ExtractionOptions, ArchiveEntry, ModificationOptions, FileAttributes and StreamChecksum) as open ticket afff68e3, which has no CompressionOptions item, so this ticket is the one that covers this block. This is type 1 because the code is the authority by a landed, closed decision and the reference only has to follow it. Done means the CompressionOptions section shows no public fields and documents how each value is set and read.

### Options

Type 1, with two equivalent presentations. Either keep a struct block but render the fields without pub (or with pub(crate) and a note that they are not accessible), or drop the field list and replace it with the constructors (for_writable, try_new), builders (with_level, password, with_progress, with_boxed_progress) and accessors (format, level, split_size, password_ref, has_progress) the type actually exposes (source: ticket 9af70b15, route 2, widened from split_size to all five fields by reopen). Whichever presentation is chosen should match how the sibling struct blocks are fixed under ticket afff68e3, so the reference treats encapsulated types one way; doing this block in the same change as those items avoids two styles (proposed by reopen). For split_size specifically, say that it reads through split_size(), that no setter exists, and why (DEF-002). Restoring pub on the field is ruled out: it would reverse OI-0076-005 and db66e9f and would need a design record first (source: ticket 9af70b15, route 1).

### Evidence

- docs/API_REFERENCE.md, '#### `CompressionOptions`': 'pub format: ArchiveFormat,' 'pub level: CompressionLevel,' 'pub password: Option<Password>,' 'pub split_size: Option<u64>,' 'pub progress: Option<Box<dyn ProgressCallback>>,'
- src/options.rs, CompressionOptions: 'pub(crate) format', 'pub(crate) level', 'pub(crate) password', 'pub(crate) split_size: Option<u64>,', 'pub(crate) progress'
- src/options.rs, split_size rustdoc: '**Becomes non-`pub` in 0.5.0** (OI-0076-005), read through [`Self::split_size`](method@Self::split_size). No setter replaces it'
- src/options.rs: 'pub fn split_size(&self) -> Option<u64>'
- Cargo.toml: 'version = "0.4.0"'; CHANGELOG.md '## [Unreleased]': 'This will be 0.5.0, and the bump is forced.'
- Commit db66e9f (2026-09-10) 'feat(api)!: demote the eight encapsulated structs' fields, and prove it from outside the crate' - changes all five fields to pub(crate); edits docs/API_REFERENCE.md in 18 lines elsewhere.
- git blame on the struct block in docs/API_REFERENCE.md: f94fdbe (2026-04-14) for format, level, split_size and progress.
- scripts/encapsulation-probe.sh: CompressionOptions probes only 'CompressionOptions::format write|E0616' and 'CompressionOptions::level read|E0616'.
- ticket afff68e3 (open; 20 verified API reference drifts covering ExtractionOptions, ArchiveEntry, ModificationOptions, FileAttributes, StreamChecksum, not the CompressionOptions block)
- ticket 9af70b15 (reconcile-docs finding, 2026-09-14)

# Discharged 2026-10-19 — configured test scratch and eleven documentation corrections

Closed after a0be7c9, 5832513, 73ea9fc, 2652554 and f98f8c6. Entry bodies below are preserved verbatim. A separate gate-preparation ticket, b35214eb-f830-47e8-8d69-44811864b3fc, was filed and resolved in df8431d to replace three fixed sanitizer-test directories with owned temporary directories; it was completed before entering this live register.

## Bring the Slice 4 (modification) checklist's DEF-005 box and status line into line with DEF-005's 2026-09-03 closure

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/project/implementation-slice-checklists.md, docs/project/stub-manifest.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:71c27bae-dc36-4961-9ad2-b9219a8096a3, docs/project/implementation-slice-checklists.md (Slice 4 last box), docs/project/stub-manifest.md#DEF-005 (Closed 2026-09-03)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The modification slice in `docs/project/implementation-slice-checklists.md` still ends with an unticked box saying the "open remainder" is DEF-005's three ZIP-modify caveats, and the slice status still reads "DEF-005 caveats tracked". The stub manifest closed DEF-005 on 2026-09-03 by owner ruling: each caveat is now decided rather than pending, which is what DEF-005's own exit criterion asked for. The checklist is the last project tracker still presenting that remainder as open work, and the fix is to annotate the box and status line with the closure and tick the box.

### Background

The implementation slice checklists track, per slice, the done-criteria for each group of mandatory scenarios; Slice 4 covers modification (SCN-MOD-01 through SCN-MOD-04, scenario ids from `docs/project/intake.md`). Its last box reads "- [ ] **Partial:** residual ZIP-modify caveats (DEF-005) — … the open remainder is exactly DEF-005's three caveats: ZIP64 >4 GiB boundary coverage, encrypted-ZIP re-encryption (rejected; couples to OI-0081-006), and crash-recovery journaling", and the slice's status line reads "Shipped for the ZIP/7z scope; DEF-005 caveats tracked". DEF-005 is a row in `docs/project/stub-manifest.md`, the register of deferrals (DEF-nnn); its exit condition is "All remaining caveats closed or formally accepted" and its status is "Closed (2026-09-03, owner ruling)". The ruling decided all three: ZIP64 above 4 GiB is accepted as a permanent caveat, encrypted-ZIP re-encryption stays rejected, and crash-recovery journaling is settled by the tempfile + atomic-rename design. `Limitations.md` §2 already carries the result for users ("This is an accepted permanent caveat as of 2026-09-03 (owner ruling), not a gap awaiting work"; "there is no crash-recovery journal"). The same closure was propagated to `docs/project/phase-state.yaml`, `docs/project/status.md` and `docs/project/implementation-impact-report.md` in commit af4caf0 under ticket 243762e3, whose closing comment named this checklist as a fifth locus it deliberately left alone because no ticket covered it. That comment framed ticking the box as "a judgement about 'accepted permanent caveat' counting as done"; DEF-005's own exit criterion answers it, because "formally accepted" is one of the two ways the criterion is met. The file already shows both house styles: a never-shipped capability is struck and left unticked with a dated correction ("Password encryption for ZIP"), while resolved items are ticked with a dated "Resolved" annotation. Ticket 7318f6ca, "Residual ZIP-modify caveats (DEF-005)", is still open in state `blocked` with a "Needs decision" comment from 2026-08-12 that the 2026-09-03 ruling has since answered; it names this box as one of its sources, but it is not this item's ticket. While the box stays unticked, the checklist tells a reader the modification slice has open work that the manifest, the status page and the public limitations all call decided. It is type 1 because the decision exists and is recorded; only the transcription is missing. Done means the box is ticked with a dated note citing the 2026-09-03 ruling and the manifest row, and the status line no longer says the caveats are tracked as open.

### Options

**Method** (proposed by reopen):
1. Re-read the DEF-005 row in `docs/project/stub-manifest.md` and `Limitations.md` §2 so the annotation quotes their current wording.
2. Tick the Slice 4 box and append a dated note in the file's existing "Resolved" style: closed 2026-09-03 by owner ruling; ZIP64 above 4 GiB accepted as a permanent caveat, encrypted-ZIP re-encryption rejected, journaling settled by tempfile + atomic rename; see the manifest's DEF-005 row and `Limitations.md` §2. Keep the original text rather than deleting it.
3. Change the status line from "DEF-005 caveats tracked" to say the caveats are accepted and documented.
4. Run `bash scripts/doc-hygiene.sh`.

A second shape exists in the same file — strike the box text and leave it unticked, as the never-shipped ZIP password item is. It fits less well here: that pattern marks a capability that was never built, whereas DEF-005 met its own exit criterion. Either shape removes the contradiction; ticking matches the manifest's "Closed".

Ticket 7318f6ca's state is a separate matter for whoever owns that ticket.

### Evidence

- docs/project/implementation-slice-checklists.md Slice 4: "- [ ] **Partial:** residual ZIP-modify caveats (DEF-005) — no scenarios are ignore-gated anymore … the open remainder is exactly DEF-005's three caveats"
- docs/project/implementation-slice-checklists.md Slice 4: "**Status:** Shipped for the ZIP/7z scope; DEF-005 caveats tracked"
- docs/project/stub-manifest.md DEF-005: "All remaining caveats closed or formally accepted" | "**Closed (2026-09-03, owner ruling)**"
- Limitations.md §2: "This is an accepted permanent caveat as of 2026-09-03 (owner ruling), not a gap awaiting work."
- docs/project/status.md: "**DEF-005 struck 2026-09-03 (owner ruling):** its three remaining caveats are decided rather than pending"
- docs/project/implementation-impact-report.md DEF-005 row: "**Closed 2026-09-03 (owner ruling)**"
- commit af4caf0 (2026-10-09, DEF-005 closure propagated to phase-state, status, IIR-001)
- commit 5246582 (2026-09-03, "RULING 11 — DEF-005 is struck")
- ticket 243762e3 (resolved; closing comment names this checklist box as an untouched fifth locus)
- ticket 7318f6ca (open, state blocked; lists this box among its sources)
- docs/project/implementation-slice-checklists.md Slice 3: "- [ ] ~~Password encryption for ZIP~~ — **Corrected 2026-10-09 …" (strike-and-leave-unticked precedent)

## CAPABILITY_MATRIX says RAR creation is unreachable "because the Windows build is broken", which its own Windows section calls unknown

- **Type:** 1
- **Sources:** ticgit:6e1faa30-9943-4c5b-8207-7511bcdc097b
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The RAR/RAR5 creation bullet in `docs/CAPABILITY_MATRIX.md` says the Windows-only `external::RarCreator` "is not reachable today because the Windows build is broken". It ends with "RAR creation currently works on no platform." The same file's Windows section is more careful. It says only the default feature set is known not to compile. Every reduced set, including the libarchive-free set that contains `external-rar-create`, is "unknown rather than known-broken", and the lane that would check it has never been run. The bullet turns that unknown into a stated cause and claims a negative result that was never recorded.

### Background

`docs/CAPABILITY_MATRIX.md` (added in `727b4eb`, 2026-09-05) is the per-format, per-platform capability reference, and it says of itself: "This file is the canonical answer. Where it disagrees with README, the crate rustdoc, or `Limitations.md`, this file is right and the other should be fixed." The overstatement was found on 2026-10-09 while verifying ticket 50809641, where this sentence had been read as evidence that the capability does not exist at all; that ticket was resolved by separating the shipped code path from the out-of-scope capability, and this sentence conflates them a third way. `external::RarCreator` shells out to a licensed WinRAR `rar.exe` and is compiled only under `#[cfg(all(target_os = "windows", feature = "external-rar-create"))]` in `src/lib.rs`; in `Cargo.toml`, `external-rar-create = ["create"]` pulls in no libarchive. The Windows section names two causes of the default-set failure — the `libc::_open_osfhandle` / `libc::_close` spelling in `src/ffi/libarchive_wrapper/writer.rs` (ticket 0fa86dc7) and missing link directives for `archive.lib` — and says both now live inside the `libarchive` feature, "so a build that omits `libarchive` reaches neither". The known breakage is therefore in code the RarCreator configuration does not compile, and whether that configuration builds is simply unrecorded. The release gate's `check-windows-cfg` lane in `scripts/release-gate.sh` checks exactly `read,zip-read,create,zip-write,external-rar-create`, but it is owner-invoked only under the 2026-09-01 hold on Windows work. Other open items already mark that code as unverified rather than broken: `src/external/rar.rs` is compiled by nothing on the macOS host (the residual of ticket a5b31ffe, a Type 3 backlog entry), and its test module has never compiled (ticket 883f0f6a). The same overstatement appears twice more: the file's own "Known documentation defects" list says "RAR creation is reachable on no platform", and `README.md`'s Build Requirements says "the Windows build does not currently compile, so that lane is not reachable today either" (item root-front-door-8 of ticket b9346da8). Because the file claims precedence over README and the rustdoc, its wording spreads, and a reader takes a known failure where none is on record. Running the probe is non-macOS engineering that waits for the owner's call; correcting the sentence does not, which is why this is Type 1. Done means the RarCreator sentence says the path is unverified on Windows and absent by design everywhere else, names the `check-windows-cfg` lane as what would settle it, and "RAR creation currently works on no platform" is either qualified or backed by a recorded result.

### Options

**Method (source: ticket):** rewrite the end of the RAR/RAR5 bullet in the Create section to match the Windows section's wording. The path should read as unverified on Windows, absent by design on every other platform, and settled by the owner-invoked `check-windows-cfg` lane. Qualify "works on no platform" the same way. In the same change, correct the duplicate in the file's "Known documentation defects" list; that item also opens by quoting README as saying RAR creation "continues to work" on Windows, wording README no longer carries, so its premise needs restating as well. README's current sentence ("the Windows build does not currently compile, so that lane is not reachable today either") is the same overstatement, filed as root-front-door-8 in ticket b9346da8, so do README's copy in the same pass and have the two front-door documents say the same thing. One docs commit.

**The other genuine route (source: ticket's closing note):** the owner runs `scripts/release-gate.sh --with-windows-check`, and the sentence then states the recorded result, whether broken or building. Facts: this gives a stronger statement than "unverified", but only the owner may trigger it under the 2026-09-01 hold. An agent must not run the probe "to be sure", and the wording correction does not depend on it.

### Evidence

- docs/CAPABILITY_MATRIX.md — RAR/RAR5 create bullet: "is not reachable today because the Windows build is broken**. RAR creation currently works on no platform."
- docs/CAPABILITY_MATRIX.md — Windows section: "No *other* Windows configuration has a recorded compile result either, so a reduced build is unknown rather than known-broken. The gate's `check-windows-cfg` lane now probes a libarchive-free set (`read,zip-read,create,zip-write,external-rar-create`), but it is owner-invoked only and has not been run."
- docs/CAPABILITY_MATRIX.md — "so a build that omits `libarchive` reaches neither"
- docs/CAPABILITY_MATRIX.md — "## Known documentation defects": "The Windows build does not compile in its default feature set, so RAR creation is reachable on no platform."
- docs/CAPABILITY_MATRIX.md — "This file is the canonical answer."
- src/lib.rs — `#[cfg(all(target_os = "windows", feature = "external-rar-create"))]`
- Cargo.toml — `external-rar-create = ["create"]`
- scripts/release-gate.sh — `--with-windows-check   add the Windows cfg-compile lane (L6). OWNER-INVOKED ONLY`
- README.md — "the Windows build does not currently compile, so that lane is not reachable today either"
- ticket 50809641 (resolved), ticket 0fa86dc7 (open, Windows build), ticket a5b31ffe (resolved, residual in backlog), ticket 883f0f6a (open), ticket b9346da8 (open, README copy)

## Finish MADR-0029's scratch-path sweep: one parser fixture and the manual-snippet harness still name the owner's scratch volume

- **Type:** 1
- **Sources:** ticgit:fd373b78-81ff-4243-bd07-a937498adb85
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

MADR-0029's 2026-07-20 owner reversal says committed source no longer hardcodes the machine-specific `/Volumes/Temp/claude` scratch path. It also says both TOML-parser fixtures in `tests/common/config.rs` were re-pointed to `/example/archive-tmp`. In the tree, one of those fixtures, `test_parse_config_toml_matches_shipped_layout`, still uses `/Volumes/Temp/claude` in its input and its assertion. Separately, `tests/manual_snippets.rs` builds its scratch directory under a hardcoded `/Volumes/Temp/claude` root and creates it with `fs::create_dir_all`. The fixture is a sweep that was never finished. The harness was added after the record, so it needs either to use the shared helper or to be named in the record as an exception.

### Background

MADR-0029 is a Markdown Architectural Decision Record (MADR) under `docs/records/` that originally rejected a portability sweep over hardcoded scratch paths; its `## Amendment (2026-07-20, owner reversal)` reverses that rejection because Windows, macOS and Linux became first-class platforms, and `docs/records/index.yaml` now catalogues it `status: superseded`. The reversal's premise is that "Tests must pass on a clean checkout of any of the three without the operator first creating a machine-specific scratch directory", and its point is that "the committed source no longer bakes in that path". It routed fifteen live scratch paths through `tests/common/mod.rs::temp_test_dir()`, which resolves `UNIFIED_ARCHIVE_TEMP_DIR`, then the untracked machine-local `.unified-archive.toml`, then `std::env::temp_dir()`, and it scrubbed six more occurrences, including "2 TOML-parser fixtures re-pointed to a neutral example path (`/example/archive-tmp`)". In `tests/common/config.rs` one fixture does use `/example/archive-tmp`, but `test_parse_config_toml_matches_shipped_layout` still feeds `temp_dir = "/Volumes/Temp/claude"` and asserts `Some(PathBuf::from("/Volumes/Temp/claude"))`. That fixture exercises only the parser and never touches the filesystem, so re-pointing it changes no behaviour, which is the reasoning the record already gives for its sibling. `tests/manual_snippets.rs` type-checks the Rust snippets in `manual/` against the built crate; its two tests that shell out to `rustc` (`checked_snippets_type_check` and `broken_snippet_fixture_is_rejected`) are `#[ignore]`d and create the scratch directory through the `prepare()` helper they share, while the file's other tests run on every `cargo test`, and since commit `f6f72ee` (2026-10-15, ticket 3783d441) the ignored pair runs as release-gate lane L5b `manual-snippets` in `scripts/release-gate.sh`, the script the owner runs on each platform as this project's definition of CI (continuous integration) under AD-0070 (an architecture decision record). When the ticket was filed on 2026-10-09 the harness held a `SCRATCH` constant set to `/Volumes/Temp/claude/ua-manual-snippets`; `f6f72ee` replaced it with a `scratch()` function that joins `/Volumes/Temp/claude`, the checkout directory's name and `manual-snippets`, so the shape changed but the hardcoded root did not. The file's module docs state this as deliberate policy: "Scratch files go under `/Volumes/Temp/claude/<checkout dir>/`, never `/tmp`, never `$TMPDIR`". Because the lane is now part of the release gate, a host without that path — for example a Linux machine, where an ordinary account cannot create a top-level `/Volumes` — must create it before the lane can pass, which is the situation the reversal's premise rules out; this has not been run off macOS, since non-macOS work waits on the owner. The record was accurate about the harness when written, because the harness postdates the 2026-07-20 amendment. MADR-0029 is 210 lines with three amendments, the latest from ticket 4da59590 on 2026-10-09, so it is under the cap and can still take an amendment if the exception route is chosen. It is Type 1: the record's own premise settles the fixture, and the acceptance criteria name both legal routes for the harness. Done means both parser fixtures use the neutral path or the record says why one does not, the harness's scratch root comes from the helper or is named in a dated MADR-0029 amendment, and `cargo test --test manual_conformance -- --test-threads=2` and the config parser tests pass.

### Options

**Fixture (source: ticket):** in `tests/common/config.rs`, change `test_parse_config_toml_matches_shipped_layout`'s input line and assertion to `/example/archive-tmp`, in a test-only commit of its own. The tree then matches what MADR-0029 already says, so no amendment is needed.

**Harness — two genuine routes, kept in a separate commit from the fixture (the ticket asks that the two not be folded together):**
- **Route the root through the shared resolver (source: ticket).** Replace the hardcoded `Path::new("/Volumes/Temp/claude")` in `scratch()` with the configured temp root. Facts: the file currently pulls in only `common/manual_pages.rs` via `#[path]`, so it would also need `common/config.rs` (or `common/mod.rs`). `temp_test_dir()` creates a fresh directory on every call, while the harness writes `control.rs` and `batch.rs` and expects them to share one directory, so the root has to be resolved once per run. On the owner's machine `.unified-archive.toml` or `TMPDIR=/Volumes/Temp/claude/Unified-Archiver` keeps the files on the scratch volume. The module docs need rewording. No record change is needed.
- **Name the harness as an exception (source: ticket).** Keep the code and add a dated amendment to MADR-0029 saying this `--ignored` harness writes under `/Volumes/Temp/claude` on purpose. Facts: no code change. But this carves an exception out of the owner's own reversal premise, and the harness now runs in a release-gate lane on every platform the owner gates. So taking this route is the owner's call, not an agent's.

### Evidence

- docs/records/MADR-0029-r0060-reject-scratch-path-portability-sweep.md — "`tests/common/config.rs` — 2 TOML-parser fixtures re-pointed to a neutral example path (`/example/archive-tmp`)"; "the committed source no longer bakes in that path"; 210 lines, 3 `## Amendment` sections
- tests/common/config.rs — `test_parse_config_toml_matches_shipped_layout`: `"temp_dir = \"/Volumes/Temp/claude\"\n"` and `Some(PathBuf::from("/Volumes/Temp/claude"))`
- tests/manual_snippets.rs — `fn scratch() -> PathBuf { ... Path::new("/Volumes/Temp/claude").join(project).join("manual-snippets") }` and `fs::create_dir_all(&dir)`
- tests/manual_snippets.rs module doc — "Scratch files go under `/Volumes/Temp/claude/<checkout dir>/`, never `/tmp`, never `$TMPDIR`"
- scripts/release-gate.sh — lane L5b: `run_lane manual-snippets bash -c 'cargo build && cargo test --test manual_snippets -- --ignored --test-threads=2'`
- commit f6f72ee (2026-10-15) — replaced `const SCRATCH: &str = "/Volumes/Temp/claude/ua-manual-snippets"` with `scratch()`
- tests/common/mod.rs — `pub fn temp_test_dir()` using `config::temp_dir()` with `std::env::temp_dir()` fallback
- ticket 4da59590 (resolved) — the MADR-0029 lifecycle ticket; ticket 3783d441 (resolved) — wired the snippet lane into the gate

## Intake marks the large-dataset creation scenario resolved, but only its progress half was resolved; bounded memory during creation is unverified

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:2ca41c98-7530-478d-9786-83bc9ca855d0
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

In the intake document, the row for SCN-CRE-04, the scenario where an archive is created from a very large dataset, expects two things: bounded memory use, and per-entry progress reports. The row is stamped "Resolved (OI-025-003, AD 0021)", but those two citations resolved only the progress reports. Every other scope document says bounded memory during creation has never been verified, and intake has no note of that gap. The stamp also sits in the `Critical?` column, which is defined to hold only Yes or No.

### Background

`docs/project/intake.md` is the retroactive intake record. Its scenario table gives each mandatory scenario identifier (SCN-…) a trigger, an expected output, and a `Critical?` flag. For SCN-CRE-04, "Create from large dataset", the trigger is "10GB+ data + callback" and the expected output is "Bounded memory usage, per-entry progress with total=None". In place of a flag, the row carries "Resolved (OI-025-003, AD 0021)". OI-025-003 (canonical form OI-0025-003) is an open-issues entry whose creation-progress half was resolved on 2026-04-13, once the creation progress callback was wired, and which was closed on 2026-04-14 under design change record DCR-001. AD-0021 is the architecture decision record that chose per-entry rather than per-byte progress. Neither says anything about memory, apart from AD-0021 noting that per-byte progress would cost extra memory traffic. The scenario matrix (`docs/architecture/scenario-matrix.md`) words the same scenario as "Per-entry progress invoked during creation with total=None (OI-025-003 resolved, AD 0021); bounded memory unverified for creation path". The scope document `docs/architecture/mvp-scope.md` says "Bounded-memory behavior for ZIP/TAR creation has not been independently verified via benchmarks". Intake's own "Definition of working" sentence limits its bounded-memory target (under 100 MB for 10 GB+ archives) to libarchive-backed extraction. The test suite agrees. The memory-oriented tests measure extraction. The libarchive write test checks how often progress is reported and that allocation can fail cleanly; it does not measure peak memory. On 2026-10-09 the `Critical?` column was given a legend: Yes means the scenario is core-verified or has a critical negative path. SCN-CRE-04 is the only one of the 27 rows that holds neither Yes nor No, and the scenario matrix and the design baseline both give it No for both flags. The `reconcile-docs` documentation-coherence command filed this on 2026-09-20, and an independent reviewer narrowed the claim to the overstated stamp and the missing gap note. A 2026-10-18 re-check found the row unchanged. A sibling ticket, 224b1071, fixes a copy of the old "SCN-CRE-04 is deferred" sentence in `skeleton-plan.md` and cautions against calling SCN-CRE-04 fully shipped, which is the same boundary. While the stamp stands, a reader of intake will believe large-dataset creation has been shown to run in bounded memory, and nobody will be prompted to measure it. This is type 1 (ready): the facts are agreed in three documents and the column has a definition, so the row only has to repeat them. Done means the row has a Yes/No flag, says plainly which half is resolved and which is unverified, and intake records creation-path bounded memory as a tracked gap.

### Options

Type 1 method (proposed by reopen; ticket 2ca41c98 routes it to the implementation track as a document-side fix). (1) Set the SCN-CRE-04 `Critical?` cell to the value the 2026-10-09 legend produces: "No", since the scenario matrix has Core Verification No and Critical Negative Path No. The legend defines only Yes and No, so the resolution note cannot stay in that column. (2) Annotate the Expected Output cell in the file's dated style. The per-entry progress with total=None is resolved (OI-025-003, AD-0021). Bounded memory for the creation path is unverified, as the scenario matrix and mvp-scope say. (3) Add the creation-path gap to the "Definition of working" sentence that already limits bounded memory to libarchive-backed extraction, so the gap is visible outside the table too. Steps (2) and (3) can land in either order. Separately, someone may file an implementation ticket to measure peak memory during large ZIP and TAR creation. That would let a later pass mark the half verified, but this documentation item does not need it to close.

### Evidence

- docs/project/intake.md, SCN-CRE-04 row: '| SCN-CRE-04 | Create from large dataset | 10GB+ data + callback | Bounded memory usage, per-entry progress with `total=None` | Resolved (OI-025-003, AD 0021) |'
- docs/project/intake.md, Critical? legend (adopted 2026-10-09, commit 9a27f0a): Yes corresponds to 'Core Verification? or Critical Negative Path?'
- docs/project/intake.md, Definition of working: 'Bounded memory streaming (target: <100MB for 10GB+ archives) applies only to libarchive-backed extraction paths'
- docs/architecture/scenario-matrix.md, SCN-CRE-04 row: 'bounded memory unverified for creation path'
- docs/architecture/mvp-scope.md: 'Bounded-memory behavior for ZIP/TAR creation has not been independently verified via benchmarks.'
- docs/architecture/verification-matrix.md, SCN-CRE-04 row: 'Covered (per-entry granularity)' via tests/creation_progress_test.rs
- docs/records/AD-0021-per-entry-creation-progress.md (per-entry progress decision; no memory guarantee)
- TicGit tickets 2ca41c98 (this item) and 224b1071 (sibling skeleton-plan fix that names the same boundary)

## Intake promises readable file names for every encrypted archive opened without a password; header-encrypted archives cannot meet that

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:8a85076f-ab49-4a0a-9486-727a1486ebac
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The intake document's row for the encrypted-metadata inspection scenario (SCN-INS-02) says that opening any encrypted archive without a password still gives the caller filenames and metadata. That is true only when the entry data is encrypted and the headers are not. When the headers themselves are encrypted, as with RAR5 `-hp` and sometimes 7z `-mhe`, the library cannot list the archive without the password and returns a password error. The scenario matrix already says so. The intake row still makes the unconditional promise.

### Background

`docs/project/intake.md` is the retroactive intake record. Its "Mandatory MVP Scenarios" table gives each scenario identifier (SCN-…) a trigger and an expected output. For SCN-INS-02, "Inspect password-protected archive metadata", the trigger is "Encrypted archive without password" and the expected output is "Filenames and metadata accessible; content protected", with no exception. `docs/architecture/scenario-matrix.md` maps scenarios to modules and backends. Its SCN-INS-02 row was narrowed on 2026-04-14 (commit f94fdbe) to say that standard ZIP and RAR encryption leave names readable, that "RAR5 with header encryption: metadata listing requires the password (returns ArchiveError::Password)", that 7z header encryption may also block listing, and that the behaviour is "not a universal guarantee". Intake was never brought in line. The `reconcile-docs` documentation-coherence command filed the contradiction on 2026-09-20, and an independent reviewer upheld it. A 2026-10-18 re-check found both rows unchanged. A probe run of the crate's `inspect_archive` example against the header-encrypted fixture `tests/fixtures/test_encrypted.rar` printed "Failed to list files: Password error: Password required". Against the data-only fixture `test_encrypted_data.rar` it listed the entry. The public rustdoc of `Archive::is_encrypted` describes the same limit: header-encrypted archives "refuse to surface a listing without the password". So the code and the scenario matrix agree, and intake is the stale side. This is a property of the formats, not an implementation gap: in a header-encrypted archive the file names are themselves ciphertext. The filing ticket routed the fix through the design track and asked for a human ruling. But both 2026-10-09 passes (commits 9a27f0a and 32c59a8) narrowed other intake rows in place, on the ground that governing text or code settled one side. That makes this type 1 (ready). The open question of which scope document outranks which (ticket dabd1403, deferred by the owner) does not block it, because the code decides the fact. While the row stands, a reader taking intake as the requirement will expect listing to work on any encrypted archive and will treat the password error as a defect. Done means the intake row states the header-encryption exception the scenario matrix states, with the original wording kept visible under a dated note.

### Options

Two textual routes exist, and either can go first. (A) Narrow the Expected Output cell in place (proposed by reopen; annotation style from the same table's SCN-SFX-08 and SCN-INS-04 rows and from commits 9a27f0a / 32c59a8). Strike the old text through and append a dated "Narrowed" note that repeats the scenario matrix: names and metadata are listable without a password under data-only ZIP and RAR encryption, RAR5 header encryption returns `ArchiveError::Password` on listing, and 7z header encryption may also block listing. (B) Narrow the Trigger/Input cell instead (proposed by reopen). Change it to an archive whose entry data, not headers, is encrypted, keep the expected output as it is, and add one sentence saying header-encrypted archives fall outside this scenario's guarantee. The difference: (A) keeps intake's scenario as broad as the scenario matrix's, which covers both encryption modes under one identifier, while (B) narrows what intake's scenario covers. Under (B) the scenario matrix still describes the header-encrypted case under the same identifier. Ruled out: changing the code so header-encrypted archives list without the password, because the names are encrypted. Also ruled out: a design change record (DCR), because no design decision changes; the scenario matrix has described this behaviour since 2026-04-14 (source: ticket 8a85076f resolution routes, document side stale).

### Evidence

- docs/project/intake.md, Mandatory MVP Scenarios table: '| SCN-INS-02 | Inspect password-protected archive metadata | Encrypted archive without password | Filenames and metadata accessible; content protected | Yes |'
- docs/architecture/scenario-matrix.md, SCN-INS-02 row: 'RAR5 with header encryption: metadata listing requires the password (returns `ArchiveError::Password`). 7z: header encryption may also block metadata listing. Behavior is format- and encryption-mode-specific, not a universal guarantee.'
- Commit f94fdbe (2026-04-14) introduced the scenario-matrix narrowing; intake's row was never updated
- Probe 2026-10-18: cargo run --example inspect_archive -- tests/fixtures/test_encrypted.rar -> 'Failed to list files: Password error: Password required'
- Probe 2026-10-18: cargo run --example inspect_archive -- tests/fixtures/test_encrypted_data.rar -> lists test_file.txt
- src/archive/facade.rs, Archive::is_encrypted rustdoc: 'Header-encrypted archives (e.g. 7z with -mhe, RAR with -hp) refuse to surface a listing without the password'
- Precedent for narrowing intake in place: commits 9a27f0a and 32c59a8 (2026-10-09)
- ticket 8a85076f (this item); ticket dabd1403 (scope-precedence ruling, deferred by the owner on 2026-10-09; not a blocker here)

## Make AD-0005's summary say that its batch-parallel extraction claim was partly superseded

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:f5f64187-b097-4605-9509-4c9d0fc93074
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Architecture decision AD-0005, 'Per-Entry Reopen for Parallel Extraction', is summarised everywhere by the single word 'Accepted': in its frontmatter description, in the status line at the top of its body, and in the docs/index.md entry that mirrors the description. Its own 2026-07-20 amendment says the core mechanism its decision describes, running extraction in parallel with the rayon library for batches of four or more files, was never adopted, and that this part is superseded by AD-0029. A reader who sees only the summary has no hint that the record's headline decision is partly withdrawn. The neighbouring record AD-0004, which is in the same position with respect to AD-0065, says so on every summary surface.

### Background

AD-0005 is one of the project's earliest architecture decision records, kept under docs/records/. It recorded that the library would reopen the archive for each extraction task and run batches of four or more files in parallel with rayon, a Rust parallelism library. That mechanism never shipped. rayon is not a dependency, the library starts no threads of its own, and parallel extraction is the caller's job, done by opening one handle per thread. The 2026-07-20 amendment appended to the record says all of this. It names AD-0029, the redesign around the extract_some() selective-extraction call, as superseding the batch-parallelism part, and says the rest of the record stands. Records under docs/records/ are content-immutable and change through dated amendments. But their frontmatter description and, where present, their top-of-body 'Status:' line are summary surfaces, which earlier batches have updated in place. The 2026-08-05 batch that worked through section B of the 2026-07-19 decision review did exactly that for AD-0004, writing 'superseded in part by AD 0065' into its description and its Status line. AD-0005 was not part of that batch, so its summary still reads 'Accepted'. docs/records/README.md defines three lifecycle values in docs/records/index.yaml (active, superseded, archived) and has no partial state. Both records are correctly 'active', and the two status fields the README distinguishes agree, so the README is not broken. The defect is that the human-readable summary understates the record, and docs/index.md copies that understatement. The reconcile-docs run of 2026-09-20 filed it after an independent reviewer re-checked every cited line, and nothing has changed in either record since. It is type 1 because the precedent and the amendment already exist, so the edit needs no new decision or record. Done means AD-0005's summary names the partial supersession and the index shows it.

### Options

Method (source: the AD-0004 precedent set by the 2026-08-05 decision-review section B batch). First, rewrite AD-0005's frontmatter 'description:' to say the record is accepted but superseded in part by AD-0029. It should name what was superseded (the internal rayon batch parallelism, never adopted) and what stands (Send but not Sync handles, caller-driven parallelism through per-thread reopen). Second, copy that description into the AD-0005 entry in docs/index.md, whose summaries mirror the description. Two genuine variants exist for the body's 'Status: Accepted' line, and neither has to be settled first. One is to update it the way AD-0004's was updated, since docs/records/README.md records that the 2026-08-05 and 2026-08-07 batches updated existing Status lines as trust-marker surfaces. The other is to leave the body untouched and rely on the frontmatter and the amendment, which avoids any edit below the frontmatter. No index.yaml change is called for. 'active' is the correct lifecycle value for a ruling that still mostly governs, and the README offers no partial state. Adding a 'mentions:' link between AD-0005 and AD-0029 is possible, but no convention asks for one outside the new-focused-record rule, so it is not part of done. No new amendment is needed, because the 2026-07-20 amendment already carries the substance. AD-0005 is far under the amendment cap in any case.

### Evidence

- docs/records/AD-0005-per-entry-reopen-for-parallel-extraction.md frontmatter: 'description: "Accepted"'; body: 'Status: Accepted'
- docs/records/AD-0005-per-entry-reopen-for-parallel-extraction.md '## Amendment (2026-07-20)': 'The batch-parallelism claim in the Decision Outcome is therefore **superseded in part by AD 0029** (extract_some() redesign)'
- docs/records/AD-0004-entry-metadata-caching.md description: 'Accepted; superseded in part by AD 0065 / OI-0065-003 — ...'; body: 'Status: Accepted; amended 2026-08-05 (decision-review-2026-07-19 §B) — superseded **in part** by AD 0065'
- docs/records/index.yaml: AD-0004 and AD-0005 rows, status: active, no mentions: key
- docs/records/README.md, 'The two status fields': lifecycle values active / superseded / archived; surfaces kept in step 'Where a supersession is recorded'
- docs/index.md AD-0005 entry: '* [AD: Per-Entry Reopen for Parallel Extraction](records/AD-0005-per-entry-reopen-for-parallel-extraction.md) - Accepted'
- docs/architecture/effort-and-risk.md: 'Internal parallel extraction was never adopted (AD 0005, as amended, and superseded in part by AD 0029)'
- git: no commit to either record since 2c7f349 (2026-08-20)
- ticket f5f64187

## Architecture overview's one-line ownership summary for backend adapters misses two of the files it means

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:295d9c17-e1ce-4090-a5eb-8f2fbc07ce59
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The architecture overview (docs/architecture/README.md) summarises backend ownership with one bullet: each file matching 'ffi/*_wrapper.rs' owns its backend struct, followed by five struct names. Two of those five are defined in files the pattern does not match: UnrarArchive in src/ffi/wrapper.rs and ZipWriter in src/ffi/zip_writer.rs. The rest of the same document and the module map name both files correctly, so the summary bullet alone is wrong.

### Background

The crate wraps each archive backend (the UnRAR library, libarchive, the sevenz-rust2 7z crate and the zip crate) in a safe adapter module under src/ffi/, and each adapter defines one struct that the rest of the library dispatches to. docs/architecture/README.md is the active architecture overview; its component table lists the Backend Adapters as five files, src/ffi/wrapper.rs, src/ffi/libarchive_wrapper.rs, src/ffi/sevenz_wrapper.rs, src/ffi/zip_wrapper.rs and src/ffi/zip_writer.rs. Its 'Ownership Overview' section then compresses that into one bullet using the shell-style pattern 'ffi/*_wrapper.rs', which requires an underscore before 'wrapper' and therefore matches only the libarchive, 7z and ZIP-reader files. The UnRAR adapter is named plain wrapper.rs, with no prefix, and the ZIP creation adapter is zip_writer.rs, which ends in _writer. docs/implementation/module-map.md, the file-by-file implementation map, names wrapper.rs as owner of UnrarArchive and zip_writer.rs as owner of ZipWriter, and the struct definitions in src/ffi/ confirm both. So there is no disagreement about ownership: a reader who takes the bullet's pattern literally will look for the UnRAR and ZIP-writer owners in files that do not hold them. The /reconcile-docs command filed this on 2026-09-20, and an independent reviewer narrowed it to a wording defect. A 2026-10-09 commit (3c943a5) rewrote the neighbouring archive.rs bullet and added an archive/facade.rs bullet in the same section after the Archive type moved to src/archive/facade.rs, and left this one untouched. The architecture directory is maintained as design material, so the change is a documentation edit with no code impact and no decision record. It stays a small hazard for anyone using the overview to locate code or to write tooling from it. This is type 1 because the correct content is already stated elsewhere in the same file. Done means the bullet covers exactly the five adapter files that own the five named structs.

### Options

Replace the pattern with the explicit file list (proposed by reopen): rewrite the bullet as, for example, 'Each backend adapter owns its struct: wrapper.rs (UnrarArchive), libarchive_wrapper.rs (LibarchiveArchive), sevenz_wrapper.rs (SevenZArchive), zip_wrapper.rs (ZipArchive), zip_writer.rs (ZipWriter)'. Pairs each file with its struct, which the current bullet does not, and matches the component table; slightly longer.
Widen the pattern (proposed by reopen): change it to something like 'ffi/{wrapper,*_wrapper,zip_writer}.rs' or 'each backend adapter in src/ffi/'. Shorter, but still leaves the reader to pair files with structs, and a brace pattern is less readable than a list. Both routes are documentation-only and reversible; neither needs a record.

### Evidence

- docs/architecture/README.md Ownership Overview: '- Each `ffi/*_wrapper.rs` owns its backend struct (`UnrarArchive`, `LibarchiveArchive`, `SevenZArchive`, `ZipArchive`, `ZipWriter`)'
- docs/architecture/README.md component table: 'Backend Adapters | `src/ffi/wrapper.rs`, `src/ffi/libarchive_wrapper.rs`, `src/ffi/sevenz_wrapper.rs`, `src/ffi/zip_wrapper.rs`, `src/ffi/zip_writer.rs`'
- docs/implementation/module-map.md: '`src/ffi/wrapper.rs` | Safe UnRAR adapter | `UnrarArchive`' and '`src/ffi/zip_writer.rs` | Native Rust ZIP creation | `ZipWriter`'
- src/ffi/wrapper.rs: 'pub struct UnrarArchive'; src/ffi/zip_writer.rs: 'pub struct ZipWriter'
- commit 3c943a5 (2026-10-09) edited the same section without touching this bullet
- TicGit ticket 295d9c17-e1ce-4090-a5eb-8f2fbc07ce59

## Design baseline's handoff checklist still describes the deferred-feature register as it was in April

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:0c8f1c76-b727-4710-a28b-cc68cb1e63ae
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The design baseline (docs/project/design-baseline.md) ends with a ticked handoff checklist, one of whose items reads 'Stub manifest complete (8 DEFERRED entries documented; DEF-007 closed 2026-04-13)'. The stub manifest it summarises (docs/project/stub-manifest.md, the register of features that were deliberately left unfinished) now shows seven of its eight entries closed and only DEF-002, split-archive creation, still open. The checklist names one closure, so a reader takes it that seven entries are still outstanding when one is. The same document's item-by-item list of deferred features also still carries streaming extraction as an open item, without the resolution note its closed siblings have.

### Background

The project's design baseline, BL-001-retroactive, was written retrospectively in April 2026 to record the scope and readiness of a library that already existed. Its stub manifest replaces the usual list of planned STUB markers with eight DEFERRED entries, numbered DEF-001 to DEF-008, each a feature that is architecturally present but not yet functional; a closed entry keeps its row with the marker struck through and a dated Status cell. On 2026-04-14 the baseline's 'Handoff Readiness Checklist' recorded the manifest as complete with eight entries and noted that DEF-007 (unknown-stub self-extracting archive detection) had closed on 2026-04-13. The line was already incomplete on the day it was written: DEF-006 (creation progress) had closed on 2026-04-13, the same day as DEF-007, and DEF-008 (modification options) closed on 2026-04-14 itself. Since then the manifest has closed DEF-003 (password fields held in protected memory, 2026-04-17), DEF-001 (offset opening, 2026-04-18), DEF-005 (ZIP modification caveats, accepted by owner ruling on 2026-09-03) and DEF-004 (true streaming extraction, closed 2026-09-05 under an amendment to AD-0035, an architecture decision record, but only marked closed in the manifest by commit 2dbe088 on 2026-10-09). Counting the table directly gives seven struck-through markers and one live DEFERRED marker, on DEF-002, whose Status cell reads 'Open'. The /reconcile-docs command filed this on 2026-09-20, when the manifest still showed DEF-004 open, so its count of six closed and two open has itself gone stale; the checklist line it criticises has not changed. The design baseline is an active document and is maintained by in-place correction: several of its sections were corrected on 2026-10-09 with a struck-through original and a dated 'Corrected' note, but those passes did not reach the checklist. The same baseline's 'Why DEFERRED exists' list still carries 'True streaming -- non-libarchive backends buffer then wrap in Cursor' with no resolution note; the manifest's DEF-004 row explains that extract_to_stream on the ZIP, 7z and RAR backends does still buffer, but that this is now the cost of a pull-shaped API rather than a deferral, because every backend can deliver a payload to a caller-supplied sink without buffering the whole entry. Related tickets cover the manifest's own version stamp (ticket f1579596) and another checklist item that miscounts benchmark suites (ticket 4e7389f3), so the checklist as a whole has aged. While this stays open, anyone reading the baseline to judge how much deferred work remains is told seven of eight gaps are still open. This is type 1 because the manifest is the register of record and the document already has an established correction style. Done means the checklist line, and the streaming bullet, state the manifest's current closed and open entries with a date.

### Options

Correct the checklist line in place (proposed by reopen, following the baseline's own 2026-10-09 corrections): keep the original text struck through and add a dated note such as '7 of 8 DEFERRED entries closed (DEF-001, -003, -004, -005, -006, -007, -008); DEF-002 split creation remains open — see stub-manifest.md'. In the same edit, annotate the 'True streaming' bullet under 'Why DEFERRED exists' with DEF-004's 2026-09-05 closure, keeping its true statement that extract_to_stream buffers on the non-libarchive backends but saying it is no longer a deferral. Documentation-only, reversible, no record needed.
Make the checklist line point at the manifest instead of restating it (proposed by reopen): replace the count with 'see docs/project/stub-manifest.md for current status', so it cannot go stale again. Same effort, but the checklist then no longer says on its face how much deferred work remains, and the two related checklist tickets (f1579596, 4e7389f3) would want the same treatment for consistency.

### Evidence

- docs/project/design-baseline.md Handoff Readiness Checklist: '- [x] Stub manifest complete (8 DEFERRED entries documented; DEF-007 closed 2026-04-13)' (from commit f94fdbe, 2026-04-14)
- docs/project/stub-manifest.md Status cells: DEF-001 'Closed 2026-04-18'; DEF-002 'Open'; DEF-003 'Closed 2026-04-17'; DEF-004 'Closed (2026-09-05, AD-0035 amendment + 1f1cdd7)'; DEF-005 'Closed (2026-09-03, owner ruling)'; DEF-006 'Closed (2026-04-13 ...)'; DEF-007 'Closed (2026-04-13, OI-027-001 resolved)'; DEF-008 'Closed (2026-04-14 ...)'
- grep -o '~~DEFERRED~~' docs/project/stub-manifest.md | wc -l -> 7; the one unstruck marker is on DEF-002
- commit 2dbe088 (2026-10-09): 'docs(stub-manifest): DEF-004 still read DEFERRED / Open after its route landed'
- docs/project/design-baseline.md 'Why DEFERRED exists': 'True streaming -- non-libarchive backends buffer then wrap in Cursor.'
- TicGit tickets 0c8f1c76-b727-4710-a28b-cc68cb1e63ae, f1579596, 4e7389f3
- docs/project/stub-manifest.md DEF-004 row: 'The buffered Cursor described above is still what extract_to_stream returns on the three non-libarchive backends; that is the pull-shaped API's cost, not a remaining deferral.'

## Project state file's comment calls the live records directory a dead redirect

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:2fcbf44d-cac6-4f21-8367-42181452e539
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

docs/project/phase-state.yaml, the machine-readable file that records which design and implementation phase the project is in and where its key documents live, has a comment in its artifacts list that says 'the old path below is a redirect stub only'. The line below it is 'design_change_records: docs/records/', the live, consolidated home of every decision and change record. The old path the comment means, docs/project/design-change-records/, is not in the file at all, so read literally the comment marks the real store as dead.

### Background

phase-state.yaml is the state mirror kept by the design-first-architecture workflow this repository follows: it names the current baseline, the open and closed design change records (DCRs), and, under 'artifacts:', the path of each project-control document. On 2026-07-23 four separate record stores, including docs/project/design-change-records/, were consolidated into docs/records/, and the old directory was reduced to a single index.md that opens '# Moved' and points to the new store. phase-state.yaml kept the old path for over a month afterwards. Commit 5c147a7 on 2026-09-03 corrected it, replacing 'design_change_records: docs/project/design-change-records/' with 'design_change_records: docs/records/' and adding two comment lines above the value. The second comment, 'Consolidated 2026-07-23 — the old path below is a redirect stub only', describes the line the commit removed rather than the one it added, so after the edit it points at the new path. The value itself is correct, and the first comment line, which names docs/records/index.yaml as the catalogue, is also correct. Nothing in scripts/ or tests/ reads phase-state.yaml, and YAML parsers ignore comments, so tooling is unaffected; the harm is to a person reading the file, who is told the live store is a stub. The /reconcile-docs command filed this on 2026-09-20 and an independent reviewer upheld it. Three commits edited phase-state.yaml on 2026-10-09 without touching this comment. This is type 1 because the intended meaning is clear from the commit that introduced it and the fix touches only a comment. Done means the comment either names docs/project/design-change-records/ as the old path or no longer refers to a path 'below'.

### Options

Name the old path in the comment (proposed by reopen): change the second comment line to something like 'Consolidated 2026-07-23 — the old path, docs/project/design-change-records/, is a redirect stub only.' Keeps the provenance the comment was written to give and makes the pointer explicit. One-line, comment-only, reversible.
Drop the pointer (proposed by reopen): reduce the comment to 'Consolidated 2026-07-23 from docs/project/design-change-records/' or remove the second line, relying on docs/records/README.md and redirects.yaml for the history. Shorter, loses nothing a reader cannot find in the records README, but removes the one hint in this file that an old location existed.

### Evidence

- docs/project/phase-state.yaml artifacts block: '# Consolidated 2026-07-23 — the old path below is a redirect stub only.' followed by 'design_change_records: docs/records/'
- docs/project/design-change-records/index.md: '# Moved' / 'This store was consolidated into docs/records/ on 2026-07-23.'
- commit 5c147a7 (2026-09-03) diff: '-  design_change_records: docs/project/design-change-records/' replaced by the two comment lines and '+  design_change_records: docs/records/'
- later commits to the file, de27385, d304d78, af4caf0 (2026-10-09), leave the comment unchanged
- TicGit ticket 2fcbf44d-cac6-4f21-8367-42181452e539

## The design baseline's handoff checklist says there are three benchmark suites; there are four

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:4e7389f3-0572-4213-9c20-ad69b7851c73
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The handoff checklist in `docs/project/design-baseline.md` ticks "Benchmarks exist (benches/ -- 3 benchmark suites)". The crate has had four benchmark suites since 2026-09-10, when the extraction-ratio comparison moved into `benches/`, so the count is wrong.

### Background

`docs/project/design-baseline.md` is the approved design baseline that the project handed off on. It ends with a "Handoff Readiness Checklist" of ticked statements about the tree. One of them reads "Benchmarks exist (benches/ -- 3 benchmark suites)". It was written in the repository reconstruction commit 2c7f349 of 2026-08-20, when it was true. On 2026-09-10, commit 4007267 moved the extraction-ratio comparison into `benches/extraction_ratio.rs`. That is the benchmark behind success criterion SC-010, which compares this crate's extraction speed against 7-Zip; it moved because, as an ignored test, it had been timing a debug build. `Cargo.toml` now registers four `[[bench]]` targets (archive_operations, integrity_validation_bench, sfx_detection and extraction_ratio), and `benches/` holds exactly those four files. A comment in `Cargo.toml` above the new target explains why its `test = false` setting is load-bearing. Nothing on file suggests removing it, so the document is the stale side. The `reconcile-docs` documentation-coherence command filed this on 2026-09-14. It also flagged the neighbouring line "full test suite, 867+ tests", but dropped it, because 867+ is a lower bound that the current suite still satisfies. That line must not be changed as part of this item. `design-baseline.md` had four commits on 2026-10-09, among them 17a5a9a, which corrected a stale Placeholder Policy line in place with a dated "Corrected 2026-10-09" note, but none reached the checklist. The checklist is a set of claims about the tree at handoff. A wrong count tells a reader the extraction-ratio lane is not part of the benchmark set, or that it was added outside the design. This is type 1 (ready): the evidence is two independent counts, and the editing method for this file is already established. Done means the checklist line no longer says three, and any count it gives matches `Cargo.toml` and `benches/`.

### Options

Two routes; neither must be chosen first. (A) Correct the count in place: strike "3" and add a dated note giving 4 and naming the extraction_ratio suite added by 4007267 (proposed by reopen; style source: commit 17a5a9a in the same file). This keeps the ticked item's specificity, but the count can drift again. (B) Make the line count-free, for example "Benchmarks exist (benches/; targets registered as [[bench]] in Cargo.toml)" (proposed by reopen). This stops future drift but loses the number a reader could check at a glance. Ruled out: removing a bench target to match the document, since `Cargo.toml` and 4007267 give the reason the fourth exists (source: ticket 4e7389f3 resolution routes). Whether the correction rides its own design change record or the next design-track pass is the owner's call, per the ticket. The 2026-10-09 in-place corrections to the same file used no record.

### Evidence

- docs/project/design-baseline.md, Handoff Readiness Checklist: '- [x] Benchmarks exist (`benches/` -- 3 benchmark suites)' (git blame 2c7f349, 2026-08-20)
- Cargo.toml: four [[bench]] targets named archive_operations, integrity_validation_bench, sfx_detection, extraction_ratio
- benches/: archive_operations.rs, extraction_ratio.rs, integrity_validation_bench.rs, sfx_detection.rs
- Commit 4007267 (2026-09-10): 'perf(bench): move the SC-010 ratio lane to benches/ so it stops timing a debug build'
- Commit 17a5a9a (2026-10-09): in-place dated correction of another design-baseline line
- TicGit ticket 4e7389f3

## The glossary says StreamChecksum is defined in the stream_crc module root; it is defined in the digest child file

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:b67cf12c-0838-443b-af76-c46ee2911ca6
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/architecture/dictionary.md`, the project glossary, has a "Defined In" column that names the file where each type is defined. For `StreamChecksum` it names `src/stream_crc.rs`. Since the 2026-08-21 module split that file only declares submodules and re-exports, and the struct is defined in `src/stream_crc/digest.rs`. The cell points readers at a file that has no definition in it.

### Background

The project dictionary (`docs/architecture/dictionary.md`) is a live design-phase glossary. Each project term has a meaning and a "Defined In" file. `StreamChecksum` is the public type returned when the crate reads the checksum stored in a gzip, bzip2 or xz stream header or trailer. The dictionary says it is defined in `src/stream_crc.rs`. On 2026-08-21, commit 4f521e0 split the stream-checksum module into private children: `digest` for the value types, `codec` for per-format parsing, and `detect` for dispatch. The split is recorded as a 2026-08-21 amendment to architecture decision record AD-0010. Since then `src/stream_crc.rs` is 63 lines of module documentation, `mod` declarations and `pub use` re-exports. `pub struct StreamChecksum` is defined in `src/stream_crc/digest.rs` and re-exported so its public path did not change. The module map (`docs/implementation/module-map.md`) describes this correctly: its `src/stream_crc.rs` row says "re-exports only, no logic", and its `src/stream_crc/digest.rs` row lists `StreamChecksum`. The dictionary's own column names defining child files rather than re-export roots: `SfxDetectionResult` is given as `src/sfx/result.rs` and `StubType` as `src/sfx/stub_types.rs`, both re-exported through `src/sfx.rs`. On 2026-10-09, commit 3c943a5 applied the same rule to the `Archive` row, moving it to `src/archive/facade.rs`, but left this row untouched. The `reconcile-docs` documentation-coherence command filed the finding on 2026-09-14. The dictionary had last been edited on 2026-09-03, two weeks after the split, so this row was missed by a reconciliation pass, not merely overtaken by one. While the cell is wrong, a reader looking up where the type and its fields live opens a file with no definition in it. This is type 1 (ready): code, module map and convention agree, and the same fix has already been made on a sibling row. The row's list of fields is a separate concern and is not part of this item; those fields are now crate-private behind accessors. Done means the cell names `src/stream_crc/digest.rs`.

### Options

Type 1 method (proposed by reopen; route from ticket b67cf12c, code side right). Change only the Defined In cell of the StreamChecksum row to `src/stream_crc/digest.rs`, as 3c943a5 did for the Archive row. A variant that differs only in presentation: write "`src/stream_crc/digest.rs` (re-exported from `src/stream_crc.rs`)". That keeps the public module path visible, at the cost of departing from the plain defining-file form the other rows use. Ruled out: moving the struct back into `src/stream_crc.rs`, which would reverse the split recorded in AD-0010's 2026-08-21 amendment and would need a design change record (DCR). Also ruled out: rewriting the row's field list in the same change, because the ticket scopes that as a separate concern. No record is edited.

### Evidence

- docs/architecture/dictionary.md, StreamChecksum row: '| StreamChecksum | Parsed checksum from compression stream headers/trailers. Fields: `crc32` (GZIP), `crc64` (XZ), `uncompressed_size`, `check_type`. | N/A | `src/stream_crc.rs` |'
- docs/implementation/module-map.md, src/stream_crc.rs row: 'Holds the module doc and the re-exports only, no logic.' ... 'Re-exports `StreamChecksum`, `CheckType`'
- docs/implementation/module-map.md, src/stream_crc/digest.rs row lists `StreamChecksum`, `CheckType`
- src/stream_crc/digest.rs: 'pub struct StreamChecksum {'
- src/stream_crc.rs: 'pub use digest::{CheckType, StreamChecksum};' (63-line file, no type definitions)
- docs/architecture/dictionary.md convention: SfxDetectionResult -> `src/sfx/result.rs`; StubType -> `src/sfx/stub_types.rs`; Archive -> `src/archive/facade.rs` (fixed by 3c943a5)
- Commit 4f521e0 (2026-08-21): the stream_crc split; AD-0010 amendment 2026-08-21
- ticket b67cf12c

## The project status page's next-actions line still points work at version 0.2.0, which shipped in April

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:2fb6d2bc-7435-493e-bab5-c26b099efdd8
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/project/status.md` is the human-readable mirror of the project state. Under "Immediate Next Actions" it still says the focus is on "deferred items for v0.2.0". Version 0.2.0 was released on 2026-04-24, 0.3.1 and 0.4.0 followed, and the changelog already names 0.5.0 as the next release. The line needs to name the current target, or say where next actions are tracked now.

### Background

`docs/project/status.md` is the reviewer-facing mirror of `docs/project/phase-state.yaml`, which names it as its `status:` artifact. Its "Immediate Next Actions" section has one line: "No critical Phase C gaps remain. Focus shifts to polish, test coverage, and deferred items for v0.2.0." Phase C was the April gap-remediation phase run under design change record DCR-001, which is when the line was true. Since then `CHANGELOG.md` has recorded three more dated releases after 0.1.x: 0.2.0 on 2026-04-24, 0.3.1 on 2026-08-13 and 0.4.0 on 2026-08-17. `Cargo.toml` declares version 0.4.0. The changelog's `[Unreleased]` section opens "This will be 0.5.0, and the bump is forced", because several public structs became `#[non_exhaustive]` and some error variants changed, and the deprecation attributes in the source already name 0.5.0. Day-to-day work is no longer planned in this file. It is tracked as TicGit tickets (TicGit is the repository's local ticket tracker), with the long-lived entries in `docs/backlog.md`. The `reconcile-docs` documentation-coherence command filed this on 2026-09-14. It also filed a second half about `phase-state.yaml`'s `active_scope_label: MVP v0.1.0`, which was dropped because that key names the design scope label, not a crate version, and it must not be changed as part of this item. Two later commits edited `status.md` (9a27f0a and af4caf0, both 2026-10-09). af4caf0 corrected three other stale lines in place, keeping the old text struck through beside a dated note (two read "Corrected 2026-10-09", the third records DEF-005 as struck on 2026-09-03 by owner ruling), but did not reach this one. That gives a settled method for this file: correct it as a state mirror, with no design change record. While the line stands, a reader of the status page is pointed at a milestone that can no longer receive work. This is type 1 (ready): the opposite branch, rolling the crate back to 0.2.0, is ruled out by six dated release headers, and the editing style is set by af4caf0. Done means the section no longer names v0.2.0 as the target of upcoming work, and names the current target or the current tracking location.

### Options

Two content routes, which can be combined. (A) Correct the line in place: strike the v0.2.0 sentence and add a dated "Corrected" note naming the next release as 0.5.0, citing the changelog's `[Unreleased]` heading text (proposed by reopen; style source: commit af4caf0 on the same file). This keeps the page self-contained, but it will go stale again at the next release. (B) Replace the section's content with a pointer: next actions are tracked as TicGit tickets and in `docs/backlog.md` (source: ticket 2fb6d2bc resolution routes, "a statement that next-action tracking has moved to TicGit / docs/backlog.md"). This stops the line drifting with every release, but the page no longer names a milestone. Ruled out: rolling `Cargo.toml` back to 0.2.0, since six dated changelog release headers contradict it. Also ruled out: touching `phase-state.yaml`'s `active_scope_label`, which is a scope label and not a version (source: ticket 2fb6d2bc, dropped half).

### Evidence

- docs/project/status.md, '## Immediate Next Actions': '- No critical Phase C gaps remain. Focus shifts to polish, test coverage, and deferred items for v0.2.0.'
- Cargo.toml: 'version = "0.4.0"'
- CHANGELOG.md release headers: '## [0.4.0] - 2026-08-17', '## [0.3.1] - 2026-08-13', '## [0.2.0] - 2026-04-24' (plus 0.1.2, 0.1.1, 0.1.0)
- CHANGELOG.md [Unreleased]: '> **This will be 0.5.0, and the bump is forced.**'
- docs/project/phase-state.yaml: 'status: docs/project/status.md'
- Commit af4caf0 (2026-10-09) corrected three other status.md lines in place with dated notes and left this one
- TicGit ticket 2fb6d2bc

# Completion journal — 2026-10-19 (documentation and hygiene verification)

Commit `af85af6` reconciles the streaming/split deferrals, five SFX/stub drifts, 27 scenario identifiers, the password-creation test witness, and the MADR-0012 naming alias. Five tickets below are verified closed; `a95d109f` remains live pending the required final workspace gate. The old repository-hygiene ticket was already satisfied in the tree, including owner commit `32b19be` for untracking machine-local configuration.

Validation: doc-hygiene clean; manual_conformance 19 passed/1 existing ignored, manual_snippets 17 passed/2 existing ignored, record_citations_test 13 passed; native exit 0 for each. Commit hooks passed. Jev accepted 12 criteria; one config-tracking criterion was uncertain and confirmed manually from Git tracking/history. Three ZIP migration policy tickets were re-evaluated with alternatives and a preferred mixed approach: all remain Type 2 (one Jev automatic classification and two manually reviewed).

## A superseded decision record still cites 'AD 0007' for a statement that lives in a different record since the renumber

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:b9e0f3d1-0549-4911-ac94-9e5008569863
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

MADR-0012, a superseded review-gate decision about rejecting creation passwords for non-ZIP formats, cites 'AD 0007' four times as the source of the rule 'creation-time encryption is ZIP-only'. Since the 2026-07-23 consolidation renumbered the record stores, 'AD-0007' names the dual-ZIP read-backend decision, which never mentions creation at all; the rule the citations mean is in MADR-0007, the old gate decision 0007. Two sibling records that make the same citation already carry a dated naming note explaining the alias, and MADR-0012 does not, so a reader following its citations today lands on the wrong record.

### Background

Until 2026-07-23 the project kept architecture decisions (docs/architecture/decisions/) and review-gate decisions (docs/decisions/) in separate stores, each numbered from 0001, and both wrote their ids as 'AD 00NN'. The consolidation into docs/records/ gave the first series the prefix AD- and the second the prefix MADR-, and docs/records/redirects.yaml maps each old path to its new file; over the band 0001 to 0032 every bare 'AD 00NN' therefore has two possible targets. MADR-0012 (old gate decision 0012, written for review finding R0001-0006) recorded that the libarchive creation path should reject a password for every non-ZIP format, and justified it by 'AD 0007 explicitly states: creation-time encryption is ZIP-only'. That sentence, and the 'password ignored' wording MADR-0012 also attributes to AD 0007, appear in MADR-0007 ('ZIP AES-256 creation encryption'), which in turn points back with 'corrected in AD 0012'. AD-0007 ('Dual ZIP backend strategy') is about choosing between the piz and zip crates for reading and contains the word 'creation' zero times. MADR-0012 has since been superseded by MADR-0024 and its single 2026-08-05 amendment says so, but that amendment says nothing about the alias. MADR-0022's 2026-08-04 amendment carries an explicit naming note for exactly this alias, and MADR-0007's amendment lists MADR-0022 and MADR-0027 as the records that cite it as 'AD 0007', omitting MADR-0012. Records in docs/records/ are content-immutable, so the four citations cannot be edited in place; the correction channel is a dated Amendment section, and docs/records/README.md caps that channel at five amendments or 400 lines. MADR-0012 is 84 lines with one amendment and is not pinned in scripts/doc-hygiene.sh, so the amendment route is open, as it was for AD-0051 in commit 3a36847, which fixed a stale bare citation the same way and added a mentions: link in docs/records/index.yaml. The automated citation check, tests/record_citations_test.rs, deliberately excludes docs/records/ because findings there cannot be fixed in place, so nothing will flag this automatically. The /reconcile-docs command filed this on 2026-09-20 and an independent reviewer narrowed it to a missing naming note rather than a citation of superseded governance. While it stays open, anyone auditing the encrypted-creation history through MADR-0012 is sent to a record with no bearing on creation. This is type 1 because the meaning of the citation is settled by the text and the fix has two in-repository precedents. Done means a reader of MADR-0012 is told, inside that record or in the record its citations mean, that its 'AD 0007' is MADR-0007.

### Options

Amend the citing record (proposed by reopen, following MADR-0022's naming note and commit 3a36847): append '## Amendment (<date>, naming note)' to MADR-0012 stating that its four 'AD 0007' references predate the 2026-07-23 renumber and mean MADR-0007 (old gate-0007), not AD-0007 (dual-ZIP read backend), and add 'mentions: [MADR-0007]' to MADR-0012's entry in docs/records/index.yaml. Brings MADR-0012 to two amendments, well under the cap; the fix sits where the reader of the bad citation already is.
Amend the cited record (proposed by reopen): append an amendment to MADR-0007 (117 lines, one amendment, unpinned) extending its existing naming note to list MADR-0012 alongside MADR-0022 and MADR-0027. Equally legal and keeps the alias explanation in one place, but a reader of MADR-0012 only finds it by already knowing to open MADR-0007, which is the problem being fixed.
Both amendments may be made together; they do not conflict. No new record is needed in any route, because the meaning of the citation is not in dispute.

### Evidence

- docs/records/MADR-0012-r0001-reject-non-zip-creation-password.md: 'AD 0007 explicitly states: "creation-time encryption is ZIP-only"' and 'this enforces AD 0007's contract at the facade boundary'
- grep -c creation docs/records/AD-0007-dual-zip-backend-strategy.md -> 0
- docs/records/MADR-0007-r051-zip-aes256-creation-encryption.md: 'document that creation-time encryption is ZIP-only (AES-256)', 'corrected in AD 0012', 'password ignored'
- docs/records/MADR-0022-r0057-zip-aes-creation-regression.md amendment: 'Naming note: this record's "AD 0007" references ... predate the 2026-07-23 renumber; the AES-creation acceptance actually lives in MADR-0007 (old gate-0007)'
- docs/records/MADR-0007-r051-zip-aes256-creation-encryption.md amendment: 'Naming note: MADR-0022 and MADR-0027 cite the AES-creation acceptance as "AD 0007"' (MADR-0012 not listed)
- docs/records/redirects.yaml: docs/architecture/decisions/0007-dual-zip-backend-strategy.md -> AD-0007; docs/decisions/0007-r051-zip-aes256-creation-encryption.md -> MADR-0007
- tests/record_citations_test.rs EXCLUDED_PREFIXES includes 'docs/records/'
- commit 3a36847 (precedent: amendment plus index.yaml mentions: link for a stale bare citation in AD-0051)
- TicGit ticket b9e0f3d1-0549-4911-ac94-9e5008569863
## Decide whether the repository-hygiene ticket is finished now that all six items, including the two owner calls on machine-local config, are fixed in the tree

- **Type:** 1
- **Verified:** yes — gated manual-review finding, triaged 2026-08-06
- **Sources:** ticgit:aa37c64f-0d44-4a3a-bbb6-79a51599c54f
- **First seen:** 2026-08-05
- **Last seen:** 2026-10-19

### Description

A 2026-08-05 manual-writing pass found six small hygiene problems: two configuration files tracked in git that pinned paths meaningful on one machine only, two module files in a layout the project forbids, a Windows build warning printed even on working builds, and two examples that printed misleading output. Every one of them is now fixed in the tree, including the two that waited on the owner, who untracked both configuration files on 2026-09-03. The ticket is still open, so the only thing left is to agree that it is finished, or to keep it open for the one fix that cannot be exercised on this host: the Windows warning guard.

### Background

Ticket aa37c64f was filed by the `write-diataxis-manual` bootstrap run on 2026-08-05 and grouped six items that each took a few lines to fix. Item 1 was `.cargo/config.toml`, tracked and pinning `[build] target-dir` to an absolute path on the author's machine, and item 2 was `.unified-archive.toml`, tracked and pinning the test harness's `temp_dir` to the author's scratch volume; the ticket and its 2026-08-06 triage left both to the owner because build-output and scratch locations on this machine are owner-controlled. Items 3, 5 and 6 landed on 2026-08-06: `src/ffi/mod.rs` and `src/external/mod.rs` became `src/ffi.rs` and `src/external.rs` (the project's Rust convention is file-as-module, never `mod.rs`), the `Confirmed: Yes/No` line that could only print 'No' left `examples/detect_sfx.rs`, and `examples/stream_checksum.rs` stopped telling users to check a file extension the checksum code never reads. Item 4 landed on 2026-08-21 (commit b778c2a): `build.rs` now prints its Windows libarchive `cargo:warning` only when `windows_libarchive_link_config_present()` finds no link configuration, rather than on every Windows build. The owner then made both remaining calls in commit 32b19be on 2026-09-03, untracking both files; `.gitignore` now excludes `/.cargo/*` and `/.unified-archive.toml`, and only `.cargo/config.toml.example` and `.unified-archive.toml.example` are tracked. The operator manual page `manual/reference/operator/en/build-environment.md` was later corrected to match: it now says the repository ships only the `.example` file and that the Windows warning is conditional. No `mod.rs` remains under `src/`, and none of the scanned registers lists any of the six items. The one part not verifiable here is item 4's guard, which is compiled only on a Windows host, and the owner has asked that Windows-only work wait until called for; Windows libarchive discovery itself is owned by OI-0065-001 (the open-issues entry for that work). While the ticket stays open it reads as two pending owner decisions that were in fact taken, so every backlog pass re-raises it. It was type 2 because of the two configuration calls; done means the ticket closed, with or without a separate note that the Windows guard is unexercised.

### Options

- **Close the ticket now** (proposed by reopen). All six items are resolved in the tree and the two owner calls are recorded in commit 32b19be. Effort: one ticket closure citing the commits. No record needed. Leaves item 4's Windows-only guard unexercised, as everything Windows-only is today.
- **Close it and hand the Windows check to the Windows work** (proposed by reopen). Close the ticket and add a verification line to OI-0065-001, which already owns Windows libarchive discovery, saying that a Windows build should confirm the `cargo:warning` fires only when no link configuration is present. Same effort plus one line in `docs/project/open-issues.md`; keeps the unexercised guard visible where Windows work will look.
- **Keep the ticket open until a Windows build has run** (proposed by reopen). Nothing changes now; the ticket waits on a Windows host, which the project does not have and whose work the owner has deferred. The item keeps reappearing in register passes with no action possible.

Open question for the owner: is the ticket finished as it stands, or does the Windows warning guard need a Windows build before it closes?

### Evidence

- git ls-files: only `.cargo/config.toml.example` and `.unified-archive.toml.example` are tracked
- .gitignore: `/.unified-archive.toml`, `/.cargo/*`, `!/.cargo/config.toml.example`
- commit 32b19be (2026-09-03) "chore!: untrack the two machine-local config files"
- build.rs: `if !windows_libarchive_link_config_present() {` before printing "cargo:warning=Windows libarchive linking will be configured in future implementation"; the helper is `#[cfg(target_os = "windows")]`; introduced by commit b778c2a (2026-08-21)
- `find src -name mod.rs` returns nothing; `src/ffi.rs` and `src/external.rs` exist
- examples/detect_sfx.rs: only a comment remains — "`Confirmed` is reserved for callers that verify a ..."
- examples/stream_checksum.rs: "(the format is detected from magic bytes; the extension is ignored)"
- manual/reference/operator/en/build-environment.md: "The repository ships `.cargo/config.toml.example`, not a working `.cargo/config.toml`." and "The Windows `cargo:warning` is conditional, not unconditional."
- ticket aa37c64f (state new), 2026-08-06 triage comment: "Three of the six items are FIXED; three are owner calls and keep this ticket open."
## stub-manifest.md and sfx_coverage_report.md: five verified drifts from the 2026-10-10 sweep

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:1d2d44a2-0dbf-406f-b02d-13280cfe5f20
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The 2026-10-10 sweep found four stale cells in the stub table of `docs/project/stub-manifest.md` and one wrong bullet in `docs/sfx_coverage_report.md`. All five quotes are still present at HEAD. The two medium items are about the manifest's "Dummy Behavior" column, which claims to describe behaviour today. DEF-006's cell says a cancelled creation surfaces as `ArchiveError::format(_, "Creation cancelled by user")`. The code returns `ArchiveError::Cancelled`, and that string appears nowhere in `src/`. DEF-001's cell says "Only the TAR/ISO arms still stage a tempfile slice". In fact any SFX payload the in-place gates decline is staged, ZIP, RAR and 7z included.

### Background

The ticket is one of the 2026-10-10 drift sweep's outputs (one agent finds, a second independent agent re-derives from the tree defaulting to refute; verdicts CONFIRMED or PARTLY with narrowed wording), here three low and two medium. `docs/project/stub-manifest.md` is the register of DEF-nnn deferrals (stub-manifest deferral ids), one of the registers `/reopen` scans, and its Dummy Behavior column says what the code does now, which is why stale cells there mislead. It has no comments, and at HEAD every quote still matches. The manifest's two edits since then, both on 2026-10-09, fixed none of these items: `2dbe088` changed only the DEF-004 row's status, and `9a27f0a` rewrote the DEF-001 row to close ticket 8df623b9, which is the edit that wrote the "Only the TAR/ISO arms still stage a tempfile slice" sentence the sweep found wrong the next day. For DEF-006 (sfx-coverage-1, medium): `src/ffi/common.rs` returns `ArchiveError::Cancelled { operation }` on `ControlFlow::Break`, `grep -rn 'Creation cancelled by user' src` finds nothing, and the callback fires per 64 KiB chunk rather than per entry, so code matching the documented error would never fire. For DEF-001 (sfx-coverage-3, medium): `ArchiveState::open_at_offset_with_format_hint_and_progress` in `src/archive.rs` tries `try_open_in_place` and falls back to `stage_sfx_payload`; the in-place route applies only to SFX-shaped inputs (SFX = self-extracting archive) — an outer path with an executable extension plus a per-format gate — and a test asserts `PayloadAccess::Staged` for a ZIP payload behind `payload.bin`, while DCR-015's 2026-09-05 amendment (DCR = design change record) names makeself gzip-tar installers as the real staged class. For DEF-005 (sfx-coverage-4, low, PARTLY): the cell's "the 2026-09-03 ruling that libarchive stays the permanent ZIP rewriter" predates AD-0071's 2026-09-05 amendment (AD = architecture decision record), which made that permanence conditional on DEF-004's ZIP streaming reader; the verifier also notes the ruling is dated 2026-09-02 elsewhere, and rejected two parts of the original finding — "rewriter" is AD-0071's own term, and whether DEF-004's precondition is now met is disputed — so the fix is a dated "Superseded" annotation, not a claim that the migration is unblocked. For DEF-003 (sfx-coverage-5, low): passwords are `pub(crate) password: Option<Password>` in `src/options.rs`, and the `Password` newtype keeps `SecStr` out of every public signature; the same wrong type label sits in `docs/architecture/effort-and-risk.md` (item arch-september-9 of ticket 224b1071). For the coverage report (sfx-coverage-6, low): it credits "gzip reserved-flag screening" to review id R0079-0031, which in `src/sfx/detection.rs` is about strong magic numbers winning over the two-byte gzip signature, and it lists the check as a covered error path although its only negative test stops at Stage 1 before the gzip probe runs. If a test for that branch is wanted, that is code work for a separate ticket; this one only stops the report from claiming coverage it lacks. It is Type 1 because each item is a correction against named code, with the narrowed verdicts bounding the wording. Done means every quote is gone or no longer contradicts the tree, replacements are checked against the named symbols, `bash scripts/doc-hygiene.sh` is clean, and the three named test targets pass.

### Options

**Method (source: ticket):** correct the four manifest cells and the one report bullet. Each replacement is written from the named code, not from the old prose:
- DEF-006: name `ArchiveError::Cancelled` (operation `create`) and per-64-KiB-chunk callbacks.
- DEF-001: say that in-place applies only to SFX-shaped inputs the per-format gates accept, and that everything else is staged.
- DEF-005: add a dated "Superseded" annotation citing AD-0071's 2026-09-05 amendment, in the style the DEF-004 row already uses, and correct the ruling date. Do not say the DEF-004 precondition is met.
- DEF-003: `Option<Password>`.
- The coverage report: drop the R0079-0031 credit and the coverage claim.

Fix the effort-and-risk.md copy of the DEF-003 label in the same pass as ticket 224b1071, so the two documents use the same wording. The manifest is a scanned register, so it gets a docs commit of its own. Run the hygiene script and the three named test targets.

### Evidence

- docs/project/stub-manifest.md — DEF-006: "`ControlFlow::Break` surfaces as `ArchiveError::format(_, "Creation cancelled by user")`"
- docs/project/stub-manifest.md — DEF-001: "Only the TAR/ISO arms still stage a tempfile slice"
- docs/project/stub-manifest.md — DEF-005: "See also the 2026-09-03 ruling that libarchive stays the permanent ZIP rewriter"
- docs/project/stub-manifest.md — DEF-003: "`ExtractionOptions.password` and `CompressionOptions.password` are `Option<SecStr>`"
- docs/sfx_coverage_report.md — "gzip reserved-flag screening R0079-0031"
- src/ffi/common.rs — `return Err(ArchiveError::Cancelled { operation });`; `grep -rn 'Creation cancelled by user' src` → no match
- src/options.rs — `pub(crate) password: Option<Password>,` (both option structs)
- docs/records/AD-0071-libarchive-owns-zip-modification.md — amendment "(2026-09-05, the stated reasons were wrong; the real one is a precondition)": "Permanence becomes conditional"
- commit 2dbe088 (2026-10-09) — changed only the DEF-004 row of the manifest; commit 9a27f0a (2026-10-09) — rewrote the DEF-001 row for ticket 8df623b9 and introduced the "Only the TAR/ISO arms still stage a tempfile slice" sentence
- ticket 224b1071 (same SecStr label in effort-and-risk.md)
## The scope document lists the 27 mandatory scenarios without their scenario IDs

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:b4a6a333-cb5e-4342-ad38-61dfa0232d8e
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

docs/architecture/mvp-scope.md, the document that says what the library's minimum viable product covers, lists 27 in-scope scenarios as plain bullets under five user stories. Every other document that tracks scenarios (the scenario matrix, verification matrix, design baseline and intake) identifies them by IDs such as SCN-INS-01, but mvp-scope carries none, and nothing states which bullet is which ID. The two lists do correspond exactly, bullet n of each user story to scenario n of the matching group, but a reader can only discover that by counting.

### Background

The project follows the design-first-architecture workflow, whose first design phase produces mvp-scope.md (in-scope and out-of-scope behaviour) and scenario-matrix.md (one row per mandatory scenario with its ID, actor, inputs, outputs and touched modules). The scenario IDs are grouped by area: SCN-INS for inspection, SCN-EXT for extraction, SCN-CRE for creation, SCN-MOD for modification and SCN-SFX for self-extracting-archive detection, with 5, 5, 5, 4 and 8 scenarios respectively. mvp-scope.md groups the same scenarios under 'User Story 1' to 'User Story 5' with the same counts and in the same order, so the n-th bullet under a user story is the n-th scenario of its group. Neither document links to the other, and no sentence anywhere records the correspondence. The workflow's own rules require IDs in the scenario matrix but only require mvp-scope to 'state in-scope scenarios', so the absence breaks no rule and no statement in either document contradicts the other. The /reconcile-docs command filed this on 2026-09-20 as a traceability gap, and an independent reviewer narrowed but upheld it. Its practical cost is that edits to mvp-scope cannot be tied to the scenario they affect without counting: for example the 2026-10-09 correction to the password-creation bullet (commit 9a27f0a) had to be matched to SCN-CRE-03 by position. Tagging would also make small wording differences between the two lists visible, such as SCN-CRE-02's 'Create with max compression' against the bullet 'Create with configurable compression levels (Store through Ultra)', and SCN-SFX-01's '(ZIP)' against the bullet's '(ZIP, RAR, 7z)'; those are differences of emphasis, not contradictions, and are outside this item. A related open ticket (dabd1403) asks which of the four scope documents takes precedence when they differ; adding IDs does not answer that question and does not depend on it. This is type 1 because the mapping is exact and can be written mechanically. Done means a reader of mvp-scope.md can tell, without counting, which scenario ID each in-scope bullet is.

### Options

Tag every bullet with its ID (proposed by reopen): prefix or suffix each of the 27 in-scope bullets with its scenario ID, for example '(SCN-INS-01)'. Makes the link explicit and greppable from both sides and survives reordering; 27 small edits to one file, reversible, no record needed. Future bullets would then need an ID at the time they are added.
State the mapping once (proposed by reopen): add one sentence under '## In-Scope Scenarios' saying the bullets are listed in scenario-ID order (User Story 1 = SCN-INS-01 to -05, and so on) and pointing to docs/architecture/scenario-matrix.md. One edit and no per-bullet churn, but the mapping stays positional and breaks silently if a bullet is inserted, removed or reordered.
Both routes can be combined with a link from scenario-matrix.md back to mvp-scope.md; neither needs a design change record, since no scope changes.

### Evidence

- grep -c 'SCN-' docs/architecture/mvp-scope.md -> 0
- grep -c '^| SCN-' docs/architecture/scenario-matrix.md -> 27 (also 27 in docs/project/design-baseline.md, docs/architecture/verification-matrix.md, docs/project/intake.md)
- docs/architecture/mvp-scope.md '## In-Scope Scenarios': top-level bullets per user story 5, 5, 5, 4, 8
- docs/architecture/scenario-matrix.md rows SCN-INS-01..05, SCN-EXT-01..05, SCN-CRE-01..05, SCN-MOD-01..04, SCN-SFX-01..08
- design-first-architecture skill, phase 1 detail: mvp-scope.md 'Must state: in-scope scenarios ...'; scenario-matrix.md 'For every mandatory scenario include: scenario ID and name ...'
- commit 9a27f0a (2026-10-09) struck the 'Create password-protected archives (ZIP)' bullet in mvp-scope.md, the bullet that corresponds to SCN-CRE-03 by position
- ticket b4a6a333 (this item); ticket dabd1403 (scope-precedence question, deferred by the owner on 2026-10-09); ticket 27a41caa (sibling traceability finding from the same 2026-09-20 run: docs/architecture/walkthroughs.md anchors 7 of the 27 scenarios)
## Verification matrix points the password-protected-creation scenario at test files that do not test it

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:fb7c4dc0-7e90-4563-aeeb-69b388517735
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The verification matrix (docs/architecture/verification-matrix.md, the table that tells a reviewer where each mandatory scenario is tested) lists scenario SCN-CRE-03, 'Create password-protected archive (rejected)', as covered by two integration test files, tests/integration/creation.rs and tests/password_handling_test.rs, and says those tests assert the OperationBlocked error 'for every format'. Neither file creates an archive with a password: the first never mentions passwords, and the second tests only reading encrypted RAR archives. The assertions that do exist are unit tests compiled inside the library's own source files, and every one of them uses the ZIP format. The row therefore names the wrong place for the evidence, the wrong test level, and a wider breadth than is tested.

### Background

SCN-CRE-03 is one of the 27 mandatory scenarios in the project's scenario set; it covers the case where a caller asks the library to create an encrypted archive. MADR-0027 (a review-gate decision record in docs/records/, titled 'This Library Does Not Produce Encrypted Archives') made that request a rejection path, and its 2026-07-20 amendment turned the permanent ban into 'deferred behind an explicit opt-in', which a 2026-09-02 amendment then paused. The rejection is implemented once, in CompressionOptions::validate_for_format in src/options.rs, which returns ArchiveError::OperationBlocked whenever a password is present, before any per-format branch; src/creation.rs calls it on every create. The behaviour is therefore the same for all nine writable formats (7z, ZIP, TAR and six compressed TAR variants), and the scenario matrix and design baseline describe that behaviour correctly. The verification matrix, however, makes a claim about tests, not behaviour, and that claim is wrong. tests/integration/creation.rs contains no occurrence of the word password; its only OperationBlocked assertion checks that the RAR format is refused for creation, with no password set. tests/password_handling_test.rs exercises open_encrypted on RAR fixtures, which is the read side the row itself says remains supported. The real creation-password assertions are three ZIP-only unit tests: test_create_with_password_rejected_for_zip in src/format.rs, deprecated_loose_paths_still_behave in src/options.rs, and test_validate_pending_commit_rejects_password_in_options in src/modification/tests.rs, the last of which goes through the modify path rather than create. A neighbouring test, split_size_is_rejected_for_every_writable_format, shows the project already writes every-format loops for a sibling rejection, but no such loop exists for passwords. The /reconcile-docs command filed this on 2026-09-14; a 2026-10-09 commit (9a27f0a) edited the matrix's note about this row's flag columns but left the row's Test Location and Status cells as they were. While the row stays as written, a reviewer deciding whether SCN-CRE-03 needs new tests is sent to two files where the evidence is absent and told that every format is asserted when one is, so a later change that made the password check per-format could break the other eight formats with no test failing. This is type 1: the tests are the authority on what is tested, no record demands integration-level coverage, and the matrix already accepts unit-test locations in src/ for other rows (SCN-SFX-08 names functions in src/sfx/detection.rs). The separate, still-unmade owner ruling on this row's two flag columns (Core Skeleton and Critical Negative Path) is out of scope and must not be resolved by this fix. Done means the row's Verification Type, Test Location and Status cells describe tests that exist and the formats they actually assert.

### Options

- Correct the row to the tests that exist (source: ticket fb7c4dc0, 'If the current tests are right' route): change Test Location to name src/format.rs test_create_with_password_rejected_for_zip (optionally also src/options.rs deprecated_loose_paths_still_behave and src/modification/tests.rs test_validate_pending_commit_rejects_password_in_options), set Verification Type to Unit, narrow 'for every format' to ZIP, and optionally note that validate_for_format rejects before any format branch so the behaviour is format-independent by construction. Keep 'Covered'. Documentation-only, one table row, fully reversible; no record needed because MADR-0027 already states the rule. Leaves eight formats without a direct assertion.
- Make the row true by adding tests (source: ticket fb7c4dc0, 'If the document is right' route): add a creation-password rejection test that loops over WritableFormat::ALL and asserts OperationBlocked for each, modelled on split_size_is_rejected_for_every_writable_format; put it in tests/integration/creation.rs if the row's Integration label and file name are to stand, or as a unit test in src/options.rs with the row's location updated to match. Larger change (new test code, one cargo test run), but it closes the coverage gap rather than describing it. No record needed.
- Combine both (proposed by reopen): add the every-format loop and point the row at it, which turns the breadth claim true and the location accurate in one change. Differs from the second route only in also updating the row's location and type to wherever the new test lands.

### Evidence

- docs/architecture/verification-matrix.md SCN-CRE-03 row: 'Integration | `tests/integration/creation.rs`, `tests/password_handling_test.rs` | Covered — tests assert `ArchiveError::OperationBlocked` for every format per MADR-0027'
- grep -ci password tests/integration/creation.rs -> 0; tests/password_handling_test.rs -> 37 (read-side open_encrypted on RAR)
- src/format.rs fn test_create_with_password_rejected_for_zip: CompressionOptions { format: ArchiveFormat::Zip, password: Some(crate::Password::new("secret")), .. } then asserts matches!(err, crate::ArchiveError::OperationBlocked { .. })
- src/options.rs fn deprecated_loose_paths_still_behave: 'a password is rejected for every format (MADR-0027)' asserted on a ZIP CompressionOptions only
- src/modification/tests.rs fn test_validate_pending_commit_rejects_password_in_options: ZIP modify path only
- src/options.rs fn split_size_is_rejected_for_every_writable_format loops over WritableFormat::ALL; no password equivalent exists
- src/options.rs validate_for_format: 'if self.password.is_some() { return Err(ArchiveError::operation_blocked(ops::CREATE, ... MADR-0027 ...' ; src/creation.rs calls options.validate_for_format()?
- src/options/writable_format.rs WritableFormat::ALL lists SEVEN_ZIP, ZIP, TAR, TAR_GZIP, TAR_BZIP2, TAR_XZ, TAR_ZST, TAR_LZ4, TAR_LZMA
- commit 9a27f0a (2026-10-09) edited only the matrix's flag-column note for SCN-CRE-03
- docs/records/MADR-0027-reject-encrypted-archive-creation.md
- TicGit ticket fb7c4dc0-7e90-4563-aeeb-69b388517735

# Resolution update 2026-10-19 — RAR missing-volume fix

Closed e487def0 in 312c1ba after seven red/green regressions and 26 passing component tests.

## Single-entry RAR extraction reports a volume removed after listing as a plain I/O error instead of a missing volume

- **Type:** 1
- **Sources:** ticgit:e487def0-bc33-438e-90b9-ed605b763fda
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Since commit 4c0705c (2026-10-18) the crate has a typed error, `ArchiveError::MissingVolume { archive, volume, reason }`, for a multi-volume archive whose next part cannot be found. For RAR it is raised at listing time, by the integrity test, and by the extraction routes that hand UnRAR an extract context: `extract_all` and the capped memory and stream extractions. The single-entry routes that pass no extract context still report a volume that disappeared after the listing as `ArchiveError::Io` carrying UnRAR's generic `ERAR_EOPEN` ("cannot open archive at …"), because nothing records which volume UnRAR was trying to open. The same late removal therefore surfaces as two different error variants depending on which extraction call a caller used.

### Background

RAR archives can be split across volumes (`name.part1.rar`, `name.part2.rar`, …); the crate reads them through the vendored UnRAR library, which opens each continuation volume itself and reports volume changes to a callback the crate installs. Ticket f8a4c499, a request from the downstream AdvancedDeduplicator project, asked the crate to report which volumes an archive actually consumed and to type a missing volume; commit 4c0705c landed that work on 2026-10-18 and closed the ticket. That commit records each volume UnRAR reports opening in the handle's callback context, and the extract context (`UnrarExtractContext` in `src/ffi/wrapper.rs`) records the volume UnRAR asks for and cannot get, so the error can name it. A route that installs no extract context has no such record, so when UnRAR fails to open a continuation volume during extraction the only thing that reaches the crate is the return code `ERAR_EOPEN`, which the general error mapping turns into an `Io` error naming the first volume. The listing walk already handles the equivalent case without a record: `walk_error` in `src/ffi/wrapper.rs` maps `ERAR_EOPEN` on a volume archive to `MissingVolume` with `volume: None`, because in the walk calls that code has exactly one source. The gap is documented rather than hidden: the `MissingVolume` rustdoc in `src/error.rs` says the single-entry routes "still report that late case as an `Io` error (`ERAR_EOPEN`)", and the commit message lists it as a known gap. The case only arises when a volume is removed between a successful listing and the extraction, because a volume missing from the start makes the listing itself fail with the typed error first. Callers that match on `MissingVolume` to tell a user which part to supply get an I/O error from these routes instead, which reads as a disk or permission problem. Ticket cba8dddc (filed 2026-10-16, second-reader verdict on 2026-10-18) described the same loss of the missing-volume diagnostic on context-less single-entry extraction; this ticket is the narrower follow-up written after 4c0705c, so the two overlap on that half. It is ready work (type 1): the ticket names the fix and the test, and the alternative it mentions is a fallback for when no record exists rather than a competing design. Done means every single-entry RAR extraction route reports a volume removed after listing as `MissingVolume`, a test proves it for each route, and the rustdoc sentence describing the gap is removed.

### Options

**Method (source: ticket e487def0).** First write the failing test: list a multi-volume RAR set (the committed `tests/fixtures/test_multivol_boundary.part*.rar` set added by 4c0705c is one candidate), remove part 2, then extract a member that spans it through each single-entry route — `extract_file_with_options` and the uncapped memory and stream extractions — and assert `ArchiveError::MissingVolume`. Then give those routes the volume-recording context the other extraction routes already install, so the error can name the volume UnRAR asked for. Finally remove the "single-entry routes that install none" sentence from the `MissingVolume` rustdoc and the matching known-gap notes.

**Fallback the ticket names (source: ticket e487def0).** Where a route genuinely cannot carry a context, map `ERAR_EOPEN` during a multi-volume entry read to `MissingVolume` with `volume: None`, as `walk_error` already does for the listing walk. This loses the volume name but keeps the variant consistent; it is a fallback for that case, not a different design.

### Evidence

- src/error.rs, `MissingVolume` rustdoc: "the single-entry routes that install none still report that late case as an `Io` error (`ERAR_EOPEN`)"
- src/ffi/wrapper.rs `walk_error`: maps `ERAR_EOPEN` on a volume archive (`ROADF_VOLUME`) to `ArchiveError::missing_volume(&self.path, None, …)`
- src/ffi/wrapper.rs: `ERAR_EOPEN => ArchiveError::io(` … "UnRAR ERAR_EOPEN: cannot open archive at {}" in the general mapping
- commit 4c0705c (2026-10-18) message: "Known gap (documented): a RAR volume removed after listing is still Io (ERAR_EOPEN) on single-entry extraction routes that install no extract context."
- ticket f8a4c499 (resolved by 4c0705c); ticket cba8dddc (overlapping missing-volume half)


# Superseded entry 2026-10-19 — recovery fixture promoted to Type 1

## Close the RAR recovery-percentage ticket now that the return type was widened, or first add a real archive fixture for large percentages

- **Type:** 2
- **Verified:** yes — 2026-08-26, from the vendored SDK's own comment in `arcread.cpp`
- **Sources:** ticgit:7ca20895-d409-43f1-8493-e26f8e14c907
- **First seen:** 2026-08-26
- **Last seen:** 2026-10-19

### Description

A RAR archive can carry a recovery record, extra redundancy used to repair damage, sized as a percentage of the archive. Since RAR 6.10 that percentage can go up to 1000%, but this crate's `recovery_percentage()` used to return an 8-bit value and answered 'cannot be determined' for anything above 255%. The owner ruled on 2026-09-03 to widen the return type to `Option<u16>`, and that change is in the tree with tests built from synthetic RAR5 headers. The ticket is still open; the one thing it asked for that has not been done is a test against a real archive created with a large recovery record.

### Background

The question came from the vendored UnRAR source, `src/ffi/native/unrar/arcread.cpp`, whose comment says the recovery percentage "is stored as a single byte up to RAR 6.02 and as vint since 6.10, where we extended the maximum RR size from 99% to 1000%." The crate parses that field itself, and until September 2026 the public accessor returned `Option<u8>`, so a percentage of 256 or more failed `u8::try_from` and reached callers as `Ok(None)`, which the documentation defines as "percentage cannot be determined". Ticket 7ca20895 was filed on 2026-08-26 asking for a choice between widening the type, which breaks the public signature, and keeping it with a distinguishable outcome. Ruling 6 (commit 5246582, 2026-09-03) chose to widen: `recovery_percentage()` now returns `Result<Option<u16>>` on the legacy `Archive` facade (`src/archive/facade.rs`), on the v2 `ReadArchive` handle (`src/archive/mode_split.rs`) and on the UnRAR backend (`src/ffi/wrapper.rs`). The widening is bounded: a value above `u16::MAX` is treated as a malformed record and stays on the `None` branch, and RAR4 archives gain nothing because they store no percentage field and the value is derived from block counts. `CHANGELOG.md` records it as the one signature change of the release window. The ticket's second criterion is met: the `FIXTURE_RECOVERY` table in `tests/recovery_percentage_edge_cases.rs` is typed `Option<u16>`, and `recovery_percentage_is_typed_wide_enough_for_rar_6_10` makes narrowing the type again a compile error. Large values are covered by unit tests over synthetic RAR5 blocks in `src/ffi/wrapper/tests.rs` (`rar5_recovery_carries_percentages_above_a_byte` for 256, 300, 999 and 1000, and `rar5_recovery_still_rejects_a_percentage_past_u16`). The third criterion, a fixture built with `rar -rr300p` or similar, is not met: every committed RAR fixture was made with `-rr5p` or no record, and the test file says RAR creation is not permitted in the suite. Committed RAR fixtures come from `scripts/generate-rar-fixtures.sh`, a script run by hand outside any build, which needs the third-party `rar` tool and has no line for a large recovery record. No scanned register lists the item. It is type 2 only in that someone must say whether synthetic coverage satisfies the fixture criterion; done means the ticket closed, with or without a real large-record fixture.

### Options

- **Close on the synthetic coverage** (proposed by reopen). The widened type, the type-pinning test and the synthetic RAR5 tests at 256, 300, 999, 1000 and past `u16::MAX` are taken as meeting the intent of the fixture criterion, since the property under test is the parse and the type, not RAR's encoder. Effort: one ticket closure citing commit 5246582 and the test names. No record needed. A change in how real `rar` output encodes the field would not be caught.
- **Add a real large-record fixture, then close** (source: ticket 7ca20895 acceptance criteria and Verification). Add a `-rr300p` (or `-rr1000p`) line to `scripts/generate-rar-fixtures.sh`, run it by hand with the `rar` tool, commit the archive, and add its row to `FIXTURE_RECOVERY`. Small effort where `rar` is installed; adds one binary fixture to the repository and one more input to a hand-run script. Fully reversible.

Open question for the owner: does synthetic-header coverage satisfy the ticket's fixture criterion, or must a real archive built with a large recovery record be committed before it closes?

### Evidence

- src/ffi/native/unrar/arcread.cpp comment: "It is stored as a single byte up to RAR 6.02 and as vint since 6.10, where we extended the maximum RR size from 99% to 1000%."
- src/archive/facade.rs, src/archive/mode_split.rs, src/ffi/wrapper.rs: `pub fn recovery_percentage(&self) -> Result<Option<u16>>`
- commit 5246582 (2026-09-03): "RULING 6 — `recovery_percentage()` returns `Option<u16>`."
- CHANGELOG.md: "**`Archive::recovery_percentage()` returns `Option<u16>`, not `Option<u8>`.**"
- tests/recovery_percentage_edge_cases.rs: `const FIXTURE_RECOVERY: &[(&str, bool, Option<u16>)]` and "No committed fixture exercises the widened band — that would take `rar -rr256p` and RAR creation is not permitted in this suite."
- tests/recovery_percentage_edge_cases.rs: `fn recovery_percentage_is_typed_wide_enough_for_rar_6_10()`
- src/ffi/wrapper/tests.rs: `fn rar5_recovery_carries_percentages_above_a_byte()` (`for percent in [256u64, 300, 999, 1000]`) and `fn rar5_recovery_still_rejects_a_percentage_past_u16()`
- scripts/generate-rar-fixtures.sh: recovery fixtures are built only with `-rr5p` (`test_recovery.rar`, `test_encrypted_recovery.rar`, `test_encrypted_data_recovery.rar`)
- ticket 7ca20895 (state new) acceptance criterion: "A fixture built with `rar -rr300p` (or similar) covers the case."


# Resolution update 2026-10-19 — real wide recovery fixture

Closed 7ca20895 in 60887d4 after a verified 300% RAR fixture and 35 passing all-features recovery tests; original Type 2 body and its promotion are preserved above.

## Complete real-archive coverage for recovery percentages above 255%

- **Type:** 1
- **Verified:** yes — owner ruling 6 in 5246582 and original fixture acceptance criterion re-read on 2026-10-19
- **Sources:** ticgit:7ca20895-d409-43f1-8493-e26f8e14c907
- **First seen:** 2026-08-26
- **Last seen:** 2026-10-19

### Description

The approved `Option<u16>` change is implemented on the backend, legacy facade and v2 read handle. Complete the remaining original criterion with a real 300% recovery archive generated outside the build and consumed by a regression test.

### Background

RAR 6.10 permits recovery percentages through 1000%. Owner ruling 6 (5246582) widened the API and the fixture oracle; synthetic unit tests cover 256, 300, 999, 1000 and values beyond `u16::MAX`. The original ticket also requires an archive built with `rar -rr300p`. The manual generator already provides the authorized creation workflow, and both `rar` and `unrar` are installed on this host. Creation during tests remains prohibited.

### Options

- Close using synthetic coverage alone: smallest change, but requires waiving the original real-fixture criterion and cannot test an actual encoder's output.
- Add a real fixture and retain synthetic boundary tests: satisfies every criterion, exercises both encoder interoperability and malformed/boundary values, and adds only a small committed archive plus generator/test documentation. Selected mixed method.

No new owner decision is needed to fulfill the existing criterion. Promoted from Type 2 after manual review of Jev's ready 0.78/review result; the previous entry is preserved in the archive.

### Evidence

- Ticket 7ca20895 explicitly requires a real large-recovery-record fixture generated through `scripts/generate-rar-fixtures.sh`.
- Commit 5246582 records the widening decision; `FIXTURE_RECOVERY` is already `Option<u16>`.
- `src/ffi/wrapper/tests.rs` supplies synthetic wide-value and out-of-range parser tests.
- `rar` and `unrar` resolve under `/opt/homebrew/bin`; the generator keeps CLI creation outside builds/tests.


# Superseded entry 2026-10-19 — requested collapse diagnostic is ready

## Give a listing-only caller a cheap way to learn that a ZIP's listing collapsed duplicate names

- **Type:** 2
- **Sources:** ticgit:2a88cd7f-07dd-4a0b-a09f-6a7560a753ce
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

When a ZIP's central directory holds two or more records with byte-identical names, the `zip` crate keeps only one of them, so `list_files()` shows fewer entries than the file carries. If the crate can attribute the collapse to specific names, the listing succeeds silently with the deduplicated view; only operations that read data (bulk extraction, the integrity walk, the id-addressed stream, a by-name read of the duplicated name) refuse. A caller that works from the listing alone (names, sizes, header CRC32s) has no public way to learn that the listing it was handed is incomplete, and the ticket asks for one that reads no entry data.

### Background

The ZIP backend is the `zip` crate (the only ZIP reader since DCR-009, the design change record that collapsed the former dual ZIP backend into one). That crate indexes entries by name, so records with byte-identical names collapse into the last one. To compensate, `src/ffi/zip_wrapper/raw_directory.rs` walks the raw central directory once and builds a `RawCentralDirectory` index with a set of `duplicate_names` and an `any_undetected` flag for collapses it could not pin to a name; its `is_collapsed()` is `pub(super)`, visible only inside the ZIP wrapper. Three guards in `src/ffi/zip_wrapper.rs` consume that index: `reject_if_duplicate` refuses a by-name read of a duplicated name, `reject_if_collapsed` refuses whole-view operations (`extract_all`, `validate_integrity`, `extract_to_stream` by listing id), and `reject_if_unlocalizable` refuses `list_files()` itself only when the collapse cannot be attributed. The narrow listing gate is deliberate: the rustdoc on `reject_if_unlocalizable` says an archive carrying one ambiguous name must keep listing so its unambiguous entries stay reachable, and the cross-backend single-entry parity suite (`tests/integration/single_entry_defense_parity.rs`) pins that contract. That work closed OI-0001-003 (an open-issues entry, archived as resolved on 2026-09-02). The gap was found from outside the crate: AdvancedDeduplicator (ADD), a downstream consumer, takes per-member evidence from the listing's header CRC32 and size and never reads data, so it never meets any of the refusals and can account for an archive as if the collapsed listing were complete; the consequence for ADD is described in the ticket. ADD has said it will treat a non-empty answer as an archive it cannot account for and register the file as a loose file instead. Nothing public exposes the index today: `v2::ReadArchive::list_files()` returns `&[ArchiveEntry]`, a bare slice with no room for a flag, while `ArchiveEntry` is `#[non_exhaustive]`, so a field could be added to it without breaking callers. Only ZIP produces a collapse; 7z and the libarchive formats list every header record, so the signal would be empty for them. It is type 2 because it adds public API and the shape is open: the ticket offers a names-returning method or a flag, and the project has treated new public surface as an owner decision before (ticket 7dd69d12 and ticket 81f344c0). Done means one public, data-free signal across all backends, plus tests for the ticket's three acceptance cases: a ZIP with two byte-identical `a.txt` records whose payloads differ reports the collapse without a password, distinct names report none, and an unattributable collapse still fails `list_files()`.

### Options

- **A method on the read handle returning the collapsed names** (source: ticket). Add `collapsed_names(&self) -> Result<Vec<String>>` (or similar) to `v2::ReadArchive` and the `Archive` facade, with a `ReadBackend` default that returns an empty list and a ZIP override that reads `RawCentralDirectory` (`ambiguous_names()` already sorts the names). Effort: small, because the index and its sorted accessor already exist. Blast radius: additive only; no existing signature changes. Reversibility: an added public method can only be removed in a breaking release. Record: a new AD (architecture decision record) or a DCR amendment for the public addition.
- **A collapse flag on the listing snapshot** (source: ticket, "an `is_collapsed()` flag on the listing snapshot"). Today the listing is a bare `&[ArchiveEntry]`, so a snapshot-level flag needs either a new listing type returned by `list_files()`, which breaks every caller, or a second accessor next to it, which amounts to the first option with a boolean answer. Effort: medium if the return type changes. Blast radius: every `list_files()` caller in the crate, its tests and the manual. Record: a new AD, and a version bump if the return type changes.
- **A per-entry field on `ArchiveEntry`** (proposed by reopen). Because `ArchiveEntry` is `#[non_exhaustive]`, a field such as a count of shadowed records under this name can be added without breaking callers, and it arrives with the listing the caller already reads. Effort: small to medium (the ZIP listing must join the raw index during listing, and every backend must leave the field at zero). Blast radius: the entry type, its builder and the documentation of its fields. Record: a new AD.
- **Decline, and have the consumer probe through an existing refusal** (proposed by reopen). Today the collapse is observable only as `OperationBlocked` from an operation that `reject_if_collapsed` guards: `extract_all()`, `validate_integrity()`, or the id-addressed `extract_to_stream`. The cheapest of these is a by-id stream request for any one entry, which is refused before any payload is read; on an archive that is not collapsed, though, the same call extracts that entry, so the header-only caller pays for one entry's data it must discard, and an extraction call stands in for a listing signal. Effort: none here. Record: a dated note on the ticket.

Open question: which public shape, if any, should carry the collapse signal? The owner answers it.

### Evidence

- ticket 2a88cd7f (description; no comments)
- src/ffi/zip_wrapper.rs: `fn reject_if_unlocalizable` rustdoc, "Listing is deliberately the *narrow* gate"
- src/ffi/zip_wrapper.rs: `fn reject_if_collapsed`, called from `extract_all`, `validate_integrity` and both `extract_to_stream` paths
- src/ffi/zip_wrapper/raw_directory.rs: `pub(super) fn is_collapsed(&self) -> bool { self.any_undetected || !self.duplicate_names.is_empty() }`
- src/archive/mode_split.rs: `pub fn list_files(&self) -> Result<&[ArchiveEntry]>`
- src/entry.rs: `#[non_exhaustive] pub struct ArchiveEntry`
- src/ffi/zip_wrapper/tests.rs: `test_zip_collapsed_duplicate_refused_outside_the_by_name_paths` asserts `entries.len() == 2` for three raw records
- tests/integration/single_entry_defense_parity.rs: `zip_backend_duplicate_name_rejected`
- docs/project/open-issues-archive.md: `## OI-0001-003: ZIP duplicate-collapse guard is neither source-atomic nor applied across the API`


# Resolution update 2026-10-19 — facade deprecation status corrected

Closed d0c6d813 in f652e12 through AD-0077; AD-0053 is unchanged, documentation hygiene is clean, and all 13 citation tests pass.

## Correct AD-0053's stale claim that `Archive` is not yet deprecated, through a new focused record

- **Type:** 1
- **Sources:** ticgit:d0c6d813-cdbc-41b4-8860-98b54946adf9
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The last amendment of AD-0053 ends by saying the facade removal (its "Step 4") is deliberately not taken because "`Archive` carries no `#[deprecated]` yet". That reason stopped being true one hour after it was written: commit `a4c51db` put `#[deprecated(since = "0.5.0", ...)]` on 65 of `Archive`'s 70 public methods the same evening. The governing record for the facade migration therefore tells anyone planning the removal that the deprecation has not shipped. AD-0053 is over the amendment cap and pinned, so the correction has to be a new focused record that names the real blocker.

### Background

AD-0053 is an architecture decision record (AD) under `docs/records/`, titled "Review 0068 Group D — design baseline for the remaining architectural pass", and its status line calls it the "governing baseline for the unexecuted remainder" of the migration from the legacy `Archive` facade to the typed v2 handles (`v2::ReadArchive`, `WriteArchive`, `ModifyArchive`). Its fourth and final `## Amendment`, dated 2026-09-10 and written for ticket 9448d81e (the now-resolved ticket that gave the v2 handles a real backend), closes under "What remains of the migration." with: "Step 4 is now *possible* and is deliberately not taken here: `Archive` carries no `#[deprecated]` yet, and the ticket is explicit that the deprecation and the removal must not ride one release." That amendment landed in commit `015ad6c` at 21:48 on 2026-09-10, and commit `a4c51db` ("feat(api)!: deprecate Archive's methods in favour of the v2 handles") landed at 22:48 the same evening, on the same ticket, by the same author. At HEAD `src/archive/facade.rs` carries 65 attributes reading `since = "0.5.0"`, and its module docs, under "# Deprecation (0.5.0)", say "Sixty-five of the seventy methods carry `#[deprecated]` naming the v2 handle". The clause is false in the sense it is used — as the reason the removal waits — but literally true of the type: `pub struct Archive` itself carries no attribute, deliberately, because a type-level attribute cannot name a per-method replacement, so the correcting text has to say which of the two senses it means. The conclusion still stands for a different reason: five methods have no v2 counterpart to point a deprecation at (`open_sfx_with_limits`, `open_at_offset_with_limits`, `open_with_sfx_progress_and_limits`, `payload_access`, `commit_changes_with_warnings`), which is ticket 7dd69d12 and its own Type 2 backlog entry. The deprecations are dated 0.5.0 while `Cargo.toml` reads `version = "0.4.0"`, which is ordinary forward-dating for an unreleased version, but the new record should name the release the deprecation belongs to so the removal can be sequenced against a real number. The correction cannot be a fifth amendment: AD-0053 is 512 lines with four amendments, over the 400-line cap in `docs/records/README.md`, and is pinned shrink-only in `scripts/doc-hygiene.sh`, whose R2 rule fails the release gate's `doc-hygiene` lane if a pinned record grows. That README rule sends the next correction to a new focused record registered in `docs/records/index.yaml` with a `mentions:` link to the parent, which is not rewritten and keeps its `status:`; AD-0076 (2026-10-16), written to correct the over-cap DCR-012 (DCR = design change record), is a recent record of exactly this shape. While this stays open, an agent planning the facade removal reads a governing record saying the deprecation has not shipped, and could redo it or put deprecation and removal into one release. It is Type 1 because the README rule leaves one legal channel and the ticket's acceptance criteria fix the content; nothing about the crate is being decided. Done means a new record exists and is registered with `mentions: [AD-0053]`, it distinguishes the two senses and names ticket 7dd69d12 as the real blocker, AD-0053's body and `index.yaml` status are untouched, and `./scripts/doc-hygiene.sh` and `cargo test --test record_citations_test -- --test-threads=2` both pass.

### Options

**Method (source: ticket d0c6d813 acceptance criteria; `docs/records/README.md` amendment cap):**
1. Draft a new AD under `docs/records/` with the next free number (AD-0076 is the highest at HEAD), on the AD-0076 pattern: a Status section saying it is the focused successor for one correction to AD-0053 and that AD-0053's ruling and status are unchanged.
2. Quote the AD-0053 clause verbatim; state the operative sense (false since `a4c51db`: 65 of 70 methods deprecated, per the `src/archive/facade.rs` module docs) and the literal sense (true: the struct carries no attribute, by design).
3. State the real blocker for Step 4 — the five methods with no v2 counterpart, ticket 7dd69d12 — and the release the deprecation is from (0.5.0, against the current 0.4.0 in `Cargo.toml`).
4. Register it in `docs/records/index.yaml` with `mentions: [AD-0053]`; leave AD-0053's entry alone.
5. Run `./scripts/doc-hygiene.sh` and `cargo test --test record_citations_test -- --test-threads=2` and record both native exit statuses.

**Ruled out by the evidence:** a fifth amendment on AD-0053 (the R2 pin in `scripts/doc-hygiene.sh` fails the gate); editing the sentence in place (record bodies are content-immutable); changing AD-0053's `status:` (the README rule forbids it); and folding the correction into ticket 7dd69d12's work, which is a Type 2 decision about new v2 surface and would make a one-file documentation fix wait on an unrelated owner ruling.

### Evidence

- docs/records/AD-0053-r0068-group-d-architectural-pass-design-baseline.md — final `## Amendment` (dated 2026-09-10, written for ticket 9448d81e, headed "D2's reshape landed, and it needed a second half D2 did not name"): "`Archive` carries no `#[deprecated]` yet, and the ticket is explicit that the deprecation and the removal must not ride one release."
- src/archive/facade.rs — module doc "# Deprecation (0.5.0)": "Sixty-five of the seventy methods carry `#[deprecated]` naming the v2"; `grep -c 'since = "0.5.0"'` returns 65
- commit 015ad6c (2026-09-10 21:48 +0900) — the amendment; commit a4c51db (2026-09-10 22:48 +0900) — "feat(api)!: deprecate Archive's methods in favour of the v2 handles"
- Cargo.toml — `version = "0.4.0"`
- AD-0053 is 512 lines with 4 `## Amendment` sections; scripts/doc-hygiene.sh pins it at 4 amendments and 512 lines
- docs/records/README.md — "A record at five `## Amendment` sections, or over 400 lines, takes no further amendment."
- docs/records/AD-0076-dcr-012-version-bump-discharged.md — precedent focused record for an over-cap parent
- ticket 7dd69d12 — five `Archive` methods with no v2 counterpart (the real blocker); ticket 9448d81e — resolved parent work


# Superseded entry 2026-10-19 — requested per-member metadata API is ready

## Expose a public one-pass CRC32-and-size resolver for archive members whose headers carry no CRC32 (AdvancedDeduplicator request)

- **Type:** 2
- **Sources:** ticgit:7fd0626a-9cf0-402c-b7e2-e86796a226ca
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

AdvancedDeduplicator (ADD), a downstream project, fingerprints every archive member as (CRC32, uncompressed size). Some headers carry no CRC32: TAR-family archives, standalone compressed streams, ISO images, AE-2 AES ZIP entries and 7z entries without a stored CRC. For those members the public routes are poor. Calling `extract_to_stream` per member re-decompresses from the start on libarchive formats, so the cost is quadratic. Running `extract_all` and then hashing needs temp space equal to the uncompressed size. The crate already has a private one-pass resolver that serves its content digest. ADD asks for a public, id-keyed v2 API that returns each member's CRC32 and measured size in one payload pass, with nothing staged to disk. Per-entry errors must stay separate from whole-pass errors, and the call must honour the caller's `ExtractionLimits` and cancellation.

### Background

The request was filed on 2026-10-17, and ADD says it will switch its scanner's libarchive arm from extract-all to this call once it exists. The private primitive is `ArchiveState::resolve_crc32_single_pass` in `src/inspection.rs`, added for OI-0001-009 (an open-issues entry) and ticket 82bf8fd4: it builds a `PayloadTarget` for every file entry with no CRC32, keyed on the stable listing id, walks the payloads once through `ReadBackend::visit_payloads_by_listing_id`, and returns a map from id to CRC32. Its only caller is `calculate_content_multiset_digest_and_size`, behind `calculate_manifest_digest` and `calculate_manifest_summary`; `docs/API_REFERENCE.md` already says ADD uses that digest for content-identity matching, so ADD can get one digest over all members but not the per-member values. The id key is deliberate: a path-keyed pass would merge repeated paths, the aliasing removed under OI-0076-002 that DCR-012 (a design change record about the content digest) made load-bearing. Only the libarchive backend implements the one-pass walk; the trait default returns `NotImplemented` and the resolver falls back to per-entry reads. `src/backend.rs` explains why: ZIP's CRC-less entries (AE-2 AES) are random-access seeks into the central directory and 7z's (entries without the optional kCRC digest) are indexed because sevenz-rust2 loads the table of contents up front — so the quadratic cost ADD describes is specific to libarchive formats (TAR family, ISO, standalone streams). The primitive falls short of the request in four ways: it returns CRC32 only, not a measured byte count; it bounds each payload by its declared size exactly, or by the crate's `DEFAULT_MAX_FILE_SIZE` when none is declared, not by the caller's `ExtractionLimits`; it has no progress or cancellation hook; and the first faulty member aborts the whole pass, so a truncated member and an unreadable container come back the same way. It also carries DCR-011's rule that digest methods hold CRC-less entries to their declared size exactly, so a public API has to choose whether "measured size" means bytes actually decoded, as ADD asks, or the declared size enforced; the two differ only on a damaged member. `ExtractionOptions` already carries `limits` and a `progress` callback that the extraction paths honour, so a public call could take the same options. It is Type 2 because it adds public surface to `v2::ReadArchive` (the typed read handle replacing the deprecated `Archive` facade), no recorded decision covers it, and the result type, error model and entry selection become permanent once released. Done means the owner's decision is recorded and, if accepted, the API exists with tests for repeated paths, per-entry versus whole-pass errors, limits and cancellation, and `docs/API_REFERENCE.md` documents it.

### Options

- **A dedicated resolver, as requested (source: ticket).**
  - Shape: for example a `ReadArchive` method taking ids (or "all CRC-less files") and `&ExtractionOptions`, returning per-id `Result<(u32, u64)>` inside a whole-pass `Result`.
  - Build it on `visit_payloads_by_listing_id`, adding measured size, caller limits, progress and cancellation, and continue past a member fault where the backend can. Other backends fall back per entry, as the private resolver does today.
  - Effort: moderate to high.
  - Blast radius: one new public method and result type. The visitor change is shared with the content digest, whose DCR-011 semantics must not move.
  - Record: a new AD (architecture decision record).
- **A general one-pass member visitor (proposed by reopen).** Expose a public call that hands the caller a bounded `Read` for each requested member in one pass, and let ADD compute CRC32, size, or any later hash itself.
  - Effort: similar.
  - Blast radius: larger. Ascending-id ordering, reader lifetime and the limits contract become public promises.
  - Benefit: more general, since no new method is needed when a caller wants a different hash.
  - Record: a new AD.
- **Extend the digest call (proposed by reopen).** Add a variant of `calculate_content_multiset_digest_and_size` that also returns the per-member (id, CRC32, size) list it already computes.
  - Effort: smallest.
  - Blast radius: one method.
  - Limitation: it inherits the digest's whole-pass error model and fixed bounds, so two of ADD's conditions would not be met: per-entry errors and caller limits.
  - Record: an AD or a DCR amendment against the digest contract.
- **Decline (proposed by reopen).** ADD keeps extract-all to a temp directory.
  - Effort here: none.
  - Cost: temp space equal to the uncompressed size, and a large TAR or ISO that fits in no temp directory cannot be fingerprinted at all.

**Open question:** should `v2::ReadArchive` gain a public one-pass, id-keyed per-member CRC32 and size API, and in which shape? The project owner answers it, because it adds public API.

### Evidence

- src/inspection.rs — `fn resolve_crc32_single_pass(&self, entries: &[ArchiveEntry]) -> Result<HashMap<usize, u32>>`, whose rustdoc opens "Resolve every CRC-less file entry's CRC32 in a **single** traversal of the archive" and cites OI-0001-009 and ticket 82bf8fd4
- src/inspection.rs — only caller: `calculate_content_multiset_digest_and_size`; `crc32_of_bounded_payload` uses `HardCapReader::exact(reader, declared)` or `HardCapReader::ceiling(reader, crate::security::DEFAULT_MAX_FILE_SIZE)`
- src/backend.rs — default `visit_payloads_by_listing_id` returns `ArchiveError::not_implemented(...)`; "Only libarchive overrides this"
- src/ffi/libarchive_wrapper/reader.rs — `pub(crate) fn visit_payloads_by_listing_id(` (the one-pass walk)
- docs/API_REFERENCE.md — "the libarchive backend resolves **all** of its CRC-less entries in a single traversal" ... "Used by AdvancedDeduplicator for content-identity matching."
- src/options.rs — `ExtractionOptions` fields `pub(crate) limits: ExtractionLimits`, `pub(crate) progress: Option<Box<dyn ProgressCallback>>`
- src/archive/mode_split.rs — v2 `ReadArchive` has `extract_to_stream`, `extract_to_stream_with_options`, `extract_all`, `calculate_content_multiset_digest_and_size`; no per-member CRC API
- docs/records/DCR-011-digest-exactness-for-crc-less-entries.md — "Digest methods hold CRC-less entries to their declared size exactly"
- ticket 82bf8fd4 (resolved, added the private one-pass walk)

# Discharged 2026-10-19 — fresh-consumer repair and register verification

Tickets f008ed5a and 67219932 closed after commits 80f9330 and e03feb2 respectively. The source entries below are preserved as written. The external probe now compiles its positive consumer and rejects all 15 negative cases; the two OI entries are archived with clean doc hygiene.

## Keep fresh consumers on the supported ZIP API and distinguish probe setup failures

- **Type:** 1
- **Verified:** yes — fresh external probe failed before any visibility assertion on 2026-10-19
- **Sources:** ticgit:f008ed5a-6882-453f-a5ba-e8b55520369d
- **First seen:** 2026-10-19
- **Last seen:** 2026-10-19

### Description

The `zip = "2.2"` requirement admits 2.6.1, whose generic `ZipFile` type does not compile with this wrapper. The checkout's ignored lock selects 2.4.2 and hides the problem. Keep dependency resolution on the supported 2.4 patch line and make the encapsulation probe identify setup failures accurately.

### Background

The standalone probe for 67219932 selected 2.6.1 and failed with six E0107 errors before compiling its negative tests. It then described missing diagnostics as successful field access. Native exit 1 correctly rejected the gate, but the explanation was wrong. The two register entries remain open pending a successful probe.

### Options

- Constrain production and dev ZIP requirements to the supported 2.4 patch line and add a positive setup target before negative probes. Selected: repairs fresh consumers while preserving the tested backend.
- Upgrade the wrapper to the generic dependency API: broader backend/test changes and new behavioral validation, unnecessary for restoring the existing supported API.
- Seed only the probe with the checkout lock: masks the same failure for fresh downstream consumers and leaves the published requirement incorrect.

### Evidence

- Native external-probe failure archive `0ef2931a63fe4d35`: six E0107 diagnostics under ZIP wrapper sources; no probe reached type checking.
- Registry sources: 2.4.2 declares `ZipFile<'a>`; 2.6.1 declares `ZipFile<'a, R: Read>`.
- Both ZIP requirements in `Cargo.toml` currently permit every 2.x minor release.

## Close and archive two open-issues entries whose work is finished: OI-0001-005 and OI-0075-004

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:67219932-dbdf-4e24-b35a-ebab93812c01, docs/project/open-issues.md#OI-0001-005 (Status OPEN; box 3 waits on ticket c1296744, resolved), docs/project/open-issues.md#OI-0075-004 (Status PARTIALLY LANDED; all boxes ticked)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Two entries in `docs/project/open-issues.md` describe finished work but cannot leave the live register because their own text says otherwise. OI-0001-005 (entry-kind rules on `ArchiveEntryBuilder`) still has `Status: OPEN` and an unticked third box that waits on the field demotion of ticket c1296744 — which landed on 2026-09-10 (commit `db66e9f`, all `ArchiveEntry` fields now crate-private). OI-0075-004 (Review 0075's API and SFX/RAR batch) has every box ticked and its Status says all fourteen items are resolved, but the Status word is still "PARTIALLY LANDED" and one table row is still marked "PARTIALLY RESOLVED" for work that shipped in the 0.5.0 window. Each needs its Status and boxes brought up to date and then a verbatim move to `docs/project/open-issues-archive.md`.

### Background

The repository's `CLAUDE.md` section "Register Archive Paths" says `docs/project/open-issues.md` holds live work only, and that an entry is discharged only when its `- **Status:**` line reads RESOLVED, CLOSED, WONTFIX or DUPLICATE, every `### Verification` box is ticked, and the body records no pending work; a discharged entry moves verbatim to `docs/project/open-issues-archive.md` and is listed in the live file's `## Archived entries` index so a citation by id still resolves. The last passes that did this were commits `eaf522e` and `3d535d8` on 2026-10-09 (ticket d8f6b11a, ten entries) and `4646f5b` on 2026-10-15 (OI-0076-005). OI-0001-005 comes from Review 0001 finding R0001-0043: the builder could produce a `Directory` with a payload size or a `File` with a link target. Its 2026-09-10 update records the owner's 2026-09-05 ruling that `ArchiveEntryBuilder::build()` became fallible and that `entry_kind_violation` now refuses a `crc32` on a `Directory`, and boxes 1 and 2 were ticked then. Box 3 ("Existing `ArchiveEntryBuilder` call sites migrated") was left for "the field demotion in ticgit c1296744"; at HEAD every field of `ArchiveEntry` in `src/entry.rs` is `pub(crate)`, `ArchiveEntry::new` and `ArchiveEntry::directory` carry `#[deprecated(since = "0.5.0")]`, and `scripts/encapsulation-probe.sh` proves from an external crate that `e.path` cannot be read and `e.entry_type` / `e.crc32` cannot be assigned. Ticket c1296744 is resolved, and `docs/backlog.md`'s 2026-09-10 note already says "OI-0001-005 and OI-0076-005 both close"; only the register did not follow. OI-0075-004 bundles fourteen Review 0075 findings; its Status lists them all as landed, its 2026-08-17 update closes the last (R0075-0084, the streaming digest walk, ticket 93272f13, resolved), and all three boxes are ticked. The rows that still read as future work are now done in the tree: R0075-0078's "v0.4 deprecates them and demotes the public fields" (deprecations and `pub(crate)` fields in 0.5.0), R0075-0031's deferred creation of `TarZst` / `TarLz4` / `TarLzma` (writable since 2026-08-04 per `src/options/writable_format.rs`), R0075-0083's "v0.4 will deprecate" `detect_multipart` (the facade method is deprecated since 0.5.0), and R0075-0081's un-deprecated flat options bag (`CompressionOptions::new` and `Archive::create` are deprecated since 0.5.0). `scripts/doc-hygiene.sh` rule R1 flags an entry with a terminal Status, no unticked box and no pending keyword as stranded, so once either Status is corrected the gate will demand the move — the edit and the move belong in one change; a keyword scan of both entries at HEAD finds none of R1's words. This is type 1: no decision is open, only bookkeeping against evidence already in the tree. Done means both entries carry a terminal Status naming their evidence, OI-0001-005's third box ticked with a dated comment, both moved verbatim to the archive and indexed, and `scripts/doc-hygiene.sh` clean.

### Options

Method (proposed by reopen), one change for both entries:

1. Re-confirm each fact against the tree on the day: `ArchiveEntry`'s fields `pub(crate)`, the deprecations on `ArchiveEntry::new` / `directory`, `scripts/encapsulation-probe.sh`'s `ArchiveEntry` probes, and the writable compressed-tar formats.
2. OI-0001-005: set Status to `RESOLVED 2026-09-10` naming ticket c1296744 and commits `4726550` and `db66e9f`; tick box 3 with a dated HTML comment saying what was read; leave the 2026-09-02 and 2026-09-10 updates as written.
3. OI-0075-004: set Status to `RESOLVED`, keeping the existing text after it; append a dated closure note to the R0075-0078 row, as was done for R0075-0084, naming the 0.5.0 deprecations and the field demotion.
4. Move both entries verbatim to `docs/project/open-issues-archive.md` and add one line each under `## Archived entries` in the live file, with a sentence in that section's preamble for this move, matching the 2026-10-09 and 2026-10-15 ones.
5. Confirm neither is owned by an open ticket (c1296744, 93272f13 and d8f6b11a are all resolved) and run `scripts/doc-hygiene.sh` to a clean exit.

No alternative route: the CLAUDE.md rule leaves no other way to discharge an entry, and leaving them is the failure the 2026-09-13 compaction was run to fix.

### Evidence

- CLAUDE.md — "Register Archive Paths": "An entry is discharged only when its `- **Status:**` line reads `RESOLVED`/`CLOSED`/`WONTFIX`/`DUPLICATE`, **every** `### Verification` box is ticked, and the body records no pending work."
- docs/project/open-issues.md — OI-0001-005: "- **Status:** OPEN"; box 3 comment: "This box moves with the field demotion in ticgit c1296744."
- src/entry.rs — every field of `pub struct ArchiveEntry` is `pub(crate)`; `ArchiveEntry::new` and `ArchiveEntry::directory` carry `#[deprecated(since = "0.5.0", ...)]`
- commit db66e9f — "feat(api)!: demote the eight encapsulated structs' fields, and prove it from outside the crate"
- scripts/encapsulation-probe.sh — probes `ArchiveEntry::path read|E0616`, `ArchiveEntry::entry_type write|E0616`, `ArchiveEntry::crc32 write|E0616`, `ArchiveEntry struct literal|E0639`
- docs/backlog.md — 2026-09-10 note: "OI-0001-005 and OI-0076-005 both close."
- docs/project/open-issues.md — OI-0075-004 Status: "PARTIALLY LANDED ... **All 14 R0075 OI items resolved.**"; R0075-0078 row: "**PARTIALLY RESOLVED 2026-04-30** ... v0.4 deprecates them and demotes the public fields"
- src/options/writable_format.rs — "`TarZst` / `TarLz4` / `TarLzma` joined it on 2026-08-04"
- src/archive/facade.rs — `#[deprecated(since = "0.5.0", note = "use unified_archive::v2::ReadArchive::detect_multipart")] pub fn detect_multipart` and `#[deprecated(since = "0.5.0", note = "use unified_archive::v2::WriteArchive::create")] pub fn create`
- scripts/doc-hygiene.sh — R1 flags "fully discharged entries" with a terminal Status, no `- [ ]` and no pending keyword
- commits eaf522e, 3d535d8 (2026-10-09) and 4646f5b (2026-10-15) — previous archival moves
- ticket c1296744 (resolved), ticket 93272f13 (resolved)

# Discharged 2026-10-19 — ZIP listing coverage diagnostic

Ticket 2a88cd7f closed in 7a83888 after the requested API, AD-0078 and focused verification. The entry below is preserved verbatim.

## Expose a header-only diagnostic for ZIP listing collapse

- **Type:** 1
- **Sources:** ticgit:2a88cd7f-07dd-4a0b-a09f-6a7560a753ce
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Add the requested `ReadArchive::collapsed_names(&self) -> Result<Vec<String>>` diagnostic so a listing-only caller can learn that a ZIP view omits duplicate-name records without decoding their payloads.

### Background

The raw ZIP central-directory index already identifies attributable duplicate names and unattributable collapse. Listing intentionally permits the former so unambiguous entries remain accessible, while whole-view operations refuse incomplete coverage. AdvancedDeduplicator explicitly requests a public, cheap signal and proposes this method signature. The prior Type 2 entry inferred an approval requirement from unrelated API decisions; this ticket already requests the addition and contains concrete acceptance cases.

### Options

- Add the requested accessor on the v2 read handle, return sorted attributable names, fail on unattributable collapse, and return an empty list for backends whose listings preserve records. Selected: uses the existing cache and preserves listing behavior.
- Change the listing return type or add per-entry collapse fields: broader public changes and builder work without improving the requested archive-level decision.
- Reject every collapsed listing: violates the deliberate contract that unambiguous names remain reachable.

Promoted on 2026-10-19 after Jev classified ready (0.85, margin 0.70, auto). Record the additive contract and test differing payloads under identical names, distinct names, password-free/header-only inspection, and continued refusal of unattributable collapse. The original request does not require expanding the deprecated legacy facade.

### Evidence

- Original ticket requests a public diagnostic on `ReadArchive` and offers `collapsed_names(&self) -> Result<Vec<String>>`.
- `src/ffi/zip_wrapper/raw_directory.rs`: cached duplicate names, unattributable-collapse flag, and sorted name accessor.
- `src/ffi/zip_wrapper.rs`: the raw scan uses the cached file descriptor; listing and extraction have deliberately different refusal guards.
- Existing single-entry parity tests preserve access to unambiguous entries.

# Discharged 2026-10-19 — RAR listing timestamp repair

Ticket 5ac89b21 closed in 86991e8 after real-archive red/green regressions and component checks. The original entry below is preserved verbatim. Separate filesystem timestamp and Intel precision work remains live as b8767f9b and b81fcef0.

## RAR listing invents modification times for entries dated before 1970 or stored without one

- **Type:** 1
- **Verified:** yes, in part — reopen 2026-10-18 reproduced only part of the claim at HEAD 4cadcef, and this entry describes that part alone; the rest is in the verdict comment on the ticket
- **Sources:** ticgit:5ac89b21-c416-478a-9a2e-4de0afa5deee
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The modified time the crate lists for a RAR entry comes from a high-resolution Windows timestamp, and when that is missing or earlier than 1970 the code falls back to the older DOS date field. For exactly those cases UnRAR computes the DOS field from a number that has already wrapped around, so the listing publishes a far-future date (2042 for a 1969 file in the probe, 2057 for a file stored without a time) instead of reporting the time as unknown. The extracted file's on-disk time is set separately by UnRAR and does not match the listing.

### Background

The item comes from finding F5 of docs/architecture/insight/unrar-file-bridge.md (filed as F12 on 2026-10-16) and is TicGit ticket 5ac89b21, TicGit being the repository's local ticket tracker; a second reader checked it on 2026-10-18 against commit 4cadcef. UnRAR, the vendored RARLAB C++ library under src/ffi/native/unrar/, gives the crate two modification times per file header: a 64-bit Windows FILETIME (100-nanosecond ticks since 1601) and a 32-bit DOS date-time whose year field holds years since 1980 in seven bits. parse_header_named in src/ffi/wrapper.rs converts the FILETIME with filetime_to_system_time, the conversion that DD-020-002 (a design-decision record, now archived) corrected, and that function deliberately returns None for times before 1970 rather than clamping them (review finding R0069-0030). The very next statement, '.or(modified)', then falls back to dos_time_to_system_time whenever that returned None, undoing the policy for the cases it was written for. In the vendored library both fields come from the same internal time: dll.cpp fills the FILETIME from hd->mtime.GetWin() and the DOS field from hd->mtime.GetDos(), and GetDos goes through RarTime::GetUnixNS, an unsigned subtraction that wraps for any time before 1970 and for an unset time. The probe needed a hand-patched fixture, because rar 7.23 on macOS cannot store a pre-1970 time correctly (it wrote a wrapped 2009 value); with a genuine 1969-06-15 03:30:45.5 UTC FILETIME in the header the crate listed 2042-01-03 12:05:18 UTC, and an entry stored with no time at all (rar -tsm-) listed 2057-07-22. The ticket predicted 1969 would list as 2097; that would hold only if UnRAR computed the DOS year from the real date, which it does not. The on-disk time of an extracted file does not come from the crate's conversion at all: UnRAR applies the header mtime itself (SetCloseFileTime in extract.cpp; only the modification time is requested, since RAROptions::Init leaves the creation- and access-time settings at EXTTIME_NONE), and the crate overrides it only when preserve_times is false. The ticket also predicted the extracted file would carry the true 1969 time; on the HFS+ volume the probe could use, it carried 2554-01-03 from the same unsigned wrap, the stock unrar 7.23 tool behaved identically, and APFS was not tested. Sub-second precision on disk depends on UnRAR's UNIX_TIME_NS macro, which os.hpp defines only when _POSIX_C_SOURCE is at least 200809L or the target is Apple arm64; preprocessing UnRAR's headers with build.rs's defines confirmed it is set for arm64 macOS and not for x86_64 macOS, so Intel Macs write whole seconds through utime() while the listing keeps 100-nanosecond ticks. While this is open, any caller that sorts, filters or compares RAR entries by modified time sees invented dates for old or undated entries, contrary to the crate's stated None-for-pre-1970 policy. The listing fix is ready (type 1): the policy exists and the ticket's acceptance explicitly accepts 'lists None rather than a wrapped year'. Done looks like pre-1970 and undated RAR entries listing None, with the on-disk year-2554 problem and the Intel precision tracked as a separate item.

### Options

Method (proposed by reopen): in parse_header_named, take modified from filetime_to_system_time alone and delete the dos_time_to_system_time fallback, together with the function and its unit test if nothing else uses them. The fallback cannot add information with this library: the DOS field is derived from the same internal time as the FILETIME, and the fallback is reached only when the FILETIME is zero or before 1970, exactly the cases where UnRAR's DOS value is computed from a wrapped number. Keeping the fallback but restricting it, for example to a zero FILETIME, would still publish the 2057-style date measured for an undated entry, so it does not meet the acceptance. Add two fixtures: a RAR5 entry whose header carries a pre-1970 FILETIME (the rar tool on Unix cannot write one, so a generated archive's time record is patched and its header CRC recomputed, as the probe did) and an entry stored with -tsm-, both asserting that modified is None. The on-disk mismatch lies outside this item's acceptance and belongs to a new item: UnRAR stamps year 2554 on pre-1970 entries and whole seconds on Intel macOS. It could be addressed by having finalize_staged_file stamp the time derived from the header FILETIME itself (it already stamps the current time when preserve_times is false) or by patching the vendored RarTime arithmetic; that choice belongs to the new item, alongside 8371477d, which covers directory times UnRAR stamps directly.

### Evidence

- src/ffi/wrapper.rs parse_header_named: 'let modified = filetime_to_system_time(header.mtime_low, header.mtime_high).or(modified);' where modified was 'dos_time_to_system_time(header.file_time)'
- src/ffi/wrapper.rs filetime_to_system_time rustdoc: 'or None for pre-1970 timestamps rather than collapsing them to UNIX_EPOCH (R0069-0030)'
- src/ffi/native/unrar/dll.cpp RARReadHeaderEx: 'D->FileTime=hd->mtime.GetDos();' and 'uint64 MRaw=hd->mtime.GetWin();'
- src/ffi/native/unrar/timefn.cpp: 'uint64 RarTime::GetUnixNS()' returning 'itime*(1000000000/TICKS_PER_SECOND)-ushift'; GetDos packs '((lt.Year-1980)<<25)' from GetLocal, which starts from GetUnix()
- src/ffi/native/unrar/extract.cpp: 'CurFile.SetCloseFileTime(Cmd->xmtime==EXTTIME_NONE ? NULL:&Arc.FileHead.mtime, ...)'; options.cpp RAROptions::Init sets only 'xmtime=EXTTIME_MAX;' after zeroing
- src/ffi/native/unrar/os.hpp: '#if _POSIX_C_SOURCE >= 200809L || defined(__APPLE__) && defined(__arm64__)' guarding '#define UNIX_TIME_NS'
- Second-reader probe 2026-10-18 at commit 4cadcef: a 1969-06-15 03:30:45.5 UTC FILETIME listed as 2042-01-03 12:05:18 UTC and extracted with mtime 2554-01-03 on HFS+; an entry without a stored time listed 2057-07-22; clang preprocessing of rar.hpp set UNIX_TIME_NS for arm64 and not for x86_64
- docs/records/DD-020-002-unrar-filetime-epoch-offset.md
- docs/architecture/insight/unrar-file-bridge.md, finding F5
- ticket 8371477d

# Discharged 2026-10-19 — historical RAR disk timestamps

Closed ticket b8767f9b-8ffa-4c63-8c93-bd1d2773ce98 after commit `9921184`, seven timestamp regressions and the documented component checks. Full workspace validation remains pending in the active goal. Entry below is preserved verbatim.

## Repair pre-1970 filesystem mtimes during RAR extraction

- **Type:** 1
- **Verified:** yes — real RAR5 extraction and SDK source checked 2026-10-19
- **Sources:** ticgit:b8767f9b-8ffa-4c63-8c93-bd1d2773ce98
- **First seen:** 2026-10-19
- **Last seen:** 2026-10-19

### Description

Restore a representable pre-1970 mtime during timestamp-preserving RAR extraction instead of applying the SDK's unsigned Unix-time wrap. Keep the established listing policy (`None` for pre-epoch values).

### Background

The independent RAR5 FILETIME fixture stores 1969-06-15 03:30:45.5 UTC. Its data validates and extracts correctly, but stock UnRAR 7.23 applied a 2554 date on Temp and the library reached the signed-nanosecond ceiling on Scratch. `GetUnixNS` subtracts the epoch offset in an unsigned type. Ticket 5ac89b21 removes a separate DOS fallback from listing and does not correct the SDK-written filesystem metadata.

### Options

- Correct the staged-file time in Rust from the raw FILETIME: uses the existing finalization boundary but requires carrying that timestamp through affected paths.
- Correct signed conversion in the vendored SDK: repairs the source of the wrap but requires quotient/remainder and platform boundary checks.
- Suppress historical timestamps: loses representable metadata and does not fulfill timestamp preservation.

Choose the smallest complete conversion repair after tracing the affected paths. This is implementation work under the existing preservation contract; no new public API decision is required. Preserve normal times and the explicit preservation-off behavior.

### Evidence

- `tests/rar_timestamp_test.rs`: valid stored RAR5 fixture, payload verification and listing/disk observation.
- Native red run `f12885159c6835b5` records the library's incorrect extracted timestamp.
- Stock `unrar t` passes; `unrar lt` output `5bd816ed47e23cd1` reports the wrapped future date.
- `src/ffi/native/unrar/timefn.cpp::GetUnixNS` and `file.cpp::SetCloseFileTimeByName` carry the unsigned conversion to filesystem syscalls.

# Discharged 2026-10-19 — structural R1 completion checks

TicGit `fc850ffd-9346-46b1-abc7-4a9d897c94a8` closed after implementation `aaa5ef4`, 13 regression tests, restored native gate probes and a clean current-tree gate. The entry below is preserved verbatim.

## Make the doc-hygiene gate's "stranded open-issues entry" check read structure, not keywords

- **Type:** 1
- **Sources:** ticgit:fc850ffd-9346-46b1-abc7-4a9d897c94a8
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Rule R1 of `scripts/doc-hygiene.sh` flags an entry in `docs/project/open-issues.md` (the live open-issues register) as finished but not archived when three things hold: a terminal status, no unticked box, and no "pending prose". The third test is a case-insensitive keyword regex (`pending`, `TBD`, `not yet`, `remains open`, `follow-up` and four more) over the whole entry, including its historical problem text and the HTML evidence comments that quote what was read. So a keyword used in the past tense, in a negation or about another entry hides a finished entry, and real outstanding work worded without a keyword goes undetected. Whether an entry counts as archivable currently depends on its wording.

### Background

The doc-hygiene script runs as the first lane of `scripts/release-gate.sh` and is the only automated check over the documentation, so it is all that stops the live register from refilling with finished entries, the problem the 2026-09-13 register compaction was run to fix. The register's own header states the rule: an entry moves to `docs/project/open-issues-archive.md` only when its status is terminal, every `### Verification` box is ticked and its body records no pending work. R1's first two conditions check that structurally; the third approximates the last with the regex `\b(pending|TBD|to be decided|decide later|open question|not yet|still needs|remains open|follow-up)\b` applied to the full entry block, which is still in the script at HEAD 4cadcef. The ticket was filed on 2026-10-09 from the first dataset large enough to measure it: while working ticket d8f6b11a, sixteen entries marked resolved were checked by hand, and R1 disagreed with the human reading on eleven. Ten entries were genuinely discharged (archived in commit 3d535d8), and R1 would have flagged only one; the other nine were hidden by phrases such as "not a pending fd follow-up". The sharper case was OI-0076-005, which had real outstanding manual work but passed only because a correction happened to say "remains open". That specific example has since resolved: commit 01369f6 fixed the manual sentence the ticket quotes, and commit 4646f5b archived OI-0076-005 on 2026-10-15. The defect is unchanged, though. At HEAD the gate is green (`bash scripts/doc-hygiene.sh` exits 0), and every live entry with a terminal status still has an unticked box, so the keyword test is not deciding anything today; it will decide the next time an entry's last box is ticked. It is type 1 because the acceptance criteria define done and the direction is set by evidence: a fix that stays a keyword scan cannot tell "not a pending follow-up" from "is pending". Done means a keyword appearing only in an HTML comment, a negation or a cross-entry reference no longer suppresses the check; a discharged-looking entry with outstanding work worded outside the list is caught; each of the four probe shapes is shown to fire with the tree restored afterwards; and the script stays green on the current tree with no pinned-baseline growth.

### Options

Method:
1. Read only the parts of an entry that state its current position, not the whole block: its `Status:` line, plus a declared outstanding-work field or the update and residual sections. Strip `<!-- ... -->` spans and the Problem section from what is read; the ticket measured that excluding HTML comments alone removes four of the nine false suppressions. (source: ticket, "Scope the search")
2. Make the outstanding-work signal structural: require a field such as `- **Outstanding:** none` on an entry with terminal status, so R1 reads a field instead of scanning prose. Add the field to the terminal-status entries in the live register at the same time, which keeps the gate green with no baseline growth. (source: ticket, "Make it structural instead")
3. Probe the change against the four shapes (a historical mention, a negated mention, a mention of another entry's state, and a real outstanding clause using none of the keywords), show each firing, and restore the tree after each. The 2026-09-13 pass had a probe match an archived neighbour; commit 2f02455 had to reword 17 reason lines. (source: ticket, "Cautions carried from the last gate change")
4. Land it as its own build/tooling commit, never folded into a docs commit, with `bash scripts/doc-hygiene.sh` green afterwards. (source: ticket, the same cautions section)

A narrower route keeps a keyword scan but limits it to the status and update sections without adding a field (source: ticket, "Scope the search"). The ticket's own evidence rules this out as a complete fix, because negation is not solvable by a regex, so it would leave the over-suppression half of the defect. Adding the field changes the register's entry format, so `/reopen` and the register's header guidance must describe the field too (proposed by reopen).

### Evidence

- ticket fc850ffd (description; no comments)
- scripts/doc-hygiene.sh: `PEND = re.compile(r'\b(pending|TBD|to be decided|decide later|open question|not yet|still needs|remains open|follow-up)\b', re.I)` applied to the whole `## OI-` block
- scripts/doc-hygiene.sh: `if re.search(r'^\s*-\s*\[ \]', blk, re.M) or PEND.search(blk): continue`
- `bash scripts/doc-hygiene.sh` at 4cadcef: exit 0, "doc-hygiene: clean"
- docs/project/open-issues-archive.md: "is therefore **accepted-permanent** for this architecture, not a pending fd follow-up."
- commit 3d535d8 "docs(open-issues): archive the ten entries that were in fact discharged"
- commit 01369f6 removed "All fields are public" from manual/reference/user/en/options-and-defaults.md; commit 4646f5b archived OI-0076-005
- ticket d8f6b11a (closed): "Sixteen open-issues entries say RESOLVED while their own evidence says otherwise"

## Implement the requested one-pass per-member CRC32 and measured-size API

- **Type:** 1
- **Sources:** ticgit:7fd0626a-9cf0-402c-b7e2-e86796a226ca
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Implement the explicitly requested public v2 API returning CRC32 and measured byte counts by stable listing id, in one payload pass without disk staging, respecting caller limits and cancellation and distinguishing member failures from container failures.

### Background

AdvancedDeduplicator needs per-member values when headers omit CRC32. The current private digest resolver shares a traversal on libarchive, but returns only CRC32, uses fixed/exact bounds, aborts on the first error and has no caller cancellation. Other backends fall back to per-entry reads. Exposing that map alone cannot meet the request. The earlier Type 2 classification inferred an approval gate from the fact that an API is public; the original ticket already requests that surface and supplies behavioral constraints.

### Options

- Dedicated metadata resolver/report: selected. Accept listing ids, retain each member's measured result or error, distinguish a failed/aborted traversal from completed coverage, and enforce the requested limits/cancellation. Share internal traversal machinery while preserving the existing digest contract.
- General public member-reader visitor: similar implementation effort with extra lifetime/order promises, beyond the metadata request.
- Return the digest's private map: smaller but does not satisfy measured size, caller limits, cancellation or error separation.
- Keep extract-all or repeated reads: retains the disk-space or repeated-decompression problem the request addresses.

Promoted 2026-10-19 after Jev classified ready (0.95, margin 0.90, auto). Record the additive API contract during implementation; substantial engineering remains. Verify one-pass behavior per backend rather than assuming the existing fallback meets it. Preserve duplicate ids/paths correctly and never count an unvisited member as successful after a container abort.

### Evidence

- Original ticket expressly requests the public id-keyed API and its traversal, resource and error guarantees.
- `src/inspection.rs::resolve_crc32_single_pass` returns only a CRC map, applies the digest's fixed size policy and falls back on `NotImplemented`.
- `src/backend.rs::visit_payloads_by_listing_id` has a libarchive override and a default refusal.
- DCR-011's existing digest exactness remains a separate contract, unaffected by this addition.

## Add regression tests for the small Review 0076 fixes that still have none

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:788159fe-eafa-459e-9f3e-9235e2e98b2a, docs/project/open-issues.md#OI-0076-008 (Status; Verification boxes)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

OI-0076-008 bundled 22 small fixes from Review 0076; the code for all of them landed by 2026-07-06, but its first Verification box, "Each sub-item has a regression where applicable", is unticked. A grep of `tests/` and of the in-crate `#[cfg(test)]` modules at HEAD finds no test that would fail if these fixes were reverted: R0076-0015 (`ZipWriter::add_file_from_data_with_metadata` can be cancelled mid-write); R0076-0012, -0064 and -0065 (cancellation in the backend extraction loops, mid-entry copies and creation progress returns the typed `ArchiveError::Cancelled` rather than a format error); R0076-0047 (libarchive's disk-copy refusal carries the caller's operation name); R0076-0018 (a `ZipWriter` dropped after a failed finalize warns, without panicking); R0076-0013 (a failed parent-directory fsync in `AtomicOutputFile::commit` warns instead of being swallowed); and R0076-0070 (the UnRAR progress byte counter saturates). The register names only 0015, 0013 and the failure half of 0018; the other three are found by this pass.

### Background

OI-0076-008 ("Misc small correctness items (residual)") is an open-issues entry (OI) in `docs/project/open-issues.md` holding 22 review findings from Review 0076, numbered R0076-0009 through R0076-0093, each a small independent fix. Its Status reads "RESOLVED (code) 2026-07-06; **verification outstanding** 2026-10-09", and neither of its two Verification boxes is ticked. The first box was reworded on 2026-08-12 to say regressions live in `#[cfg(test)]` modules under `src/`, with a note that five sub-items had no regression anywhere, "R0076-0009/0062, R0076-0015 among them"; the 2026-10-09 re-check (ticket d8f6b11a) found 0009/0062 now covered, 0015 unchanged, 0013 untested and 0018 tested only on its success path. This pass checked each sub-item against the tree for a test that would fail on revert. Covered: 0009 and 0062 by `tests/stream_bound_test.rs` (`cap_below_declared_size_is_refused_by_staging_backends` and siblings), 0046 by `checksum_failure_classifier_matches_known_messages` in `src/ffi/libarchive_wrapper.rs`, 0048 by `test_zip_wrapper_backslash_entry_opens_by_listed_name`, 0069 by the three `filetime_conversion_*` tests in `src/ffi/wrapper/tests.rs`, 0074 and 0075 by `src/archive/sfx_fallback_error_tests.rs`, 0091 by `tests/digest_exactness_test.rs` and the `HardCapReader` tests in `src/streaming.rs`, and 0093 by the tiny-file extension-fallback tests in `src/format.rs`. Not applicable: 0023, 0024, 0025 and 0026 changed `build.rs`, which `cargo test` does not exercise, and three of them are moot today because `build.rs` compiles UnRAR with the `cc` crate, no longer invokes `make` and no longer stages sources; 0063's checked arithmetic guarded the 7z extract-to-memory loop, which the tree no longer has — `SevenZArchive::extract_to_memory_capped` in `src/ffi/sevenz_wrapper.rs` delegates to the shared `ffi::common::read_entry_to_memory_capped`, the same substitution the register's 2026-10-09 update records for 0009/0062. For R0076-0012/0064/0065, the typed `Cancelled` variant is asserted only in `tests/integration/sfx_staging_progress.rs` and the `extract_file` tests in `src/extraction.rs`, neither of which is a path these fixes touched; `tests/creation_progress_test.rs` checks only that the message contains "cancel", and the RAR contract tests check only that extraction stopped or failed. Nothing in `src/` or `tests/` calls `ZipWriter::add_file_from_data_with_metadata` (the one call of a method by that name is on the libarchive writer, in a test), but it stays public through `pub mod ffi`, and `write_data_chunked` is exercised only through `add_file_from_data`. R0076-0047's refusal lives in libarchive's `copy_data` and only fires when decoded bytes exceed the per-entry cap during the disk copy; no test drives `extract_all` or `extract_file` into it and checks the `operation` field. R0076-0013 and the failure half of R0076-0018 need a way to make `sync_parent_dir` or `ZipWriter::finish` fail on demand, which production code does not offer. The second Verification box, a recorded gate run over the backend matrix, rides ticket ca2ac0c8 (open: the feature profile behind the `test-v2-api-only` release-gate lane does not build) and is outside this item. This is type 1: every test here can be written and run on the macOS dev host. Done means each uncovered sub-item has a test that fails when its fix is reverted, or a written "not applicable" reason, and the first box is ticked with a comment naming them.

### Options

Method (proposed by reopen), in order of how cheaply each test can be made to fail on revert:

1. **R0076-0015** — in `src/ffi/zip_writer.rs`'s test module, mirror `tests/creation_progress_test.rs::progress_callback_break_cancels_creation_zip` against `add_file_from_data_with_metadata` with a payload larger than one write chunk, and assert `ArchiveError::Cancelled`.
2. **R0076-0012/0064/0065** — tighten the existing cancellation tests to `matches!(err, ArchiveError::Cancelled { operation })` with the expected label: `extract_all` on a multi-entry ZIP, 7z, tar (libarchive) and RAR fixture, a mid-entry break on a payload large enough to span chunks, and the creation test.
3. **R0076-0047** — drive libarchive's disk-copy refusal through both `extract_all` and `extract_file` and assert `OperationBlocked` with the right `operation`; a raw `.gz` stream read through libarchive, extracted under a `max_file_size` smaller than its decoded length, is the fixture shape that reaches it (how the copy-stage cap is derived is documented beside `copy_data` in `src/ffi/libarchive_wrapper/reader.rs`).
4. **R0076-0070** — a unit test that seeds the UnRAR progress counter near `u64::MAX` and checks it saturates.
5. **R0076-0013 and R0076-0018's failure path** — two genuine routes: add a test-only way to make `sync_parent_dir` / `ZipWriter::finish` fail and assert the warning path returns `Ok` (for 0013) and does not panic (for 0018); or record them as "not applicable" in the box comment, which the box's own "where applicable" wording allows, on the ground that a fault-injection seam in production code costs more than the regression it buys.

Each new test should be checked by reverting its fix locally, seeing it fail, and restoring. Then tick the first box with a dated comment listing the covered, not-applicable and moot sub-items.

### Evidence

- docs/project/open-issues.md — OI-0076-008 Status: "neither `### Verification` box ticks: R0076-0015 has no regression anywhere"
- docs/project/open-issues.md — OI-0076-008 box 1 comment (2026-10-09): "Two more are uncovered: R0076-0013's `eprintln!` in `AtomicOutputFile::commit` has no test, and `test_zip_writer_drop_finishes` exercises only the success path of R0076-0018's `Drop`."
- src/ffi/zip_writer.rs — `pub fn add_file_from_data_with_metadata` ("R0076-0015: chunk-writes through [`write_data_chunked`]"); no test or in-crate caller references it
- tests/creation_progress_test.rs — `progress_callback_break_cancels_creation_zip` asserts `msg.to_lowercase().contains("cancel")` only
- tests/contract/progress_contract.rs — `contract_progress_cancellation` asserts `calls < total_entries || result.is_err()` only
- tests/integration/sfx_staging_progress.rs and src/extraction.rs (`break_before_the_write_cancels_without_writing`) — the only `ArchiveError::Cancelled` assertions in the tree
- src/ffi/libarchive_wrapper/reader.rs — `copy_data(..., crate::error::ops::EXTRACT_ALL, ...)` and `copy_data(..., crate::error::ops::EXTRACT_FILE, ...)`; refusal text "exceeds the configured per-entry limit" appears in no test
- src/ffi/common.rs — `AtomicOutputFile::commit`: `if let Err(e) = sync_parent_dir(&final_path) { eprintln!(...) }` (R0076-0013), untested
- tests/stream_bound_test.rs — `cap_below_declared_size_is_refused_by_staging_backends`, `cap_below_declared_size_is_refused_by_rar` (R0076-0009/0062 covered)
- build.rs — "now delivered without the previous staging/artifact-purge machinery" (R0076-0024 moot)
- ticket ca2ac0c8 (open) — release-gate profiles that do not pass, including `test-v2-api-only`; owns the second box

## Architecture walkthroughs cover only 7 of the 27 mandatory scenarios

- **Type:** 1
- **Verified:** yes — reopen verified 2026-10-18 by re-reading the cited documents and code at HEAD 4cadcef; the check is recorded in the verdict comment on the ticket
- **Sources:** ticgit:27a41caa-d98d-4da9-a28a-8f67036baae9
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/architecture/walkthroughs.md` is meant to give an end-to-end architectural walkthrough for each mandatory scenario, plus a failure-path walkthrough for each scenario with a critical negative path. It has walkthroughs for 7 of the 27 scenario identifiers in the scenario matrix and mentions one more in passing. The other 20 have none, and three critical-negative scenarios have no failure-path walkthrough.

### Background

The repository follows the design-first-architecture method; `docs/project/phase-state.yaml` describes itself as "Machine-readable project state for design-first-architecture skill". That method's phase-1 rules for `walkthroughs.md` say "every mandatory scenario gets a happy-path walkthrough" and "scenarios marked critical also get a negative/failure-path walkthrough". The rule is written in the method's own definition, outside this repository; no document under `docs/` restates it. The scenario matrix (`docs/architecture/scenario-matrix.md`) is headed "Scenario-to-system mapping for all mandatory MVP scenarios" and lists 27 scenario identifiers. Intake and the design baseline list the same 27 as mandatory. `walkthroughs.md` has five happy-path walkthroughs: inspection SCN-INS-01, extraction SCN-EXT-01, creation SCN-CRE-01, modification SCN-MOD-01, and self-extracting-archive (SFX) detection SCN-SFX-01. It also has three failure-path walkthroughs: encrypted archive without password (SCN-EXT-02), corrupted archive (SCN-EXT-04), and a path-traversal walkthrough that carries no scenario identifier. SCN-SFX-08, the unknown-stub case, is described inside the SFX detection walkthrough's first stage but has no walkthrough of its own. The 20 scenarios with no walkthrough are SCN-INS-02 to -05, SCN-EXT-03 and -05, SCN-CRE-02 to -05, SCN-MOD-02 to -04, and SCN-SFX-02 to -08. Five scenarios have "Critical Negative Path" set to Yes in the scenario matrix: SCN-INS-02, SCN-INS-03, SCN-EXT-02, SCN-EXT-04 and SCN-CRE-03. Only the two extraction ones have failure-path walkthroughs. The `reconcile-docs` documentation-coherence command filed this on 2026-09-20, merging 13 per-identifier candidates into one ticket, and an independent reviewer kept it while narrowing it to the absence itself: the document's opening line, "End-to-end architectural walkthroughs for mandatory scenarios", claims no complete coverage, so there is no sentence-level contradiction, only missing required artifacts. The document has had no commit since 2026-09-01. Other open tickets already record stale steps in the existing walkthroughs: ticket f672f8b5 (a removed backend variant name) and four items in ticket 224b1071. While the gap stays open, the encrypted-metadata, integrity-validation, multipart, rejected-encrypted-creation and large-dataset scenarios have no architectural description of how data moves through the modules. Any scenario-coverage check over the design bundle will keep reporting all 20. This is type 1 (ready): the rule is explicit, and the only open choice is how to group the text. Done means every one of the 27 identifiers is named by a walkthrough, and each critical-negative scenario has a failure-path walkthrough.

### Options

Both routes satisfy the rule, and neither must be chosen first. (A) One section per missing scenario (proposed by reopen). Write 20 new happy-path sections plus failure-path sections for SCN-INS-02, SCN-INS-03 and SCN-CRE-03. This is the most explicit route and the most text, and several sections would repeat the same flow. (B) Shared walkthroughs that name several identifiers (proposed by reopen). Where the flow is the same, name the variant scenarios in an existing walkthrough with a short per-identifier note. SCN-SFX-02 to -05 differ from SCN-SFX-01 only in stub and payload type within the same staged detection pipeline; SCN-SFX-06 and -07 are that pipeline's rejection cases (a standard archive that is not an SFX, and an executable with no payload); and SCN-SFX-08, the unknown-stub rejection, is already described in its first stage. SCN-EXT-03 (multi-layer) and SCN-EXT-05 (progress) are variants of extraction. SCN-CRE-02 and -05 (compression level) are variants of creation. SCN-MOD-02 to -04 are variants of the copy-on-write modification flow. SCN-INS-05 (filtered listing) is a variant of inspection. Under (B), new sections are needed only where the flow differs: SCN-INS-02 encrypted metadata, which must state the format-dependent outcome the scenario matrix gives (see ticket 8a85076f); SCN-INS-03 integrity validation; SCN-INS-04 multipart; SCN-CRE-03 rejected encrypted creation; and SCN-CRE-04 large-dataset creation, which must not claim verified bounded memory (see ticket 2ca41c98). Under either route, fix the stale steps filed on ticket f672f8b5 and ticket 224b1071 first or in the same change, so new sections do not copy them. Not open to this item without an owner decision: declaring the document a set of representative walkthroughs. That departs from the method's rule and would need a recorded deviation (source: ticket 27a41caa resolution routes).

### Evidence

- docs/architecture/walkthroughs.md headings: '### 1. Archive Inspection (SCN-INS-01)', '### 2. Archive Extraction (SCN-EXT-01)', '### 3. Archive Creation (SCN-CRE-01)', '### 4. Archive Modification (SCN-MOD-01)', '### 5. SFX Detection (SCN-SFX-01)', '### F1. Encrypted Archive Without Password (SCN-EXT-02, negative)', '### F2. Corrupted Archive (SCN-EXT-04)', '### F3. Path Traversal Attack (Security)'
- docs/architecture/walkthroughs.md opening line: 'End-to-end architectural walkthroughs for mandatory scenarios.'
- docs/architecture/scenario-matrix.md: 'Scenario-to-system mapping for all mandatory MVP scenarios.' with 27 SCN rows
- design-first-architecture skill, phase-details/phase-1-scope-scenarios-architecture.md: 'every mandatory scenario gets a happy-path walkthrough'; 'scenarios marked critical also get a negative/failure-path walkthrough'
- reconcile-docs command definition: 'A mandatory scenario with no walkthrough, no verification row, or no checklist block is a finding'
- Last commit to walkthroughs.md: 804c005 (2026-09-01)
- TicGit tickets 27a41caa (this item; merges candidates K006, K007, K009, K011, K012, K014, K015, K017, K018, K019, K021, K023, K024), f672f8b5 and 224b1071 (stale steps in the same file)

## Bring the capability matrix up to date with the September behaviour changes (10 drifts)

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:59c7cf26-c608-4cab-9798-1e976698d7d1
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/CAPABILITY_MATRIX.md` calls itself "the canonical per-format, per-platform capability reference", yet ten of its claims were invalidated by work that landed in the days after its 2026-09-08 edit, and nine of them are still there. It says non-split RAR always lists a CRC32 (BLAKE2 RAR5 entries list none) and that a 7z solid block's first member reports the block's packed size (every solid member now reports `None`). It says 7z `created`/`accessed` are always `None` (both are now filled when recorded) and that a 7z modification holds each retained entry in memory (it streams through libarchive). It also gives a stale reason for the SFX (self-extracting archive) executable-extension gate, describes `split_size` as a public field, names documents that no longer carry the false ISO claim, quotes 45 `from_le_bytes` sites (there are 30 at 4cadcef and 31 at 4c0705c), and attributes XZ/LZMA decoding to the wrong library. The tenth claim, that the RAR missing-volume error names the absent volume, was overtaken on 2026-10-18 by commit 4c0705c, which added `ArchiveError::MissingVolume` and reworded that bullet.

### Background

The ticket is one of the per-document tickets from the 2026-10-10 documentation drift sweep, where each finding was produced by one agent and re-derived from the tree by a second that defaulted to refuting it. Of the 10 findings, 9 are CONFIRMED and 1 PARTLY (narrowed), rated 4 medium and 6 low. The matrix was created in commit 727b4eb and, at the review HEAD 4cadcef, had last been edited in c419c69 on 2026-09-08. Most of its drift comes from commits of 2026-09-09 and 2026-09-10: 606e2ab (RAR CRC32 only for CRC32-hashed entries), cdb2154 (7z solid members report no compressed size), de75d01 (7z created/accessed times), db66e9f (option fields demoted to `pub(crate)`) and the in-place SFX (self-extracting archive) password reopen from ticket 32ae28fe. Re-grepping each quoted sentence at 4cadcef finds all 10 present. The next commit, 4c0705c on 2026-10-18 ("feat(volumes)"), added `ArchiveError::MissingVolume { archive, volume, reason }` to `src/error.rs`, with `volume` an `Option<PathBuf>`, and rewrote the matrix's split-volume bullets: the capability-matrix-1 sentence "missing fails at listing with an error naming what is absent." now reads "with `ArchiveError::MissingVolume` naming what is absent.", so that item is overtaken by code rather than open, and the other nine quotes are still present at 4c0705c. Spot checks confirm the tree side of those nine. `src/ffi/sevenz_wrapper.rs` has `let compressed_size = if is_dir || !placement.sole_member {` and `entry_parsed.created = Self::entry_created_time(entry);`. `src/options.rs` declares `pub(crate) split_size: Option<u64>,`. `grep -rho from_le_bytes src` counts 30 at 4cadcef and 31 at 4c0705c, against the matrix's 45. The matrix is the page other documents defer to on what each format can do, and its consumers include people deciding which fields to trust (the `crc32` and `compressed_size` bullets feed digest-fallback and ratio-check decisions) and maintainers weighing open decisions. The clearest case of the second is the SFX gate: open ticket b0818b4c asks whether the executable-extension gate on in-place opens can be lifted, and the matrix still justifies the gate with a reason the code's own rustdoc on `try_open_in_place` calls discharged. It is type 1 because each correction states what the tree does, and the ticket's acceptance criteria define done: no quote remains or contradicts the tree, every replacement is checked against the named symbol, and the doc-hygiene script plus the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

Method:
1. Per-entry metadata (capability-matrix-2, -3, -4): rewrite the `crc32`, `compressed_size` and `created`/`accessed` bullets from `src/ffi/wrapper.rs` and `src/ffi/sevenz_wrapper.rs` `parse_entry`, citing the tests that pin each behaviour (`tests/rar_hash_type_test.rs`, `tests/sevenz_solid_skip_alignment_test.rs`, `tests/sevenz_timestamps_test.rs`). Remove the matching sentence in "Known documentation defects".
2. Behaviour (capability-matrix-5, -6, -7): a 7z modification streams retained entries through libarchive (AD-0071, an architecture decision record). The in-place reopen with a password exists, so the gate's stated reason is gone; describe the gate without settling ticket b0818b4c's question. `split_size` is crate-private with only a read accessor.
3. capability-matrix-1: commit 4c0705c already reworded the RAR bullet to name `ArchiveError::MissingVolume`. Check that wording against the variant in `src/error.rs` (its `volume` is an `Option<PathBuf>`, so the bullet must not promise a name the error cannot always carry) and record the item as overtaken rather than re-editing it.
4. Provenance and counts (capability-matrix-8, -9, -10): say the ISO wording was already corrected in the rustdoc, README.md and docs/API_REFERENCE.md; replace 45 with the count at the commit being edited (30 at 4cadcef, 31 at 4c0705c) or drop the count; and attribute XZ/LZMA decoding to the system libarchive/liblzma, since `lzma-rust2` is reached only through `sevenz-rust2` for 7z.
5. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), record exit statuses, and re-grep every quote.

If ticket af16a63a lands first, the matrix's warning wording needs no change; its `SkippedUnsupportedEntry` mention concerns the modify path. The full quote list is in ticket 59c7cf26.

### Evidence

- ticket 59c7cf26 (description; 10 findings; no comments)
- All 10 quoted sentences re-grepped at 4cadcef and present; at 4c0705c (2026-10-18, the next commit, which edited docs/CAPABILITY_MATRIX.md) nine remain and the capability-matrix-1 sentence is gone
- docs/CAPABILITY_MATRIX.md at 4c0705c: "missing fails at listing with `ArchiveError::MissingVolume` naming what is absent."
- src/error.rs at 4c0705c: `MissingVolume { archive: PathBuf, volume: Option<PathBuf>, reason: String }`
- docs/CAPABILITY_MATRIX.md: "**`crc32`** — ZIP, 7z, RAR (non-split) yes."
- src/ffi/sevenz_wrapper.rs: `let compressed_size = if is_dir || !placement.sole_member {`
- src/ffi/sevenz_wrapper.rs: `entry_parsed.created = Self::entry_created_time(entry);`
- src/options.rs: `pub(crate) split_size: Option<u64>,`
- `grep -rho from_le_bytes src | wc -l` gives 30 at 4cadcef and 31 at 4c0705c; the matrix says 45
- ticket b0818b4c (open): "Decide whether the SFX-shaped-path gate on in-place opens can be lifted"

## Correct the documents that misstate DEF-002 (split_size is refused, not ignored) and still call DEF-004 open

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/architecture/effort-and-risk.md, docs/project/implementation-impact-report.md, docs/project/stub-manifest.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:a95d109f-cf3d-4853-bb75-d129833ff0ce, docs/project/implementation-impact-report.md (Known implementation gaps table), docs/project/stub-manifest.md#DEF-002 (Dummy Behavior: Field exists but ignored by all writers), docs/architecture/effort-and-risk.md (split_size public but unused)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Two stub-manifest deferrals are described wrongly in several project documents. DEF-002, the reserved `split_size` creation option, is called "ignored", "unused" or "public but unused", although the field is crate-private with no setter and the create path refuses any value with `OperationBlocked` — and the manifest's own DEF-002 row is one of the places that says "ignored". DEF-004, streaming an entry's payload out of the ZIP, 7z and RAR backends, has been closed in the manifest since 2026-09-05, yet the impact report, the status page, the slice checklists and others still list it as open or deferred. The work is to bring each place into line with the manifest and the code without dropping the behavioural facts that are still true.

### Background

`docs/project/stub-manifest.md` is the register of deferrals (each row a DEF-nnn, a stub-manifest deferral), and its header defines the Dummy Behavior column as how the gap behaves today, with later changes annotated in place as dated Superseded notes. DEF-002's row still reads "Field exists but ignored by all writers", while `CompressionOptions::validate_for_format` in `src/options.rs` refuses `Some(_)` for every format with "split_size is not supported by any backend yet (DEF-002); leave it None", and since commit db66e9f (2026-09-10) the field is `pub(crate)` with only a read accessor. The "rejected, not ignored" correction is carried by `docs/architecture/rough-schema.md` (whose own frontmatter dates it 2026-08-09; the tree's history was reconstructed on 2026-08-20, so git dates it no more finely than that) and repeated in the Out-of-Scope table of `docs/architecture/mvp-scope.md` and in `docs/architecture/config-surface.md`, but it never reached the manifest; ticket dae55e78 (open) calls this the second time the same wrong claim has been adjudicated, after ticket 9713ff01 was closed on that ground on 2026-08-21. DEF-004's row was flipped to Closed on 2026-10-09 (commit 2dbe088), recording that all four backends now deliver a payload to a caller-supplied sink (`stream_payload_to_sink_by_listing_id`, commit 1f1cdd7) under the exit criterion AD-0035 (an architecture decision record) rewrote in its 2026-09-05 amendment. That row keeps one behavioural fact on purpose: `extract_to_stream` still returns a buffered `Cursor` on the ZIP, 7z and RAR backends, which the manifest calls "the pull-shaped API's cost, not a remaining deferral". So the defect at each DEF-004 locus is the status word — Open, Deferred, "tracked by DEF-004", "when DEF-004 lands" — and not the description of the buffering, which should stay. `docs/project/implementation-impact-report.md` (IIR-001, the single standing implementation impact report) is updated in place under AD-0075, and its DEF-001, DEF-005 and DEF-007 rows already carry dated closure annotations in the shape its DEF-004 row now needs; the DEF-005 row was repaired that way in commit af4caf0 under ticket 243762e3. Several loci are already owned by open tickets: the intake non-goal (dae55e78), the `split_size` rows of `docs/architecture/effort-and-risk.md` (224b1071), `docs/CAPABILITY_MATRIX.md`'s split bullet (59c7cf26) and streaming section (b9ecf6fd), `docs/API_REFERENCE.md`'s `pub split_size` field (9af70b15), the streaming explanation page `manual/explanation/developer/en/streaming-and-memory.md` (2a3ee28d) and design-baseline's "8 DEFERRED entries" checklist count (0c8f1c76). Ticket dae55e78's own narrowing section — the ticket is tagged `unverified`, so no second reader has ruled on it — calls two DEF-002 sentences literally true, design-baseline's "field exists but no writer honors it" and mvp-scope's placeholder row "not currently honored by writers", because the refusal fires before any writer is reached; they are accurate but say nothing of the refusal. While the loci disagree, a reader of the impact report or the status page plans around a DEF-004 deferral that has closed, and a reader of the manifest believes setting `split_size` is harmless. It is type 1 because the authority is settled — the manifest for status, `src/options.rs` for DEF-002's behaviour, AD-0035's amendment for DEF-004's criterion — so every edit is a correction, not a decision. Done means every locus listed under options matches the manifest and the code or is explicitly left to its owning ticket, and `bash scripts/doc-hygiene.sh` and the documentation tests the drift tickets name stay green.

### Options

**Method.** Edit each unowned locus in place with a dated annotation in the style the impact report and status page already use (strike the stale word; add "Closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`)" or "rejected with `OperationBlocked`, not ignored"); leave loci owned by open tickets to those tickets so two repairs do not collide; then re-grep for `DEF-002`, `DEF-004`, `split_size` and "true streaming". Changing the code to match the documents — making `split_size` silently ignored, or reopening DEF-004 — is ruled out: ticket dae55e78 calls that route "the unlikely one", and the manifest and AD-0035's amendment are the side the project chose. (proposed by reopen)

**DEF-002 loci** (code: crate-private field, no setter, refused):
- `docs/project/stub-manifest.md`, DEF-002 Dummy Behavior: "Field exists but ignored by all writers" — wrong; unowned (ticket dae55e78 lists it as related wording outside its own remedy, and its 2026-09-14 comment says the fix is to propagate the rough-schema correction into this row).
- `docs/project/implementation-impact-report.md`, Known implementation gaps, DEF-002 Gap: "`CompressionOptions::split_size` not honored" — true but silent on the refusal; Status "Open" matches the manifest. Unowned.
- `docs/architecture/effort-and-risk.md`: Slice 4 risk note "`split_size` option exists but is not honored by any writer — IG-005-08" and Known Technical Debt row "`split_size` public but unused | API advertises non-functional feature | Implement or narrow API surface" — the table row is wrong on both "public" and "unused". Owned by ticket 224b1071.
- `docs/project/intake.md`, Explicit Non-Goals: "`split_size` field exists but is unused — IG-005-08". Owned by ticket dae55e78.
- `docs/CAPABILITY_MATRIX.md`, "Create split" bullet: "exists as a public field but no writer consumes it". Owned by ticket 59c7cf26.
- `docs/API_REFERENCE.md`: `pub split_size: Option<u64>,`. Owned by ticket 9af70b15.
- `specs/001-unified-archive/data-model.md`: `pub split_size: Option<u64>,` and "> **Deferred (DEF-002):** `split_size` field exists in the struct but is currently ignored by all creation backends." — unowned; the file's 2026-04-18 drift disclaimer does not cover it.
- `docs/project/skeleton-plan.md` lists split archive creation among "Hidden internal deferrals (no user-visible surface)", although `CompressionOptions::split_size()` is public — unowned, minor.
- `docs/project/design-baseline.md` ("field exists but no writer honors it") and mvp-scope's Allowed DEFERRED Placeholders row ("not currently honored by writers") — literally true per ticket dae55e78's own narrowing; sharpening them is optional.

**DEF-004 loci** (manifest: Closed 2026-09-05):
- `docs/project/implementation-impact-report.md`, DEF-004 row, Status "Open" — unowned.
- `docs/project/status.md`, "Remaining tracked gaps: DEF-002 (split creation), DEF-004 (true streaming for non-libarchive backends) … tracked as DEFERRED" — unowned.
- `docs/project/implementation-slice-checklists.md`, Slice 2: "**Deferred:** True streaming (DEF-004)" — unowned.
- `docs/project/design-baseline.md`, "Why DEFERRED exists": "True streaming -- non-libarchive backends buffer then wrap in Cursor." with no closure note, and "true streaming" in its Out-of-Scope list, which would need the same narrowing its 2026-10-09 note gave two other exclusions — unowned (the checklist count is ticket 0c8f1c76).
- `docs/project/skeleton-plan.md`, "True streaming extraction" in its DEFERRED list and "true streaming for non-libarchive backends" under hidden deferrals — unowned (ticket 224b1071 covers other lines of this file).
- `docs/architecture/mvp-scope.md` Out-of-Scope "True streaming extraction" row and `docs/project/intake.md`'s "True streaming extraction" non-goal — the buffering they describe is still true of `extract_to_stream`, but both omit the sink route and the closure. Unowned.
- `docs/architecture/effort-and-risk.md`, Known Technical Debt: "Streaming APIs memory-backed for most backends | … | Implement handle-backed streaming readers" — the suggested resolution is the criterion AD-0035's amendment retired. Not among ticket 224b1071's findings; unowned.
- Rustdoc and the API reference: `src/archive/facade.rs` and `src/backend.rs` ("tracked by DEF-004 and OI-0057-007", both now closed — OI-0057-007, an open-issues entry, sits in `docs/project/open-issues-resolved.md`), and `src/streaming.rs` and `docs/API_REFERENCE.md` ("when DEF-004 lands genuine incremental readers for the staging backends"). Unowned; the `src/` edits are comment-only.
- Already owned elsewhere: `docs/CAPABILITY_MATRIX.md`'s Streaming section (ticket b9ecf6fd) and `manual/explanation/developer/en/streaming-and-memory.md` (ticket 2a3ee28d).

**Left as written:** record bodies under `docs/records/` (content-immutable — MADR-0028, a review-gate decision record, and IG-005-08, a legacy review-disposition record, state their own dates), `docs/index.md`'s IG-005-08 line (it mirrors that archived record's own description), and dated `CHANGELOG.md` history.

### Evidence

- docs/project/stub-manifest.md header: "The `Dummy Behavior` column states how the gap behaves *today*"
- docs/project/stub-manifest.md DEF-002: "Field exists but ignored by all writers"
- docs/project/stub-manifest.md DEF-004 Status: "**Closed (2026-09-05, AD-0035 amendment + `1f1cdd7`)**"; Dummy Behavior: "that is the pull-shaped API's cost, not a remaining deferral"
- src/options.rs: "pub(crate) split_size: Option<u64>," and "split_size is not supported by any backend yet (DEF-002); leave it None"
- docs/project/implementation-impact-report.md: "| DEF-002 | `CompressionOptions::split_size` not honored | — | SCN-CRE-* split creation | Open |"
- docs/project/implementation-impact-report.md: "| DEF-004 | Non-libarchive backends buffer then wrap in `Cursor` | — | SCN-EXT-* streaming | Open |"
- docs/architecture/effort-and-risk.md: "| `split_size` public but unused | API advertises non-functional feature | Implement or narrow API surface |"
- docs/architecture/effort-and-risk.md: "| Streaming APIs memory-backed for most backends | Memory diverges from true streaming expectations | Implement handle-backed streaming readers |"
- docs/project/status.md: "DEF-002 (split creation), DEF-004 (true streaming for non-libarchive backends), ~~DEF-005 (some ZIP modify edge cases)~~ — out-of-MVP-scope and tracked as DEFERRED."
- docs/project/implementation-slice-checklists.md Slice 2: "**Deferred:** True streaming (DEF-004), true in-memory extraction for UnRAR/libarchive"
- docs/project/design-baseline.md: "True streaming -- non-libarchive backends buffer then wrap in Cursor."
- docs/project/skeleton-plan.md: "**Hidden internal deferrals** (no user-visible surface): true streaming for non-libarchive backends, SecStr password migration, split archive creation."
- docs/project/intake.md: "Split archive creation (`split_size` field exists but is unused — IG-005-08)"
- specs/001-unified-archive/data-model.md: "`split_size` field exists in the struct but is currently ignored by all creation backends."
- src/streaming.rs and docs/API_REFERENCE.md: "when DEF-004 lands genuine incremental readers for the staging backends"
- src/archive/facade.rs and src/backend.rs: "(tracked by DEF-004 and OI-0057-007)"
- docs/architecture/rough-schema.md: "DEFERRED (DEF-002): rejected with `OperationBlocked` for every format, not silently ignored"
- commits db66e9f (field demoted), 1f1cdd7 (sink route on every backend), 2dbe088 (manifest DEF-004 flipped), af4caf0 (DEF-005 rows repaired)
- tickets dae55e78, 224b1071, 59c7cf26, 9af70b15, b9ecf6fd, 2a3ee28d, 0c8f1c76 (open; own some loci)
- ticket 9713ff01 (resolved 2026-08-21 on the 'refused, not ignored' ground); ticket 243762e3 (resolved; DEF-005 precedent)

### Implementation status (2026-10-19)

Implemented in `af85af6`; the documentation gates passed with native exit 0. The required final workspace test remains pending until source edits are complete, so the ticket stays in progress and this entry remains live.

## Correct the feature and build documentation where it contradicts Cargo.toml, build.rs and the scripts (16 drifts)

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:a69a248d-c84d-4d80-8693-53077aa1f284
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Six documents that describe the crate's features, dependencies and build disagree with the tree in 16 verified places. They give a dependency table that shows `sevenz-rust2` 0.19 and an AES-enabled `zip` as always compiled; both are in fact optional. They say the `read` feature gates listing and extraction, though `read = []` gates nothing, and that the v2 handles wrap `Archive`, though they sit on the crate-private `ArchiveState`. They say a missing libarchive codec surfaces as `ArchiveError::Format`; the crate returns `CodecUnavailable`. They say every non-Windows build links libarchive, although `build.rs` only probes for it when the `libarchive` feature is on, and they give test-file counts and skip behaviour that the suite no longer has. All 16 are still present at HEAD.

### Background

The items come from the 2026-10-10 documentation drift sweep. It ran 29 document lanes; each finding was produced by one agent and re-derived from the live tree by a second agent that defaulted to refuting it, and some were also hand-checked. The ticket marks 13 findings CONFIRMED and 3 PARTLY (narrowed by the verifier), and rates 12 medium and 4 low. The affected files are `manual/reference/developer/en/cargo-features.md` (6 items), `manual/how-to/operator/en/install-native-dependencies.md` (3), `manual/reference/operator/en/build-environment.md` (3), `manual/tutorials/developer/en/build-and-test-from-source.md` (2), the `[features]` comment block in `Cargo.toml` (1) and `docs/records/README.md` (1). No commit since the ticket was filed on 2026-10-10 has touched any of the six files, and re-grepping each item's quoted sentence at HEAD 4cadcef finds all 16 still present, so nothing is discharged. Spot checks against the tree agree with the ticket. `Cargo.toml` has `sevenz-rust2 = { version = "0.22", optional = true }`, `read = []` and `modify = ["read", "create", "libarchive"]`, so dropping only `libarchive` from a feature list that keeps `modify` or `v2-api` brings libarchive back. `scripts/doc-hygiene.sh` fails with `(( n >= MAX_AMENDMENTS ))` and `MAX_AMENDMENTS=5`, while the records README says a record "at five `## Amendment` sections" takes no further amendment, an off-by-one that would turn the release gate's doc-hygiene lane red on a fifth amendment the README allows. There are 59 tracked `.rs` files directly under `tests/`, against the tutorial's "Twenty-seven". The pages matter because they are the operator and contributor manual: readers use them to choose feature sets, provision native libraries, match errors and judge what blocks removing the deprecated `Archive` facade. One item is coupled to a code defect: the Windows recipe in install-native-dependencies.md fails to compile because of open ticket 0fa86dc7 (`libc::_open_osfhandle` / `libc::_close` do not exist), so the page is wrong until that code fix lands or the page says so. It is type 1 because each correction is a statement of what the tree does, and the ticket's acceptance criteria define done. Done means none of the 16 quoted sentences remains or contradicts the tree, each replacement is checked against the named symbol rather than the old prose, `bash scripts/doc-hygiene.sh` is clean, and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` passes.

### Options

Method:
1. Work file by file from the ticket's list (the full set of 16 quotes, with what the tree says instead, is in ticket a69a248d). For each item, re-read the named symbol (`Cargo.toml` features, `build.rs`, `src/ffi.rs` cfgs, `src/external.rs` re-exports, `src/ffi/libarchive_wrapper/writer.rs` `create_inner`, `scripts/doc-hygiene.sh`) and write the replacement from it, not from the old sentence.
2. Where a finding names a sibling page with the same claim, fix both in the same pass: the `where rar.exe` discovery claim also appears in install-native-dependencies.md, and the libarchive-drop claim in build-and-test-from-source.md Step 9. The three-benches tree in `docs/implementation/workspace-topology.md` is the same gap as build-surface-10, but it is item structural-maps-10 of ticket 1d63f867 and is corrected there, not here.
3. Two items have two genuine routes:
   - Amendment cap (build-surface-7): either change `docs/records/README.md` and the R2 header comment in `scripts/doc-hygiene.sh` to say four is the most a record may carry, so the documents follow enforcement, or change the script's test to `n > MAX_AMENDMENTS`, so enforcement follows the documents. The first is documentation only; the second changes a release-gate rule and, as the ticket says of decisions, would be split out and recorded.
   - Windows recipe (tutorials-build-9): either state on the page that the default-feature Windows build currently fails to type-check and point to ticket 0fa86dc7, or leave the page until that code fix lands. The owner has deferred Windows-only work, so the first route is the one that does not wait.
4. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), recording native exit statuses, then re-grep every quote.

`*.ko.md` and `/ko/` pages are out of scope by standing owner ruling. Record bodies under `docs/records/` are content-immutable; `docs/records/README.md` is not a record body and can be edited.

### Evidence

- ticket a69a248d (description; 16 findings; no comments)
- All 16 quoted sentences re-grepped at 4cadcef and still present; no commit since 2026-10-10 touches the six files
- Cargo.toml: `sevenz-rust2 = { version = "0.22", optional = true }`
- Cargo.toml: `read = []`, `modify = ["read", "create", "libarchive"]`, `v2-api = ["read", "integrity", "create", "modify"]`
- manual/reference/developer/en/cargo-features.md: "`read` gates listing, entry lookup, extraction and streaming."
- scripts/doc-hygiene.sh: `MAX_AMENDMENTS=5` and `if (( n >= MAX_AMENDMENTS )); then`
- docs/records/README.md: "A record at five `## Amendment` sections, or over 400 lines, takes no further amendment."
- `git ls-files tests` lists 59 `.rs` files directly under tests/; the tutorial says "Twenty-seven standalone test files"
- ticket 0fa86dc7 (open): "Windows build is broken: libc::_open_osfhandle / libc::_close do not exist"

## Correct the ten places where CHANGELOG.md's Unreleased (0.5.0) section misdescribes the release

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:fc222c75-cf92-4d76-a7c6-0ae511ca1873
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The `## [Unreleased]` section of `CHANGELOG.md`, the release notes and migration guide for the coming 0.5.0, contradicts the tree in 10 verified places. It tells callers that option-struct fields can still be read and assigned, although every one is now `pub(crate)`. It counts one signature change where there are several and three 0.5.0 deprecations where there are 71. It says RAR volume sets report `Support::Partial`, though they report `Full`. It names methods that do not exist (`Archive::bound_read_identity`, the two `open_at_offset_with_password` constructors), says the `MissingVolume` diagnostic never reaches callers when a test now asserts that it does, and gives `cargo test --release` as the release step instead of `scripts/release-gate.sh`. All 10 are still present at HEAD.

### Background

The ticket is one of the per-document tickets from the 2026-10-10 documentation drift sweep, where each finding was produced by one agent and re-derived from the tree by a second that defaulted to refuting it. Of the 10 findings, 8 are CONFIRMED and 2 PARTLY (narrowed), rated 6 medium and 4 low. `CHANGELOG.md`'s Unreleased section (more than 1,200 lines above the `## [0.4.0] - 2026-08-17` heading) was written while the 2026-09-10 encapsulation and deprecation work was still landing, so several entries describe intermediate states; its last edit before the sweep was d842328 on 2026-09-11, and commit 4c0705c on 2026-10-18 appended entries for the new `consumed_volumes` method and `MissingVolume` error without touching the ten passages. Re-grepping each quoted sentence at 4cadcef and at 4c0705c finds all 10 still present. Spot checks confirm the tree side. `src/format.rs` sets `multipart_read: Support::Full` for RAR and RAR5. No `bound_read_identity` exists anywhere in `src/`. `scripts/release-gate.sh` contains no `--release` invocation. `#[deprecated(since = "0.5.0")]` appears 65 times in `src/archive/facade.rs` and 3 times each in `src/entry.rs` and `src/options.rs`. The changelog is the document a downstream user reads to size a migration, so understating the breaks (the fallible `ArchiveEntryBuilder::build`, the typed content total, the loss of field access) and overstating what still compiles leads directly to failed upgrades. AD-0076 (an architecture decision record added on 2026-10-16) records that the 0.4.0 bump was performed and tagged, and `v0.4.0` is the newest tag, so the Unreleased section is the live text for the next release. The release-process step matters as well: AD-0070 defines a release as one recorded `scripts/release-gate.sh` run, which now has 22 `run_lane` invocations, 20 of them run on every invocation (the Windows and cross-compile lanes sit behind flags), and a maintainer following the changelog's checklist would skip all of them. It is type 1 because each correction states what the tree does, and the ticket's acceptance criteria define done: no quote remains or contradicts the tree, each replacement is checked against the named symbol or against `git show v0.4.0:` for before-and-after claims, and the doc-hygiene script plus the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

**Method (source: ticket fc222c75 acceptance criteria; the grouping into passes is proposed by reopen):**
1. Field-access and migration entries (changelog-1, -2): state that every field of `CompressionOptions`, `ModificationOptions` and `ExtractionOptions` is `pub(crate)` and reachable only through accessors and `with_*` setters, and drop the claim that `with_level` and `with_progress` are missing. `scripts/encapsulation-probe.sh` is the check, since it asserts the expected E0616 errors.
2. Counts (changelog-3, -8): recount the signature changes against the `v0.4.0` tag and the deprecations against `src/`, which has 71 at `since = "0.5.0"`, and fix both the lead-in and the `### Deprecated` paragraph.
3. Stale behaviour (changelog-4, -6, -7): RAR `multipart_read` is `Support::Full`, `MissingVolume` reaches the caller, and the `#[allow(deprecated)]` paragraph has to cover the examples, benches and integration tests that carry crate-level suppressions.
4. Names (changelog-9, -10): replace the nonexistent method names with what the tree has, `ArchiveState::bound_file_identity` (crate-private) and the single `open_at_offset(path, offset, password)` constructors, or reword without naming internals.
5. Release process (changelog-5): point step 3 at `scripts/release-gate.sh` and the AD-0070 recording rule instead of `cargo test --release`.
6. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), record exit statuses, and re-grep every quote.

Released sections such as `## [0.4.0]` describe what was true at their tag and are not in scope. The full quote list is in ticket fc222c75.

### Evidence

- ticket fc222c75 (description; 10 findings; no comments)
- All 10 quoted sentences re-grepped at 4cadcef and at 4c0705c (2026-10-18) and still present; the section's last edit before the sweep was d842328 (2026-09-11), and 4c0705c only appended `consumed_volumes`/`MissingVolume` entries
- CHANGELOG.md: "3. Run full test suite: `cargo test --release`"
- CHANGELOG.md: "- **`ArchiveFormat::Rar` and `Rar5` report `multipart_read: Support::Partial`, not `Full`.**"
- src/format.rs: `multipart_read: Support::Full,` in the RAR/RAR5 arm
- `grep -rn bound_read_identity src` returns nothing
- `grep -c -- --release scripts/release-gate.sh` returns 0; the script has 22 `run_lane` invocations, 20 of them unconditional
- `since = "0.5.0"`: 65 in src/archive/facade.rs, 3 in src/entry.rs, 3 in src/options.rs
- `git tag` newest is v0.4.0; docs/records/AD-0076-dcr-012-version-bump-discharged.md

## Finish correcting the user how-to and explanation pages: 24 of the 30 verified drifts remain

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:2a3ee28d-2cbd-42e6-a56f-55581c421eb2
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Fifteen pages under `manual/how-to/` and `manual/explanation/` were found to contradict the tree in 30 places. Two 2026-10-14 commits fixed six of them outright and half of a seventh. The 24 that remain describe behaviour, not syntax, so the snippet type-check cannot catch them. They describe capabilities as absent that the crate has: 7z split sets, the `*_with_limits` openers, the crate-root `RateLimiter` re-export. They describe safety options as inert that are wired (`reject_unsafe_paths`, `max_sfx_payload_size`). They say every SFX (self-extracting archive) open copies the payload to a temporary file, and that modification resets directory metadata, though it preserves it by default. They give `(String, u64)` as the return type of `calculate_content_multiset_digest_and_size`, and a sample that matches the wrong operation label. They say ISO writing is blocked upstream, and that resolved open-issues entries are not moved to the archive.

### Background

The ticket is the manual how-to and explanation ticket from the 2026-10-10 documentation drift sweep, where each finding was produced by one agent and re-derived from the tree by a second that defaulted to refuting it. It listed 30 findings across 15 pages, including two rated high. Two dated comments record what has been discharged since. Commit 09fd298 ("the how-to recipes now compile") discharged `howto-create-modify-5` (the removed `ExtractionOptions::password` builder) and was credited with `howto-extract-stream-5`. Commit c18d5e2 discharged five wrong-error-variant claims traced to commit b778c2a: `howto-create-modify-1` and `-2` (a missing ZIP password is `Password`, not `Format`), `-4` (`CodecUnavailable`, not `Format`), `-9` (the creation-poisoning paragraph) and `howto-extract-stream-2` (a missing RAR volume is `Corruption`, not `Io`). The second comment warns that `-9` has two distinct poison flags with different `finish()` behaviour, and that a later edit must not merge them again. Re-grepping every quote at HEAD 4cadcef confirms those six are gone. It also shows that `howto-extract-stream-5` is only half done: the page's sample now uses `.with_progress(...)`, but the sentence directly below it, "Assign the field: `ExtractionOptions` has a builder for `password` only.", is still there and contradicts it. The remaining 24 sit on 14 pages, and spot checks confirm they are still wrong. `src/lib.rs` re-exports `RateLimiter` at the crate root. `manual/reference/user/en/format-support-matrix.md` (fixed in 7bb0c67) now says 7z `multipart_read` is `Full`, while `extract-multi-part-rar-sets.md` still says "7z numeric volumes are not supported, and are not even detected." `v2::ReadArchive::calculate_content_multiset_digest_and_size` returns `Result<(String, SizedContentTotal)>`. A few of the remaining items concern the extraction-safety pages and the SFX (self-extracting archive) staging description; their tree-side detail is in the ticket and is not repeated here. The ticket's own comment makes the case that the snippet gate from ticket 3783d441 is necessary but not sufficient: it would have caught the eleven compile breaks and none of these. It is type 1 because each correction states what the tree does, and the ticket's acceptance criteria define done: no quote remains or contradicts the tree, every replacement is checked against the named symbol, and `bash scripts/doc-hygiene.sh` plus the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

Method:
1. Take the 24 open items page by page from ticket 2a3ee28d (its description gives each quote and tree fact; its two comments list what is already discharged and must not be redone). The pages with most left are `create-an-archive.md` (3), `extraction-safety-model.md` (3), `extract-untrusted-archives-safely.md` (3) and `report-progress-and-cancel.md` (3, counting the leftover "has a builder for `password` only" sentence).
2. Group the edits by source of truth so each is checked once: the SFX in-place versus staged split (`src/archive.rs` `try_open_in_place`, `src/extraction.rs`) covers `howto-extract-stream-4`, `-8`, `explanation-7` and `-9`; directory-metadata preservation in the modify rewrite covers `explanation-5` and `howto-create-modify-8`; 7z split-set reading covers `howto-extract-stream-1` and `explanation-4`; the limits and strict-path wiring covers `explanation-1`, `-2`, `howto-extract-stream-3` and `-6`.
3. Where a page states an open decision as fact, say it is undecided rather than settle it: ISO writing is unbuilt and its scope is unrecorded (`explanation-6`).
4. For `explanation-10`, describe the current register rule: a discharged open-issues entry moves verbatim to `docs/project/open-issues-archive.md` and is indexed from the live file.
5. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`; the snippet lane needs a fresh `cargo build` first), record exit statuses, and re-grep every quote.

`/ko/` pages are out of scope by standing owner ruling.

### Evidence

- ticket 2a3ee28d (description: 30 findings over 15 pages; comments dated 2026-10-14 recording 7 discharged, 23 open)
- commit 09fd298 "docs(manual): the how-to recipes now compile, and the snippet lane is green"
- commit c18d5e2 "docs(manual): four how-to pages name the error variant b778c2a replaced"
- Quote re-grep at 4cadcef: 6 absent (howto-create-modify-1, -2, -4, -5, -9, howto-extract-stream-2); 24 present
- manual/how-to/user/en/report-progress-and-cancel.md: "Assign the field: `ExtractionOptions` has a builder for `password` only." directly after a sample calling `.with_progress(`
- manual/how-to/user/en/extract-multi-part-rar-sets.md: "7z numeric volumes are not supported, and are not even detected."
- manual/reference/user/en/format-support-matrix.md: "**`SevenZip` `multipart_read` is `Full`.**"
- src/lib.rs: `LibarchiveCompressionOptions, ProgressCallback, RateLimiter, SevenZCompressionOptions,` in the crate-root re-export
- src/archive/mode_split.rs: `) -> Result<(String, SizedContentTotal)> {`

## Fix the eleven verified drifts in the user manual and the getting-started guide

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:595ea346-6bad-4746-a321-bab167396290
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/USER_MANUAL.md` and `docs/GETTING_STARTED.md`, both marked `status: active`, contradict the crate in 11 verified places. Several of their Rust examples no longer compile: they read fields made private on 2026-09-10 (`result.warnings`, `report.total_entries`, `e.path`) and call a setter, `.progress(...)`, that was renamed `with_progress`. The manual presents the deprecated `Archive` facade as the main entry point and never mentions the `v2` handles that the deprecations point to. Both files call Linux "tested" although no Linux run has ever been recorded. The manual also gives a false reason why ISO cannot be created and overstates what `StreamBound::Cap(n)` guarantees, and the guide says libarchive is found through `pkg-config`, though on macOS `build.rs` checks the Homebrew paths first. All 11 are still present at HEAD.

### Background

The ticket is one of the per-document tickets from the 2026-10-10 documentation drift sweep. Each finding there was produced by one agent and re-derived from the live tree by a second that defaulted to refuting it. Of the 11, 8 are CONFIRMED and 3 PARTLY (narrowed by the verifier), rated 8 medium and 3 low. At the review HEAD 4cadcef neither file had changed since commit db66e9f on 2026-09-10, the commit that demoted the public fields of `ArchiveEntry`, `ResultWithWarnings` and `ValidationReport` to `pub(crate)` behind accessors (part of OI-0076-005, an open-issues entry) and updated only some of the examples; the next commit, 4c0705c on 2026-10-18, rewrote the multi-volume paragraphs of `docs/USER_MANUAL.md` and left every quoted sentence in place. Commit 6c0b44e renamed `ExtractionOptions::progress` to `with_progress` on the same day as db66e9f, and commit a4c51db then marked 65 of `Archive`'s 70 methods `#[deprecated(since = "0.5.0")]`, each naming a `unified_archive::v2` handle as the replacement. Re-grepping each quoted sentence at 4cadcef and again at 4c0705c finds all 11 still present. `for warning in &result.warnings {` alone appears three times in the guide and once in the manual. These two files sit outside the `manual/` bundle that `tests/manual_snippets.rs` type-checks in the release gate's `manual-snippets` lane, so nothing compiles their examples, which is how they rotted while the `manual/` pages were repaired between 2026-10-10 and 2026-10-15. The platform claim conflicts with AD-0070 (the architecture decision record that defines "release-verified" as a recorded per-platform run): `docs/verification/` holds four run records, all macOS, and README.md and `docs/CAPABILITY_MATRIX.md` already say Linux is unverified. Two items touch neighbouring work: the ISO wording correction is already in the `ArchiveFormat::can_create` rustdoc in `src/format.rs`, and the Windows half of the platform caveat depends on open ticket 0fa86dc7 (the default Windows build does not compile). It is type 1 because every fix states what the tree already does, and the ticket's acceptance criteria define done. Done means none of the 11 quotes remains or contradicts the tree, every replacement is checked against the named symbol, and `bash scripts/doc-hygiene.sh` and the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

Method:
1. Compile-breaking examples first (user-manual-1 to -5): replace field reads with the accessors the tree has, namely `result.warnings()`, `report.total_entries()`, `report.validated()`, `report.failed()` and `e.path()`, and `.progress(...)` with `.with_progress(...)`, including the inline comment that names `.progress`. Check each block by type-checking it against the crate, as the sweep did, because no gate compiles these two files.
2. Positioning (user-manual-6): rewrite section 1 of the manual so it introduces `unified_archive::v2` (`ReadArchive`, `WriteArchive`, `ModifyArchive`) as the API the deprecations point to. Then decide per example whether to port it to v2 or keep it on `Archive` with a note that the facade is deprecated. Porting all 23 `Archive::` examples is the larger route; adding the note is the smaller one. Both satisfy the ticket, and the choice belongs to whoever does the work.
3. Facts: change "Linux: tested" to unverified on both pages, citing AD-0070 and `docs/verification/`. Replace the ISO parenthetical with the reason the `can_create` rustdoc gives: the crate never binds `archive_write_set_format_iso9660`. Restrict the over-production caveat to `StreamBound::DeclaredSize`, as the `StreamBound` rustdoc in `src/streaming.rs` does. Describe macOS libarchive discovery as Homebrew paths first, `pkg-config` as the fallback.
4. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), record exit statuses, and re-grep every quote.

The full quote list, with what the tree says for each, is in ticket 595ea346. Bringing these two files under the snippet type-check would stop the recurrence, but it changes a test target's scope and is not asked for by this ticket (proposed by reopen, as a possible follow-up only).

### Evidence

- ticket 595ea346 (description; 11 findings; no comments)
- All 11 quoted sentences re-grepped at 4cadcef and at 4c0705c and still present; docs/GETTING_STARTED.md last changed in db66e9f (2026-09-10), docs/USER_MANUAL.md in 4c0705c (2026-10-18), which touched only its multi-volume paragraphs
- docs/GETTING_STARTED.md: `for warning in &result.warnings {` three times; `.progress(MyProgress { last_percent: 0 });`; `println!("Total entries: {}", report.total_entries);`
- docs/USER_MANUAL.md: `- Linux: tested`; `- ISO (libarchive ISO support is read-only)`; front matter `status: active`
- docs/verification/: four records, all `2026-09-03-*-macos.md`
- tests/manual_snippets.rs: type-checks the `manual/` bundle only ("manual/ is not present in this checkout, so the snippet collection would be empty")
- ticket 0fa86dc7 (open): Windows default build does not compile

## Fix the nine verified drifts in the stream-checksum guide, `docs/STREAM_CRC32.md`

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:ba7a3c8e-feed-4268-9209-a84a262d541f
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/STREAM_CRC32.md`, the guide to per-file, stream and archive-level checksums, contradicts the crate in 9 verified places. Its examples read fields that became private on 2026-09-10 (`checksum.crc32`, `report.validated`, `ArchiveEntry.crc32`), so they do not compile. Its RAR5 row claims a CRC32-or-BLAKE2 checksum is exposed for every entry, but a BLAKE2-hashed entry exposes none. Its bzip2 section says CRCs from all blocks are combined, while the code returns only the last stream's CRC. It points readers at an `Archive::resolve_crc32_single_pass` that does not exist, and it files the shipped archive CRC and manifest digest under "Future Enhancements". All 9 are still present at HEAD.

### Background

The ticket is one of the per-document tickets from the 2026-10-10 documentation drift sweep, where each finding was produced by one agent and re-derived from the tree by a second that defaulted to refuting it. Of the 9 findings, 8 are CONFIRMED and 1 PARTLY (narrowed), rated 3 medium and 6 low. The guide is `status: active`, is linked from `docs/index.md` as "Stream Checksums and Archive Integrity", and was last changed by commit db66e9f on 2026-09-10. That commit demoted the public fields of `StreamChecksum`, `ValidationReport` and `ArchiveEntry` to `pub(crate)` behind accessors and fixed most, but not all, of this guide's field reads. Re-grepping each quoted sentence at 4cadcef and at 4c0705c (2026-10-18, which did not touch the file) finds all 9 still present. Spot checks confirm the tree side. `src/stream_crc/digest.rs` declares `pub(crate) crc32: Option<u32>` with public `crc32_value()` and `crc32_raw()`. The only `resolve_crc32_single_pass` is a private method on `ArchiveState` in `src/inspection.rs`. `src/ffi/wrapper.rs` sets `entry.crc32` only when `header.hash_type == crate::ffi::unrar::RAR_HASH_CRC32`, which `tests/rar_hash_type_test.rs` pins with `blake2_rar_entries_report_no_crc32`. The bzip2 codec has `test_bzip2_stream_crc_multi_stream_returns_last_eos`. Two of the findings correct the guide's reasoning rather than its API. The UnRAR SDK already hands the RAR5 BLAKE2 digest to the crate through the `RARHeaderDataEx` header struct, so "Would need to parse extra area records" misstates the cost of exposing it; and a 7z archive written without the optional per-entry CRC property (kCRC) or a BLAKE2-hashed RAR5 archive contributes nothing to `calculate_archive_crc`, so format-independence holds in fewer cases than the guide says. A reader who trusts the guide keys deduplication or integrity checks on values that do not cover what it claims. This guide is outside the `manual/` bundle that the release gate's snippet lane type-checks, so nothing catches the broken examples. It is type 1 because every correction states what the tree does, and the ticket's acceptance criteria define done: no quote remains or contradicts the tree, each replacement is checked against the named symbol, and the doc-hygiene script plus the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

**Method (source: ticket ba7a3c8e acceptance criteria; the grouping into passes is proposed by reopen):**
1. Examples: replace `checksum.crc32.unwrap()` and the other `StreamChecksum` field reads with the accessors (`crc32_value()`/`crc32_raw()`, `crc64_value()`, `uncompressed_size()`, `check_type()`), and the `ValidationReport` and `ArchiveEntry` reads with `validated()`, `failed()` and `crc32()`. Type-check each changed block, since no gate compiles this file.
2. Claims: say which entries list no CRC32 (AE-2, that is WinZip AES-encrypted, ZIP entries; BLAKE2 or no-hash RAR5 entries; 7z entries written without a CRC) and what that does to `calculate_archive_crc`. Mark the RAR5 per-file checksum as CRC32-only in the summary table. Say that bzip2 returns the final stream's CRC for a multi-stream file, matching the gzip and xz multi-member caveats. Replace "Would need to parse extra area records" with the fact that the digest arrives in `RARHeaderDataEx` but is not put on `ArchiveEntry`.
3. Pointers and structure: point the `resolve_crc32_single_pass` and `calculate_content_multiset_digest_and_size` references at where the documented behaviour is (the public methods on `v2::ReadArchive` and the facade), and move `#### Derived Checksums` from under `### Future Enhancements` to the section describing current support, fixing the TAR bullet's cross-reference.
4. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), record exit statuses, and re-grep every quote.

The full list of quotes and tree facts is in ticket ba7a3c8e. Exposing the BLAKE2 digest on `ArchiveEntry` would be new public API and is not part of this item.

### Evidence

- ticket ba7a3c8e (description; 9 findings; no comments)
- All 9 quoted sentences re-grepped at 4cadcef and still present; docs/STREAM_CRC32.md last changed in db66e9f (2026-09-10)
- docs/STREAM_CRC32.md: `println!("CRC32: {:08X}", checksum.crc32.unwrap());`
- docs/STREAM_CRC32.md: `| **RAR5** | ❌ No | ✅ CRC32 or BLAKE2sp-256 | ❌ No | Optional recovery CRC |`
- src/stream_crc/digest.rs: `pub(crate) crc32: Option<u32>`, `pub fn crc32_value(&self) -> Option<u32>`
- src/inspection.rs: `fn resolve_crc32_single_pass(&self, entries: &[ArchiveEntry])` (private, on ArchiveState)
- src/ffi/wrapper.rs: `entry.crc32 = if !is_directory && header.hash_type == crate::ffi::unrar::RAR_HASH_CRC32 {`
- tests/rar_hash_type_test.rs: `fn blake2_rar_entries_report_no_crc32()`
- src/stream_crc/codec/bzip2.rs: `fn test_bzip2_stream_crc_multi_stream_returns_last_eos()`

## Fix the twenty verified drifts in `docs/API_REFERENCE.md` against the API it publishes

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:afff68e3-a12f-4794-b021-d88feccda403
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

`docs/API_REFERENCE.md` is the hand-maintained API reference, marked `status: active`, and it misdescribes the public API in 20 verified places. It prints option, report, entry, warning and checksum types with `pub` fields and copy-paste examples that read or assign them, although the fields became `pub(crate)` on 2026-09-10. It shows `ArchiveEntryBuilder::build()` as infallible and a `FormatCapabilities::default()` that does not exist. It gives incomplete variant lists for `ArchiveWarning` and `ArchiveError`, and says a password-less digest of an AES-encrypted (AE-2) ZIP fails as `Format` when it fails as `Password`. It also misstates what `create_libarchive`, `compression()`, `supports_compression()` and the `security` module cover, and claims the v2 handles need no fallback to `Archive`. All 20 are still present at HEAD.

### Background

The ticket is the API-reference ticket from the 2026-10-10 documentation drift sweep, where each finding was produced by one agent and re-derived from the tree by a second that defaulted to refuting it. All 20 are CONFIRMED, rated 17 medium and 3 low. The file's last change before the sweep was commit a8bc7db on 2026-10-09, which fixed an unrelated `StubType::detect` sentence; commit 4c0705c on 2026-10-18 then added the new `MissingVolume` error and the `consumed_volumes` method to the reference without touching any of the 20 passages. Re-grepping each quoted sentence at 4cadcef and at 4c0705c finds all 20 still present. Most of the drift comes from commit db66e9f (2026-09-10), the encapsulation pass recorded as OI-0076-005 (OI = open-issues entry; this one was discharged to the archive on 2026-10-15). It demoted the public fields of eight structs to `pub(crate)` behind accessors and `with_*` setters, and later work repaired the `manual/` bundle but not this file; `docs/project/open-issues-archive.md` names this ticket as the owner of the same drift in `docs/`. Other items come from b778c2a (2026-08-21), which made a missing AE-2 password return `ArchiveError::Password`, and from new variants added to `ArchiveWarning` (case collisions, skipped special entries, entries dropped by modify, backend advisories) and to `ArchiveError` (an incomplete-verdict error carrying `failed_before_abort`, which the printed block still omits even after 4c0705c added `MissingVolume` to it). One finding overlaps open backlog work: the reference says adopting the v2 handles (the typed `v2::ReadArchive`, `v2::WriteArchive` and `v2::ModifyArchive` handles that replace the deprecated `Archive` facade) "no longer requires dropping back to `Archive`", while ticket 7dd69d12 records five `Archive` methods with no v2 counterpart. Another ticket, 9af70b15, separately owns this file's `CompressionOptions::split_size` field. The reference is the document a downstream developer copies from, so every stale field block and example produces E0616 or E0599 compile errors, and the wrong variant lists mislead error and warning handling. Nothing type-checks this file; the snippet lane (`tests/manual_snippets.rs`) covers only `manual/`. It is type 1 because each correction states what the tree does, and the ticket's acceptance criteria define done: no quote remains or contradicts the tree, every replacement is checked against the named symbol, and the doc-hygiene script plus the `manual_conformance`, `manual_snippets` and `record_citations_test` targets pass.

### Options

**Method (source: ticket afff68e3 acceptance criteria; the grouping of items into passes is proposed by reopen):**
1. Struct blocks and examples (api-ref-core-1 to -5, api-ref-support-2, -3, -4): reprint each struct's public surface from `src/options.rs`, `src/modification.rs`, `src/entry.rs`, `src/inspection.rs`, `src/error.rs` and `src/stream_crc/digest.rs` as accessors and `with_*` setters rather than fields, and rewrite the examples to use them. Type-check the examples, since no gate compiles this file. If ticket 9af70b15 is still open, fix `split_size` in the same pass.
2. Signatures and constructors (api-ref-core-6, api-ref-support-1): `build()` returns `Result<ArchiveEntry, ArchiveError>`; replace the `FormatCapabilities::default()` advice with how the type is actually obtained.
3. Variant lists and error claims (api-ref-support-5, -7, -8, api-ref-core-7): print the full `ArchiveWarning` and `ArchiveError` variant sets from `src/error.rs`, and change the AE-2 digest refusal to `ArchiveError::Password`, dropping the reference to the closed ticket.
4. Scope and semantics (api-ref-core-8, -9, -10, api-ref-support-6, -9, -10): describe directory-metadata preservation, the formats `create_libarchive` writes, what `compression()` and `supports_compression()` actually report, the public items of the `security` module, and the v2 gaps ticket 7dd69d12 tracks, without deciding that ticket.
5. Run `bash scripts/doc-hygiene.sh` and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` (with `TMPDIR=/Volumes/Temp/claude/Unified-Archiver`), record exit statuses, and re-grep every quote.

The full quote list is in ticket afff68e3.

### Evidence

- ticket afff68e3 (description; 20 findings, 17 medium and 3 low; no comments)
- All 20 quoted sentences re-grepped at 4cadcef and at 4c0705c (2026-10-18) and still present; the file's last change before the sweep was a8bc7db (2026-10-09), and 4c0705c added only the `MissingVolume` and `consumed_volumes` passages
- docs/API_REFERENCE.md: `pub validated: usize,`, `pub warnings: Vec<ArchiveWarning>,`, `pub check_type: CheckType,` in printed struct blocks
- docs/API_REFERENCE.md: "legacy `Archive` facade; adopting them no longer requires dropping back"
- docs/API_REFERENCE.md: the printed `ArchiveError` block has no `IntegrityScanAborted` arm, while `pub enum ArchiveError` in src/error.rs has 14 variants
- docs/project/open-issues-archive.md: "The same drift in `docs/` has its own tickets: `afff68e3` (`docs/API_REFERENCE.md`), `9af70b15` (`CompressionOptions::split_size` in the same file)"
- ticket 9af70b15 (open): `CompressionOptions::split_size` still published as a `pub` field
- ticket 7dd69d12 (open; backlog entry "Five `Archive` methods have no v2 counterpart, and they block removing the facade")

## Make ZIP and 7z bulk extraction report the FIFO, socket and device entries they skip, as libarchive already does

- **Type:** 1
- **Sources:** ticgit:af16a63a-b3a6-4927-b271-dc6393443cd4, docs/records/DCR-010-extraction-rejects-special-entries.md (Migration / Follow-up: SkippedUnsupportedEntry from every skipping backend)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Bulk extraction refuses to create FIFOs, sockets and device nodes on every backend, and the libarchive backend reports each such skip as an `ArchiveWarning::SkippedUnsupportedEntry`. The ZIP and 7z bulk loops skip the same entries without any warning. A caller who gets an empty warning list from a ZIP or 7z extraction therefore cannot tell whether everything in the archive was written, while the same entry inside a TAR is reported. This entry also carries the open follow-up of DCR-010, which asked for the warning from all three skipping backends.

### Background

DCR-010 (design change record, 2026-08-09, "Extraction rejects non-regular, non-directory entries on every backend") changed extraction from a link deny-list to a kind allow-list: only regular files and directories are written, and everything else is skipped. Its "Migration / Follow-up" section admits the caller-visible half was left incomplete. `ArchiveWarning` then had only `SkippedSymlink` and `SkippedHardLink`, and reporting a FIFO with a link variant would have been a false statement, so the new skips were silent. That cuts against MADR-0010's driver that "callers need to know what was skipped" (MADR-0010 is the decision record that introduced `ResultWithWarnings`). The follow-up became ticket 28d0d2c3, resolved by commit b778c2a, which added `ArchiveWarning::SkippedUnsupportedEntry` and the `UnsupportedEntryKind` classifier in `src/error.rs` but wired emission only into the libarchive bulk walk. Dated 2026-09-03 amendments to both DCR-010 and MADR-0010 record that emission is libarchive-only and that the backends now diverge. The tree at HEAD matches: the only production call to `ArchiveWarning::skipped_unsupported_entry(` is in `src/ffi/libarchive_wrapper/reader.rs`. The ZIP bulk loop in `src/ffi/zip_wrapper.rs` has `EntryType::Other => continue,` next to a `SkippedSymlink` push. The 7z bulk loop in `src/ffi/sevenz_wrapper.rs` calls `skip_entry` under a comment that still says "No `ArchiveWarning` variant describes a skipped special entry yet, so the skip is silent", which has been false since b778c2a. The user manual documents the gap as current behaviour: `manual/reference/user/en/errors-and-warnings.md` says under `### SkippedUnsupportedEntry` that "The ZIP and 7z extraction loops skip the same entry kinds silently", and its `ResultWithWarnings<T>` paragraph warns that "An empty warning list does not prove every entry was materialised". The safety half of DCR-010 is not in question here; special entries do not reach the disk. This is type 1 because the variant, its constructor and `UnsupportedEntryKind::from_unix_mode` already exist and both loops already keep a warnings vector, so nothing is left to decide. RAR is out of the ticket's scope until someone checks whether UnRAR can surface a special entry at all, although the MADR-0010 amendment lists RAR among the silent backends. Done means a ZIP fixture and a 7z fixture that each carry a FIFO or device-mode entry return exactly one `SkippedUnsupportedEntry` with reason `UnsupportedKindOnExtract` from `extract_all` and write nothing for it. The selection-based calls that share the loop (`extract_some`, `extract_files`, `extract_by_ids`, `extract_filtered`) must report a selected special entry the same way, the manual page must be rewritten, and DCR-010 and MADR-0010 each need a dated amendment.

### Options

Method, in order:
1. ZIP: in the bulk loop of `src/ffi/zip_wrapper.rs`, replace `EntryType::Other => continue,` with a push of `ArchiveWarning::skipped_unsupported_entry(normalized_name, kind)` before `continue`. Take `kind` from `UnsupportedEntryKind::from_unix_mode` applied to the mode the loop already reads as `raw.unix_mode()` (the `Option<u32>` it passes to `classify_zip_entry_type`), and fall back to `UnsupportedEntryKind::Other` when there are no mode bits or the classifier returns `None`.
2. 7z: in `src/ffi/sevenz_wrapper.rs`, push the same warning into the loop's existing `warnings` vector before the `EntryType::Other` `skip_entry` call, and delete the stale "No `ArchiveWarning` variant…" comment. Keep `classify_entry_type`'s zero-nibble fallthrough as it is: a 7z entry with no Unix mode stays classified by its directory flag and is not reported as special. Ticket af16a63a states that rule as "the absence of data is not evidence of a device node" and attributes it to ticket 28d0d2c3's closing note, but the sentence is not in the 28d0d2c3 record or in commit b778c2a's message, so cite the rule from this ticket.
3. Tests: one ZIP and one 7z fixture with a FIFO or device-mode entry, asserting one `SkippedUnsupportedEntry { reason: UnsupportedKindOnExtract, .. }` from `extract_all` and from one selection-based call, and no file at the entry's path.
4. Documentation: rewrite the two sentences in `manual/reference/user/en/errors-and-warnings.md`, and add a dated `## Amendment` to DCR-010 and to MADR-0010 saying ZIP and 7z now emit the warning and RAR is still unverified.
5. Run `cargo test --all-features -- --test-threads=2` and the manual snippet lane (`cargo test --test manual_snippets -- --ignored --test-threads=2`).

The two pushes could instead go through one shared helper that maps an `EntryType::Other` plus an optional mode word to the warning (proposed by reopen). That removes the duplicated fallback but adds a function for two call sites; both routes give the same behaviour. RAR stays out of this item, as the ticket's scope says.

### Evidence

- ticket af16a63a (description; no comments)
- ticket 28d0d2c3 (resolved): "No ArchiveWarning variant for entries skipped because their kind is unsupported"; closing commit b778c2a
- src/ffi/libarchive_wrapper/reader.rs: `warnings.push(ArchiveWarning::skipped_unsupported_entry(path, kind));`, the only production call
- src/ffi/zip_wrapper.rs: `EntryType::Other => continue,` in the bulk extract loop
- src/ffi/sevenz_wrapper.rs: "No `ArchiveWarning` variant describes a skipped special entry yet, so the skip is silent"
- src/error.rs: `pub fn from_unix_mode(mode: u32) -> Option<Self>` and `pub fn skipped_unsupported_entry(path: impl Into<String>, kind: UnsupportedEntryKind) -> Self`
- docs/records/DCR-010-extraction-rejects-special-entries.md: "## Migration / Follow-up" and "## Amendment (2026-09-03, the warning variant landed; emission is libarchive-only)"
- docs/records/MADR-0010-r052-extraction-warnings-result-with-warnings.md: "## Amendment (2026-09-03, the `SkippedUnsupportedEntry` gap is closed on libarchive only)"
- manual/reference/user/en/errors-and-warnings.md: "The ZIP and 7z extraction loops skip the same entry kinds silently; no warning is emitted for them."

## Measure and record peak memory when creating large ZIP and TAR archives

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/architecture/mvp-scope.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:6cab97fa-41a8-4e75-b794-873f0ef30b99, docs/architecture/mvp-scope.md (User Story 3 implementation note)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The project expects ZIP and TAR creation to use bounded memory because both writers stream their input, but nobody has ever measured it. `docs/architecture/mvp-scope.md` says so itself — "Bounded-memory behavior for ZIP/TAR creation has not been independently verified via benchmarks" — and `docs/architecture/scenario-matrix.md` marks the scenario "bounded memory unverified for creation path". The work is to take that measurement with a committed recipe and record the result, so the expectation either becomes evidence or turns into a defect.

### Background

The expectation belongs to SCN-CRE-04 (a scenario id from `docs/project/intake.md`: "Create from large dataset", input "10GB+ data + callback", expected output "Bounded memory usage, per-entry progress with `total=None`"). Only the progress half of that scenario has been delivered and verified: OI-025-003 (an open-issues entry) and AD 0021 (an architecture decision record) wired per-entry creation progress, and `docs/architecture/verification-matrix.md` covers it with `tests/creation_progress_test.rs`. Intake nevertheless stamps the whole row "Resolved (OI-025-003, AD 0021)"; ticket 2ca41c98 (open) records that stamp as overstating what was resolved, so that ticket owns the wording and this item owns the missing measurement. User Story 3 in mvp-scope carries the note in full: "ZIP (zip crate) and TAR (libarchive) support streaming writes; 7z creation via libarchive may buffer internally. Bounded-memory behavior for ZIP/TAR creation has not been independently verified via benchmarks." The code supports the expectation without proving it: the ZIP writer in `src/ffi/zip_writer.rs` streams a file added by path through `stream_reader_exact` rather than reading it whole, and the libarchive writer in `src/ffi/libarchive_wrapper/writer.rs` hands data to `archive_write_data` in 64 KiB chunks (`WRITE_CHUNK`). What chunked writes do not settle is memory that grows with the number of entries rather than their size — the locked `zip` 2.4.2 `ZipWriter` keeps one central-directory record per entry (`files: IndexMap<Box<str>, ZipFileData>`) until it finishes — or whatever the compressors and libarchive hold internally. Archives built entry by entry through `add_file_from_data` are outside the question, because there the caller hands over the whole buffer. Nothing in `tests/` or `benches/` measures peak memory today. The repository's precedent for a measurement too heavy for the default test lane is `benches/extraction_ratio.rs`, whose criteria live in `tests/common/sc010.rs`; its history is that the same comparison run under `cargo test`'s unoptimised build produced a wrong figure, which is why it moved to the release-built bench profile. While the measurement is missing, the bounded-memory half of SCN-CRE-04 rests on reading the code, and a regression in it would go unnoticed. It is type 1 because nothing needs deciding first: the scenario, the formats and the property are already stated, and the work is to measure and write down the result. Done means a committed, re-runnable recipe; a recorded peak-memory figure for ZIP and for TAR at two input sizes far enough apart to show whether the peak tracks input size; and mvp-scope's User Story 3 note and the scenario-matrix SCN-CRE-04 row citing the result — or, if the peak does track input size, a defect ticket instead.

### Options

**Method, in order:**
1. Generate synthetic source trees under the project's temp directory in two shapes — one large file (exposes size-proportional buffering) and many small files (exposes per-entry growth) — each at two total sizes, for example 1 GiB and 4 GiB; the scenario's literal 10GB+ input is not needed to show whether the peak depends on size. (proposed by reopen)
2. Create a ZIP and a TAR from each tree through the public create API in a release build (`cargo bench` or `--release`), never under `cargo test`'s opt-level 0. (source: `benches/extraction_ratio.rs` and `tests/common/sc010.rs`, which record why)
3. Record, per run, the peak, the input size and shape, the command, the commit and the host, in the style of a `docs/verification/` record. (proposed by reopen)
4. Cite the result from mvp-scope's User Story 3 note and the SCN-CRE-04 row in `docs/architecture/scenario-matrix.md`; if a peak grows with input size, file a defect rather than softening the note. (proposed by reopen)

**Two genuine ways to take the reading:**
- **Whole-process, external** (proposed by reopen): a small bench or example binary run under the OS's own resource report (on macOS, `/usr/bin/time -l`'s maximum resident set size). Sees allocations made in C by libarchive and the compressors as well as Rust's; per-platform, and resident set size includes allocator caching, so it reads high.
- **In-process, Rust heap only** (proposed by reopen): a counting `#[global_allocator]` in a dedicated bench or test binary that tracks peak live allocations. Portable, and can carry a threshold as a regression sentinel, but it cannot see memory libarchive allocates in C, so it under-reports the TAR path.

Measuring 7z creation in the same harness is a small addition and would put a number against mvp-scope's "may buffer internally"; the item as stated covers ZIP and TAR only.

### Evidence

- docs/architecture/mvp-scope.md User Story 3: "Bounded-memory behavior for ZIP/TAR creation has not been independently verified via benchmarks."
- docs/architecture/scenario-matrix.md SCN-CRE-04: "bounded memory unverified for creation path"
- docs/project/intake.md SCN-CRE-04: "Bounded memory usage, per-entry progress with `total=None` | Resolved (OI-025-003, AD 0021)"
- docs/architecture/verification-matrix.md SCN-CRE-04: `tests/creation_progress_test.rs`, "Covered (per-entry granularity)"
- src/ffi/zip_writer.rs add_file_from_path: "stream_reader_exact(&mut file, writer, path, &label, expected_len, notify)"
- src/ffi/libarchive_wrapper/writer.rs: "const WRITE_CHUNK: usize = 64 * 1024;"
- zip 2.4.2 src/write.rs: `pub struct ZipWriter` holds `files: IndexMap<Box<str>, ZipFileData>`
- benches/extraction_ratio.rs: "`cargo test` builds at opt-level 0 ... `cargo bench` uses the `bench` profile, which inherits `release`"
- tests/common/sc010.rs (SC-010 measurement criteria shared by the bench and its sentinel)
- no peak-memory measurement anywhere under tests/ or benches/
- ticket 2ca41c98 (open; intake stamps SCN-CRE-04 resolved while its bounded-memory half is unverified)

## Test that a hard link to the archive being written is refused as an input on Unix

- **Type:** 1
- **Verified:** yes — gated register or approved baseline (docs/project/open-issues.md); re-checked against the tree on 2026-10-18
- **Sources:** ticgit:99af3843-ccc7-4529-8622-947bdd16a44e, docs/project/open-issues.md#OI-0081-005 (Verification box comments 2026-08-12 and 2026-10-09)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

When an archive is being created, the crate refuses to add the output archive itself as one of its inputs — "self-ingestion". The check, `same_file_as_output` in `src/creation.rs`, compares the device and inode numbers on Unix, so a second name for the same file (a hard link) is recognised as the output. Nothing tests that: the three self-ingestion tests pass the output's own path, and `std::fs::hard_link` appears in the tree only inside the rename helpers of `src/ffi/common.rs`. OI-0081-005's Verification comments of 2026-08-12 and 2026-10-09 both note that this Unix half is testable on the dev host today.

### Background

Self-ingestion means a create operation reading the archive it is in the middle of writing, which would store a truncated or inconsistent copy of the output inside itself; review findings R0080-0035 and R0080-0036 added the guard that refuses it. The guard runs in two places: `add_file_from_path_as` in `src/creation.rs`, which every single-file add goes through, and the manifest walk in `src/creation/manifest.rs`, which refuses "the destination archive ... found inside the source tree" during a recursive add. File identity is taken from the strongest primitive each platform has: the `(dev, ino)` pair on Unix, the volume serial number plus 64-bit file index from `GetFileInformationByHandle` on Windows, and canonical-path equality elsewhere. The Windows arm came from OI-0081-005 (an open-issues entry in `docs/project/open-issues.md`, from Review 0081 finding R0081-0032), which landed on 2026-07-19 under ticket a2a683ee, now closed. OI-0081-005's only Verification box asks for the Windows behaviour to be tested on Windows, and that is a separate, blocked item; this item is the Unix half its comments point out. The three existing tests in `src/creation.rs`'s test module — `test_add_file_from_path_rejects_output_self_ingestion`, `test_add_file_from_path_as_rejects_output_self_ingestion` and `test_recursive_create_rejects_output_inside_source_tree` — all hand the guard the output's own path, so they would still pass if the Unix arm compared paths instead of inodes. The case is reachable on the dev host: APFS and HFS+ both support hard links, and the output file exists from the moment `ArchiveState::create` returns (the existing tests rely on that), so linking it under a second name right after `create` is enough. The ZIP writer writes straight to the final path, which is why the existing tests use ZIP and why a new test should too. Adding the test does not tick OI-0081-005's box, which names a Windows run, but it removes the gap the box's comments record and should be noted there in a dated comment. This is type 1: nothing is waiting on a decision or another host. Done means one test per call site in the tree, checked by temporarily weakening the Unix comparison and seeing both fail.

### Options

Method (proposed by reopen):

1. In `src/creation.rs`'s test module, add a `#[cfg(unix)]` test that creates a ZIP output in a temp directory, makes a hard link to it under another name in the same directory, calls `add_file_from_path` on the link, and asserts the error mentions "self-ingestion" — then, like the existing test, that the writer is still usable and `finish` succeeds.
2. Add a second `#[cfg(unix)]` test for the recursive path: the output lives outside the source tree, the source tree contains a hard link to it, and `add_directory_recursive` on the tree is refused with the destination-archive message from `src/creation/manifest.rs`.
3. Check both are real by temporarily changing the Unix arm of `same_file_as_output` to compare paths (or canonical paths) and confirming both tests fail, then restore.
4. Append a dated comment to OI-0081-005's Verification box naming the two tests, leaving the box itself unticked.

Two placements are genuine: beside the three existing tests in `src/creation.rs` (which use the crate-internal `ArchiveState::create`), or as an integration test under `tests/` through the public `Archive::create`. The first keeps all self-ingestion tests together; the second tests only the public surface.

### Evidence

- src/creation.rs — `#[cfg(unix)] fn same_file_as_output(...)`: `out.dev() == cand.dev() && out.ino() == cand.ino()`
- src/creation.rs — `add_file_from_path_as`: "Refusing to add the archive's own output file '{}' as an input entry (self-ingestion)"
- src/creation/manifest.rs — "Refusing to archive the destination archive '{}' found inside the source tree (self-ingestion)"
- src/creation.rs tests — `test_add_file_from_path_rejects_output_self_ingestion`, `test_add_file_from_path_as_rejects_output_self_ingestion`, `test_recursive_create_rejects_output_inside_source_tree` (all pass the output's own path)
- grep `hard_link` over src/ and tests/ — hits only `std::fs::hard_link(from, to)?` in src/ffi/common.rs (rename helpers)
- docs/project/open-issues.md — OI-0081-005 box comment (2026-08-12): "Reopen also noted the Unix half is testable today: `std::fs::hard_link` plus the (dev, ino) arm would pin the hard-link case on the dev host, where the three current tests pass identical paths and prove nothing about links."
- docs/project/open-issues.md — OI-0081-005 box comment (2026-10-09): "`std::fs::hard_link` occurs nowhere in the tests"
- ticket a2a683ee (resolved) — Windows self-ingestion file identity

## docs/architecture and docs/design-notes: eighteen verified drifts in documents last touched in August

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:224b1071-13db-49d2-81d5-ae96485848dc, docs/project/implementation-impact-report.md (Known documentation gaps: Architecture docs row, Open)
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

Nine design documents carry eighteen verified drifts, eight rated medium and ten low, and all eighteen quotes are still present at HEAD. `config-surface.md` and `bootstrap-config.md` say the `read` Cargo feature gates listing, extraction and streaming, but `read = []` gates no library code. `walkthroughs.md` names a dispatch method that does not exist and says ZIP and 7z extract to memory. `effort-and-risk.md` lists debt that was already paid off. A design note's status line still says "parked" for a question AD-0065 settled in April, and another note treats standalone `.zst` creation as live work, although AD-0018 keeps it out of scope.

### Background

The ticket is one of the 2026-10-10 drift sweep's outputs (one agent finds, a second independent agent re-derives from the tree defaulting to refute; verdicts CONFIRMED or PARTLY with narrowed wording), covering `bootstrap-config.md`, `config-surface.md`, `effort-and-risk.md`, `persistence-and-files.md`, `scenario-matrix.md` and `walkthroughs.md` under `docs/architecture/`, two notes under `docs/design-notes/`, and `docs/project/skeleton-plan.md`. It has no comments, and every quote still matches at HEAD; the 2026-10-16 commits to these directories (`0244710` on a different design note, `e63a0f8` adding an UnRAR trace) did not touch them. The implementation impact report's "Architecture docs" row in `docs/project/implementation-impact-report.md` — stale status in architecture documents, "partially reconciled during Reviews 041/042" — is still Open, and this ticket is the concrete list for that row, though it does not audit every architecture document. A sample checked first-hand: `Cargo.toml` declares `read = []` and the three `feature = "read"` uses under `src/` are lint suppressions only, so the `read` rows assert a gate that does not exist (the same "wired to nothing" defect AD-0058's 2026-09-07 amendment recorded for `integrity`; AD = architecture decision record). `src/options.rs` declares `pub(crate) split_size` and rejects a `Some` value, so the "public but unused" debt row is already discharged. No `impl ArchiveBackend` exists anywhere in `src/`, so the walkthrough's `ArchiveBackend::extract_all_with_options` step names nothing. And `oi-0075-002-snapshot-caching.md` has frontmatter "Status: parked design note." over a body that opens "**Status:** closed out. AD-0065 selected Option A". Three medium items concern how `walkthroughs.md` and `persistence-and-files.md` describe extraction's path checks, handle reuse and temporary-file cleanup; details are in the ticket, and corrections there must follow the code exactly. Several items repeat drifts tracked elsewhere: the `Option<SecStr>` label (arch-september-9) is the same as stub-manifest's DEF-003 cell in ticket 1d2d44a2; the directory-metadata sentence in `scenario-matrix.md` and `skeleton-plan.md` (arch-august-6) is the same as README's in ticket b9346da8; and the "SCN-CRE-04 and SCN-SFX-08 are deferred" sentence in `skeleton-plan.md` (arch-august-8) is the copy that commit `17a5a9a` (ticket 6e8f39c9) fixed in `design-baseline.md` and missed here. The verifier narrowed that last one: SCN-SFX-08 (the scenario id for rejecting an unknown SFX stub; SFX = self-extracting archive) is shipped, but SCN-CRE-04's bounded-memory half is still unverified (ticket 2ca41c98), so the corrected wording must not call it fully shipped. It is Type 1: each item corrects a document to match named code, and the ticket's own rule splits out anything that needs a decision — for example, if someone prefers to make `read` a real gate rather than correct the two rows, that is a design question for a separate ticket. Done means every quote is gone or no longer contradicts the tree, replacements are checked against the named symbols, `bash scripts/doc-hygiene.sh` is clean, and the three named test targets pass.

### Options

**Method (source: ticket):** correct the nine documents item by item from the ticket's "Tree says" evidence, using the narrowed wording where it is given. Do the shared facts in one pass with their siblings:
- The `SecStr` label together with ticket 1d2d44a2.
- The directory metadata together with ticket b9346da8.
- The skeleton-plan sentence using design-baseline's corrected wording from `17a5a9a`, keeping SCN-CRE-04's unverified half (ticket 2ca41c98).

For the two `read` rows, describe what the feature actually does. It changes lint allowances, it gates about ten integration-test files, and `integrity`, `modify`, `sfx` and `v2-api` depend on it. Making `read` gate library code is the alternative, but it is code work and a design choice, so the ticket's rule moves it to its own ticket. It is not an option inside this one.

After the corrections land, check whether the impact report's "Architecture docs" row can close or should be narrowed. This ticket does not cover `verification-matrix.md`, which that row names. Use one docs commit per directory, or one in total.

### Evidence

- docs/architecture/config-surface.md — "| `read` (default) | `Cargo.toml` | `src/inspection.rs`, `src/extraction.rs`, `src/streaming.rs`"; "Required on macOS/Linux for libarchive linking"; "Progress callback invoked per-entry with `total=None`"
- docs/architecture/bootstrap-config.md — "| `read` | enabled | Listing, entry lookup, extraction and streaming. |"
- docs/architecture/effort-and-risk.md — "`ZipReader::list_files_for_limits` lacks optimization"; "`split_size` public but unused"; "multi-part detection present but extraction untested for ZIP/7z"; "are `Option<SecStr>`"
- docs/architecture/walkthroughs.md — "`ArchiveBackend::extract_all_with_options` routes to correct backend"; "ZIP and 7z extract to memory and verify CRC32" (plus two further medium items; see the ticket)
- docs/architecture/persistence-and-files.md — "Modification is the one exception: it builds its own"
- docs/architecture/scenario-matrix.md — "directory metadata still uses backend defaults. Compression configurable via"
- docs/project/skeleton-plan.md — "SCN-CRE-04 and SCN-SFX-08 are deferred"; "payloads up to the ceiling in AD 0040 are materialized"
- docs/design-notes/libzstd-rs-sys-evaluation.md — "The Route B reasoning below is kept as live analysis for the standalone case"
- docs/design-notes/oi-0075-002-snapshot-caching.md — `description: "Status: parked design note."` vs body "**Status:** closed out. AD-0065 selected Option A"
- Cargo.toml — `read = []`; `grep -rn 'feature = "read"' src` → 3 lines, all lint suppressions
- src/options.rs — `pub(crate) split_size: Option<u64>,`; `grep -rn 'impl ArchiveBackend' src` → none
- docs/project/implementation-impact-report.md — "| Architecture docs | ... | `docs/architecture/*.md` | Open |"
- tickets 1d2d44a2, b9346da8 (shared drifts), 6e8f39c9 (resolved, fixed the design-baseline copy in 17a5a9a), 2ca41c98 (open, SCN-CRE-04 bounded-memory half)

## README.md and Limitations.md: seven verified prose drifts from the 2026-10-10 sweep

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:b9346da8-4140-4493-904e-15304ff90700
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The 2026-10-10 documentation drift sweep verified seven places where the prose of `README.md` and `Limitations.md` contradicts the tree; the code samples in those files were fixed separately. All seven quoted passages are still present at HEAD, so all seven remain. README says retained directories' metadata "still uses backend defaults". It says UnRAR operations on different files run "with zero contention", and it credits the zip crate with "All ZIP read and extract". Limitations.md describes behaviour that only exists after the `v0.4.0` tag as if it were `v0.4.0`, and it files 7z split reading under "Not supported:". The full list, with the verifiers' narrowed wording, is in the ticket.

### Background

The ticket comes from the 2026-10-10 documentation drift sweep: 29 document lanes and 283 agents, where each finding was produced by one agent and then re-derived from the live tree by a second, independent agent that defaulted to refuting it; verdicts are CONFIRMED, or PARTLY where the verifier narrowed the claim, and the ticket gives each item's verbatim quote so it can be found without line numbers. This ticket carries four README items and three Limitations items, rated six low and one medium. It has no comments. At `4cadcef` every one of the seven quotes matched verbatim; commit `4c0705c` (2026-10-18) then reworded the multi-part bullets of README.md and Limitations.md for the new `consumed_volumes` method, so the tail of the 7z bullet that root-front-door-9 quotes now reads differently, but the bullet still sits under "Not supported:" and the other six quotes still match, so all seven findings stand. The only other README commit since filing, `4da8252` on 2026-10-10, fixed the headline code examples, not these. A sample checked first-hand against the tree: `src/modification.rs` replays retained directories through `add_directory_entry_with_metadata` (commit `47b9acf`, 2026-09-09), so mtime and Unix mode survive a rewrite, though — the verifier's narrowing — accessed and created timestamps do not; `src/ffi/wrapper.rs` declares `static UNRAR_LOCK: Mutex<()>`, one process-wide lock that serialises UnRAR work even on different files; and `src/format.rs` rates SevenZip `multipart_read: Support::Full` while Limitations lists 7z numeric splits under "Not supported:". The one medium item, root-front-door-4, is Limitations.md's preamble "This document lists the important caveats for `unified-archive` `v0.4.0`": the `v0.4.0` git tag resolves to `2c7f349` (2026-08-20), more than two hundred commits behind the current tree (233 at `4cadcef`), while the document describes as v0.4.0 behaviour things `CHANGELOG.md` files under Unreleased (to become 0.5.0), such as 7z split reading, in-place SFX (self-extracting archive) opens and default-on v2 handles, so a user pinning the tag, as README advises while the crate is unpublished, expects features the tag lacks. Two items overlap other open tickets: root-front-door-8, README's "the Windows build does not currently compile, so that lane is not reachable today either", is the same overstatement ticket 6e1faa30 targets in `docs/CAPABILITY_MATRIX.md`; and root-front-door-6, Limitations' "The stable public workflow centers on:" `Archive`, rests on the 65-method deprecation that ticket d0c6d813 wants recorded. `docs/CAPABILITY_MATRIX.md` declares itself canonical over README and Limitations, so where the two disagree with it the direction of the fix is already set. The narrowed verdicts bound the fixes: the directory-metadata sentence must not say directories keep metadata "the same way" files do, and the zip-crate bullet needs a mode qualifier (Read and Extract modes) rather than removal, since Modify mode reads ZIP through libarchive under AD-0071 (an architecture decision record). These are the project's front-door documents, so each drift misleads the widest audience. It is Type 1: each item is a correction checked against a named symbol, and the ticket's rule splits out any item that turns out to need a decision. Done means every quote is gone or no longer contradicts the tree, each replacement is checked against the symbol it names, `bash scripts/doc-hygiene.sh` is clean, and `cargo test --test manual_conformance --test manual_snippets --test record_citations_test -- --test-threads=2` is green.

### Options

**Method (source: ticket):** take the seven items in the ticket's order. For each one, re-grep the quote, re-read the named symbol, and write the replacement from the code, not from the old prose. Where the ticket gives a verifier's narrowed wording, use that, not the original finding. Apply root-front-door-8 together with ticket 6e1faa30, so README and the capability matrix say the same thing about the Windows-only RAR creator in one change. root-front-door-6 can cite the deprecation directly from `src/archive/facade.rs`; it does not have to wait for ticket d0c6d813's record. Run the three named test targets and the hygiene script, and record the native exit statuses.

**The one item that may not be a pure correction:** root-front-door-4 asks which version Limitations.md describes. Relabelling the preamble to describe the current tree, and marking what the `v0.4.0` tag lacks, keeps the document useful. If the implementer finds that the owner wants the document pinned to the released tag instead, the ticket's rule applies: split that item out with the decision recorded, and fix the other six.

### Evidence

- README.md — "directory metadata still uses backend defaults" (Limitations bullet "Modification is rewrite-based and limited to ZIP/7z.")
- README.md — "**Thread Safety**: Concurrent operations on different files with zero contention"
- README.md — "**zip crate** - All ZIP read and extract (encrypted and unencrypted) plus unencrypted ZIP creation"
- README.md — "the Windows build does not currently compile, so that lane is not reachable today either"
- Limitations.md — "This document lists the important caveats for `unified-archive` `v0.4.0`."
- Limitations.md — "The stable public workflow centers on:"
- Limitations.md — under "Not supported:": "7z numeric split volumes (`.001`, `.002`, ...) — **supported for reading since 2026-09-05.**" (the bullet's opening; commit 4c0705c reworded its tail, which the ticket also quotes)
- commit 4c0705c (2026-10-18) — reworded README.md's multi-part bullet and Limitations.md's 7z split bullet; the four quoted README sentences are untouched
- src/ffi/wrapper.rs — `static UNRAR_LOCK: Mutex<()> = Mutex::new(());`
- src/modification.rs — `.add_directory_entry_with_metadata(` in the commit replay; commit 47b9acf (2026-09-09)
- src/format.rs — SevenZip `multipart_read: Support::Full`
- `git rev-parse v0.4.0^{commit}` → 2c7f349 (2026-08-20); `git rev-list --count v0.4.0..4cadcef` → 233 (234 at 4c0705c)
- ticket 6e1faa30 (same Windows overstatement in CAPABILITY_MATRIX), ticket d0c6d813 (deprecation record)

## Repository maps (workspace-topology, module-map, docs indexes): ten verified omissions and mislabels

- **Type:** 1
- **Verified:** yes — the ticket carries its filer's `verified` tag
- **Sources:** ticgit:1d63f867-8ee7-457c-aea2-85535945f12d
- **First seen:** 2026-10-18
- **Last seen:** 2026-10-19

### Description

The documents that claim to map the repository carry ten verified drifts, all still present at HEAD. They are `docs/implementation/workspace-topology.md`, `docs/implementation/module-map.md`, `docs/README.md`, `docs/architecture/index.md` and `docs/project-index.md`. They call the planning-era `specs/` contracts "Canonical API contract documents". They leave out `docs/records/` and `benches/extraction_ratio.rs`. They list a deleted helper (`find_pattern_last`), and they list creation methods as `impl Archive` when the methods now live on the crate-private `ArchiveState`. They leave the public archive-path-policy functions out of `security.rs`'s public inventory and point to a ZIP-only example as a ZIP/7z one. They keep an old "v0.1.0" title, and they call `docs/index.md` exhaustive although it omits `docs/verification/` and `docs/log.md`.

### Background

The ticket is one of the 2026-10-10 drift sweep's outputs (one agent finds, a second independent agent re-derives from the tree defaulting to refute), and all ten items are rated low. These pages exist so a reader can find things without searching, so an omission sends them to the wrong place or makes them conclude something does not exist. The ticket has no comments, and every one of the ten quotes still matches at HEAD; recent commits to `docs/` (for example `f36a41b`, `0244710` and `e63a0f8` on 2026-10-16) did not touch these passages. A sample checked first-hand: `benches/` holds four files and `Cargo.toml` registers four `[[bench]]` targets, while the topology tree lists three under "# Criterion benchmarks" — the missing `extraction_ratio.rs` is the harness for SC-010 (the success criterion of matching 7-Zip's extraction speed within 20%) and is not a Criterion bench, the same three-versus-four gap ticket 4e7389f3 records for `docs/project/design-baseline.md`. `grep -rn find_pattern_last src` finds nothing (the helper was deleted in `57dd021`, 2026-09-09), though module-map still lists it. `examples/modify_archive.rs` never mentions 7z, though `docs/README.md` calls it a ZIP/7z example. `docs/architecture/mvp-scope.md`'s title has had no "v0.1.0" since `5b42c55`, and `docs/index.md` links neither `docs/verification/` (the AD-0070 release-gate run records) nor `docs/log.md`. Item structural-maps-1 touches ticket ff94878b: whether the `specs/` contracts are normative is exactly the per-file ruling that ticket asks the owner for, but the factual correction here holds either way, because the contracts' own 2026-04-18 banners say canonical behaviour lives in `src/` and `docs/API_REFERENCE.md`. Item structural-maps-2 rests on `reviews/` and `issues/` being git-ignored and the decision log having moved to `docs/records/` on 2026-07-23. Two items were narrowed by their verifiers: the `src/` tree in workspace-topology (structural-maps-5) is incomplete — it labels `src/stream_crc.rs` as checksum parsing although that file only declares modules, and omits the vendored UnRAR C++ tree, `src/format/multipart.rs` and two other modules — but the verifier judged the impact navigational only; and the `security.rs` row in module-map (structural-maps-4) is an omission from the public inventory, not a misclassification. While these stay open, a contributor using the maps looks for decisions in an untracked directory, misses the SC-010 bench and the public path-policy API, and takes the planning contracts for the API. It is Type 1: each fix is a factual correction against the tree. Done means every quote is gone or no longer contradicts the tree, `bash scripts/doc-hygiene.sh` is clean, and the three named test targets pass.

### Options

**Method (source: ticket):** work through the five documents, correcting each item from the tree and using the narrowed wording where the ticket gives it. Two choices sit inside the method, and the evidence settles neither:
- For the `src/` tree in workspace-topology (structural-maps-5), there are two genuine routes. One is to make the tree complete. The other is to add the `...` marker the `tests/`, `examples/` and `specs/` branches already use and fix the `stream_crc.rs` label. The 2026-09-03 fix (`c09b9f1`) treated missing modules as defects, which points at completeness. The marker is cheaper, and it does not drift with every new module.
- For structural-maps-1, describe the contracts in neutral terms ("planning-era API contracts; canonical behaviour is in `src/` and `docs/API_REFERENCE.md`"), so the wording does not get ahead of the owner's ruling on ticket ff94878b.

Take benches/ together with ticket 4e7389f3, which has the same gap in design-baseline. One docs commit.

### Evidence

- docs/implementation/workspace-topology.md — "Canonical API contract documents (6 files)"; "# Criterion benchmarks"; "# Decision log and reviewed items"; "# GZIP/BZIP2/XZ checksum parsing"
- docs/implementation/module-map.md — "Archive write-mode API (`impl Archive` methods: create, ..."; "`ExtractionLimits`, `ExtractionLimitsBuilder`, `Cap`, `CompressionRatio` (public)"; "`find_pattern_last`"
- docs/README.md — "`modify_archive.rs` - queue and commit ZIP / 7z modifications"
- docs/architecture/index.md — "* [MVP Scope: unified-archive v0.1.0](mvp-scope.md)"
- docs/project-index.md — "[docs/index.md](./index.md) — every document under `docs/`, by directory"
- benches/ — archive_operations.rs, extraction_ratio.rs, integrity_validation_bench.rs, sfx_detection.rs; Cargo.toml — 4 `[[bench]]`
- `grep -rn find_pattern_last src` → no match; commit 57dd021 (2026-09-09)
- `grep -ciE '7z|seven' examples/modify_archive.rs` → 0
- docs/architecture/mvp-scope.md — `title: "MVP Scope: unified-archive"`
- src/security.rs — `pub enum ArchivePathPolicy`, `pub fn set_archive_path_policy`
- ticket ff94878b (specs/ disposition), ticket 4e7389f3 (same benches gap in design-baseline)


# Discharged 2026-10-19 — native feature-profile Clippy repair

## Make three of the crate's feature-profile builds pass clippy with warnings treated as errors

- **Type:** 1
- **Verified:** yes — 2026-09-13, from the ticket
- **Sources:** ticgit:ca2ac0c8-2286-43bf-9f1e-fabf3d68a686, docs/project/open-issues.md#OI-0076-008 (backend-matrix box waits on it)
- **First seen:** 2026-09-13
- **Last seen:** 2026-10-19

### Description

The crate can be built with different sets of Cargo features, and three of the sets the release gate script uses fail `cargo clippy --all-targets -- -D warnings`. Two creation-only profiles fail because a namespace helper, `contains_dir`, is no longer called by any production code and is only used by a test that those profiles do not compile. The profile that adds the v2 API to a ZIP-plus-RAR reader fails because a benchmark names a 7z function that is compiled out, and because a test file leaves an import and a helper unused when ZIP writing is off. The benchmark and test-file fixes are mechanical. Current source resolves the helper question: it has only two test callers, so removing it while preserving those namespace assertions changes no production behavior.

### Background

AD-0058 (architecture decision record 0058) split the crate into operation features (`read`, `create`, `modify` and others) and format features, and `scripts/release-gate.sh`, the project's recorded release checklist, builds or tests a set of profiles so each combination is shown to work on its own. While verifying ticket 9448d81e on 2026-09-10, the author ran clippy with `-D warnings` over every feature set named in the script; three failed, and checking out the commit before that work showed all three were older. A re-run at HEAD (`4cadcef`) on 2026-10-18 reproduces them exactly. The two creation profiles, `create,zip-write,sevenzip,libarchive` and `create,read,zip-read,zip-write,sevenzip,libarchive`, each fail once, in the library's unit-test build, with "method `contains_dir` is never used" in `src/write_namespace.rs`. `contains_dir` belongs to `NamespaceTracker`, the conflict checker shared by the create and modify write paths. Its create-side caller was removed on purpose by commit 9ffcc1c (2026-09-09, review finding R0002-0017), because asking whether a directory was reserved made `add_directory` silently skip directories that had never been written; `add_directory` now asks `dir_already_emitted` instead. The same commit marked `contains_dir` `#[cfg_attr(not(test), allow(dead_code))]`, so normal builds are quiet, but its only remaining use is the unit test `record_dir_still_coalesces_repeats_and_nested_paths` in `src/modification.rs`, which compiles only with `modify`; a test build without `modify` therefore warns. Its doc comment still opens with "Lets the create-side `add_directory` skip re-emitting a directory entry", which the next paragraph of the same comment contradicts. The third profile, `read,zip-read,rar-support,v2-api`, fails on `benches/integrity_validation_bench.rs`, which defines `bench_validation_7z` under `#[cfg(feature = "sevenzip")]` but lists it in `criterion_group!` unconditionally (a hard E0425 error), and on `tests/modification_fidelity_test.rs`, whose top-level import and `zip_named` helper go unused because every test in it needs `zip-write` or `sevenzip`; the file is compiled at all because `v2-api` implies `create` and `modify`. The release gate itself is not red on any of this: it runs clippy only on all features and on `read,zip-read`, the creation profile is a `cargo check` lane and the other two are `cargo test` lanes, where warnings do not fail and benches are not built. OI-0076-008, an open-issues entry, keeps its 'gate green on the typical backend matrix' box unticked partly because of this ticket. Reassessment on 2026-10-19 promotes this to Type 1: the original ticket leaves the private caller investigation to whoever takes it, and reserves no public policy or interface choice for the owner. The source evidence settles that investigation. Done means all three profiles pass Clippy with `-D warnings`, with the namespace test assertions preserved.

### Options

**Method (settled by source inspection on 2026-10-19):** remove the unused private `contains_dir` helper and its obsolete creation-side explanation, and preserve the two coalescing assertions directly against the namespace directory set. Add a no-op 7z benchmark function when the backend is disabled, matching the existing RAR feature fallback. Gate each modification-fidelity import and helper on the features required by its callers. Reproduce the affected profile diagnostics, then verify the three reported profiles and the other currently named native release profiles with Clippy warnings denied. Run the affected namespace and modification-fidelity tests. Ticket ca2ac0c8 is claimed for this implementation.

Keeping a test-only helper is also mechanically possible, but adds no behavior beyond the two assertions. A blanket dead-code allowance would retain the obsolete helper and hide future caller drift. The source ticket's possible missing production caller is ruled out by the deliberate R0002-0017 emission-guard fix. No public API, dependency, or release-gate policy decision is needed for the selected repair. Adding new permanent Clippy lanes is a separate policy option and is not part of this change.

### Evidence

- `cargo clippy --keep-going --no-default-features --features create,zip-write,sevenzip,libarchive --all-targets -- -D warnings` at HEAD 4cadcef, 2026-10-18: exit 101, single error "method `contains_dir` is never used" in src/write_namespace.rs, in the "lib test" target
- Same command with `create,read,zip-read,zip-write,sevenzip,libarchive`: exit 101, same single error
- Same command with `read,zip-read,rar-support,v2-api`: exit 101; "error[E0425]: cannot find function `bench_validation_7z` in this scope" (benches/integrity_validation_bench.rs), "unused imports: `ArchiveFormat`, `Archive`, `CompressionOptions`, and `EntryType`" and "function `zip_named` is never used" (tests/modification_fidelity_test.rs)
- `cargo test --no-run --no-default-features --features read,zip-read,rar-support,v2-api` at HEAD: exit 0; no bench target built; the two test-file diagnostics appear as warnings
- src/write_namespace.rs: `#[cfg_attr(not(test), allow(dead_code))]` on `pub(crate) fn contains_dir`; doc: "Lets the create-side `add_directory` skip re-emitting a directory entry ..." then "**Not the emission guard.**"
- src/creation.rs `add_directory`: "R0002-0017: the guard asks whether a header was *emitted*, not whether the path is reserved." then `ns.dir_already_emitted(path)`; commit 9ffcc1c (2026-09-09) "fix(create): separate \"directory reserved\" from \"directory written\""
- src/modification.rs test `record_dir_still_coalesces_repeats_and_nested_paths`: `assert!(ns.contains_dir("a"));` — the only use of the method
- benches/integrity_validation_bench.rs: `#[cfg(feature = "sevenzip")] fn bench_validation_7z(` and `criterion_group!(benches, bench_validation_zip, bench_validation_rar, bench_validation_7z, ...)`
- tests/modification_fidelity_test.rs: `#![cfg(all(feature = "modify", feature = "create"))]`; every test gated on `zip-write` or `sevenzip`; `#[cfg(feature = "zip-read")] fn zip_named(`
- Cargo.toml: `v2-api = ["read", "integrity", "create", "modify"]`
- scripts/release-gate.sh: clippy lanes only `--all-features` and `--features read,zip-read`; `cargo check --all-targets ... --features create,zip-write,sevenzip,libarchive`; `cargo test ... --features read,zip-read,rar-support,v2-api`


# Verification 2026-10-19 — feature-profile repair

Ticket ca2ac0c8 is resolved in commit 5ef0a5c. All 13 native-profile Clippy commands and
54 test executions across five focused commands passed. The native runtime matrix
remains tracked separately by ticket 24b6c1e6.


---

> Archived 2026-10-22. Reason: ticgit `24b6c1e6-80c1-4912-97e8-1a92f12d87c5` resolved after [native matrix verification](verification/2026-10-22-9bc87f6-macos.md); the original entry follows verbatim.

## Record the native backend matrix after the feature-profile repairs

- **Type:** 1
- **Verified:** yes — OI-0076-008's unticked matrix criterion and the current committed release recipe were re-read on 2026-10-19.
- **Sources:** ticgit:24b6c1e6-80c1-4912-97e8-1a92f12d87c5, docs/project/open-issues.md#OI-0076-008 (backend-matrix verification), scripts/release-gate.sh, docs/verification/README.md
- **First seen:** 2026-10-19
- **Last seen:** 2026-10-19

### Description

Record execution of the native backend profiles and format-isolation lanes after the known profile build defect is repaired. The default and all-features workspace suites have passed at commit 76135b4, but those two feature configurations do not exercise every isolated configuration. The unticked matrix criterion needs a recorded native run with each lane's own terminal status.

### Background

OI-0076-008 grouped 22 correctness fixes from Review 0076. Its regression-coverage criterion is now verified by ticket 788159fe and the default and all-features workspace runs. Its second criterion is a different obligation: verification across the typical backend matrix. The release recipe gained isolated format and operation-feature lanes after the four existing September verification records. Those older records therefore do not show that the current matrix ran. Ticket ca2ac0c8 repairs three configurations that fail Clippy when warnings are errors. Compiling those configurations does not establish that their tests executed. This follow-up preserves that distinction when the repair tickets close. The feature-profile repair is now committed as 5ef0a5c and its ticket is closed after all 13 native-profile Clippy checks and five focused test commands passed. The native matrix is ready to run on this macOS host without enabling the held Windows or Linux cross lanes. The verification README explicitly allows a record assembled from individually run lanes when each native exit status is retained. Done means a fingerprinted native record and a truthfully resolved matrix checkbox, with platform omissions still stated.

### Options

- **Run the native lanes individually** (proposed by reopen). With ca2ac0c8 resolved, freeze the source inputs and execute the committed native lane commands with two test threads and the current approved temporary root. Preserve one execution record per stage and document these invocation differences. This produces the required evidence on the available host without changing release policy.
- **Wait for another recorded native run** (source: the verification criterion and docs/verification/README.md). An operator can run the same recipe and supply the fingerprinted results. The matrix box stays unticked until that evidence exists; Clippy success alone cannot replace it.
- **Descope the matrix requirement** would change the accepted verification contract and needs an owner decision. No such change is selected or needed to perform the native run.

### Evidence

- OI-0076-008: `- [ ] Gate green on the typical backend matrix`.
- scripts/release-gate.sh: `profile-read-minimal`, `profile-read-zip`, `profile-read-all-formats`, `check-profile-create-pure`, `profile-create`, `profile-modify`, `profile-full`, and the format-isolation lanes name the required configurations.
- docs/verification/README.md: "A hand-assembled record is acceptable when the lanes were run individually, provided each lane's own exit status is captured."
- At 76135b4, default and all-features workspace runs each returned native exit 0 with 2356 passed and 12 ignored; archives 00456ac9f4105690 and fd029fa7364a8054. Those results are not represented as a full isolated-feature matrix.

---
