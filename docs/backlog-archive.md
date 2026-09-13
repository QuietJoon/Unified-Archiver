---
type: Reference
title: "Backlog — Archive"
description: "Discharged backlog entries moved verbatim out of docs/backlog.md, kept for audit and historical context."
tags: [project-control]
generated:
  by: claude-code/claude-opus-5
  at: 2026-09-13T12:50:15Z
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
