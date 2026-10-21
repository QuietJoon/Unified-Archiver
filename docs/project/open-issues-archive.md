---
type: Reference
title: "Open Issues — Archive"
description: "Discharged OI entries moved verbatim out of open-issues.md, kept for audit and historical context."
tags: [project-control]
generated:
  by: codex/gpt-6
  at: 2026-10-21T20:37:53Z
status: deprecated
---

# Open Issues — Archive

Entries moved verbatim from [`open-issues.md`](open-issues.md) once discharged. An entry is
discharged when its `- **Status:**` line reads `RESOLVED`/`CLOSED`/`WONTFIX`/`DUPLICATE`, **every**
`### Verification` box under it is ticked, and its body records no pending or deferred work. A
`RESOLVED` label alone is not enough — sixteen entries carrying that label stayed in the live
ledger at the 2026-09-13 move because they still had unticked boxes or pending prose.

Ten of those sixteen were moved here on 2026-10-09 (ticgit `d8f6b11a`) after each was re-checked
against the tree: the work had landed and the register had not caught up. The other six stayed, and
their Status lines in the live ledger now name what is outstanding.

One more was moved on 2026-10-15: `OI-0076-005`, once the manual debt it had created was paid and
a gate lane held it.

Two more moved on 2026-10-19 (ticgit `67219932`): OI-0001-005 and OI-0075-004, after current source and external-probe verification.

Bodies are unchanged, including their per-box HTML evidence comments. Each entry keeps its original
id, so a citation from source or from `docs/records/index.yaml` resolves here by id.

Do not add OPEN issues here, and do not condense an entry on arrival — the evidence comments are
the only surviving record of what was read to tick each box.

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-04-30, all verification boxes ticked, no unfinished work recorded.

## OI-0065-002: `created` / `accessed` timestamps dropped during modify rewrite

- **Source:** R0065-0009, R0065-0010 (Review 0065)
- **Date:** 2026-04-22
- **Decision:** ACCEPT (explicit user route into Open_Issues during Phase 2 DEFER)
- **Status:** RESOLVED 2026-04-30 — the reader closes the listing-side gap: `Archive::open(...).list_files()` surfaces `accessed` / `created` from the 0x5455 extended-timestamp extra field on unencrypted ZIPs. (Mechanism note, 2026-08-06: the fix originally shipped as a hybrid `zip`-metadata + `piz`-mmap reader; DCR-009 removed `piz`, and the extended-timestamp parsing now lives in the sole `zip`-crate backend — `src/ffi/zip_wrapper.rs`. The resolution itself is unaffected.)

### Problem

Listing code populates `ArchiveEntry.created` and `ArchiveEntry.accessed`
from the source archive, but both metadata-aware write helpers in
`src/ffi/libarchive_wrapper.rs` and `src/ffi/zip_writer.rs` only propagate
`metadata.modified` plus permissions. A `commit_changes()` round-trip with
`preserve_metadata=true` therefore silently drops `created` and `accessed`.

Review 0065 Cluster D resolved the documentation half of the problem by
narrowing every public-facing reference to "modification time and Unix
permissions" (README, USER_MANUAL, API_REFERENCE, architecture docs,
scenario matrix, verification matrix, stub-manifest, status, baseline,
impact report, rustdoc for `modify_with_options` / `ModificationOptions`,
and the `tests/modification_options_test.rs` header comment). This OI tracks
the code-side implementation gap.

### Impact

Callers opting into `preserve_metadata=true` receive a narrower guarantee
than a naive read of earlier docs suggested. The archive's `modified` time
still survives; `created` and `accessed` regress to whatever the backend
defaults to.

### Required Actions

1. Thread `entry.created` and `entry.accessed` through
   `ZipWriter::add_file_from_reader_with_metadata` and
   `LibarchiveArchive::add_file_from_reader_with_metadata` /
   `add_file_from_data_with_metadata` on every backend that supports them
   (ZIP extra fields, libarchive `archive_entry_set_atime` /
   `archive_entry_set_birthtime`). **Done 2026-04-28.** ZIP writer now
   attaches a 0x5455 ("Universal Time") extra-field block carrying
   mtime/atime/ctime; libarchive writer calls
   `archive_entry_set_atime` / `archive_entry_set_birthtime`. Source-side
   listing reads ZIP 0x5455 ctime via libarchive's `archive_entry_ctime`
   fallback so the round-trip closes through libarchive.
2. Add a metadata round-trip test. **Done 2026-04-28** —
   `tests/modification_options_test.rs::modify_zip_preserves_atime_and_btime_through_commit`
   verifies the 0x5455 block survives commit_changes via the `zip` crate's
   wire-level reader.
3. Once landed, widen the public wording back from "modification time and
   Unix permissions" to the full field list. **Done 2026-04-30** — both
   the writer side and the default-reader listing surface
   `accessed` / `created`. `ModificationOptions::preserve_metadata`
   rustdoc and the public docs can drop the Piz-reader caveat.

### Resolution (2026-04-30) — hybrid metadata reader

User route during Phase 2 discussion of this OI rejected path (a) and
asked for a **hybrid** option: keep `piz` for mmap-backed extraction
(its main reason to exist) but use the `zip` crate purely for its
`extra_data_fields()` accessor on the listing path. Implementation
landed in `src/ffi/piz_wrapper.rs::read_zip_extended_timestamps`:

- `PizArchive::list_from_mapping` walks the central directory through
  piz exactly as before, then runs a second, metadata-only pass through
  `zip::ZipArchive<Cursor<&[u8]>>` over the same mmap bytes.
- For each entry index, 0x5455 timestamps (`mod_time` /
  `ac_time` / `cr_time`) are merged into the piz-derived
  `ArchiveEntry`. piz still owns extraction; `zip` is metadata-only on
  this path.
- The merge is best-effort — a `zip` parse failure leaves the
  piz-derived listing untouched. piz already errors out on genuinely
  broken archives at its own parse step, so soft-failing here cannot
  let corruption slip through.
- AD 0065 (backend caching baseline — Option A) memoises this richer
  listing in `cached_listing`, so the second-pass cost is paid once
  per `Archive`.

### Verification

- [x] `created` round-trip covered by a wire-level test
      (`modify_zip_preserves_atime_and_btime_through_commit`).
- [x] `accessed` round-trip covered by the same wire-level test.
- [x] `preserve_metadata` rustdoc widened.
- [x] Hybrid reader test at
      `tests/integration/zip_extended_timestamps.rs` confirms
      `Archive::open(...).list_files()` surfaces `accessed` and
      `created` from 0x5455 (Piz-default code path).

### Related

- AD 0020 (additive modification options extension)
- `src/modification.rs::ModificationOptions`
- `src/ffi/zip_writer.rs`, `src/ffi/libarchive_wrapper.rs`

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-04-30, all verification boxes ticked, no unfinished work recorded.

## OI-0075-002: Snapshot semantics and `unsafe Send` audit

- **Source:** R0075-0001, R0075-0004 (Review 0075)
- **Date:** 2026-04-29
- **Decision:** ACCEPT (explicit user route into Open_Issues during Phase 2 D-A — "Tighten document, but keep as open issue")
- **Status:** RESOLVED 2026-04-30 — Option A landed (AD 0065). Libarchive backend memoises listing in a `OnceCell<Vec<ArchiveEntry>>`; Piz backend gains the same listing cache. Every read backend now agrees on "frozen at first observation." Regression test in `tests/integration/backend_caching_baseline.rs` modifies the archive on disk between two `list_files()` calls and asserts both return the cached snapshot.

### Problem

Review 0075 raised two coupled concerns:

- **R0075-0001** — `Archive`'s rustdoc claimed snapshot semantics
  the backends do not uniformly deliver. Piz/ZipReader/SevenZ now
  cache parsed metadata; libarchive re-reads on every operation;
  UnRAR keeps its FFI handle alive. The rustdoc was rewritten in
  Review 0075 to call out per-backend caching behaviour explicitly
  (`docs see "Snapshot semantics — best-effort metadata cache"`),
  but the runtime caching gap remains.
- **R0075-0004** — the `unsafe impl Send for Archive` SAFETY
  comment had drifted (Piz now holds an `OnceCell<Mmap>`, ZipReader
  holds a `Mutex<Option<RawZipArchive<File>>>`). The SAFETY comment
  was rewritten in this review and a compile-time `Send` assertion
  added (`const _: fn() = || { fn assert_send<T: Send>() {} … };`)
  so future drift fails at type-check time.

### Impact

For R0075-0001 the documentation-side fix lands the contract
explicitly; the latent risk is that callers reading the old wording
expected a frozen view of the archive on disk and may be surprised
when the libarchive backend observes external rewrites. Aligning the
backends behind a uniform caching policy (or formalising the lazy
re-read backends in their own type so the contract is structural)
is the work this OI tracks.

For R0075-0004 the SAFETY comment is now accurate and a static
assert anchors it; a future field addition that introduces a
non-`Send` type will fail compilation.

### Required Actions

1. Decide the caching baseline:
   - Option A — every read backend memoises listing/metadata once,
     freezing the view at first use.
   - Option B — accept lazy reopen as documented and treat
     "snapshot" wording as a best-effort metadata cache (current
     state).
2. If option A is chosen, extend the libarchive backend to cache the
   parsed metadata after the eager open-time validation.
3. Land regression tests covering observable cache divergence
   (modify the file on disk between two `list_files()` calls and
   assert backend behaviour matches the chosen policy).

### Verification

- [x] Rustdoc on `Archive` reflects the actual per-backend caching
      story (Review 0075).
- [x] Compile-time `Send` assertion in `archive.rs` (Review 0075).
- [x] Backend caching policy ADR (AD 0065 — Option A).
- [x] Per-backend regression tests
      (`tests/integration/backend_caching_baseline.rs` covers libarchive
      and Piz; ZipReader/SevenZ/UnRAR already satisfied the contract).

### Related

- AD 0054 (Piz / Zip handle caching)
- AD 0053 (Group D architectural pass)
- AD 0065 (Backend caching baseline — Option A)
- `src/archive.rs::Archive`
- `src/ffi/libarchive_wrapper.rs` — (`src/ffi/piz_wrapper.rs` was deleted by DCR-009 on 2026-07-23; the ZIP half of this item now lives in `src/ffi/zip_wrapper.rs`)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-04-30, all verification boxes ticked, no unfinished work recorded.

## OI-0075-003: Drop / finish error semantics for write archives

- **Source:** R0075-0005 (Review 0075)
- **Date:** 2026-04-29
- **Decision:** ACCEPT (Phase 2 D-B — "Fix it. Can change API. Plan with AD-0053")
- **Status:** RESOLVED 2026-04-30 — AD-0053 D2 typed-handle split landed (`v2-api` feature). `WriteArchive::finish(self)` consumes the handle, making it the only durable commit path; `ModifyArchive::commit_changes(self)` does the same for modify mode. The legacy `Archive` sum type keeps the `finalized` / `write_poisoned` sticky flags for v0.3 source-compat — they will be retired together with the legacy facade in v0.4.

### Problem

`Archive::Drop` previously discarded the `Result` from
`finalize_write_backend`, hiding finalize errors from any caller who
forgot `finish()` / `close()`. Review 0075 routed this for inline
fix plus AD-0053 D2 sequencing.

### Resolution (this review)

Review 0075 adds two fields to `Archive`:

- `write_poisoned: bool` — set when a write/modify operation has
  failed in a way that leaves the backend in an undefined state.
  Subsequent `add_*` and `finish` calls return
  `OperationBlocked` so callers cannot keep stacking writes on a
  broken handle.
- `finalized: bool` — set when `finish()`/`close()` (Write) or
  `commit_changes()` (Modify) succeeds. The `Drop` impl checks this
  flag and emits a structured `eprintln!` when it sees a Write-mode
  handle dropping without finalize, and refuses to re-finalize a
  poisoned handle silently.

The contract recorded in `Archive::finish` rustdoc still expects
callers to invoke `finish()`/`close()` for durability; Drop is
explicitly best-effort.

### Remaining work

The user's Phase 2 routing said "plan with AD-0053 D2". The typed
`WriteArchive` split planned in AD-0053 D2 is the long-term home for
this contract — at that point `finish()` consuming `WriteArchive`
becomes the *only* durable commit path, and Drop on `WriteArchive`
can either panic (for unfinished writes) or fail loudly via the
poison logic added here. Finalising the Drop story is part of the
D2 implementation pass.

### Verification

- [x] `write_poisoned` blocks `add_*` and `finish` after a backend
      failure.
- [x] Successful `commit_changes()` flips `finalized = true` so Drop
      stays silent.
- [x] Drop emits a structured `eprintln!` when called without
      finalize.
- [x] AD-0053 D2 lands the typed `WriteArchive` and removes the
      sticky-flag indirection on the typed surface (legacy `Archive`
      keeps the flags for v0.3 source-compat).

### Related

- AD 0053 (Group D architectural pass — D2 split)
- `src/archive.rs::Archive`
- `src/modification.rs::Archive::commit_changes`

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-07-06 (TicGit `2e546a2a`), all verification boxes ticked, no unfinished work recorded.

## OI-0076-002: Backend single-entry defense parity (`ValidatedEntry` token)

- **Source:** R0076-0036, 0037, 0038, 0050, 0053, 0054, 0055, 0056, 0057, 0058, 0059, 0060, 0061, 0090 (Review 0076)
- **Date:** 2026-05-01
- **Decision:** ACCEPT (Phase 2 routing — auto mode default, ValidatedEntry approach unifies the 14 individual fixes)
- **Status:** RESOLVED 2026-07-06 (TicGit `2e546a2a`) — `ValidatedEntry<'_>` token +
  `validate_single_entry` gate landed in `src/security.rs` (no public
  constructor; `check_single_entry_safe` = gate + limits, returns the token).
  Every backend single-entry method (piz/zip/7z/UnRAR/libarchive ×
  extract_file / extract_to_memory / extract_to_stream families) now
  validates FIRST against its own memoised listing, then **seeks by the
  token's stable listing id** instead of name-scanning — killing first-match
  duplicate resolution — with a listing-drift guard at the seek site (the
  AD 0065 snapshot can go stale if the file is rewritten; drift errors
  loudly). Output naming uses the validated normalized path (R0076-0050).
  In-method link/dir checks and directory-materialize branches were deleted;
  kind policy lives only in the gate.
  - **Design note vs. the original criteria:** the token flows *inside* the
    backend boundary rather than through method signatures — `pub mod ffi`
    exposes the backends publicly, so a `pub(crate)` token type cannot
    appear in their signatures (E0446), and the trait-object dispatch /
    ValidatedSource path-based callers would make signature-level tokens a
    D1-scale refactor. Policy centralization, the token, and "backends
    consume only validated resolutions" are achieved; the `&str` parameters
    remain as the resolution *input*, not the policy carrier.
  - **Known asymmetry (documented in the parity suite):** the zip-crate
    backend's central-directory map dedupes duplicate names upstream
    (R0079-0026 — later records replace earlier ones), so its own listing
    holds one record per name and duplicate rejection cannot trigger there;
    facade traffic for unencrypted ZIPs routes through Piz, which rejects.
  - **Behavior changes:** direct backend single-entry calls on directory
    entries now error instead of mkdir-and-Ok (the R0064-0013-era pin in
    `tests/integration/directory_entry_single_file.rs` was flipped
    accordingly); duplicate-path CRC-less digests
    (`calculate_content_multiset_digest_and_size` on e.g. `tar -rf` tars)
    now error at the gate instead of silently re-hashing the first
    occurrence — id-based digest streaming is tracked as TicGit `2a6e3153`.
  - **Tests:** new `tests/integration/single_entry_defense_parity.rs`
    (10 tests: directories, symlinks, hardlinks, duplicates, not-found
    shape, happy-path retention across piz/zip/7z/libarchive + RAR
    not-found) plus a libarchive stale-listing drift regression and the
    rewritten 7z duplicate-rejection unit test. Full `--all-features`
    suite green; clippy `-D warnings` clean.

### Problem

The facade gate `check_single_entry_safe` (`src/security.rs`) rejects
non-regular entries, duplicate paths, and ambiguous names for public
entry-point APIs. Each backend (`zip_wrapper`, `piz_wrapper`,
`sevenz_wrapper`, `libarchive_wrapper`) repeats parts of this gate or
omits it for direct backend methods. Review 0076 enumerates 14 sites
where direct backend calls produce inconsistent results: directories
treated as success, duplicate names resolved to first match, non-file
entries handed out as bytes/streams.

### Impact

A direct backend caller bypasses the facade-level safety contract:
- ZIP / Piz / SevenZ `extract_to_memory` can buffer non-regular entries.
- ZIP / Piz / SevenZ single-file extract create directories and return
  `Ok` instead of `OperationBlocked`.
- ZIP / Piz / SevenZ duplicate-name resolution is "first match wins"
  rather than "ambiguous → reject".
- libarchive single-file / memory / stream extract do not check
  `EntryType::File` before reading.

The facade-vs-backend asymmetry is the design problem; fixing each of
the 14 sites independently duplicates work that R0076-0090's
`ValidatedEntry`/resolved-token approach replaces.

### Required Actions

1. Define `ValidatedEntry` (or equivalent typed token) carrying the
   resolved entry index/path, the entry kind already validated, and a
   `pub(crate)` constructor only.
2. Migrate backend single-entry methods to accept `&ValidatedEntry`
   instead of `&str`.
3. Move single-entry safety policy into one place; backends consume
   only validated tokens.
4. Make direct backend single-entry methods inaccessible outside the
   validated-facade path (or document the new contract clearly).

### Verification

- [x] `ValidatedEntry` lands with `pub(crate)` constructors only
- [x] All 14 R0076 sites resolve through the shared gate and seek by the token's listing id  <!-- Reworded 2026-08-12: Required Action 2 ("accept `&ValidatedEntry` instead of `&str`") was deliberately not executed — see this entry's design note; the token is consumed inside the backend rather than carried in signatures. All 14 sites are migrated in that sense. -->
- [x] `tests/integration/single_entry_defense_parity.rs` (new) covers
      directories, symlinks, hardlinks, duplicates per-backend
  <!-- Ticked 2026-08-12: reopen verified the suite exists with 10 tests. Coverage gaps the file itself documents and this box does not claim: 7z duplicates are covered at unit level only, RAR covers not-found only, and hardlinks are tar-only by format limitation. -->
- [x] Every exported backend single-entry method routes through `validate_single_entry` before any archive or filesystem access (the `&str` signatures remain — `pub mod ffi` keeps them reachable — but they are gate-protected)  <!-- Reworded 2026-08-12: the original criterion was false in the tree and unachievable while `pub mod ffi` is public; it also contradicted this entry's own design note. -->

### Related

- AD 0053 (Group D architectural pass — D3 ValidatedSelection token established the precedent)
- R0076-0090 (the unifying recommendation)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-06-06, all verification boxes ticked, no unfinished work recorded.

## OI-0076-004: v2-api typed handle parity gaps

- **Source:** R0076-0085, 0086, 0087, 0088 (Review 0076)
- **Date:** 2026-05-01
- **Decision:** ACCEPT (Phase 2 routing — auto mode default, additive expansion of the v2-api typed handles)
- **Status:** RESOLVED 2026-06-06 — full mode-appropriate parity reached and the split-Drop contract unified. `ReadArchive` gained the complete inspection + extraction surface (`extract_file`/`extract_files`/`extract_by_ids`/`extract_some`/`extract_filtered`/`extract_to_memory[_with_options]`/`extract_to_stream[_with_options][_unbounded]`, `entry_count`/`find_entry`/`find_entries`/`list_files_for_limits`/`calculate_archive_crc`/`calculate_content_multiset_digest_and_size`/`calculate_manifest_summary`/`detect_multipart`/`check_symlinks`/`is_solid`/`has_recovery_record`/`recovery_percentage`/`extension_format`) plus `open_with_sfx_progress` and the static `extract_stub` (R0076-0085). `WriteArchive` gained `add_directory_recursive` + write-progress `entry_count` (R0076-0086). `ModifyArchive` gained `add_entry_from_reader`/`replace_entry`/`replace_entry_from_path`/`replace_entry_from_reader` plus source inspection (`list_files`/`entry_count`/`find_entry`/`find_entries`) so `remove_entry_by_id` is actually usable (R0076-0087). R0076-0088: `WriteArchive` is now the **single finalization owner** via the new `pub(crate) Archive::finalize_write_on_drop` — drop-without-finish runs one best-effort finalize (freeing the libarchive write handle that would otherwise leak, since `LibarchiveArchive` has no `Drop` of its own; `ZipWriter` self-finalizes) and warns once; `finish()` remains the only error-surfacing commit path. Parity matrix documented in `docs/API_REFERENCE.md`; recorded as DCR-004 + AD 0053 addendum. Tests: 5 new in `src/archive/mode_split.rs` (read parity, recursive add, reader/replace + source inspection, ZIP best-effort drop, libarchive no-leak drop).

### Problem

AD 0053 D2's typed handles (`ReadArchive`, `WriteArchive`, `ModifyArchive`)
under the `v2-api` cargo feature are intentionally additive but miss
several legacy facade operations that block adopting the typed API
without falling back to `Archive`:

- **R0076-0085** — `ReadArchive` lacks selective extract by id, raw-name
  extraction, and several inspection workflows present on the legacy
  facade.
- **R0076-0086** — `WriteArchive` lacks `add_directory_recursive`.
- **R0076-0087** — `ModifyArchive` lacks `add_entry_from_reader` and
  the `replace_entry*` operations.
- **R0076-0088** — Both `WriteArchive::Drop` and the inner
  `Archive::Drop` own write-mode finalization warning and execution;
  ownership of the durability boundary is split.

### Impact

Users adopting the typed API in v0.4 still need to drop back to the
legacy facade for common workflows (recursive add, reader-based
modification, replace). The split Drop ownership creates two paths to
finalization with subtly different semantics.

### Required Actions

1. Define v2 feature parity explicitly; either expose missing
   operations or document the typed API as intentionally partial.
2. Add `WriteArchive::add_directory_recursive`,
   `ModifyArchive::add_entry_from_reader`, and
   `ModifyArchive::replace_entry*`.
3. Make the typed wrapper the sole owner of finalization semantics
   by taking or marking the inner archive before Drop, or document
   the legacy delegation explicitly.

### Verification

- [x] v2-api parity matrix documented (`docs/API_REFERENCE.md` Typed Handle API section)
- [x] Add/replace/recursive parity reached (ReadArchive full read surface; WriteArchive `add_directory_recursive`; ModifyArchive reader/replace + source inspection)
- [x] Drop ownership unified (single finalization path via `Archive::finalize_write_on_drop`)
- [x] Existing v2-api tests extended for new methods (5 new tests in `src/archive/mode_split.rs`; full `--features v2-api` suite green)

### Related

- AD 0053 D2 (typed handle split) — addendum records the parity + Drop-ownership decision
- OI-0075-003 (Drop / finish error semantics — overlaps with R0076-0088; resolved consistently: `finish()` is the error-surfacing commit path, drop is best-effort)
- DCR-004 (this session's parity + single-finalization-owner change)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-07-23, all verification boxes ticked, no unfinished work recorded.

## OI-0080-002: Piz mmap lifetime vs. external truncation/mutation (AD 0065 hardening)

- **Source:** R0080-0003 (Review 0080)
- **Date:** 2026-07-17
- **Decision:** ACCEPT (doc correction landed with Review 0080; code hardening tracked here)
- **Status:** RESOLVED 2026-07-23 — **eliminated by construction**, not mitigated. The AD 0007 R4 collapse (owner-approved; paired DCR-009) removed the `piz` backend and its `memmap2::Mmap` entirely. The sole ZIP backend (`zip` crate) reads over `std::fs::File`: external truncation surfaces as an ordinary I/O error, never a `SIGBUS`, and there is no shared mapped view for an in-place overwrite to silently mutate. The `memmap2` dependency is gone. No hardening code was needed because the hazard's substrate no longer exists. Note: a future opt-in `Cursor<Mmap>` fast path (AD 0007 Option C) would re-introduce this hazard and must reopen this OI if pursued.

### Problem

The Piz backend memoises a `memmap2::Mmap` per archive handle (`OnceCell<Mmap>`). AD 0065
described this as a stable snapshot, but an mmap is a live view of the inode: a non-cooperating
process truncating the archive makes later access to mapped pages past EOF raise SIGBUS
(deterministic process crash), and an in-place same-length overwrite silently changes bytes under
the cached listing. Read paths take no advisory lock (only modify mode locks — MADR-0009).

### Impact

Crash (not memory-unsafety UB) or silently inconsistent reads when an external writer mutates the
archive mid-session. Requires a non-cooperating local writer — the same threat class AD 0009
accepts — but AD 0065's original wording over-promised immutability (now corrected).

### Required Actions

1. Decide the hardening shape: (a) capture open-time file identity + length and revalidate before mmap-backed reads, (b) snapshot hot ranges into owned storage where stable semantics are required, and/or (c) a SIGBUS-tolerant read wrapper. Option (a) is the cheapest and mirrors the identity revalidation landed for modify mode in Review 0080.
2. Weigh perf/memory cost against the mmap fast path AD 0065 exists for; record the outcome as an AD 0065 amendment.

### Verification

- [x] Resolved by removal — the mmap substrate is deleted (AD 0007 2026-07-23 collapse / DCR-009); `memmap2` no longer a dependency; the sole ZIP backend reads over `File`. A concurrent-truncation regression test is moot because no mmap remains to fault.

### Related

- AD 0065 (amended 2026-07-17: "live mapping" wording; amended 2026-07-23: live-mmap portion removed), AD 0007 (2026-07-23 collapse), DCR-009, AD 0009, R0080-0005 identity-revalidation work

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-07-19, all verification boxes ticked, no unfinished work recorded.

## OI-0080-003: Thread an entry-count budget into listing parsers

- **Source:** R0080-0010 (Review 0080)
- **Date:** 2026-07-17
- **Decision:** ACCEPT (tracked — architectural)
- **Status:** RESOLVED 2026-07-19 — `ReadBackend::list_files_budgeted(Option<usize>)` is now the required trait method (`list_files()` = provided delegate with `None`); all five backends enforce the budget in their uncached parse paths, and every limits-carrying extraction path threads `Some(limits.max_entry_count)` via `Archive::list_files_for_limits_budgeted`. Honest per-backend guarantee (documented on each override): libarchive and UnRAR abort before reading past the budget+1-th header (bounds library work too); zip/piz/sevenz-rust2 materialize their library-internal TOC on reader construction, so the budget bounds only our `ArchiveEntry` Vec — the post-materialization gate remains the effective cap there. Cached listings (AD 0065) bypass the budget by design; failed budgeted parses do not poison the cache. Tests: 3 in zip_wrapper (abort shape, None succeeds, cache-hit bypass). TicGit `fcdd2e` closed.

### Problem

`max_entry_count` has exactly one consumer: `check_extraction_safe`, which receives an
already-materialized `&[ArchiveEntry]`. Every backend fully parses and allocates the listing
before the limit is consulted, so the limit cannot prevent the memory/CPU cost of parsing an
attacker-controlled number of metadata records.

### Impact

Bounded DoS surface: a crafted archive with millions of central-directory/TOC records costs full
parse + allocation before rejection. Payload bytes are separately capped; this is metadata-only.

### Required Actions

1. Thread an entry budget into each backend's listing parser (`list_files*` implementations) and abort before allocating past it.
2. Document the residual: C libraries (libarchive/unrar/sevenz-rust2) materialize their own internal TOCs, capping how early Rust can abort — state the achievable guarantee per backend.

### Verification

- [x] Over-budget listing is a true streaming abort on libarchive and UnRAR (never reads past budget+1 headers); on the `zip` crate and sevenz-rust2 it bounds only this crate's `Vec<ArchiveEntry>`, because those libraries parse their central directory / TOC at reader construction  <!-- Reworded 2026-08-12: the original criterion named the pure-Rust backends, which are precisely the two that cannot do it; the abort landed on the other two. -->
- [x] Regression test with a synthetic high-entry-count archive
  <!-- Ticked 2026-08-16: verified against the tree. `src/ffi/zip_wrapper.rs::test_zip_list_files_budget_aborts_over_budget` builds a synthetic 50-entry ZIP through `build_many_entry_zip`, asserts `list_files_budgeted(Some(10))` fails as `OperationBlocked` with a reason containing "parsed more than 10 entries", then asserts a later unbudgeted parse still returns all 50 — covering the abort shape and the no-cache-poisoning half in one test. Its doc comment names OI-0080-003. The box was satisfied when the Status flipped to RESOLVED and was simply never ticked. Note the coverage this box does not claim: the synthetic-archive regression is zip-only, so the libarchive/UnRAR true-streaming-abort guarantee asserted by the box above rests on the implementation, not on a test. -->

### Related

- AD 0062 (extraction limits), R0080-0011 (archive-wide count gate — fixed in Review 0080)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-09-02, all verification boxes ticked, no unfinished work recorded.

## OI-0080-005: Manifest-based recursive creation (single-walk pinning)

- **Source:** R0080-0034 (Review 0080)
- **Date:** 2026-07-17
- **Decision:** ACCEPT (tracked)
- **Status:** RESOLVED 2026-09-02 — all four Required Actions. Actions 1–3 landed 2026-08-21
  (ticgit `330f3851`, closed); Action 4 landed 2026-08-26 in `2832f40`, verified in the tree and
  written up in the Update of 2026-09-02 below. The 2026-08-21 status text is kept verbatim from
  here on, because everything in it except its Action-4 clause still describes the design correctly,
  and that clause is superseded rather than deleted. *(2026-08-21, as written:)* RESOLVED
  2026-08-21 (ticgit `330f3851`, closed) for Required Actions 1–3; **Action 4
  (root-preservation semantics, R0081-0046) is untouched and restated below.** `src/creation/manifest.rs`
  holds a `SourceManifest` built by one walk — path, kind, size, mtime, unix mode and, on Unix,
  inode identity per entry — which reserves every entry in the write-mode namespace as it records
  it and is then replayed by `manifest.write_into(backend, ...)`. Because the replay is
  backend-agnostic, both writer backends emit the manifest rather than re-walking, which is Action 2
  without the reshaping of two separate recursive-add APIs the action anticipated. Action 3 is
  decided the cheaper way and documented as such: **path + identity revalidation at emission**, not
  open-at-validation — `verify_unchanged` runs immediately before each source is handed to the
  backend, and the module states plainly what the pin does and does not promise (the *set* is
  pinned; the window between `verify_unchanged` and the backend's own stat is narrowed, not closed,
  and is covered by the writers' declared-size guards). Each drift class carries its own error so a
  caller restoring a backup can tell them apart: vanished → `Io`/`NotFound`, size change →
  `Corruption` naming "grew"/"shrank", replaced object or changed inode → `OperationBlocked`
  ("was replaced"), same-size in-place rewrite → `OperationBlocked` ("was modified in place").
  Directory mtime is deliberately excluded from the drift check, because a directory's mtime moves
  whenever a child is created.

### Problem

Recursive archive creation performs two independent `WalkDir` traversals: the facade's paths-only
pre-walk (namespace + type validation) and each backend's own emission walk. Filesystem mutations
between the walks can introduce paths that were never validated, change entry types, or create
namespace conflicts after output has begun. The split is a documented deliberate design
(one cheap validation pass up front; backends own their I/O walk).

### Impact

TOCTOU requiring a racing local writer mutating the source tree mid-create — the cooperating-
process assumption of AD 0009 applied to creation. Severity is low after Review 0080: specials
are now rejected at preflight (R0080-0033), the output archive cannot be ingested
(R0080-0035/0036), and emission-side checks remain as defense in depth. The residual is
unvalidated late-appearing regular files.

### Required Actions

1. Design a single-manifest creation flow: the validation walk produces a manifest of (path, kind, metadata, optionally opened fd); backends emit exactly that manifest instead of re-walking.
2. Requires reshaping both writer backends' recursive-add APIs (zip_writer + libarchive) — schedule with the v0.4 backend-trait work.
3. Decide fd-pinning depth (open-at-validation defeats swaps but costs descriptors on huge trees; path+identity revalidation at emission is the cheaper middle ground).
4. Define root-preservation semantics (R0081-0046): when the added directory is a filesystem root (`/`, `C:\`) the relative path strips to empty and the root entry is currently skipped — decide whether to synthesize a stable archive name or document the drop, as part of the manifest model.

### Verification

- [x] One traversal feeds both validation and emission
  <!-- Ticked 2026-08-21: verified by reading src/creation.rs — `add_directory_recursive` calls `SourceManifest::build(dir_path, &output_path, OP, ...)` once and then `|backend, manifest| manifest.write_into(backend, OP)`, so the emission consumes the recorded manifest and neither writer re-walks. Confirmed by the manifest module's own tests: `build_records_the_whole_tree_in_walk_order` and `build_reserves_every_recorded_entry_exactly_once`. -->
- [x] Regression test: file appearing between validation and emission is not silently archived
  <!-- Ticked 2026-08-21: `test_recursive_add_ignores_sources_created_after_the_walk` in src/creation.rs uses the per-entry progress callback as the hook to create a file strictly between the walk and the write, then asserts through the public facade that the archive holds the recorded file and NOT the latecomer — and it first asserts the hook actually ran ("the test's own hook did not run — it proves nothing"), so it cannot pass vacuously. Its siblings `test_recursive_add_reports_source_removed_mid_write` and `test_recursive_add_reports_source_growth_mid_write` pin the two reportable drift classes. Note the resolved reading: appearance is *excluded* by the pin rather than reported, which the module doc states as a design choice, not an oversight. -->

### Residual (2026-08-21) — Required Action 4 is still owed

Root-preservation semantics (R0081-0046) were not addressed. When the added directory is a filesystem
root (`/`, `C:\`) the relative path strips to empty and the root entry is skipped; nothing in
`src/creation.rs` or `src/creation/manifest.rs` mentions R0081-0046 or a root case, so the manifest
model inherited the behaviour without ruling on it. The choice the action asks for — synthesize a
stable archive name, or document the drop — is unmade.

### Update (2026-09-02) — Required Action 4 landed; the Residual above is discharged

Root-preservation semantics were decided the first of the two ways the action offered — synthesize a
stable archive name — and the decision lives in the shared walk rather than in either writer, which
is why it did not show up where the 2026-08-21 check looked. `src/ffi/common.rs` defines
`archive_base_for_root()` and `compose_archive_path()` alongside
`DEFAULT_ROOT_ARCHIVE_NAME = "rootfs"`, called from `walk_directory_tree()`, which
`SourceManifest::build` uses; both writer backends inherit it because both replay the manifest
rather than walking themselves. Five unit tests in the same file pin the behaviour, including the
`/rootfs` → `rootfs/rootfs` collision case that a synthesized name has to survive. Landed in
`2832f40` (2026-08-26) and recorded in `CHANGELOG.md` as a behaviour change.

The Residual section above is left exactly as it was written on 2026-08-21 and is discharged by this
update rather than by an edit to it.

One thing this update deliberately does not claim: the ruling has no record under `docs/records/`.
Grepping that tree and `docs/project/` for `rootfs` returns nothing, so `add_directory_recursive`
on a filesystem root changed the shape of its output backed only by code comments and a
`CHANGELOG.md` line — unlike the comparable creation-output change of the same week, which got
`DCR-013`. That gap is reported to the record owner rather than filled here.

### Related

- AD 0009 (threat model), R0080-0033/0035/0036 (Review 0080 layered fixes), AD 0053 (backend trait evolution)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-08-21 (ticgit `165103b8`, closed), all verification boxes ticked, no unfinished work recorded.

## OI-0081-002: Typed compression-option builder invariants

- **Source:** R0081-0005 (residual), R0081-0006 (Review 0081)
- **Date:** 2026-07-18
- **Decision:** ACCEPT (tracked — the dead 7z password setter + over-absolute claim were fixed in this review; the deeper invariant work is tracked here)
- **Status:** RESOLVED 2026-08-21 (ticgit `165103b8`, closed) — Required Action 1 landed as **both**
  branches it offered. `WritableFormat` (`src/options/writable_format.rs`) is a newtype over
  `ArchiveFormat` whose sole invariant is `inner.can_create() == true`, checked once in
  `WritableFormat::new`, with per-format associated constants (`ZIP`, `SEVEN_ZIP`, `TAR`,
  `TAR_GZIP`, `TAR_BZIP2`, `TAR_XZ`, `TAR_ZST`, `TAR_LZ4`, `TAR_LZMA`) and an `ALL` slice. It is
  **derived from `can_create()` rather than hand-listed**, which is the constraint the register
  attached to this item after the writable set grew on 2026-08-04: unit tests in that file fail if
  `new`, `ALL` or any constant stops agreeing with `ArchiveFormat::can_create`, so the predicate
  keeps exactly one definition. Both `CompressionOptions` and `LibarchiveCompressionOptions` gained
  `for_writable(WritableFormat)` (infallible, for a literal format) and `try_new(ArchiveFormat)`
  (fallible, for a computed one). `LibarchiveCompressionOptions::new` — the loose path this item was
  filed against — is `#[deprecated(since = "0.4.0")]` with a note naming both replacements, rather
  than removed, so behaviour is unchanged for callers that keep using it. Required Action 2 is
  answered in the same pass and in the direction the action anticipated: `CompressionOptions::password`
  is now `#[deprecated]` too, on the ground that every value it can produce is rejected by
  `Archive::create`, with the deprecation explicitly scheduled to lift when OI-0081-006's opt-in
  ships. `WritableFormat` is re-exported at the crate root, so a caller no longer takes the
  constructor from the root and its argument from `unified_archive::options::`.

### Problem

The compression-option builders advertise that "invalid combinations cannot be constructed at all,"
but two escape hatches exist: `SevenZCompressionOptions::password` (fixed in this review — setter
removed / claim softened per MADR-0027's no-encrypted-creation stance, which its 2026-07-20
amendment downgraded from permanent to deferred behind an explicit opt-in — see OI-0081-006) and
`LibarchiveCompressionOptions::new(format)`, which accepts any `ArchiveFormat` and defers
write-capability rejection to `Archive::create_libarchive` (R0081-0006, claim softened in this
review). A true compile-time guarantee for the libarchive builder needs a restricted
writable-format enum.

### Impact

The typed-builder guarantee is weaker than documented for libarchive; a caller can build an options
value that only fails at call time. Low severity (runtime rejection is correct), but the type-level
promise is imperfect.

### Required Actions

1. Introduce a `WritableFormat` (or equivalent restricted enum) for `LibarchiveCompressionOptions::new`, or a fallible constructor, so non-writable formats cannot be selected.
2. Revisit the 7z password setter when encrypted creation lands (rejected at the creation boundary
   today, but no longer permanently: MADR-0027's 2026-07-20 amendment defers it behind an explicit
   opt-in, tracked as OI-0081-006 / ticgit 2c54e5).

### Verification

- [x] Non-writable libarchive formats are unconstructable (or rejected in a fallible constructor)
  <!-- Ticked 2026-08-21, both halves of the disjunction: read first-hand in src/options.rs and src/options/writable_format.rs. `LibarchiveCompressionOptions::for_writable` takes a `WritableFormat`, which cannot hold a non-creatable format, so that path is unconstructable; `try_new` is the fallible constructor and returns Err for one. The loose `new` still exists and still accepts anything — deliberately, `#[deprecated]` rather than removed for source compatibility — and two call sites keep it on purpose with recorded reasons: `libarchive_options_with_uncreatable_format_fails_at_create_time` needs it because `WritableFormat` cannot express `Rar` at all, so migrating it would delete the test's subject, and one assertion in src/options.rs exists to pin the loose path's back-compat behaviour. -->

### Related

- MADR-0027 (no encrypted-archive creation), R0081-0005/0006 (in-review fixes)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-07-19, all verification boxes ticked, no unfinished work recorded.

## OI-0081-003: Old / V7 tar content detection

- **Source:** R0081-0011 (Review 0081)
- **Date:** 2026-07-18
- **Decision:** ACCEPT (tracked — new feature scope)
- **Status:** RESOLVED 2026-07-19 — `tar_v7_header_ok` probe added after the ustar branch: requires 512 bytes, no `ustar` magic, valid stored checksum (shared `tar_header_checksum_ok`, signed variant kept), non-empty name, octal size/mtime fields, and V7 linkflag (NUL/`0`/`1`/`2`). Detection-only change (extraction unchanged; libarchive already reads V7). Tests: synthesized V7 tar detects as Tar; all-zero, corrupted-checksum, and random-byte buffers rejected; ustar tests untouched. False-positive surface at or below the R0080-0076 baseline. TicGit `830d26` closed.

### Problem

TAR content detection requires the `ustar` marker plus header-checksum validation (checksum added
by R0080-0076). Pre-POSIX V7 tar has no `ustar` marker, so extensionless or misnamed V7 tar
archives are not content-detected, even though libarchive can read them. `.tar`-named archives still
detect via extension fallback.

### Impact

Extensionless/misnamed V7 tar archives fail to open by content detection. Narrow (the common case is
covered by extension fallback).

### Required Actions

1. Add a strict 512-byte checksum-validated old-tar probe (octal size/typeflag validation, magic absent) that does not reintroduce the false-positive surface R0080-0076 just cut.
2. Add false-positive fixtures (random data must not classify as V7 tar) and a V7 fixture (none exists today).

### Verification

- [x] V7 tar fixture detects; false-positive fixtures rejected
  <!-- Ticked 2026-08-12: reopen verified the synthesized V7 fixture detects as Tar (asserting the ustar branch is not what matched) and that six false-positive fixtures are each rejected, three with the checksum recomputed so the secondary gate does the rejecting. -->

### Related

- R0080-0076 (ustar checksum tightening — do not regress), AD 0015

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-09-02 (ticgit `12d4310b`, closed), all verification boxes ticked, no unfinished work recorded.

## OI-0080-006: Libarchive header-status policy is split across the six read walks

- **Source:** R0080-0018 (Review 0080; review archived to the cold store 2026-08-07)
- **Date:** 2026-08-07
- **Decision:** ACCEPT (recovered by the `/indy-review-cleanup` triage of Review 0080, which had
  no single closure record; this finding was never routed)
- **Status:** RESOLVED 2026-09-02 (ticgit `12d4310b`, closed) — all four Required Actions. The
  policy is accept-`ARCHIVE_WARN` everywhere, it is implemented once rather than at eight call
  sites, a source-shape test stops it re-diverging, and the warning text that used to be discarded
  now reaches callers. Required Action 3 — the one genuinely outstanding piece as of 2026-09-02 —
  was completed in the same pass that wrote this line; see the Update below. Note for a later
  reader: the Problem section that follows describes the state on 2026-08-07 and is kept as the
  record of what was found, not as a description of the tree.

### Problem

`src/ffi/libarchive_wrapper/reader.rs` calls `archive_read_next_header` from six places and
applies two different success policies to the result:

- **Accept `ARCHIVE_WARN`** — `test_integrity`, and both `LibarchiveStreamReader::open` walks
  (backing `extract_to_stream` and `extract_to_stream_by_listing_id`).
- **Reject `ARCHIVE_WARN`** — `list_files_metadata_only_uncached`, `extract_all_with_options`
  and `extract_file_with_options`, which use the bare `result != ARCHIVE_OK` form and return
  `ArchiveError::format`.

### Impact

On a single archive whose header read returns `ARCHIVE_WARN`, `test_integrity` reports it clean
and `extract_to_stream` succeeds, while `list_files`, `extract_all` and `extract_file` all fail
with a format error. That is the "integrity says valid, normal reads say broken" contradiction the
finding named — plus a same-entry `extract_file` vs `extract_to_stream` split that did not exist
when the review was written.

`docs/investigation/codebase/ffi-libarchive.md` states the contract as uniform ("OK and WARN are
the two statuses the wrapper accepts as success on header reads and data skips"), which only three
of the six sites implement, so the documented contract is itself wrong today.

### Required Actions

1. Decide one header-status policy for all six walks. `checked_data_skip` already standardises
   OK/WARN for skips (OI-0076-007), so the precedent points at accept-WARN everywhere — but
   accepting WARN on a listing walk deserves an explicit ruling, not an inherited one.
2. Apply it to all six call sites and record the decision.
3. Reconcile `docs/investigation/codebase/ffi-libarchive.md` with whatever lands.
4. Add a regression test on a WARN-producing fixture asserting that integrity, listing and both
   extraction paths agree.

### Update (2026-09-02) — resolved; what was read to say so

Checked against the tree rather than against the closing ticket comment.

* **One policy, one call site.** `unsafe fn next_header_status(archive, archive_path, entry_ptr)`
  in `src/ffi/libarchive_wrapper/reader.rs` is the only place production code calls
  `archive_read_next_header`, and all eight read walks route through it. It maps `ARCHIVE_EOF` to
  `HeaderStatus::Eof`, `ARCHIVE_OK` to `HeaderStatus::Ok`, `ARCHIVE_WARN` to
  `HeaderStatus::Warned(text)` and everything else through `classify_libarchive_error_at`. The only
  other occurrence of the symbol in `src/` is inside `src/ffi/libarchive_wrapper.rs`'s
  `#[cfg(test)] mod tests`, which is test code, not a read walk.
* **The ruling Action 1 asked for was taken explicitly, not inherited.** Accepting `ARCHIVE_WARN` is
  argued in the helper's own rustdoc: libarchive returns `ARCHIVE_WARN` when it *recovered* and the
  header is usable, so refusing it makes this crate stricter than the library it wraps, in a way no
  caller asked for.
* **The discarded half was fixed too, and it is the part a status-only fix would have missed.** The
  text libarchive attaches was previously dropped at every accepting site, so a caller was told the
  archive was fine with no way to learn what the library had objected to. It now returns inside
  `HeaderStatus::Warned`, is wrapped by `libarchive_advisory` as
  `ArchiveWarning::BackendAdvisory { backend, operation, message }` (`src/error.rs`), and drains to
  the facade through `Archive::take_backend_warnings`.
* **Action 4's regression test exists and it guards the shape as well as the behaviour.**
  `tests/libarchive_header_policy_test.rs`: `every_header_read_goes_through_the_single_policy_helper`
  asserts exactly one call site *and* that it sits inside the helper — the divergence class a
  behavioural test cannot catch, because a ninth site added tomorrow would still pass every
  behavioural assertion on today's fixtures — and `no_read_walk_compares_the_warn_status_on_its_own`
  bounds the stray comparisons. Beside them,
  `listing_and_integrity_agree_on_an_archive_libarchive_warns_about` pins the contradiction this
  entry was filed for, and `the_warning_text_reaches_the_caller_instead_of_being_discarded` and
  `a_listing_caller_can_still_reach_what_the_backend_said` pin the advisory route.
* **Action 3 is done as of this update.** `docs/investigation/codebase/ffi-libarchive.md` still
  asserted the old split as current — that `test_integrity` and the stream readers accept
  `ARCHIVE_WARN` while listing and extraction reject it, so "one warning-producing archive can
  therefore pass integrity/streaming and fail ordinary listing or disk extraction". That sentence
  was false against the tree, which made it the one place in this slice where a document
  *contradicted* the code rather than merely lagged it. Both the "FFI Return-Code Discipline" bullet
  and the `OK`/`WARN` contract line in its Key Data Structures section were rewritten to the
  implemented contract on 2026-09-02.

One caveat carried forward rather than hidden: `docs/investigation/` is a **regenerated** tree —
`tests/record_citations_test.rs` excludes it for exactly that reason, calling it "regenerated
snapshots; a hand-fix is churn the next generation undoes", and the page's own frontmatter carries a
`generated:` block. The hand-fix is correct today and the next generation may re-stale it. If it
does, that is a generator-input problem, and this box should be re-opened with a dated reason rather
than the page hand-patched a second time.

### Verification

- [x] All six `archive_read_next_header` sites share one documented policy
  <!-- Ticked 2026-09-02: eight sites, not six - the 2026-08-21 recount stands - and all eight now go through unsafe fn next_header_status in src/ffi/libarchive_wrapper/reader.rs, which is the only production caller of archive_read_next_header in src/. Verified by grepping src/ for the symbol: three hits, one being the extern declaration in src/ffi/libarchive.rs, one being the helper, and one inside src/ffi/libarchive_wrapper.rs's #[cfg(test)] mod tests. The policy is documented in the helper's rustdoc, which states why WARN is accepted rather than leaving it inherited from checked_data_skip. -->
- [x] A WARN-producing fixture yields consistent verdicts across integrity/list/extract/stream
  <!-- Ticked 2026-09-02: tests/libarchive_header_policy_test.rs stages a malformed PAX tar built in the test itself (no committed fixture needed) and asserts listing and integrity agree on it, that the advisory text survives to the caller rather than being discarded, that a listing caller can reach what the backend said, and that a backend with no advisories returns an empty list. Read the test source first-hand for the assertions rather than inferring them from the names. -->
- [x] `ffi-libarchive.md` matches the implemented contract
  <!-- Ticked 2026-09-02, and this is the box that was genuinely outstanding: the page had asserted the OLD split as current, which is a document contradicting the tree rather than lagging it. Both affected passages were rewritten in this pass - the "FFI Return-Code Discipline" bullet and the OK/WARN sentence under Key Data Structures. Caveat recorded in the Update above and repeated here because it is the reason this tick could go stale without anyone touching the policy: docs/investigation/ is a regenerated tree, excluded from tests/record_citations_test.rs on exactly that ground, so a future generation may reintroduce the old sentence. If it does, re-open this box with a dated reason. -->

### Related

- OI-0076-007 (`checked_data_skip` OK/WARN standardisation — the precedent)
- AD 0047 (content-based digest; separate walk, unaffected)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-09-06, all verification boxes ticked, no unfinished work recorded.

## OI-0080-007: 7z backend fidelity gaps — error classification and integrity drain

- **Source:** R0080-0025, R0080-0026 (Review 0080; review archived to the cold store 2026-08-07)
- **Date:** 2026-08-07
- **Decision:** ACCEPT (recovered by the `/indy-review-cleanup` triage; consolidated from two
  findings in the same backend that were never routed)
- **Status:** RESOLVED 2026-09-06 — item 1 documented (owner ruling 2026-09-03), item 2
  implemented as a third error class (owner ruling, AD 0073). Required Action 3 was answered by
  measurement rather than left conditional: `sevenz-rust2` **does** re-sync the solid cursor after
  a short callback read (10 of 30,000 bytes consumed from entry 1; entry 2 still returned complete
  and byte-correct), so the mis-attribution as originally described is unreachable by that route.
  The guard is kept for the decode-*error* state, which is a different state and could not be
  observed on this host. Two unbounded read loops were found and bounded while implementing it.
  A separate, pre-existing hang on corrupt LZMA2 input is filed as ticgit `f8c4b2` — it is inside
  the upstream decoder and is not fixed here.

### Problem

Two independent gaps in `src/ffi/sevenz_wrapper.rs`, both leaving 7z stricter-looking but
less truthful than the other backends:

1. **Corruption reclassified as wrong password** (`classify_decode_error`). When
   `entry_encrypted && self.password.is_some()`, every `ArchiveError::Io{operation == "read"}` and
   every `ArchiveError::Corruption` is rewritten to `ArchiveError::password(...)`. The behaviour is
   narrower and softer than at review time — unencrypted entries and write-side I/O keep their
   class, the original error text survives inside the message, and the wording hedges with
   "likely" — but the *typed* variant is unrecoverably `Password`, so a caller matching on the
   error type cannot distinguish damaged media (correct password) from a wrong passphrase.
2. **Integrity ignores solid-stream drain failures** (`test_integrity`). The post-corruption
   recovery drain is `while entry_reader.read(&mut buf).unwrap_or(0) > 0 {}` — the first drain
   error yields 0, silently ends the drain, and the callback returns `Ok(true)`, so the walk
   continues with the solid-stream cursor possibly mid-entry and a later good file can be blamed.

### Impact

Item 1 is genuinely ambiguous at the format level: 7z AES has no authentication tag, so the
backend cannot always know which case it is in. The defect is that the API does not *say* so.
Item 2 makes 7z the outlier of three: the same gate fixed the sibling findings the opposite way in
libarchive (`classify_libarchive_error` on a non-EOF terminal status, R0080-0019) and in UnRAR
(partial-progress error on a failed `RAR_SKIP`, R0080-0020).

### Required Actions

1. Item 1 — choose between an explicitly ambiguous typed shape (e.g. a `PasswordOrCorruption`
   variant, or `Password { ambiguous: true }`) and a documented public statement that `Password`
   on an encrypted 7z entry means "wrong password **or** corrupt payload". Either is acceptable;
   silence is not.
2. Item 2 — decide whether the drain aborts the walk on error. The in-code comment (R0075-0054)
   declines the finding's *reporting* ask ("would require a parallel failed-list the caller cannot
   interpret") but never addresses aborting, which is the cheaper half.
3. Item 2 — first verify whether `sevenz-rust2`'s `for_each_entries` re-syncs the solid cursor
   after a short callback read. If it does, the mis-blame is unreachable and this half closes as
   moot with a comment; if it does not, it is a real mis-attribution bug.

### Verification

- [x] An encrypted 7z entry with a correct password and corrupt payload is distinguishable from a
      wrong-password failure, by type or by documented contract — documented, not typed
      (owner ruling 2026-09-03; `ArchiveError::Password` rustdoc states the ambiguity per backend)
- [x] Solid-stream drain behaviour on error is decided, implemented and commented — the scan
      aborts with `ArchiveError::IntegrityScanAborted`, carrying the verdicts already reached
      (AD 0073). Extracted as `drain_to_realign` so both abort branches are testable; neither is
      producible from a real archive on this host. Both mutation-checked.
- [x] `for_each_entries` cursor re-sync question answered in the record or the code comment —
      **it does re-sync**, measured 2026-09-06 and recorded in AD 0073

### Related

- R0080-0019 / R0080-0020 (the sibling findings, fixed the opposite way in libarchive and UnRAR)
- R0080-0030 (narrowed the blast radius: real archive-file I/O errors abort via the stashed
  `operational_error` and never reach the drain, so only corruption-class errors are suppressed)
- `docs/investigation/codebase/ffi-sevenz.md` ("Password Classification (three layers)") —
  a description of the behaviour, not a disposition of it

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-08-21 (ticgit `75db9f0f`, closed), all verification boxes ticked, no unfinished work recorded.

## OI-0080-008: Zstd archives with a leading skippable frame are undetectable

- **Source:** R0080-0075 (Review 0080; review archived to the cold store 2026-08-07)
- **Date:** 2026-08-07
- **Decision:** ACCEPT (recovered by the `/indy-review-cleanup` triage; never routed)
- **Status:** RESOLVED 2026-08-21 (ticgit `75db9f0f`, closed) — Required Action 1 took the
  *skip-the-prefix* branch and deliberately did **not** add `Zst` to the extension-fallback set,
  because content-based detection is the policy and that set is small on purpose.
  `ArchiveFormat::detect_from_bytes` now calls `zstd_frame_offset`, which walks leading skippable
  frames (`0x184D2A50`–`0x184D2A5F`) by their **stored length** — an exact jump, never a scan —
  and returns `None` when the probe window ends inside the prefix or a per-call frame budget is
  exhausted, so a crafted chain of empty skippable frames cannot make detection walk the whole
  buffer and a short buffer falls through to "undetected" rather than being guessed. Action 3 is
  covered: the compound-tar promotion runs on whatever `detect_from_bytes` returned, so a `.tar.zst`
  behind the same prefix reaches `TarZst`.

### Problem

`ArchiveFormat::detect_from_bytes` (`src/format.rs`) matches zstd only on
`magic.starts_with(&[0x28, 0xB5, 0x2F, 0xFD])`, and the comment above it still claims that a
leading skippable frame "would instead be a custom wrapper not produced by mainstream encoders".
RFC 8878 contradicts that: skippable frames (magic `0x184D2A50`–`0x184D2A5F`) are legal anywhere
between frames, first position included.

### Impact

`ArchiveFormat::detect` falls through to the extension fallback, which is gated on
`is_extension_fallback()` = {Tar, Iso, Lzma, TarLzma}. `Zst` is absent from that set, so a
standards-conforming `.zst` with a leading skippable frame ends as
`ArchiveError::format(None, "Unknown archive format")` and **cannot be opened by any path** —
not by extension, not by content. Blast radius is contained (Zst is read-only via libarchive),
which is why this is an open issue rather than a decision record.

### Required Actions

1. Skip leading skippable frames when probing for the zstd magic, or add `Zst` to the
   extension-fallback set — decide which, since they have different failure modes on a truncated
   file.
2. Confirm libarchive's zstd filter actually bids on a skippable-frame prefix before detection
   promises extraction; a detection fix that hands libarchive a file it then refuses is worse than
   the current honest failure.
3. Cover `.tar.zst` with the same prefix in whichever fix lands.

### Verification

- [x] A `.zst` file with a leading skippable frame is **detected** — the *opens* half rests on a
      hand verification, see the note
  <!-- Ticked with a narrowed scope 2026-08-21: detection is pinned first-hand by test_detect_zst_behind_leading_skippable_frame and test_detect_zst_behind_zero_length_and_high_variant_skippable_frames in src/format.rs, plus test_detect_zst_skippable_frame_budget_boundary for the budget edge. The *opens* half is NOT pinned by any lane: no fixture in tests/fixtures/ carries a skippable-frame prefix, so nothing exercises Archive::open → libarchive on such a stream. What stands behind it is a recorded manual verification in the src/format.rs comment ("Verified against the linked libarchive (3.8.9): its zstd read filter bids on the skippable magic and extracts such a stream"), which is exactly what Required Action 2 asked for but is a one-time check against one linked build, not a regression. tests/fixtures/ is outside this pass's file ownership. -->
- [x] The same holds for `.tar.zst`
  <!-- Ticked 2026-08-21 with the same scope as the box above: test_detect_tar_zst_behind_leading_skippable_frame in src/format.rs writes a skippable-prefixed stream to `test_detect.tar.zst` and asserts ArchiveFormat::detect returns TarZst, and asserts the same bytes named `skipped.zst` detect as Zst — so the compound promotion demonstrably runs on the post-prefix verdict. Detection only; no extraction lane. -->
- [x] A truncated/garbage file still fails with a clear error rather than being misdetected
  <!-- Ticked 2026-08-21: test_detect_zst_skippable_prefix_truncated_probe_is_undetected covers a short header, a truncated skippable payload and a prefix-only buffer, and test_detect_zst_skippable_prefix_does_not_widen_the_zst_claim covers a skippable prefix followed by ZIP bytes and by noise — every one asserts `detect_from_bytes` returns Err rather than guessing Zst. Read first-hand in src/format.rs; the suite is green at 38 suites / 1865 passed / 0 failed / 13 ignored (1833 was the pre-change baseline; the
  figure first recorded here was that baseline rather than the observed run). -->

### Related

- README support matrix (Zst is read-only; creation is out of scope here)

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-08-21 (ticgit `371828`, closed), all verification boxes ticked, no unfinished work recorded.

## OI-0056-010: Test lanes that silently self-disable

- **Source:** R0056-0037, R0056-0064 (Review 0056; review archived to the cold store 2026-08-07)
- **Date:** 2026-08-07
- **Decision:** ACCEPT (recovered by the `/indy-review-cleanup` triage; Review 0056 routed only
  2 of its 130 findings, and neither of these)
- **Status:** RESOLVED 2026-08-21 (ticgit `371828`, closed) — both halves, and wider than the entry
  asked. Required Action 1 took the *library-native* branch wherever a fixture could be built in
  process (`streaming_memory.rs`, `integrity_edge_cases_test.rs`, `stream_crc_test.rs`,
  `digest_duplicate_path.rs`, `link_skip_single_file.rs`, `single_entry_defense_parity.rs`,
  `non_utf8_paths.rs`, `concurrency.rs`) and the *declare-it-explicitly* branch where the external
  tool is irreplaceable — those lanes are `#[ignore]`d with the reason **and** the exact command
  line, on the stated principle that "an `#[ignore]` nobody can run is indistinguishable from a
  deleted test". Required Action 2 was answered by splitting the perf file in two: the controlled
  half runs in the default lane and **asserts** the SC-010 `unified / native <= 1.2` ratio against
  the shared `SC010_MAX_RATIO` constant, and the wall-clock half that shells out to a native
  archiver is `#[ignore]`d with its command, so nothing prints a verdict nobody checks. Vacuity
  floors were added where a lane iterates a fixture set, so an empty glob now fails instead of
  passing. The ignored count rose from 6 to 13, which is the honest direction: those are lanes that
  used to pass while skipping.

### Problem

Two test lanes report success without testing anything:

1. **External `zip` CLI dependency.** `tests/integration/streaming_memory.rs` and
   `tests/integration/performance_baseline.rs` build fixtures via `Command::new("zip")` and
   `eprintln`-skip when the binary is absent, so coverage silently vanishes on hosts without the
   zip CLI — even though `Archive::create` can build ZIP fixtures in-process. (The same pattern in
   `concurrency.rs` was already fixed with library-native fixtures, which is the model.)
2. **Perf baseline never asserts.** `tests/integration/performance_baseline.rs` prints
   `✓ PASS` / `△ ACCEPTABLE` / `✗ NEEDS IMPROVEMENT` for the measured unified-vs-native ratio; the
   only assertions against the stated 1.2 threshold are synthetic-arithmetic tests, so a real
   regression never fails the suite.

### Impact

A green run on a machine without the zip CLI is indistinguishable from a green run with full
coverage, and a genuine performance regression cannot turn the suite red. Both defeat the point of
having the lanes at all. The perf file was revisited later (R0074-0078 quieted its doc prints)
without anyone ruling on gate-or-demote.

### Required Actions

1. Replace CLI fixture creation with library-native creation, or declare the external dependency
   explicitly so a missing tool fails rather than skips.
2. Decide whether the perf baseline asserts in a controlled bench lane (where machine variance is
   manageable) or is demoted out of `tests/` to `benches/`. Either is defensible; printing a
   verdict nobody checks is not.

### Verification

- [x] No test lane silently skips on a missing external binary
  <!-- Ticked 2026-08-21, and the tick is exactly as wide as its wording. Verified by grepping tests/ for `eprintln!` and reading every hit: no lane skips on a missing *binary* any more — the CLI-dependent fixtures are built in process and the irreplaceable lanes are `#[ignore]`d with their command lines. What remains, and is NOT covered by this box, is four silent skips on a missing *fixture* in tests/integration/extraction.rs ("Skipping {}: fixture not found" for test.rar / test.zip / test.7z inside three loops and one single-archive lane). Those are tracked fixtures, so absence means a broken checkout rather than a host difference, but the lane still reports success having tested nothing. tests/ is outside this pass's file ownership; filed here rather than fixed. -->
- [x] The perf threshold either fails the run or no longer claims to be a test
  <!-- Ticked 2026-08-21: read first-hand in tests/integration/performance_baseline.rs. The controlled lane asserts against `SC010_MAX_RATIO = 1.2` and runs by default; the wall-clock lane carries `#[ignore = "wall-clock comparison against a native archiver CLI; run with ..."]` naming its own command; and the file's own comment records that the former `UA_PRINT_PERF_BASELINE` opt-in "only println!ed prose about SC-010 and asserted nothing, so it could not fail in either direction" and has been removed. The commit message for the perf sentinel also warns against re-`#[ignore]`ing it to silence a failure. -->

### Update (2026-09-10, MADR-0033)

Two claims above are wrong and are corrected here rather than edited out, because the mistake is
the interesting part.

**"The controlled half runs in the default lane and asserts the SC-010 ratio."** It did not. The
halves were the other way round: the default-lane test asserted only that the fixture extracted
completely and byte-exactly, and the ratio assertion lived in the `#[ignore]`d wall-clock lane.
Since `scripts/release-gate.sh` does not pass `--ignored`, **no gate has ever been red on the
SC-010 ratio**. The second Verification box and its comment repeat the same error. The only
default-lane assertion was, and remains, the R0002-0083 sentinel pinning the ceiling constant —
which is a guard against silent edits to the promise, not a measurement of whether the promise is
kept.

**Required Action 2's "gate-or-demote" is now settled: demote.** The comparison moved to
`benches/extraction_ratio.rs`. The entry called either option defensible; what decided it was that
`cargo test` builds at opt-level 0 — `Cargo.toml` declares no `[profile]` section — so the lane had
been comparing an unoptimized build of this crate *and its decompressors* against a
release-optimized `7zz`. It reported 5.14x. Unoptimized DEFLATE inflate of that fixture costs about
47 ms with this crate absent from the process entirely, which is the whole measurement. `cargo
bench` uses the `bench` profile, so both sides are now built alike.

This is the same failure class the entry itself is about, one level up. A lane that prints a verdict
nobody checks and a lane that asserts against a number nobody can interpret both report success
without testing what they claim; fixing the first did not reveal the second, because the fixture was
also degenerate (137:1 compressible, ten byte-identical members) and the profile asymmetry was
invisible from inside the test. On a corrected measurement SC-010 is **not met** — 1.27x-1.38x on
the in-scope shapes, against 1.2x.

### Related

- Host-dependent skips: **restated 2026-09-03 (AD-0070).** This read "CI absence: the repository
  still has no CI configuration (OI-0065-001), so nothing catches a host-dependent skip today."
  No hosted CI is coming, so worded that way the concern could never be discharged. The durable
  answer is not a service but the pattern this repository has now used twice — commit the fixture
  and delete the host dependency (`scripts/generate-rar-fixtures.sh`, and
  `scripts/generate-tar-fixtures.sh` with `tests/fixtures/sparse.tar` on 2026-09-03). A lane that
  needs no host tool cannot skip on a host, so there is nothing left for CI to catch.

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-08-12 (R0001-0011), all verification boxes ticked, no unfinished work recorded.

## OI-0001-001: Declared-size streams accept a clean early EOF as success

- **Source:** R0001-0009 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-08-12 (R0001-0011) — `StreamBound::DeclaredSize` is now exact-length
  whenever the preflight listing declares a size: an inner clean end-of-stream below the declaration
  surfaces as `io::ErrorKind::UnexpectedEof` (sticky across retries) instead of an ordinary EOF, while
  over-production keeps DCR-006's `InvalidData`. `Cap(n)` stays ceiling-only, and unknown-size entries
  degrade to a ceiling-only cap at `min(max_file_size, max_total_size)` rather than having a
  declaration invented for them. Mechanism: `HardCapReader::expected` +
  `StreamingExtractor::with_exact_size`, applied at the single `match bound` site in
  `Archive::extract_to_stream_impl`. Closing reference: DCR-006 Amendment 3 (2026-08-12), which also
  settles the backend-cap derivation this issue's sibling deferral (DEF-004 first step) named as open.

### Problem

`HardCapReader` in `src/streaming.rs` probes for over-production only once `seen >= cap`: it reads
one extra byte and turns a non-empty result into `InvalidData`. Under-production has no equivalent
treatment — an inner `Ok(0)` while `seen < cap` is returned to the caller unchanged, as an ordinary
EOF. A truncated entry in a format without a per-entry checksum therefore reads as a short but valid
payload.

DCR-006 settles over-production and is silent on under-production, so this is an unfilled half of
that decision rather than a departure from it.

### Impact

`StreamBound::DeclaredSize` reads as a guarantee that the stream yields exactly what the listing
declared, and it does not. A caller streaming a `.tar.gz` member whose payload was truncated in
transit receives a short buffer and a clean EOF, with nothing to distinguish it from a genuinely
short file.

### Required Actions

1. Decide whether `DeclaredSize` becomes exact-length (`InvalidData` on EOF before the expected byte
   count) or stays ceiling-only with the gap documented. Caller-supplied `Cap(n)` must keep
   ceiling-only semantics either way — a caller-chosen cap is a limit, not an assertion.
2. If exact-length: sequence it after R0001-0008 has landed. Until the authoritative listing size
   feeds `DeclaredSize` instead of the materialised buffer length, an exactness check on native
   backends compares the decoder's output against itself and can never fail.
3. Amend DCR-006 with whichever way it goes, so the next reviewer finds the answer.

### Verification

- [x] `DeclaredSize` semantics stated explicitly in the `StreamBound` rustdoc
- [x] DCR-006 amended (Amendment 3, 2026-08-12)
- [x] Exact-length chosen: a truncated CRC-less entry surfaces an error rather than a short read —
  `tests/stream_bound_test.rs::declared_size_truncated_entry_surfaces_unexpected_eof` builds a plain
  TAR, takes the listing snapshot, replaces the archive with a same-named shorter payload, and pins
  `UnexpectedEof`; `cap_bound_tolerates_a_short_entry` pins that `Cap(n)` stays ceiling-only over the
  same input.

### Related

- DCR-006 (bounded streaming hard cap) — the over-production half; Amendment 3 carries this one
- R0001-0008 (accepted, fixed in this run) — makes the declared size authoritative
- OI-0001-002 (open when written; PARTIALLY LANDED 2026-09-01) — the name-only drift guards are what
  let the shortened archive through; the exact-length stream is now a partial backstop for that
  class, not a replacement for the guards. Since 2026-09-01 a read handle is also bound to the
  archive file's identity, which refuses the *shortened* archive outright (the length moves) — but
  a same-inode same-length in-place rewrite is invisible to that binding, so this exactness bound is
  named in DCR-014 as one of the defences that remain load-bearing

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-09-02, all verification boxes ticked, no unfinished work recorded.

## OI-0001-003: ZIP duplicate-collapse guard is neither source-atomic nor applied across the API

- **Source:** R0001-0026, R0001-0030 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-09-02 — the record half landed after all, so all three Required Actions
  are met. `docs/records/DCR-009-collapse-dual-zip-to-single-zip-crate-backend.md` carries a
  **second** dated amendment, "Amendment (2026-08-21, OI-0001-003 landed — the scope question is
  closed, and this record predicted the mechanism correctly)", committed in `33712ee`; grepping that
  record for its `## Amendment` headings returns two, not the one the 2026-08-21 check found. The
  amendment is dated the same day as the check that reported it absent, so the two notes disagree
  about a single day; the checkable fact today is that the amendment is present, and the earlier
  note stays as written because it records how that conclusion was reached. The 2026-08-21 status
  text follows verbatim, superseded only in its final clause. *(2026-08-21, as written:)* PARTIALLY
  LANDED 2026-08-21 (ticgit `25285d67`, closed) — both **code** defects are
  closed exactly the way Required Action 1 prescribed, by one index rather than more guard calls;
  the **record** half (Action 3) is not. `ZipArchive` now memoises a single
  `RawCentralDirectory` — every physically stored record with its raw name bytes, the crate-side
  indices each maps to, the deduped length, the ambiguous-name set, and an `any_undetected` flag
  decided by counting rather than by `duplicate_names.is_empty()` (R0001-0028). It is read through
  the descriptor the cached handle already owns (`with_cached_file`), never a second
  `File::open`, which is the atomicity fix. Three gates hang off it: `reject_if_duplicate` for the
  by-name single-entry paths, `reject_if_collapsed` for the whole-view operations (bulk extraction,
  the integrity walk, an id-addressed stream) and `reject_if_unlocalizable` for listings, which is
  deliberately the narrow gate — a localizable ambiguity still lists, so the refusal text's own
  advice ("address the entry by id") stays reachable, and only an unattributable collision fails the
  listing closed.

### Problem

Two defects in the same mechanism, with one fix between them.

1. **Not source-atomic** (R0001-0026). `scan_duplicate_names` takes `central_directory_start()` and
   the deduped length from the cached `zip` handle, then does an independent `File::open(&self.path)`
   and scans by pathname. A replacement at that path between the two opens lets the guard bless one
   file while extraction reads another. The backend records no open-time identity, so there is
   nothing to revalidate against.
2. **Narrower than the public surface** (R0001-0030). `reject_if_duplicate` is called by the by-name
   memory and disk paths only. Listing, `entry_count`, extraction by ID, bulk extraction and the
   integrity walk all iterate `zip.len()` — the `zip` crate's already-collapsed view — so an
   ambiguous archive is refused when asked for an entry by name and silently under-reported when
   listed or extracted wholesale.

### Impact

DCR-009 states the intent as collapse-safe behaviour. As implemented, an archive with colliding
central-directory records presents a complete-looking listing and a complete-looking bulk
extraction, and only the by-name single-entry surface refuses it. A caller who never calls a by-name
method never learns the archive is ambiguous.

### Required Actions

1. Build a raw central-directory index at archive open or first listing — record count, per-record
   name bytes, and the crate index each maps to — and make every operation consult it, rather than
   adding `reject_if_duplicate` calls to more entry points.
2. That index removes the second open, which is also the atomicity fix: the scan and the extractor
   read one source. If a second open remains unavoidable, capture read identity at
   `ZipArchive::open` and revalidate across both.
3. Amend DCR-009 with the resulting scope.

### Verification

- [x] An ambiguous archive is refused (or reported ambiguous) by listing, count, bulk extraction and
      integrity, not only by the by-name paths
  <!-- Ticked 2026-08-21: verified by reading src/ffi/zip_wrapper.rs, not from the closing report. `reject_if_collapsed` covers the whole-view routes and `reject_if_unlocalizable` covers listing and the counts derived from it; both consult the same memoised index as `reject_if_duplicate`. Note the scope the code chose and documents: a *localizable* ambiguity still lists (every read of the ambiguous names is refused instead), so "refused by listing" holds only for the unattributable case — which is the honest reading of "refused OR reported ambiguous". -->
- [x] The duplicate scan and the extraction read the same source
  <!-- Ticked 2026-08-21: `scan_raw_central_directory` reads through `ZipArchive::with_cached_file`, i.e. the descriptor the cached `RawZipArchive` already owns, and performs no `File::open` of its own — read first-hand in src/ffi/zip_wrapper.rs. The second open R0001-0026 named is gone. -->
- [x] DCR-009 amended
  <!-- Unticked 2026-08-21: verified absent. docs/records/DCR-009-collapse-dual-zip-to-single-zip-crate-backend.md carries exactly one amendment, dated 2026-08-12 for R0001-0027/0028/0029, and its closing paragraph still says this residual "is untouched by any of the above and is tracked as OI-0001-003" — a sentence the code has now falsified. The scope Required Action 3 asked for is unrecorded. docs/records/ is outside this pass's file ownership. -->
  <!-- Ticked 2026-09-02: the 2026-08-21 comment above is kept verbatim and the file now contradicts it. docs/records/DCR-009-collapse-dual-zip-to-single-zip-crate-backend.md carries two dated amendment headings, not one: the 2026-08-12 one for R0001-0027/0028/0029, and "## Amendment (2026-08-21, OI-0001-003 landed - the scope question is closed, and this record predicted the mechanism correctly)", committed in 33712ee. Read first-hand by grepping the record for "## Amendment". The two code boxes above were already ticked on 2026-08-21 and were re-checked in the same pass: RawCentralDirectory with its any_undetected flag is in src/ffi/zip_wrapper/raw_directory.rs and reads through ZipArchive::with_cached_file rather than a second File::open, and reject_if_duplicate / reject_if_collapsed / reject_if_unlocalizable in src/ffi/zip_wrapper.rs are wired to list_files, extract_all, validate_integrity, extract_file and extract_to_stream. -->

### Related

- DCR-009 (collapse dual ZIP backend to the single `zip` crate) — the controlling decision
- R0001-0027/0028/0029 (accepted, fixed in this run) — hardened the scan's error handling and its
  duplicate accounting; those fixes make the guard sound where it applies, and do not widen where it
  applies

---

> Archived 2026-09-13. Reason: discharged — RESOLVED 2026-09-02, all verification boxes ticked, no unfinished work recorded.

## OI-0001-010: Recursive creation drops metadata for nonempty directories

- **Source:** R0001-0074 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-09-02 — the ZIP half landed, so both writers now emit directory
  metadata, and Required Action 3's record exists. `src/ffi/zip_writer.rs` defines
  `add_directory_entry_with_metadata(archive_path, mtime, mode)`, applying
  `FileOptions::last_modified_time` from `system_time_to_zip_datetime` and, under `#[cfg(unix)]`,
  `unix_permissions(mode)`; the metadata-free `add_directory_entry` now delegates to it with
  `None, None`, and `src/creation/manifest.rs`'s `write_into` passes `entry.mtime` and `entry.mode`
  on the ZIP arm exactly as it does on the libarchive arm. `DCR-013` is written and registered. The
  2026-08-21 status text follows verbatim, superseded in the clause that says otherwise.
  *(2026-08-21, as written:)* PARTIALLY LANDED 2026-08-21 (ticgit `9cc3d714`, closed) — the
  **libarchive** half is done and the **ZIP** half is not. Required Action 1 landed by way of the single-walk manifest
  (OI-0080-005): `Archive::add_directory_recursive` now emits every recorded directory from the
  manifest, in walk order, carrying the mtime and unix mode the one walk observed, so a non-empty
  directory contributes an entry instead of vanishing and the namespace reservation still fires
  exactly once per entry. The empty-root fallback is gone with it — the root directory is emitted
  from the manifest like any other. **What is not done:** `ZipWriter` has no metadata-carrying
  directory emit (no counterpart to `add_file_from_path`'s `last_modified_time` /
  `unix_permissions` handling), so ZIP directory entries still land with default `FileOptions` —
  present, but mode-less and mtime-less. Actions 3 (DCR + affected creation record) and the Action-4
  release-timing decision are also outstanding; the change did ship inside the 0.4.0 breaking
  window, which is the answer Action 4 asked for in practice if not on the record.

### Problem

Neither writer emits directory entries for nonempty directories during recursive creation, so parent
directory permissions and timestamps are absent from the archive entirely. The ZIP writer emits leaf
directories but without source metadata, and the empty-root fallback uses backend defaults. The net
effect is that a directory tree does not round-trip: only some directories survive as entries, and
none of them carry the source's mode or times.

### Impact

An archive created from a tree and extracted elsewhere reconstructs the files faithfully and the
directory metadata not at all. The accepted directory-metadata caveat on record covers *modification*
mode; general archive creation has no covering decision.

### Required Actions

1. Emit every directory once, before its children, with source metadata, while keeping the existing
   duplicate-namespace suppression so a directory is never written twice.
2. Weigh the compatibility cost first: this changes the entry count and byte content of every
   archive the crate creates recursively, which will move existing test expectations and invalidate
   any consumer's stored archive checksum.
3. Pair with a DCR and an update to the affected creation record, since this changes what created
   archives contain.
4. Decide whether it lands in v0.4 with the other output-affecting changes rather than in a patch
   release.

### Verification

- [x] A created tree round-trips directory modes and times on both writers
  <!-- Deliberately unticked 2026-08-21: load-bearing, not bookkeeping — one writer, not both. Verified first-hand by reading src/creation.rs: test_add_directory_recursive_preserves_nonempty_directory_metadata builds a TAR (libarchive) and asserts the non-empty directory's mtime within a one-second tolerance and its 0o750 mode on Unix, while the sibling lane test_add_directory_recursive_emits_nonleaf_zip_directory asserts only that ZIP *emits* the directory entry, and its own doc comment states why: "ZIP is still metadata-less for directories: ZipWriter has no add_directory_entry_with_metadata counterpart ... so its directory entries land with the default FileOptions". src/ffi/zip_writer.rs is outside this pass's file ownership, so the gap is reported rather than closed. The closing report on ticgit 9cc3d714 reads as if both writers were covered; against the tree it is the libarchive writer only. -->
  <!-- Ticked 2026-09-02: the 2026-08-21 comment above is kept verbatim and no longer describes the tree. It is now both writers, and the test is one shared assertion driven twice rather than two lanes asserting different things. src/creation.rs defines assert_nonempty_directory_metadata_survives(format, extension, mtime_tolerance_secs), which builds a tree with a non-empty directory at 0o750, creates the archive through the public facade, reopens it, finds the directory entry, asserts the stored mtime against the source within the tolerance and asserts permissions == Some(0o750) under cfg(unix). It is driven by test_add_directory_recursive_preserves_nonempty_directory_metadata (Tar, 1s) and test_add_directory_recursive_preserves_nonempty_zip_directory_metadata (Zip, 2s - the DOS timestamp in a ZIP record has 2-second granularity, so the wider tolerance is format accuracy, not slack). The gap the 2026-08-21 comment reported to src/ffi/zip_writer.rs's owner was closed there: add_directory_entry_with_metadata now exists and Manifest::write_into's ZIP arm hands it the recorded mtime and mode. -->
- [x] Namespace suppression still prevents duplicate directory entries
  <!-- Ticked 2026-08-21: verified by reading src/creation/manifest.rs and its tests child. The manifest reserves each recorded entry through the write-mode namespace tracker during the single walk, `build_reserves_every_recorded_entry_exactly_once` pins the once-per-entry property, and `build_stops_at_the_first_rejected_reservation` pins that a conflict aborts before any byte is written. -->
- [x] DCR written; affected record updated
  <!-- Unticked 2026-08-21: no DCR was written and no creation record was amended for this change, though it alters the entry count and byte content of every recursively created archive — exactly the class Required Action 3 wanted a record for. docs/records/ is outside this pass's file ownership, so this is filed for the record owner. -->
  <!-- Ticked 2026-09-02: the record owner acted. docs/records/DCR-013-recursive-creation-emits-directory-metadata.md exists and is registered in docs/records/index.yaml, which is the authoritative catalogue - both checked first-hand rather than taken from a closing report. The 2026-08-21 comment above is kept as written; it was accurate on its date. Half of this box is deliberately read narrowly: a DCR was written, which is what Required Action 3 asked for first; whether a separate pre-existing creation record also needed amending was not re-litigated here, and if the record owner judges that one did, this box should be re-opened with a dated reason rather than argued about in place. -->

### Related

- The accepted directory-metadata caveat (modification mode) — adjacent, does not cover creation
- OI-0080-005 (RESOLVED 2026-09-02) — manifest-based recursive creation with single-walk pinning; the same walk

---

---

## OI-0069-001: R0069 Group A — API-shaping & format-detection design tracker

- **Source:** R0069-0001, R0069-0010, R0069-0017, R0069-0052, R0069-0058, R0069-0059, R0069-0070, R0069-0071 (Review 0069 Group A)
- **Date:** 2026-04-25
- **Decision:** ACCEPT (explicit user route into Open_Issues during Phase 2 Group A)
- **Status:** RESOLVED 2026-04-28 — all six A-group decisions plus R0069-0052 landed inline
- **Plan:** [`docs/records/AD-0062-r0069-group-a-v0.3-api-shaping.md`](../records/AD-0062-r0069-group-a-v0.3-api-shaping.md)
- **Implementation commits:**
  - A.4 (modify-side typed `EntrySource`) + R0069-0052 (create-side namespace gate): `227746b`
  - A.5 (extension-guided ISO detect) + A.6 (TAR.* open confirmation): `877971a`
  - A.2 (`extract_to_stream` bounded by default) + A.3 (`verify_crc32` typed error): `bf43ddc`
  - A.1 (visibility tightening: `pub(crate)` for behaviour modules, `#[doc(hidden)]` for `ffi`): `b4464cc`

### Problem

Eight findings in Review 0069 reshape API contracts or
format-detection behavior in ways that need a coordinated planning
round before landing:

- R0069-0001 — `pub mod ffi` exposes raw FFI internals; hiding them is
  a public-API break aligned with AD 0009.
- R0069-0010 — `extract_to_stream*` returns an unbounded reader by
  default; bounded-by-default is a contract change.
- R0069-0017 — `extract_to_memory_with_options` CRC contract varies
  by backend; the option needs explicit documentation or
  normalization.
- R0069-0052 — Write-mode internal namespace tracking is not
  performed; duplicate names in `add_*` go undetected until commit.
- R0069-0058 / R0069-0059 — `ModificationTracker.added: Vec<u8>`
  forces in-memory buffering; needs `add_entry_from_reader` /
  `add_file_from_path` on the modify surface.
- R0069-0070 — `detect_from_file` reads only 512 bytes, so ISO PVD
  detection (offset 32769) is structurally unreachable from a file
  path. Either widen the read or document the limitation.
- R0069-0071 — TAR.GZ/TAR.BZ2/TAR.XZ extension fallback can route a
  plain gzip with `.tar.gz` filename to the tar parser. Needs a
  verify-after-decompress step or a separate raw-stream variant.

### Impact

These findings affect public API shape, observable contracts, or
format-detection completeness. Landing them piecemeal without a
single planning round risks contradictory commits and partial
deprecation states.

### Required Actions

AD 0062 records the per-finding decisions. Implementation is staged:

1. **Additive items (land first, no caller migration):**
   - A.4 typed `EntrySource` enum + `add_entry_from_path` /
     `add_entry_from_reader` methods (R0069-0058 / R0069-0059).
   - A.5 extension-guided 33 KiB read for ISO-extension paths
     (R0069-0070).
   - A.6 backend-confirmed TAR.* error mapping (R0069-0071).
2. **Breaking items (land after additives):**
   - A.2 streaming method rename:
     `extract_to_stream` → bounded by default;
     `extract_to_stream_unbounded` → explicit unbounded variant
     (R0069-0010).
   - A.3 `verify_crc32` typed-error normalisation against TAR
     family (R0069-0017).
   - A.1 visibility tightening: `pub mod ffi`,
     `pub mod creation/extraction/inspection/modification` →
     `pub(crate)` (R0069-0001 / R0070-0080 / R0070-0092).
3. **Create-side namespace gate (R0069-0052):** apply the same
   directory-vs-file conflict detection landed for modify under
   OI-0069-002 R0069-0062 (commit `9ea5fdb`) to the create
   surface so `Archive::create` followed by duplicate `add_entry`
   calls fail with a consistent diagnostic before the writer
   backend's format-specific error.

Future evolution recorded in AD 0062: option γ (polymorphic
`add_entry<S: Into<EntrySource>>(...)`) is a non-breaking follow-up
once the typed enum stabilises.

### Review 0070 cross-references (2026-04-26)

- **R0070-0080**: `docs/API_REFERENCE.md` claims `pub mod ffi` is
  "exposed for crate-internal composition" while the modules are
  publicly accessible. Same root issue as R0069-0001 (visibility);
  collapses into Action 1 above.
- **R0070-0092**: `pub mod creation` / `extraction` / `inspection` /
  `modification` keep behaviour modules in the public surface, which
  complicates the future read-only / full facade split. Same root
  issue as the OI-0058-001 footprint plan; resolved alongside the
  facade-crate work, not as a separate task.

### Update (2026-10-09, ticgit `d8f6b11a`) — both forward-looking clauses, read against the tree

Flagged for pending/deferred language in the body. Neither clause is work this entry waits on.

- **"resolved alongside the facade-crate work, not as a separate task" (R0070-0092).** The
  visibility half did not wait for the facade crates — it landed as A.1. `src/lib.rs` declares
  `pub(crate) mod creation` / `extraction` / `inspection` / `modification` under the comment
  "Operation modules. AD 0062 A.1: visibility tightened to `pub(crate)` — the curated facade
  re-exports below are the only public entry points", and `ffi` is `#[doc(hidden)] pub mod ffi`,
  kept `pub` only so the three integration tests named in that comment can reach backend types.
  R0070-0080's doc half matches the tree too: `docs/API_REFERENCE.md` lists the backend wrapper
  types as "`pub` only because their parent module is `pub mod`, not because they are part of the
  supported API" and states "The `ffi` module is `#[doc(hidden)]`". OI-0058-001 RA 6 (facade
  crates) stays parked by the 2026-09-02 owner ruling; nothing in this entry depends on it.
- **Option γ.** AD 0062 records it as "intentionally **not in scope for v0.3**", so it is a
  cross-reference, not a Required Action here, and no box depends on it. It is also not writable
  as spelled: `src/modification.rs` declares `pub(crate) enum EntrySource` and the tree carries no
  `From` impls for it, so the polymorphic signature would first have to promote the enum to `pub`
  — which AD 0062 gates on observing the variant set in real use.

Two shape notes, so a later pass does not re-derive them as gaps. A.2's named
`extract_to_stream_unbounded` does not exist: DCR-006's 2026-07-22 amendment deleted it and its
`_with_options` twin in favour of a required `bound: StreamBound` argument
(`enum StreamBound { DeclaredSize, Cap(u64), Unbounded }`, `src/streaming.rs`), which binds harder
than the plan did — there is no default to fall through. And the four implementation commits above
are unreachable: `2c7f349` (2026-08-20) reconstructed the repository after the object-store loss,
after the 2026-08-12 tick, so the second box is no longer re-derivable from `git log`. The
sub-fixes themselves are in the tree — the R0069-0052 create-side gate in `src/creation.rs` over
`src/write_namespace.rs`, `assert_verify_crc32_supported` in `src/extraction.rs`, the 33 KiB ISO
magic window in `src/format.rs`, and the tar-stream confirmation in
`src/ffi/libarchive_wrapper/reader.rs`.

### Verification

- [x] Group A plan recorded in an ADR (per-finding outcomes documented).
- [x] Each landed sub-fix references this OI in its commit message.
- [x] All Group A items closed or explicitly rejected before v0.3
      release.
  <!-- Ticked 2026-08-12: reopen verified all three against the tree; they were satisfied when the Status flipped to RESOLVED and were simply never ticked. -->

### Related

- AD 0009 (Isolate Unsafe Behind Safe Wrappers)
- AD 0053 (Group D architectural pass design baseline)

---

## OI-0069-003: R0069 R0069-0033 — RAR memory-extract path verification

- **Source:** R0069-0033 (Review 0069 Group C residual)
- **Date:** 2026-04-25
- **Decision:** ACCEPT (explicit user route into Open_Issues during Phase 2 Group C)
- **Status:** RESOLVED 2026-04-28

### Problem

`UnrarArchive::extract_to_memory` extracts to a temp directory then
recomputes the expected output path with `sanitize_entry_path`. If
UnRAR normalises paths differently (case folding, separator
canonicalisation, edge-case escapes), the follow-up open can fail or
read an unexpected location.

### Resolution

`UnrarArchive::extract_file` and `extract_file_with_options` now
return the canonical written `PathBuf` and `extract_to_memory_with_limit`
opens that exact path instead of re-deriving it from the caller's
`file_path` spelling. The `ReadBackend` trait impl drops the path so
the public surface stays unchanged. Existing RAR unit and
`unrar_crc32_test` integration tests continue to pass; no
normalisation-divergent fixture has been observed yet but the
recompute-mismatch class is now structurally impossible.

### Update (2026-10-09) — the "no divergent fixture yet" caveat is retired: UnRAR never names the file

That closing clause reads as deferred work, a fixture still owed. It is not, and the reason is
stronger than the clause states. On this path UnRAR is never asked to derive an output name at all:
`unrar_extract_atomic` creates a `NamedTempFile` sibling of `safe_path`, encodes *that* path as
`UnrarDestName`, and passes it as `RARProcessFile`'s `DestName` with a null `DestPath`; on success
the crate itself installs the staged file onto `safe_path` via `rename_with_overwrite` /
`persist_noclobber`. The only string the SDK's normalisation can reach is the entry name it reports
through `list_files()`, and that single string is what `extract_file_core` pins with its drift guard
(`entry.path != validated_path`), sanitises into `safe_path`, writes to, and returns. A
normalisation-divergent fixture has nothing left to diverge from, so none is owed and nothing in
this entry waits on one.

### Verification

- [x] No silent `NotFound` path on the secondary read.
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): this box carried no evidence comment, so the 2026-08-21 rule is satisfied here rather than at the 2026-04-28 resolution. Read `extract_file_core` in src/ffi/wrapper.rs: it computes `let safe_path = sanitize_entry_path(&validated_path, &abs_dest)?` once, passes that same `safe_path` to `unrar_extract_atomic`, and returns it as the first element of its `(PathBuf, Option<u64>)`. `extract_to_memory_with_limit_op` binds it as `extracted_path` and the next statement is `std::fs::File::open(&extracted_path)` mapped to `ArchiveError::io("open_extracted", extracted_path.clone(), e)`. The secondary read opens the identical binding the write targeted, and a failure is a named io error, not a NotFound on a re-derived sibling. -->
- [x] All existing RAR memory-extract tests still pass.
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): re-run, not inherited from the 2026-04-28 closure. `TMPDIR=/Volumes/Temp/claude/7zip cargo test --lib --test unrar_crc32_test --test rar_multivolume_test --test rar_sfx_multivolume_test --test rar_header_fidelity_test -- --test-threads=2` — lib 1000 passed, rar_header_fidelity_test 4, rar_multivolume_test 19, rar_sfx_multivolume_test 16, unrar_crc32_test 4; 0 failed in every lane, CARGO_EXIT=0. The three integration suites are the ones that actually drive `extract_to_memory` over RAR fixtures (rar_multivolume_test on a split entry and on `tail_marker.txt`, rar_sfx_multivolume_test on its SFX chain, rar_header_fidelity_test on the header-fidelity entries), and the lib lane runs `ffi::wrapper::tests::the_identity_refusal_names_the_operation_that_asked`, which exercises the memory path's refusal on a swapped archive. -->

### Related

- `src/ffi/wrapper.rs::UnrarArchive::extract_to_memory`

---

## OI-0065-003: Two-layer caching memory tradeoff (AD 0065)

- **Source:** Simplify-pass review against AD 0065 implementation (Code Quality Agent, Efficiency Agent — 2026-05-01)
- **Date:** 2026-05-01
- **Decision:** ACCEPT (explicit user route into Open Issues — "note it as open issue")
- **Status:** RESOLVED 2026-07-06 — `Arc<Vec<ArchiveEntry>>` landed end to end:
  `ReadBackend::list_files` returns the shared listing; all five backends
  cache `OnceCell<Arc<Vec<ArchiveEntry>>>` (the zip-crate backend gained a
  listing cache in the process — it previously had none, so this also closes
  its AD 0065 conformance gap); `Archive::entry_cache` holds the same `Arc`
  via the new `pub(crate) Archive::list_files_shared()`. The extraction
  preflight (`list_files_for_limits_with_mmap_cap`) now returns the shared
  `Arc` instead of deep-cloning per call; the public
  `list_files_for_limits()` keeps its owned-`Vec` return (one clone) so no
  public signature changed. The two `entry_cache.get().is_none()` assertions
  compile unchanged against the new cell type. AD 0065's "two-layer caching"
  cost note carries a dated amendment. Verified by the full
  `--all-features` suite including `tests/integration/backend_caching_baseline.rs`.

### Problem

AD 0065 mandates per-backend listing memoisation ("frozen at first
observation"). The facade `Archive::entry_cache: OnceCell<Vec<ArchiveEntry>>`
predates AD 0065 and serves the public `Archive::list_files() -> &[ArchiveEntry]`
contract. The new backend-level `cached_listing` cells (added on
`PizArchive` and `LibarchiveArchive` per AD 0065) serve the
`list_files_for_limits` bypass-the-facade callers.

When an extraction's safety preflight (which runs through
`list_files_for_limits_with_mmap_cap` → backend cache) is followed by a
user-visible `Archive::list_files()` call (which populates the facade
cache from a clone of the backend's Vec), **both caches hold a
`Vec<ArchiveEntry>` for the lifetime of the `Archive` handle**. The
listing's bytes are pinned twice.

### Impact

Bounded constant-factor memory cost. For typical archives (<10K
entries) the listing footprint is small relative to payload bytes the
user is processing alongside, so the doubling is negligible. For
million-entry archives it can amount to tens of MB of redundant
storage per `Archive` handle.

The agents' surveyed concern (Code Quality #3, Efficiency #2/#3) was
that the backend cache is redundant for callers that go through the
facade, since the facade already memoises. The bypass path is where
the backend cache earns its keep, but that's a narrower set of callers
than originally implied by AD 0065.

### Required Actions

The clean architectural fix is to share storage via `Arc<Vec<ArchiveEntry>>`:

1. Change `ReadBackend::list_files` return shape to
   `Result<Arc<Vec<ArchiveEntry>>>`.
2. Update all five backend impls (Piz, ZipReader, SevenZ, Libarchive,
   UnRAR) to cache `OnceCell<Arc<Vec<ArchiveEntry>>>` and return
   `Arc::clone`.
3. Change `Archive::entry_cache` to the same `Arc` shape so both cells
   reference the same underlying `Vec`.
4. `Archive::list_files()` returns `arc.as_slice()`; `list_files_for_limits()`
   clones the inner `Vec` for owned-Vec callers.
5. Update the two unit tests that assert `entry_cache.get().is_none()`.

This is mechanical but cross-cutting. A simpler alternative — drop the
backend cache and have `list_files_for_limits` re-parse on each call —
violates the AD 0065 contract for the bypass path.

### Verification

- [x] `Arc<Vec<ArchiveEntry>>` plumbed through `ReadBackend::list_files`
      and all five backend impls.
- [x] `Archive::entry_cache` shares storage with the backend cache.
- [x] Existing AD 0065 regression tests
      (`tests/integration/backend_caching_baseline.rs`) still pass.
- [x] Memory profile of the typical extract-then-list flow shows a
      single `Vec<ArchiveEntry>` instead of two.
  <!-- Ticked 2026-08-12: reopen verified all four against the tree. Two wording defects noted and left for the OKF pass: the Status says "all five backend impls" where DCR-009 leaves four, and it cites `list_files_for_limits_with_mmap_cap`, which OI-0080-003 renamed to `list_files_for_limits_budgeted`. -->
  <!-- Verified 2026-10-09 (ticgit d8f6b11a): all four boxes re-read against the tree and all four still hold — `ReadBackend::list_files_budgeted` returns `Arc<Vec<ArchiveEntry>>` in `src/backend.rs`; `ArchiveState::entry_cache` is `OnceCell<Arc<Vec<ArchiveEntry>>>` and `list_files_shared_budgeted` hands out `Arc::clone` of the cell the backend filled; `tests/integration/backend_caching_baseline.rs` passes (`--all-features`, 2 passed, 0 failed). The deferral the comment above records is discharged in the Update below, not re-deferred. -->

### Update (2026-10-09) — the two deferred wording defects, corrected; and the Sequencing section is moot, not pending

The 2026-08-12 comment ticked all four boxes and left two wording defects "for the OKF pass". Both
are still in the Status line above, and no OKF pass will collect them: `docs/backlog.md`'s "OKF v0.2
documentation migration continuation" entry was re-typed to Type 3 on 2026-09-04 when ownership of
that migration moved outside this repository, and its scope is legacy `DD-`/`IG-` record frontmatter,
not this register's prose. The corrections are therefore made here. The Status line itself is left
intact — it is dated 2026-07-06 and was accurate then, and falsifying a dated finding is worse than
appending to it.

**"all five backends" is four.** DCR-009 deleted the `piz` backend on 2026-07-23, after the Status
was written. `src/backend.rs` carries four `impl ReadBackend` blocks today, and the cells behind them
are `ZipArchive::listing` (`src/ffi/zip_wrapper.rs`), `SevenZArchive::listing`
(`src/ffi/sevenz_wrapper.rs`), `UnrarArchive::listing` (`src/ffi/wrapper.rs`) and
`LibarchiveArchive::cached_listing` (`src/ffi/libarchive_wrapper.rs`), each
`OnceCell<Arc<Vec<ArchiveEntry>>>`. `docs/records/AD-0004-entry-metadata-caching.md` states the same
count and names AD 0065 and this entry as the two documents that still said five.

**`list_files_for_limits_with_mmap_cap` no longer exists.** The name has zero occurrences in `src/`,
`tests/` and `examples/`. The comment above calls it a rename by OI-0080-003; DCR-009's own record is
the more exact account — it lists the name under the mmap-cap plumbing it removed — and what stands
in its place is OI-0080-003's `ArchiveState::list_files_for_limits_budgeted` (`src/archive.rs`). Two
further names in the Status line drifted with the facade split, recorded here so the next reader does
not re-derive them: the cell and the shared-listing helper live on `ArchiveState`, not on `Archive`,
and the helper is `list_files_shared_budgeted`, not `list_files_shared`. What the Status asserts in
substance is unchanged — the preflight returns the shared `Arc`, and the public
`list_files_for_limits()` still returns an owned `Vec` through one clone (`src/inspection.rs`).

**The Sequencing section below is moot, not deferred work.** It recommends executing this alongside
AD 0053 D2's typed-handle migration so the listing-cache plumbing is touched once. The plumbing
landed on 2026-07-06 without waiting, and the reason the recommendation existed is gone: `ReadArchive`
in `src/archive/mode_split.rs` is a newtype over the same `ArchiveState`, so the typed handles and the
legacy `Archive` facade already share one `entry_cache` and there is no second plumbing to redesign.
Its parenthetical has drifted too — `v2-api` is no longer merely a feature gate, it is listed in both
`default` and `full` in `Cargo.toml` (AD 0058 Stage 1). Nothing is owed by that section.

With both corrections made and the Sequencing recommendation disposed of, this entry records no
pending work.

### Sequencing

Recommend executing this alongside AD 0053 D2's typed-handle default-surface
migration (currently behind the `v2-api` feature gate). When `ReadArchive` /
`WriteArchive` / `ModifyArchive` become the canonical handles, the listing
cache plumbing can be redesigned in one pass instead of touching the legacy
`Archive` facade and the typed handles separately.

### Related

- AD 0065 (Backend caching baseline — Option A; "Bad / costs" section
  explicitly notes this tradeoff)
- AD 0053 (Group D architectural pass — D2 typed-handle split)
- OI-0075-002 (the OI that AD 0065 closed; this entry tracks
  follow-up tightening)
- `src/ffi/zip_wrapper.rs` — (was `piz_wrapper.rs::PizArchive::cached_listing`, deleted by DCR-009)
- `src/ffi/libarchive_wrapper.rs::LibarchiveArchive::cached_listing`
- `src/archive.rs::Archive::entry_cache`
- `src/backend.rs::ReadBackend::list_files`

---

## OI-0076-007: Libarchive `archive_read_data_skip` return-code sweep

- **Source:** R0076-0029, 0030, 0031, 0032, 0033, 0034, 0044, 0068 (Review 0076)
- **Date:** 2026-05-01
- **Decision:** ACCEPT (Phase 2 routing — auto mode default, mechanical follow-up to AD 0059)
- **Status:** RESOLVED 2026-06-06 — added `unsafe fn checked_data_skip(archive) -> Result<()>` (ARCHIVE_OK/ARCHIVE_WARN = success, else `classify_libarchive_error`; caller frees its own handles on the Err path). All 10 physical bare-skip sites in `src/ffi/libarchive_wrapper.rs` now route through it (the 6 enumerated findings span 10 sites: `extract_all` selection 679 / symlink 697 / hardlink 705 — these free both `ext` and `archive`; single-file search 1142; memory extraction 1204/1336; integrity walk 2282/2287; streaming search 2649/2669 — these free `archive`). The two pre-existing checked `list_files` skips (R0075-0020) were also converted to the helper so the skip-check has a single source of truth. UnRAR `RAR_TEST` recovery skip (`src/ffi/wrapper.rs`, R0076-0068): the `RAR_SKIP` return is now checked and a failed recovery skip `break`s the best-effort integrity walk (the entry is already in `failed_files`; the old silent `continue` risked re-processing/stalling a wedged handle). `build_staging_path` (R0076-0044): the placeholder `remove_file` now surfaces non-`NotFound` errors as `ArchiveError::io`. Per-site handle cleanup (no leak / no double-free) and the UnRAR break + staging change adversarially verified (2 independent auditors, pass). No DCR: this completes the mechanical sweep AD 0059 already named; no design decision changed. Tests: full `--all-features` suite green (lib 464, integration 145, format-compat 45, integrity 16, crc 9, streaming 9).

### Problem

AD 0059's libarchive return-code hygiene sweep was partial; it
explicitly noted `archive_read_data_skip` checks as the "mechanical
follow-up sweep". Review 0076 enumerates the remaining 8 unchecked
sites:

- `extract_all` selection skip (R0076-0029).
- Symlink + hardlink skip in `extract_all` (R0076-0030).
- Single-file search skip (R0076-0031).
- Memory extraction skip (R0076-0032).
- Integrity walk skip (R0076-0033).
- Streaming search skip (R0076-0034).
- `build_staging_path` discards `temp_path.keep()` and `remove_file`
  results (R0076-0044).
- UnRAR `RAR_TEST` recovery skip return ignored (R0076-0068).

### Impact

A failed skip leaves the libarchive cursor in an undefined position;
the next iteration's `archive_read_next_header` may report a misleading
error or report success on a torn payload stream. Memory extraction
can buffer the wrong bytes after a skipped non-target entry. Integrity
walks can claim success after failing to advance past a metadata-only
entry. UnRAR `RAR_TEST` recovery can leave the iterator on the same
entry while the loop continues.

### Required Actions

1. Introduce a small `unsafe fn checked_data_skip(archive)` helper
   that returns `Result<()>` and surfaces skip failures via
   `classify_libarchive_error`.
2. Replace each of the 8 unchecked sites in
   `src/ffi/libarchive_wrapper.rs` with the helper, plus the matching
   unchecked spot in `src/ffi/wrapper.rs::940` for UnRAR.
3. Surface tempfile keep/remove errors in `build_staging_path` rather
   than discarding via `let _ =` (R0076-0044) — return the IO
   error to the caller.

### Update (2026-10-09) — the sweep held through the module split; nothing is outstanding

Re-checked against the tree for ticgit `d8f6b11a`, which flagged this entry for pending/deferred
language in the body. The flag is a keyword match, not a finding: every such phrase here — the
Decision line's "mechanical follow-up to AD 0059", the Problem's "the sweep was partial" and "the
remaining 8 unchecked sites", the Related line's "this OI completes it" — belongs to the problem
statement and describes the 2026-05 tree this entry was opened against. No clause in the body
records work still owed. Three things have moved since the resolution, recorded here rather than by
rewriting the dated Status above:

- **Path drift.** `src/ffi/libarchive_wrapper.rs` is now a module root with the reader in
  `src/ffi/libarchive_wrapper/reader.rs`, and that is where `checked_data_skip` and every call site
  live. The per-site line numbers quoted in the Status and in Required Action 2 are from the 2026-05
  tree and no longer resolve; the helper name is what to grep for. It has 18 call sites now rather
  than the 12 this entry enumerates, because skips added since were written through it.
- **The UnRAR half is stronger than the Status describes.** The Status says a failed recovery skip
  `break`s the best-effort integrity walk. R0080-0020 has since replaced that `break` with a typed
  `ArchiveError::operation_blocked` naming how many entries were tested and which files were already
  damaged, so a wedged handle can no longer return an `Ok` list a caller would read as a complete
  integrity result. The criterion this entry sets is met more strongly, not less.
- **Required Action 3's `keep()` half is subsumed, not deferred.** `build_staging_path` still reads
  `let _ = temp_path.keep();`, under an in-code comment calling the failure "benign and
  intentionally ignored". Checked rather than taken: in `tempfile` 3.23.0, the version `Cargo.lock`
  resolves, the unix implementation of `keep` is `Ok(())` unconditionally; where the platform
  implementation can fail it hands the `TempPath` back inside the error, and `TempPath`'s `Drop`
  unlinks the file because `disable_cleanup(true)` runs only on the success branch. Both outcomes
  converge on "placeholder gone", which is the end state the function wants, and the very next
  statement — the checked `remove_file` — grades that end state and surfaces anything other than
  `NotFound`. The discarded-result hazard R0076-0044 names is closed; there is no second half
  waiting, which is why the verification box below is scoped to the removal and is not an
  overstating tick.

### Verification

- [x] All skip sites use the checked helper (10 libarchive sites + the UnRAR `RAR_SKIP` site; the 2 pre-existing `list_files` checks also folded into the helper)
  <!-- Re-verified 2026-10-09 (ticgit d8f6b11a); the tick itself is 2026-06-06 and is left standing. `checked_data_skip` now lives in `src/ffi/libarchive_wrapper/reader.rs` after the module split, still `unsafe fn checked_data_skip(archive: *mut Archive) -> Result<()>` with ARCHIVE_OK/ARCHIVE_WARN as success and everything else through `classify_libarchive_error`. It has 18 call sites there, not the 12 this box counts — the file grew and the new skips were written through the helper. Greping `src/` for `archive_read_data_skip` returns only the `extern` declaration in `src/ffi/libarchive.rs`, the one call inside the helper, and two doc-comment mentions: no bare call site survives. The UnRAR half is in `src/ffi/wrapper.rs`, where both `skip_entry()` and the post-`RAR_TEST` recovery skip test their result against `ERAR_SUCCESS`. -->
- [x] `build_staging_path` surfaces non-`NotFound` placeholder-removal failures as `ArchiveError::io`
  <!-- Re-verified 2026-10-09 (ticgit d8f6b11a): `build_staging_path` in `src/ffi/libarchive_wrapper/reader.rs` matches `std::fs::remove_file(&path)` three ways — `Ok(())`, `Err(e) if e.kind() == std::io::ErrorKind::NotFound`, and `Err(e) => return Err(ArchiveError::io("remove_staging_placeholder", path.clone(), e))` — under a comment naming R0076-0044. The companion `temp_path.keep()` result is still discarded; see the 2026-10-09 update above for why that is subsumption rather than a missing half. -->
- [x] Existing libarchive tests still pass (full `--all-features` suite green; per-site handle cleanup adversarially verified — no leak/double-free)
  <!-- Re-verified 2026-10-09 (ticgit d8f6b11a), narrower than the original evidence and said so rather than implied: `cargo test --lib libarchive -- --test-threads=2` on default features reports `ok. 42 passed; 0 failed; 0 ignored; 0 measured; 958 filtered out` with a native exit status of 0. That is the libarchive-scoped lane, not a reproduction of the 2026-06-06 full `--all-features` run, and the adversarial handle-cleanup audit this box also cites was not re-performed — both remain 2026-06-06 evidence. -->

### Related

- AD 0059 (libarchive return-code sweep — explicitly notes this as
  the mechanical follow-up; this OI completes it, no new design decision)

---

## OI-0078-001: Fixture coverage for read-only ZST/LZ4/LZMA formats

- **Source:** R0078-0010 (Review 0078)
- **Date:** 2026-05-04
- **Decision:** ACCEPT (Phase 2 routing — explicit `track` for fixture
  generation work that exceeds in-session scope)
- **Status:** RESOLVED 2026-07-06 — six committed fixtures under
  `tests/fixtures/` (`test.txt.{zst,lz4,lzma}` standalone streams,
  `test.tar.{zst,lz4,lzma}` single-member ustar tars; all < 200 bytes,
  generation commands recorded in `tests/fixtures/README.md`) plus
  `tests/integration/readonly_codec_formats.rs` with one test per codec
  family covering format detection, the MADR-0019 stem-named raw
  pseudo-entry, `extract_to_memory` byte-exact payload, tar-member
  listing, and `extract_all` round-trip. All three tests pass against
  the linked libarchive — no `#[ignore]` fallback was needed.

### Problem

The newer libarchive-backed read-only formats (`.zst`, `.lz4`, `.lzma`,
`.tar.zst`, `.tar.lz4`, `.tar.lzma`) gained enum variants, capability
matrix entries, extension routing, and magic-byte detection (R0075-0031,
this review). They have **no fixture coverage** under
`tests/fixtures/`, so any regression in the read/list/extract path for
these formats would slip through the integration suite.

### Impact

The most regression-prone surface (magic-byte detection) is covered by
unit tests landed in this review (`test_detect_zst_magic`,
`test_detect_lz4_magic`, plus the extended `format_compatibility_test`
extension table). The deeper open/list/extract round-trip for each new
codec is not exercised end-to-end.

### Required Actions

1. Add a `.zst`, `.lz4`, `.lzma` fixture under `tests/fixtures/` (or
   generate at test time via a new dev-dependency such as the `zstd` /
   `lz4` / `lzma-rs` crates — pick one approach and apply consistently).
2. Add a `.tar.zst`, `.tar.lz4`, `.tar.lzma` fixture under the same
   directory.
3. Add one cross-format integration test per family that opens the
   fixture, lists entries, and extracts payload bytes. Existing
   integration patterns under `tests/integration/` are the right
   shape.

### Verification

- [x] Fixtures committed (or programmatic generation wired in).
- [x] Integration tests pass on every backend matrix.
- [x] No regression in build time or fixture footprint beyond a small
      delta.
  <!-- Ticked 2026-08-12: reopen verified the six fixtures, their sizes, the generation commands in tests/fixtures/README.md, and the three tests, none `#[ignore]`d. Note "committed" is not yet literally true — the fixtures are untracked along with the rest of the working tree. -->
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): the 2026-08-12 caveat above is spent. All six fixtures, `tests/fixtures/README.md` and `tests/integration/readonly_codec_formats.rs` are tracked (`git ls-files`), added by `2c7f349` "reconstruct the repository after object-store loss" (2026-08-20), and `git status --porcelain --untracked-files=all tests/fixtures/` is empty — "committed" is now literally true. `cargo test --test integration_tests readonly_codec_formats -- --test-threads=2`: 3 passed, 0 failed, 0 ignored, native status 0. Fixture footprint 663 bytes across the six files. On "every backend matrix": `src/archive.rs` routes Zst/Lz4/Lzma/TarZst/TarLz4/TarLzma to the single `LibarchiveArchive::open` arm, so the file's `#![cfg(feature = "libarchive")]` gate is the whole matrix, not a slice of it. -->

### Related

- OI-0075-004 (R0075-0031 — added the enum variants)
- MADR-0019 (libarchive `format_raw` policy for standalone codecs)

---

## OI-0081-001: Read-side file-identity revalidation (detect-then-reopen)

- **Source:** R0081-0015, R0081-0016 (Review 0081); also covers the untracked R0080-0009 (Review 0080)
- **Date:** 2026-07-18
- **Decision:** ACCEPT (tracked)
- **Status:** RESOLVED 2026-07-19 — the R0081-0017 `StubFileIdentity` helper was generalized to a read-side identity (Unix `(dev, ino, len)`; non-Unix len-only, documented weaker) and applied at every read entry point: `Archive::open` / `open_encrypted` capture identity at detection and revalidate after backend construction (typed `OperationBlocked` on drift); both SFX staging paths revalidate before the payload copy (R0075-0002 size assertion still covers mid-copy). `open_as_format` documents that binding spans detect→construct and is owned by its callers. The R0080-0009 bulk-walk half was already mitigated by the Review 0080 listing-drift cross-checks. Residuals documented: backend-internal open-by-path window (AD 0009 accepted class), `open_at_offset` with a raw caller offset has no detection open to bind, non-Unix same-length in-place overwrite undetected. Tests: identity-drift swap test (cfg(unix)) + stable-open happy path. TicGit `11da3a` closed.

### Problem

Read paths detect a format / probe an SFX from one open of the pathname, then reopen the pathname
in the selected backend (or to stage payload), never binding the two opens to one file identity:

- `Archive::open` / `open_encrypted` — format detected from one open, backend constructed from a
  second open (R0081-0015).
- `detect_sfx` + `stage_sfx_payload` — two independent opens; a same-size replacement between them
  stages different bytes than were detected (R0081-0016; size-change is already caught by the
  R0075-0002 `take`+size assertion).
- Bulk extraction — the safety gate runs on the cached AD-0065 listing while the extraction walk
  reopens `self.path` afresh (R0080-0009, landed in Review 0080 without a tracking entry — recorded
  here).

`extract_stub` (R0081-0017), the security-analysis-primitive sibling, was **fixed** in this review
(bytes read from the detection handle) and is not part of this OI.

### Impact

A non-cooperating local process replacing the pathname between the two opens can select a backend
for, or stage, bytes that are no longer present. Per MADR-0009 (advisory locking, cooperating-process
threat model), plain read has no third-inode escalation — the caller pointed at the path and
receives whatever now lives there — so this sits inside the accepted read-side threat class. Tracked
rather than fixed because it is accepted-risk hardening across several entry points, not a fresh
escalation.

### Required Actions

1. Extend the DCR-007 `LockedFileIdentity` capture+revalidate pattern to the read entry points: capture `dev`/`ino`/len at the first (detection) open and revalidate before/after backend construction and before SFX staging, aborting on drift.
2. Document the residual check-to-use window (libarchive/backends open by path with no fd hand-off).
3. Cross-reference OI-0080-002 (Piz mmap identity) — the same read-side identity concern at the mmap layer.

### Verification

- [x] Identity revalidated at each read entry point; regression test with a between-opens replacement (Unix `cfg`)
  <!-- Ticked 2026-08-12: reopen verified revalidation at every scoped read entry point plus the cfg(unix) between-opens regression test. R0001-0002 (landed 2026-08-09) closed a further gap this entry did not list — detect_sfx released the file before the identity was captured — and OI-0001-002 records that the bulk-walk drift cross-checks compare names only. -->

### Related

- DCR-007 (modify-side identity revalidation — pattern template), AD 0009, OI-0080-002, R0080-0009, R0081-0017 (fixed sibling)

### Update (2026-07-22, R0081 I6)

Required Action #2 documented the residual as "libarchive/backends open by path with no
fd hand-off." The fd hand-off (`archive_read_open_fd`) was evaluated this pass to close
that residual and **rejected** as unworkable for the libarchive read backend on a
macOS-first-class target: the handle is iterator-shaped (per-operation reopen, no single
lifetime fd), a re-handed owned fd shares one file offset across reopens while the public
API allows overlapping live `StreamingExtractor` handles, and no portable independent
open-file description can be derived from an fd (`dup`/macOS `/dev/fd/N` both share the
offset; only Linux `/proc/self/fd/N` doesn't). The backend-internal open-by-path window
is therefore **accepted-permanent** for this architecture, not a pending fd follow-up.
What landed: the read/modify/UnRAR `(dev, ino)` captures were unified into
`crate::fs_identity::InodeId` (single audited `MetadataExt` site); read-side comparison
semantics unchanged. See AD 0009 / DCR-007 amendments of the same date.

### Update (2026-10-09, ticgit `d8f6b11a`)

Re-read against the tree for the evidence-over-label pass. The one Verification box still holds and
nothing in the body is outstanding; the three clauses that scan as pending are each accounted for.

* **"Tracked rather than fixed"** in *Impact* is the 2026-07-18 filing decision, superseded by the
  Status line's fix of 2026-07-19. Left as written: the paragraph states the condition the entry was
  opened in, not the condition it is in.
* The **three residuals** named in the Status line are documented in the tree and accepted-permanent,
  not queued. `revalidate_read_identity` in `src/archive.rs` carries the first verbatim — "The
  residual is therefore accepted-permanent for this architecture, not a pending fd follow-up" — with
  the rejected `archive_read_open_fd` hand-off argued out in `src/fs_identity.rs`'s module docs.
  `open_at_offset_with_format_hint` threads `None` for the second, commented at the call site: "the
  public `open_at_offset` path takes a raw caller-supplied offset with no detection open to bind
  to". The third is structural — `ReadFileIdentity` is `len`-only under `#[cfg(not(unix))]`, and
  OI-0001-002's update of 2026-09-01 records why no stable-`std` inode analogue exists; no non-macOS
  work is scheduled against it here.
* The 2026-08-12 tick comment's caveat — the bulk-walk cross-checks compare names only — is narrower
  than the tree now is: DCR-014 (2026-09-01) bound every read backend's handle to the archive file's
  identity and re-checks it at each by-path re-open, so the R0080-0009 walk is identity-guarded as
  well as name-guarded. The per-entry fingerprint stays OI-0001-002's business, where it was
  rejected rather than deferred.

Read this pass, in `src/archive.rs`: `Archive::open` and `open_encrypted` both capture at the
detection open and call `revalidate_read_identity` after backend construction; `open_sfx` binds
staging to the identity `detect_sfx` captured from its own descriptor and fails closed when it is
absent; the in-place SFX branch revalidates under the `open_sfx` label.
`cargo test --lib read_identity_tests` — 4 passed, 0 failed.

---

## OI-0001-006: Opening an old-style RAR continuation volume cannot discover its set

- **Source:** R0001-0048 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-08-29, recorded here 2026-09-02 (ticgit `61660f`, closed) — absorbed by
  OI-0080-004 exactly as the Required Actions directed, rather than fixed independently.
  `src/format/multipart.rs` (commit `4a791fc`) is the typed parser those actions were waiting for:
  `VolumeScheme::RarOldStyle` is documented as "base.rar, base.r00, base.r01 … rolling into
  base.s00", and `parse_volume_name` derives the base stem from **any** member — there is no
  `.rar`-only source predicate left anywhere, which is the asymmetry this entry described. Both
  carried-across criteria are met; see the Update below for the test that pins the second one
  literally.

### Problem

In `detect_multipart`, old-style `.rNN` / `.sNN` sibling matching is gated on `src_is_rar`, which is
`file_name_lc.ends_with(".rar")`. Opening `archive.rar` therefore discovers the whole set, while
opening `archive.r00` — a legitimate member of the same set, and the one a user is most likely to
click when the main volume is elsewhere — reports no multipart relationship at all.

Multipart reporting consequently depends on which volume the caller happened to open.

### Impact

Low severity, real asymmetry. The caller gets a materially different answer for the same archive set
depending on entry point, with nothing in the API to indicate why.

### Required Actions

Fold into OI-0080-004 as an explicit acceptance criterion rather than patching the current
string-matching code. That issue replaces this matching wholesale with a typed `VolumeSet` /
`VolumeScheme` parser, so a fix landed here now is work that parser deletes. The criterion to carry
across:

1. A source whose name matches `<stem>.rNN` or `<stem>.sNN` derives the base stem, and the resulting
   set includes the main `<stem>.rar` volume plus the whole continuation series.
2. The reported set is identical whichever member of the set is opened.

### Update (2026-09-02) — resolved, and the acceptance criterion is tested literally

The reason this is recorded as resolved rather than as "the parser landed, so presumably this works"
is that the second criterion — "the reported set is identical whichever member of the set is opened"
— has a test written as that sentence rather than as a proxy for it.
`src/inspection/tests.rs::test_detect_multipart_old_style_set_is_the_same_from_every_member` stages
`archive.rar`, `archive.r00` and `archive.r01` as byte-copies of `tests/fixtures/test_rar5.rar`,
then asserts the identical `MultipartLayout::Multi { parts: [main, r00, r01] }` from every one of
the three entry points. Grepping `src/inspection.rs` for the old matcher's vocabulary —
`parse_rar_part_suffix`, `MAX_VOL_DIGITS`, `is_ascii_digit`, `strip_suffix` — returns nothing, so
the string-matching code the Required Actions warned against patching is gone rather than merely
bypassed, and the crate holds one answer to "is this a volume name".

Note what this does **not** resolve, since OI-0080-004 remains open for narrower reasons:
`MultipartLayout` still cannot report a *defective* set (a hole, a duplicate number, a foreign
sibling) even though `parse_volume_set` computes that information, and the 7z `.001` routing gate is
untouched. Neither is this entry's subject.

### Update (2026-10-09) — re-verified, and the cross-reference above is now half stale

Re-read against the tree for ticgit `d8f6b11a`. This entry's own subject has not moved:
`src/inspection.rs::detect_multipart` is a pure adapter over `volume_set_report`, which hands every
candidate to `format::multipart::parse_volume_set_for` anchored on the member that was opened — the
comment there names this entry, "Anchoring on the member that was opened is what makes `x.rar`,
`x.r00` and `x.r01` of one old-style set report the same list (OI-0001-006)". The test the box below
cites still passes (`cargo test --features rar-support --lib
test_detect_multipart_old_style_set_is_the_same_from_every_member`: 1 passed, 0 failed, exit 0), and
`parse_volume_name` derives the base stem from `.rNN` and `.sNN` alike (`'r' | 's' if digits.len()
== 2`), so Required Actions criterion 1 is met as well as criterion 2.

What has become false is half of the "what this does **not** resolve" note above, corrected here
rather than in place because it was true on 2026-09-02: the 7z `.001` routing gate is no longer
untouched. `SevenZip`'s `multipart_read` became `Support::Full` on 2026-09-05 (`727b4eb`) and the
gate tests `supports_multipart()`, which is derived from that field; `29dbb1b` and `72774af` (both
2026-10-09) replaced the gate's comment with "This gate no longer excludes 7z" and pinned the
behaviour in four tests in `tests/sevenz_multivolume_test.rs`. The other half stands —
`MultipartLayout` is still `Single { path }` / `Multi { parts: Vec<PathBuf> }` and carries no gap
data. Both halves are OI-0080-004's remainder, not pending work of this entry.

### Verification

- [x] Opening `.rar`, `.r00` and `.r01` of one set yields the same `MultipartLayout`
  <!-- Ticked 2026-09-02: test_detect_multipart_old_style_set_is_the_same_from_every_member in src/inspection/tests.rs, read first-hand rather than taken from ticgit 61660f's closure. It stages the three names as byte-copies of tests/fixtures/test_rar5.rar and asserts the same MultipartLayout::Multi { parts: [main, r00, r01] } from each entry point, which is this criterion stated as an assertion. Landed 2026-08-29 in the OI-0080-004 parser work (4a791fc); this box went unticked for four days only because nobody re-filed the entry. -->

### Related

- OI-0080-004 (PARTIALLY LANDED) — typed multipart volume parser; ticgit `513f99fc`. **This item was
  absorbed there, not resolved independently**, which is what the Required Actions asked for. What
  keeps OI-0080-004 itself open is narrower and is not this entry's subject: the `MultipartLayout`
  shape cannot report a defective volume set, and ~~the 7z `.001` routing gate is unchanged~~.
  **Superseded 2026-10-09 (ticgit `d8f6b11a`):** the 7z gate was answered and tested (`727b4eb`,
  `29dbb1b`, `72774af`); see the 2026-10-09 Update above. The `MultipartLayout` half still stands.

---

## OI-0001-007: Exact content total silently treats unknown entry sizes as zero

- **Source:** R0001-0049 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-09-03 (`62129b9`) — Required Action 1 was taken as a **typed newtype**,
  the third of the options this entry listed, rather than `Option<u64>` or a `(total, complete)`
  pair. `SizedContentTotal` (`src/inspection.rs`) carries the sized byte count alongside the sized
  and unsized entry counts, with private fields and `sized_bytes()` / `exact()` / `is_complete()`
  accessors, so a total that omitted unknown-size entries can no longer be mistaken for an exact
  one. `calculate_content_multiset_digest_and_size`, its `calculate_manifest_summary` shim and both
  `ReadArchive` mirrors return it; the change is listed under CHANGELOG's `[Unreleased]` Breaking.

### Problem

The content-total walk in `src/inspection.rs` adds only `Some(size)` and returns a plain `u64`. An
entry whose size the format never declared contributes zero and leaves no trace, so an advertised
exact total can be an arbitrary underestimate with nothing in the return value to say so.

### Impact

Deduplication and reporting code that compares two totals as exact quantities can conclude two
archives hold the same bytes when one of them has unknown-size members.

Note the interaction with R0001-0014, fixed in this run: libarchive previously reported unknown
sizes as `Some(0)`, so those entries were already contributing zero — but *invisibly*, disguised as
genuinely empty files. After that fix they are honestly `None`, which is better internally and
equally invisible at this API.

### Required Actions

1. Return `Option<u64>` (None when any file size was unknown) or a `(total, complete: bool)` pair —
   or decode unknown-size entries to determine the true total, at a cost that must be measured
   before being chosen.
2. Public signature change: schedule with the v0.4 API pass rather than alone.
3. Audit callers of the existing total for the same assumption.

### Update (2026-09-02) — Required Action 2's schedule is gone; the defect is unchanged

Required Action 2 says "schedule with the v0.4 API pass rather than alone", and the corresponding
`docs/backlog.md` entry recorded "the v0.4 breaking-change window" as its blocker. That window
closed with the 0.4.0 release of 2026-08-17. The window that is open is 0.5.0 — `CHANGELOG.md`'s
`[Unreleased]` section opens "This will be 0.5.0, and the bump is forced", `Cargo.toml` is still at
0.4.0, and five breaking commits landed into it on 2026-09-01/02. Read Action 2 as "schedule with
the 0.5.0 API pass"; the reason it was written — do not spend a signature break alone — is
unaffected, only the release it names.

The defect itself is unchanged and live, re-verified in the tree rather than assumed:
`content_multiset_digest_and_size` in `src/inspection.rs` accumulates inside `if let Some(size)` and
returns a plain `Result<(String, u64)>`, so an entry whose size the format never declared
contributes zero with nothing in the return to say so. It is reached from the public
`calculate_content_multiset_digest_and_size` and its `calculate_manifest_summary` shim, across 18
real call sites in `src/`, `tests/` and `examples/`.

What is now owed is the return-shape choice Required Action 1 lists, not a wait: `Option<u64>`,
a `(total, complete: bool)` pair, or a typed newtype in the style the crate has otherwise used for
this "is this number trustworthy" question. Recorded so the next reader does not re-derive the
blocker from a release that has already shipped.

**Closed 2026-10-09 (ticgit d8f6b11a).** The paragraph above was true on 2026-09-02 and is kept as
written; `62129b9` landed the next day and answered it, so "the defect itself is unchanged and
live" and "what is now owed is the return-shape choice" no longer describe this tree. The choice
was made as the typed newtype: Required Action 1 is the `SizedContentTotal` the Status line
describes, Required Action 2's 0.5.0 window is where it landed — recorded under `CHANGELOG.md`'s
`[Unreleased]` / `### Breaking` — and Required Action 3's caller audit is compiler-enforced by the
signature break, with the sites reading as deliberately converted (`tests/load_test.rs` takes
`.exact()` and `expect`s it; `examples/archive_crc.rs` prints through `Display`). Nothing in this
entry is outstanding.

### Verification

- [x] An archive with an unknown-size member cannot present a total that reads as exact
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): verified by reading the tree, not by trusting
  `62129b9`'s message. `content_multiset_digest_and_size` in `src/inspection.rs` now matches both
  arms — `Some(size)` does a `checked_add` and bumps `sized_entries`, `None` bumps
  `unsized_entries` — and `SizedContentTotal::exact()` returns `None` whenever `unsized_entries`
  is non-zero, so the only bare `u64` an incomplete total can yield is the one a caller asks for
  by name, `sized_bytes()`. The fields are private with no public constructor, so the coverage
  cannot be forged from outside, and `Display` renders an incomplete total as "at least N bytes
  (M of K file entries declare no size)". Every return path carries the type: the private
  aggregator, `ArchiveState::calculate_content_multiset_digest_and_size` and its
  `calculate_manifest_summary` shim, both `Archive` facade methods, and both `ReadArchive`
  mirrors. Green on this tree: `cargo test --lib content_size_total_tests` 7 passed, including
  `unknown_size_entry_makes_the_total_incomplete` and
  `all_entries_unsized_reports_zero_and_says_so`; `cargo test --test digest_exactness_test` 17
  passed, whose `unknown_size_entry_still_digests_and_reports_an_incomplete_total` opens the real
  `test.gz` fixture, asserts `total.exact()` is `None`, and contrasts it against `test.tar`
  asserting `tar_total.exact()` is `Some(..)`, so the flag is proved not stuck on. -->
- [x] `calculate_content_multiset_digest_and_size`'s rustdoc states what the size term guarantees
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): the public rustdoc in `src/archive/facade.rs` carries a
  section headed "# The size term is typed, and may be incomplete (OI-0001-007)". It names the two
  populations that declare no size — raw single-file `.gz`/`.bz2`/`.xz` members and libarchive
  entries with an unset size field (R0001-0014) — says `total.sized_bytes()` restores the old
  number exactly while `total.exact()` is the one to reach for when the caller was treating it as
  the archive's true size, and states that the digest is unaffected because unsized entries are
  hashed like any other. The `calculate_manifest_summary` shim beside it documents why it moved
  with the primary instead of keeping `(String, u64)` for source-compat. `ReadArchive`'s mirror in
  `src/archive/mode_split.rs` repeats the guarantee rather than deferring to the deprecated facade;
  the private aggregator in `src/inspection.rs` records why it is the one place that can report
  coverage; and `SizedContentTotal`'s own docs state the limits — it does not say *which* entries
  were unsized, and says nothing about the digest. `src/lib.rs` re-exports the type, so the
  guarantee is nameable by a caller. -->

### Related

- R0001-0014 (accepted, fixed in this run) — makes unknown sizes honest at the source
- OI-0001-008 — the digest half of the same API

---

## OI-0001-008: The content-multiset digest depends on duplicate-path grouping

- **Source:** R0001-0050 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-08-17 — Required Action 1's *first* branch was taken and the prior
  decision overturned explicitly. `content_digest_element` in `src/inspection.rs` is now
  `fn(crc32: u32) -> String` returning `format!("{crc32:08x}")`; the `path_occurrences` map and its
  ordinal suffix are deleted, and multiplicity is carried by repetition in the element vector, so
  `n` copies of one payload still contribute `n` elements. Two archives holding the same content
  multiset now digest identically whether the duplicates share one path or occupy distinct ones.
  Recorded as **DCR-012**
  (`docs/records/DCR-012-content-digest-drops-per-path-occurrence-ordinal.md`), which cites ticgit
  `2a6e3153` by name and overturns its *encoding* clause only — the id-keyed resolution that ticket
  built stands, is reaffirmed, and is now the sole mechanism that distinguishes shadowed duplicates.
  Unique-path digests are byte-identical across the change (ordinal 0 already emitted the bare hex);
  duplicate-path digests move once, carried as a BREAKING 0.4.0 changelog entry. TicGit `61426550`
  was closed `resolved` on 2026-08-17 once the full gate came back green — the sentence that stood
  here saying it was "not yet closed" was true when written and is superseded (ticgit 65d90b56).
  See the update note for what this resolution does and does not cover.

### Update (2026-08-17)

DCR-012 (2026-08-16, landed uncommitted in this tree) overtook the Problem statement and Required
Actions below, which are retained as written for history:

- The Problem paragraph is **false in the present tense**. The code no longer counts occurrences
  per `entry.path` and no longer appends a per-path ordinal; it describes the tree as Review 0001
  found it on 2026-08-09.
- **Required Action 1** — the choice is made: count nothing, encode one bare 8-hex element per file
  entry. DCR-012's property table records that the old encoding failed three contract properties,
  not one: grouped-vs-spread duplicates (the finding above), *and* re-listing one and the same
  archive in a different order, which the OI did not name.
- **Required Action 2** — honoured as a breaking change, not a silent correction: DCR-012's
  *Observable Behaviour Change* section bounds the affected population (only archives with two or
  more `EntryType::File` entries sharing one path) and routes it to a 0.4.0 minor bump with a
  BREAKING changelog entry. A digest schema marker was considered and deliberately rejected.
- **Required Action 3** — reconciled *with* AD-0047 rather than against it: AD-0047 is the record
  that says identity is content-based, and dropping the ordinal is what makes the implementation
  agree with it. `docs/API_REFERENCE.md`'s pre-existing Contract paragraph ("regardless of
  filenames, directory layout, modification times, permissions, or entry order") and its Algorithm
  step 2 ("Convert each CRC32 to 8-char hex") already described the encoding installed here, so
  that document needed no edit to become true.

Not covered by this resolution, and not created by it — recorded here because it lands on the same
API and a reader of this entry will meet it:
`calculate_content_multiset_digest_and_size` on an **AES-encrypted ZIP** now requires the archive's
password. The sibling ticgit `04ba4897` fix (also uncommitted in this tree) makes AE-2 entries list
`crc32 = None` instead of the placeholder `Some(0)`, so the digest walk streams those payloads —
which decrypts them, and which routes through `ReadBackend::extract_to_stream_by_listing_id`.

**Correction (2026-08-17, later pass — supersedes the wording it replaces).** An earlier
revision of this note, written the same day, stated that
`ZipArchive::extract_to_stream_by_listing_id` was "not wired into the `ReadBackend` impl for
`ZipArchive` in `src/backend.rs`", cited a `cargo check` `never used` warning for it, and concluded
that an AE-2 ZIP holding `sub/a.txt` and `sub\a.txt` returned `OperationBlocked` — the OI-0076-002
defect through a new door — so that **"a new ticket is owed for the `src/backend.rs` wiring"**. All
of that is **false against this tree, and no such ticket is owed.** The note was written
concurrently with the change that wired the forwarder, and so recorded a state that had already
stopped being true. Re-verified first-hand here, by running the commands rather than reading a
report:

- `impl ReadBackend for ZipArchive` in `src/backend.rs` carries the
  `extract_to_stream_by_listing_id` forwarder, delegating to the inherent method, under a rustdoc
  block that names DCR-012 and the OI-0076-002 aliasing the forward exists to prevent.
- `cargo check --all-features --lib` exits 0 and emits **no** `never used` warning of any kind; the
  only warnings in its output come from the vendored UnRAR C++ sources.
- `tests/integration/digest_ae2_duplicate_path.rs` builds exactly the archive the falsified
  paragraph described — an AE-2 AES ZIP whose two records are written `sub/a.txt` and `sub\a.txt`
  and normalize to one listing path — and asserts *through the public facade* that the digest
  returns `Ok` and that both payloads are hashed distinctly. It is registered in
  `tests/integration/mod.rs`.

What genuinely survives from that paragraph is the other, smaller half. The password precondition is
no longer undocumented — `calculate_content_multiset_digest_and_size`'s rustdoc carries a *Password
required for AE-2 AES ZIP entries* section stating that the call needs a handle opened with
`Archive::open_encrypted` and that the previous `Ok` was wrong rather than merely cheaper. **The
residual is which error a password-less handle gets:** the ZIP no-password read path still returns
`ArchiveError::Format` carrying a "Password required to decrypt file" message rather than
`ArchiveError::Password`. That mislabel predates the AE-2 fix, is tracked as ticgit `9bdf2c`, and is
named in the same rustdoc, which tells callers not to pattern-match on `Format` to detect a missing
password. It is the one thing here still owed to a ticket. Register coverage: re-checked 2026-08-17,
`04ba4897` still has no OI entry of its own here or in `open-issues-resolved.md` — the only *other*
AE-2 mention in either file is OI-0081-006, about *creating* encrypted archives — and its
`docs/backlog.md` entry was discharged the same day. This note is therefore the register's carrier
for the AE-2 consequences, and `9bdf2c` is the ticket holding the one live residual. `61426550` and
`04ba4897` both remain open.

### Update (2026-10-09)

The pending clauses in the correction above are stale. Checked with `ti show` / `ti list --all` and
against the tree rather than against the note, and left standing as written because they were true
when written:

- **"`61426550` and `04ba4897` both remain open"** is false. Both read `Status: closed` /
  `State: resolved`, and so does `9bdf2c`, the ticket the paragraph calls "the one thing here still
  owed to a ticket". No open ticket cites this entry.
- **"the ZIP no-password read path still returns `ArchiveError::Format`"** is false. In
  `src/ffi/zip_wrapper.rs`, `open_entry_by_index` maps the missing-credential case to
  `ArchiveError::password(...)`, under a rustdoc headed *Missing-credential classification (ticgit
  `9bdf2c`)* that names this entry's digest path as the second route into it, and
  `test_integrity_check_encrypted_archive` in `tests/integrity_check_test.rs` panics on any variant
  but `Password`. The change landed in `b778c2a` (2026-08-21), four days after the note was written.
- **"landed uncommitted in this tree"**, said of DCR-012 and of the `04ba4897` fix, no longer holds.
  Both are in `2c7f349`, and `git status --porcelain` is empty for `src/inspection.rs`,
  `src/backend.rs`, `src/ffi/zip_wrapper.rs`, `tests/integration/` and the DCR-012 record.

Evidence re-run rather than cited:
`TMPDIR=/Volumes/Temp/claude cargo test --all-features --lib content_digest -- --test-threads=2` —
7 passed, 0 failed, CARGO_EXIT=0; and
`TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests -- --test-threads=2 digest_`
— 5 passed, 0 failed, CARGO_EXIT=0, including `duplicate_path_tar_digests_both_payloads_distinctly`,
the archive-level sentinel the third box's comment records as un-run in the 2026-08-17 pass.

The rustdoc this note points a reader at has not kept up: the *Password required for AE-2 AES ZIP
entries* section of `calculate_content_multiset_digest_and_size` in `src/archive/facade.rs`, and the
doc comment on `ae2_digest_without_password_is_an_error_not_a_placeholder_digest` in
`tests/integration/digest_ae2_duplicate_path.rs`, both still describe the pre-`b778c2a` `Format`
classification. Recorded here so the next pass does not re-derive a closed residual from them;
source-comment drift is not a register entry's work, and this entry has nothing outstanding.

### Problem

`calculate_content_multiset_digest_and_size` counts occurrences per `entry.path` and appends that
per-path ordinal to each digest element. Two archives holding the same multiset of file contents
therefore digest differently when identical files share one path in the first archive and occupy
distinct paths in the second — although the API documents paths and layout as ignored, and AD-0047
establishes content-based identity.

### Impact

The digest is presented as a layout-independent content fingerprint and is not one. A caller using
it to decide "these two archives hold the same files" gets a false negative for a repacking that
changed only where duplicates live.

### Prior decision — read before acting

TicGit `2a6e3153`, closed `resolved` 2026-07-19: *"Restore manifest digests for duplicate-path
CRC-less archives (id-based digest streaming)"*. Its stated goal included *"The R0079-0028 per-path
occurrence ordinal in the digest encoding then reflects genuinely distinct payloads"* — so keying
the ordinal on path was a deliberate choice, reaffirmed at closure, not an oversight.

That closure solved a different problem: before it, duplicate-path CRC-less entries could not be
digested at all, and the fix made each occurrence hash its own payload. This finding is about the
*keying* of the ordinal, which the closure did not examine. Whoever picks this up must treat the
prior decision as deliberate and overturn it explicitly, or close this item as
working-as-intended and fix the rustdoc instead.

### Required Actions

1. Choose: count occurrences by content digest (making the digest genuinely layout-independent, and
   changing every emitted digest value), or keep path-keyed ordinals and amend the API contract to
   state that duplicate-path grouping participates.
2. If changing: this invalidates any stored digest. Treat it as a breaking change with a version
   note, not a silent correction.
3. Reconcile with AD-0047 either way — it is the record that says identity is content-based.

### Verification

- [x] Documented contract and implemented behaviour agree — for the digest **encoding**, which is
  what this issue is about: `docs/API_REFERENCE.md`'s Contract paragraph and Algorithm step 2 were
  already written for a bare-hex element and needed no edit, and the rustdoc on
  `Archive::calculate_content_multiset_digest_and_size` now states the layout-independence
  positively plus a `# Changed in 0.4.0 (DCR-012)` section.
  <!-- Ticked 2026-08-17: verified by reading both texts against `content_digest_element` and `content_multiset_digest_and_size` in src/inspection.rs. Scope of the tick is the encoding only. Corrected later the same day: this comment previously added that the method's *availability* contract was broken — that a duplicate-after-normalization AE-2 ZIP returned OperationBlocked because `ZipArchive::extract_to_stream_by_listing_id` was unwired in src/backend.rs. That was written against a state the tree had already left; the forwarder is present in `impl ReadBackend for ZipArchive`, `cargo check --all-features --lib` exits 0 with no `never used` warning, and tests/integration/digest_ae2_duplicate_path.rs pins the `sub/a.txt` + `sub\a.txt` AE-2 case as Ok through the facade. What remains true is narrower: on AES ZIPs the call now needs a password (documented in the rustdoc), and the missing-password error is still classified Format rather than Password — ticgit 9bdf2c, not this issue's. Appended 2026-10-09 (ticgit d8f6b11a): that last clause has stopped being true of the tree. `open_entry_by_index` in src/ffi/zip_wrapper.rs classifies the missing-credential case as ArchiveError::Password, under a rustdoc headed "Missing-credential classification (ticgit 9bdf2c)", since b778c2a (2026-08-21); tests/integrity_check_test.rs::test_integrity_check_encrypted_archive panics on any variant but Password; and 9bdf2c is closed resolved. The tick's scope is unchanged — it was always the encoding only. -->
- [x] The chosen direction is recorded, citing `2a6e3153`
  <!-- Ticked 2026-08-17: DCR-012 names the ticket in its `Overturns:` header, quotes its goal clause verbatim, and separates what is overturned (the encoding) from what stands (id-keyed resolution). Read first-hand, not inferred from index.yaml. -->
- [x] A **listing** pair differing only in duplicate-path grouping digests identically —
  `test_content_digest_grouped_and_spread_duplicates_agree` in `src/inspection.rs`, with
  `test_duplicate_path_digest_equals_bare_hex_join` pinning the values by literal (`247f72d4`,
  `e212a99e`) and asserting the pre-DCR-012 `ee663b6e` cannot return.
  <!-- Reworded and ticked 2026-08-17: the original criterion said "fixture pair", and no pair of on-disk archive fixtures exists for this case. The verified coverage is a synthetic-listing pair driven through the same private helper the public method calls, plus golden values. Ran `TMPDIR=/Volumes/Temp/claude cargo test --all-features --lib content_digest -- --test-threads=4`: 7 passed, 0 failed, CARGO_EXIT=0. The archive-level sentinel that remains is `duplicate_path_tar_digests_both_payloads_distinctly` (tests/integration/digest_duplicate_path.rs), which pins the opposite direction — distinct payloads must still differ — and was not run in this pass. Run 2026-10-09 (ticgit d8f6b11a): `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests -- --test-threads=2 digest_` — 5 passed, 0 failed, CARGO_EXIT=0, covering that sentinel and the three digest_ae2_duplicate_path cases. The lib set was re-run the same way at --test-threads=2: 7 passed, 0 failed, CARGO_EXIT=0. -->

### Related

- AD-0047 — content-based identity
- DCR-012 — the resolving record (2026-08-16); overturns `2a6e3153`'s encoding clause only
- ticgit `2a6e3153` (closed: resolved) — the prior, deliberate design
- ticgit `61426550` (closed: resolved 2026-08-17) — the implementation ticket for this resolution.
  The "still open" marker that stood here contradicted this entry's own Status line, which records
  the same closure; corrected 2026-10-09 (ticgit `d8f6b11a`) against `ti show 61426550`
- R0079-0028 — the per-path ordinal's introduction
- OI-0001-009 (RESOLVED 2026-08-17) — the single-traversal digest rewrite; DCR-012 sequenced it
  after this change and it has since landed
- ticgit `04ba4897` (closed: resolved) — the AE-2 listing fix; its `src/backend.rs` forward is wired
  and tested, and the residual it left (`Format` instead of `Password`) is itself closed, per the
  2026-10-09 update above. The "(open)" marker is corrected 2026-10-09 (ticgit `d8f6b11a`)

---

## OI-0001-009: CRC-less compressed-TAR digests recompute from the archive start per entry

- **Source:** R0001-0051 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-08-17 — Required Action 1 landed as ticgit `82bf8fd4` (uncommitted in
  this tree when that was written; in `HEAD` since — see the 2026-10-09 update). `Archive::calculate_content_multiset_digest_and_size` in `src/inspection.rs` now calls
  `resolve_crc32_single_pass` before its aggregation loop: every `EntryType::File` entry whose
  listing carries no CRC becomes a `PayloadTarget`, and the whole vector goes to
  `ReadBackend::visit_payloads_by_listing_id`, a new trait method in `src/backend.rs`. The
  libarchive backend — the only one whose CRC-less entries run to the thousands — overrides it with
  a shared-handle single-pass walk, reading each target through `BorrowedEntryReader` in
  `src/ffi/libarchive_wrapper/reader.rs` under the same `HardCapReader::exact` / `::ceiling` bound
  (`src/streaming.rs`) the per-entry route uses, so DCR-011's truncation verdict is unchanged. The
  trait default still returns `NotImplemented` and the per-entry `entry_crc32_for_digest` resolver
  stays as the fallback, so a backend without a one-pass walk (ZIP, whose CRC-less set is the
  random-access AE-2 entries) produces the identical digest by the old route. See the update notes
  for what is verified, what is not, and — in the 2026-10-09 one — why the residual left behind
  is closed.

### Update (2026-08-17)

Three things a reader of this entry should have in front of them.

**Why the resolution is keyed on ids.** `resolve_crc32_single_pass` maps `id → crc32`, never
`path → crc32`, and bails out of the one-pass route entirely if two targets ever share an id rather
than letting one map slot absorb two payloads. That is not defensive decoration: DCR-012 removed the
per-path occurrence ordinal from the digest encoding, which makes per-occurrence payload resolution
the *sole* remaining mechanism that distinguishes shadowed duplicates. A path-keyed one-pass map
would re-hash the first occurrence of every repeated path and silently reinstate the OI-0076-002
aliasing that `2a6e3153` removed.

**Ordering of errors changed, deliberately.** Payload faults (a truncated CRC-less member) now
surface before the aggregation loop's `total_size` overflow check rather than interleaved with it.
Both remain errors and both still name their cause; only which one an archive tripping both reports
first has moved.

**A correction to this register's own sibling entries.** Two same-day notes — the residual recorded
under OI-0001-008's closing item in `docs/backlog.md`, and this entry's own `- **Status:** OPEN` —
asserted that this rewrite "did not land" and that "nothing of it is half-landed". That was written
concurrently with the pass that landed it, against files the writing agent could not see change.
The four files named in the Status line above were each read first-hand in this pass before the
status was moved.

### Update (2026-10-09, ticgit `d8f6b11a`)

Re-checked against the tree in the sixteen-entry evidence pass. All six criteria still hold; three
clauses of the text above had gone stale and are amended where they stand.

**The work is in `HEAD` and its ticket is closed.** `git show HEAD:src/inspection.rs` contains
`resolve_crc32_single_pass`, and `ti show 82bf8fd4` prints `Status: closed` / `State: resolved`
with a closing comment dated 2026-08-17 — the same day this entry was written, which is why both
the Status line's "uncommitted in this tree" and the Related list's "still open" were true when
written and false by the end of that day.

**"The one residual left behind" is closed.** It was Required Action 3's remainder — the missing
`# Performance` section on `calculate_manifest_summary` — and ticgit `5c597517` (closed: resolved)
landed it, as the third box's own appended note records.

**The symbols moved; the route did not.** `015ad6c` made the implementation a crate-private
`ArchiveState` and `a4c51db` deprecated the facade in favour of the v2 handles, so the methods the
Status line names as `Archive::…` are now `pub(crate)` in `src/inspection.rs`, behind the public
surfaces in `src/archive/facade.rs` and `src/archive/mode_split.rs`.
`calculate_content_multiset_digest_and_size` still calls `resolve_crc32_single_pass` before its
aggregation loop, still reads `resolved.get(&entry.id)` with `entry_crc32_for_digest` as the
fallback, and both the id-keyed `HashSet` bail-out and the libarchive `visit_payloads_by_listing_id`
override are unchanged.

**Re-run rather than re-read.** `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test
integration_tests -- manifest_digest_perf duplicate_path --test-threads=2 --nocapture` — 5 passed,
0 failed, **0 ignored**, `CARGO_EXIT=0`, printing `list_files 662.25µs, manifest_digest 1.55575ms
over 1000 entries (ratio 2.3x, bound 50x)`. The sentinel is still in the default lane, and
`scripts/release-gate.sh`'s `test-all-features` lane runs it, so it sits inside the recorded gate
exactly as the 2026-09-03 AD-0070 correction says. `cargo check --all-features --lib` finishes with
no rustc warning of any kind.

What the call still costs is what the Impact section already declines to claim: linear in the
archive's decompressed bytes, unbounded, no progress signal. Required Action 3 reads "Bound **or**
report the work", and reporting is the half that shipped, on each of the three entry points the
third box names. A real bound or a progress callback is a new design question; nothing in this
entry waits on it.

### Problem (as found on 2026-08-09; superseded by the Status above)

For formats whose listings expose no per-entry CRC, the digest walk obtains each missing checksum by
routing that entry through a new libarchive stream positioned by a fresh sequential walk. On a
compressed TAR this decompresses from the beginning once per entry, so a summary call is quadratic
in archive size. The `src/inspection.rs` rustdoc already acknowledges the O(n²) behaviour.

### Impact (as found on 2026-08-09; the quadratic term is gone, the linear one is not)

A `calculate_manifest_summary` or content-digest call on a large `.tar.gz` can consume CPU and I/O
wildly out of proportion to what the caller asked for, with no limit and no progress signal. Unlike
the other items in this batch this is a cost defect, not a correctness one — but it is unbounded,
and no open issue or accepted deferral currently disposes of it.

Still true after the resolution, in reduced form: the call reads every CRC-less payload once, so it
remains linear in the archive's decompressed bytes, still unbounded, and still reports no progress.
What the resolution removed is the per-entry re-decompression that made it quadratic. `# Performance`
on the public methods now says so; a bound or a progress signal was never part of this issue's
Required Actions and is not claimed here.

### Required Actions

1. Compute every missing CRC in a single archive traversal and aggregate afterwards, instead of one
   traversal per entry.
2. Reconcile with the id-based streaming path that ticgit `2a6e3153` landed
   (`extract_to_stream_by_listing_id`, per-backend id-seek): a single-traversal digest walk changes
   how that path is used, and the duplicate-path regression test it added must keep passing.
3. Bound or report the work: even single-pass, a full decompression is expensive enough that the
   rustdoc should say so.

### Verification

- [x] One traversal per digest call on CRC-less formats, demonstrated by instrumentation or timing
  <!-- Ticked 2026-08-17 on two independent grounds, both checked first-hand. (1) Timing: `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests manifest_digest_does_not_reopen_archive_per_entry -- --ignored --nocapture --test-threads=4` runs the R0075-0084 sentinel in tests/integration/manifest_digest_perf.rs — 1 passed, 0 failed, CARGO_EXIT=0. That test builds a 1000-entry .tar.gz and asserts the digest costs under 50x a bare `list_files()`; its own module doc records the pre-fix ratio as ~150-200x and says the assertion "will FAIL until the streaming-walk refactor lands". It now passes, so the bound the sentinel was written to catch is no longer tripped. (2) Structure: `resolve_crc32_single_pass` issues exactly one `visit_payloads_by_listing_id` call for the whole target vector, and the libarchive override services every target from one handle via `BorrowedEntryReader` — there is no per-entry re-open left on that route to time. PENDING, and outside this pass's file ownership: the sentinel is still `#[ignore]`d and its module doc still describes the per-entry re-open as the current state and the assertion as expected to fail. Until its owner drops the `#[ignore]` and rewrites that header, the timing evidence has to be produced by hand with `--ignored`, as above, and CI does not guard the bound. CORRECTION (2026-08-17, later pass): that PENDING clause is false and is withdrawn. It was written concurrently with the pass that lifted the `#[ignore]` and rewrote the header, so it recorded a state the tree had already left. Re-verified by running the command: `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests -- manifest_digest_perf --test-threads=4 --nocapture` — note NO `--ignored` — exits 0 with 1 passed, printing `list_files 1.352166ms, manifest_digest 3.245833ms over 1000 entries (ratio 2.4x, bound 50x)`. The sentinel therefore runs in the DEFAULT lane and the timing evidence no longer has to be produced by hand. Its module doc now opens with a "Shipped behaviour" paragraph describing the single traversal, states "This test runs in the default lane", records the pre-fix ~150-200x ratio as history, and warns against re-`#[ignore]`ing it. What survives of the clause is only the CI half, and for a reason that has nothing to do with this sentinel: the repository has no CI configuration at all (`1340e934`). FURTHER CORRECTION (2026-09-03, AD-0070): that surviving half is withdrawn too. AD-0070 rules that CI here means a committed recipe run on an observing host with the native exit status recorded -- not a hosted service, which will never exist. The bound IS guarded: the sentinel runs in the default lane, so `scripts/release-gate.sh`'s test lanes execute it on every recorded run. Nothing about it is waiting on `1340e934`. -->
- [x] The duplicate-member tar regression from `2a6e3153` still passes
  <!-- Ticked 2026-08-17: `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests duplicate_path -- --test-threads=4` — 4 passed, 0 failed, CARGO_EXIT=0. The named regression is `integration::digest_duplicate_path::duplicate_path_tar_digests_both_payloads_distinctly`, which builds a `tar -cf` + `tar -rf` duplicate member with distinct payloads and a control where both occurrences are identical, and asserts the two digests differ. The other three are the AE-2 ZIP lane in digest_ae2_duplicate_path.rs, which covers the ZIP side of the same id-keyed contract. -->
- [x] Cost documented on the public methods
  <!-- NOT ticked 2026-08-17 — two of three, and the gap is named rather than rounded up. `calculate_content_multiset_digest_and_size` and `calculate_manifest_digest` each carry a `# Performance` section stating that the libarchive backend now resolves CRC-less entries in a single traversal, that a compressed TAR is decompressed once rather than once per member, and that every payload is still read so `calculate_archive_crc` remains the cheap option. `calculate_manifest_summary` — the third public entry point, a thin shim over the helper — inherits the *Password* and *Truncated entries* notes by explicit reference but has no `# Performance` heading and no pointer to one, so a caller reading only the shim learns nothing about cost. That is Required Action 3's remainder. src/inspection.rs was not in this pass's file ownership; reported to the parent rather than edited. TICKED 2026-08-17 (ticgit 5c597517): `calculate_manifest_summary` now carries its own `# Performance` section, stating that the call is not metadata-only, that CRC-less formats decompress every payload, that OI-0001-009 made that a single traversal so a compressed TAR is decompressed once rather than once per member, that it is still a full read, and pointing at `calculate_archive_crc` for the cheap path. All three public entry points now document cost. RE-READ 2026-10-09 (ticgit `d8f6b11a`): the tick still holds for the three methods it names — `calculate_manifest_digest`, `calculate_content_multiset_digest_and_size` and `calculate_manifest_summary` in `src/archive/facade.rs` each still carry a `# Performance` section naming the single traversal and pointing at `calculate_archive_crc` for the cheap path. Recording the surface shift beneath the tick rather than leaving it to be re-derived as evidence the tick lied: `v2-api` is enabled by default since 2026-09-03 (src/lib.rs) and `a4c51db` deprecated the facade methods in favour of `v2::ReadArchive`, whose methods are one-line mirrors in `src/archive/mode_split.rs`. Two of the three link into the sections above with a "mirrors [`Archive::…`]" reference; `ReadArchive::calculate_manifest_digest` reads only "Compute the archive's content-multiset digest." and links nowhere, so it inherits none of the facade's notes — cost, AE-2 password, truncation. That is v2 doc parity (the OI-0076-004 lineage) on a surface this box never named, not Required Action 3's remainder, and the methods it would point at are still public; reported to this pass's parent rather than filed here. -->

Additional verification performed for the resolution, beyond the criteria above:

- [x] The one-pass route and the per-entry fallback produce the same digest
  <!-- Verified 2026-08-17 by reading the code rather than by a differential test, and stated as such: `calculate_content_multiset_digest_and_size` consults `resolved.get(&entry.id)` first and calls `entry_crc32_for_digest` for anything the pass did not cover, and both routes compute the CRC through the same `crc32_of_bounded_payload` helper with the same declared-size bound — so DCR-011's truncation verdict and diagnostics are shared, not reimplemented. No test pins the equality of the two routes on one archive; a backend that gained a buggy one-pass walk would not be caught by the suite. -->
- [x] The resolution does not reintroduce the OI-0076-002 aliasing
  <!-- Verified 2026-08-17: `resolve_crc32_single_pass` keys its map on `e.id`, collects the target ids into a `HashSet`, and returns an empty map — abandoning the one-pass route entirely — if the set is smaller than the target vector, rather than letting one slot absorb two payloads. Exercised end to end by `duplicate_path_tar_digests_both_payloads_distinctly` and by `ae2_duplicate_path_digest_tracks_the_shadowed_payload`, both passing in the run recorded above. -->
- [x] `cargo check --all-features --lib` is clean of dead-code warnings for the new surface
  <!-- Verified 2026-08-17: exit 0, and no `never used` warning of any kind. The only warnings in its output are `-Wnontrivial-memcall` from the vendored UnRAR C++ sources, which are not rustc diagnostics. Recorded because the falsified claim this pass corrects rested on exactly this command reporting the opposite. -->

### Related

- ticgit `2a6e3153` (closed: resolved) — built the id-based streaming this rewrite must not break
- ticgit `82bf8fd4` — the implementation ticket for this resolution; **closed: resolved**
  <!-- Corrected 2026-10-09 (ticgit `d8f6b11a`): this read "**still open**". `ti show 82bf8fd4`
  prints `Status: closed` / `State: resolved`, and the ticket's last comment is "Fixed and closed
  2026-08-17 (OI-0001-009 / R0001-0051)" — the same day this entry was written, so the line was
  overtaken within hours rather than wrong when written. -->
- MADR-0001 — listing stays metadata-only, which is why the CRCs must be computed on demand at all
- DCR-011 — the exact/ceiling payload bound the one-pass walk reuses unchanged
- DCR-012 — dropped the per-path ordinal, which is why this rewrite had to stay id-keyed
- OI-0001-008 (RESOLVED 2026-08-17) — the encoding half of the same API

---

## OI-0076-005: Encapsulate public-field structs (v0.4)

- **Source:** R0076-0003, 0082 (Review 0076), R0076-0095 partial
- **Date:** 2026-05-01
- **Decision:** ACCEPT (Phase 2 routing — auto mode default, deferred to v0.4 deprecation cycle)
- **Status:** RESOLVED 2026-09-10 — both halves are complete. `ExtractionLimits` was first
  (R0081 I1, 2026-07-22); the `#[non_exhaustive]` half finished 2026-08-29 / 2026-09-01; the
  accessor prerequisite and then the field demotion landed 2026-09-10 under ticgit `c1296744`.
  All eight structs in scope carry non-`pub` fields, proved from outside the crate by
  `scripts/encapsulation-probe.sh`. See the two 2026-09-10 updates below.
  **Amended 2026-10-09 (ticgit `d8f6b11a`):** the API work above is resolved and both verification
  boxes now tick, but this entry is **not discharged** — the `write-diataxis-manual` sync it created
  remains open, and the live register it names as that work's owner no longer holds it. See
  the 2026-10-09 update below.
  **Discharged 2026-10-15 (ticgit `1e6360b0`, `3783d441`):** the manual debt that amendment held
  open is paid, and a committed gate lane now holds it. See the 2026-10-15 update below. Moved
  to the archive the same day.

### Problem

`ExtractionLimits` (R0076-0003) and `ArchiveEntry` (R0076-0082) expose
every field as public mutable. Validators have invariants that public
field assignment can bypass: `ArchiveEntry::permissions` should not
contain file-type bits, directories should not have sizes,
`ExtractionLimits::max_compression_ratio` should be finite and
positive (the R0076-0001 inline fix added a runtime guard but does not
prevent invalid construction).

`CompressionOptions` (R0076-0095) overlaps: format-specific builders
(`ZipCompressionOptions`, etc.) already exist as the recommended path,
but the flat-bag `CompressionOptions` remains struct-literal-compatible
for v0.3.

### Impact

Future invariants added by builders/setters can be bypassed by struct
literal updates. Adding a field is a source-breaking change for every
struct-literal initialiser in the wild.

### Required Actions

1. Define a private-fields + builder API for `ExtractionLimits` with
   validation in setters. Deprecate public-field access paths.
2. Promote `ArchiveEntryBuilder` (already shipped, R0075-0078) to the
   primary construction path; deprecate `ArchiveEntry::new` /
   `directory` and demote public fields to `pub(crate)` in v0.4.
3. Decide CompressionOptions deprecation timeline alongside the
   format-specific builders — coordinate with v0.4 cut.

### Verification

- [x] `ExtractionLimits::builder` is the documented primary API (R0081 I1) — public fields removed outright (pre-1.0), not `#[deprecated]`
- [x] `ArchiveEntry::new` / `directory` carry `#[deprecated]`
  <!-- Ticked 2026-09-01, verified by reading `src/entry.rs` rather than inferred from a closing report: `ArchiveEntry::new`, `ArchiveEntry::directory` and `ArchiveEntry::symlink` all carry `#[deprecated(since = "0.5.0", …)]`, each note naming its builder replacement (`file(..).build()`, `dir_at(..).build()`, `symlink_at(..).build()`) and the 0.6.0 removal. The 2026-08-21 note above ("still unticked, item 2 untouched") was true when written and is superseded. The rest of item 2 — demoting `ArchiveEntry`'s public fields to `pub(crate)` — is NOT done; what landed instead is `#[non_exhaustive]` on the struct, which closes external construction and exhaustive matching while leaving the fields `pub` and assignable. That is a different guarantee (field-addition freedom, not invariant enforcement) and is recorded as such in the 2026-09-01 Progress section below. OI-0001-005 (ticgit deff990a) still owns the entry-kind invariant half. -->
- [x] `CompressionOptions` deprecation pathway documented
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a), from `src/options.rs` rather than from a closing report: the type carries an `# Encapsulation timeline (OI-0076-005)` doc block whose last stage reads "**0.6.0** — [`Self::new`] is removed; construct through [`Self::for_writable`], [`Self::try_new`], or a typed builder", and `CompressionOptions::new` carries its own `# Deprecation timeline (OI-0076-005)` block — 0.4.x un-attributed, 0.5.0 attributed, 0.6.0 removed — plus `#[deprecated(since = "0.5.0", note = "… Removed in 0.6.0.")]`. Required Action 3's decision is made and written down, and it is not "deprecate the bag": the flat `CompressionOptions` stays, its loose constructor is scheduled out, and the typed builders are "deliberately left alone" because every method on a builder is a setter and nothing competes for a name there. The comment below was true the day it was written — the attribute landed 2026-08-22 in `01e65bd`, the following day. -->
  <!-- Deliberately unticked 2026-08-21: partly satisfied, and the tick would overstate it. What landed (ticgit 165103b8) is a documented pathway for the *loose libarchive constructor* and for the *7z-style password setter*: `LibarchiveCompressionOptions::new` and `CompressionOptions::password` are both `#[deprecated(since = "0.4.0")]` with notes naming the replacement (`for_writable` / `try_new`) or the condition that lifts the deprecation (OI-0081-006). The flat-bag `CompressionOptions` itself is NOT deprecated and no timeline for it is recorded — `CompressionOptions::new` is the ordinary construction path for ZIP and 7z creation and carries no attribute. Item 3's decision, "the deprecation timeline alongside the format-specific builders", is therefore still unmade. -->
- [x] Internal call sites migrated to builders
  <!-- Ticked 2026-10-09 (ticgit d8f6b11a): the `ArchiveEntry` axis the comment below calls untouched landed 2026-08-22 in `01e65bd` — 187 sites, of which 48 entry constructions moved to `ArchiveEntry::file(path, id).build()`, 132 literal formats to `CompressionOptions::for_writable` and 7 computed ones to `::try_new`. Re-derived from the tree rather than taken from that commit message: `ArchiveEntry::new(` and `ArchiveEntry::directory(` appear nowhere under `src/`, `tests/`, `examples/` or `benches/`, and the one `ArchiveEntry::symlink(` left is the equivalence test `deprecated_symlink_constructor_matches_symlink_at` in `src/entry.rs`. Four loose-constructor call sites remain and all four are the kept-with-a-reason shape this box's own comment below already accepts — `WritableFormat` cannot express `Iso` or `Rar`, so migrating would delete the test's subject: `src/options/writable_format.rs`, `src/options.rs`, `tests/integration/creation.rs` and `tests/integration/compression_builder_split.rs`, each `#[allow(deprecated)]` with the reason written above it. What this tick does NOT claim: in-crate field-by-field construction stays, by the decision recorded in the 2026-09-10 second update — the backend parse paths finish through `pub(crate) build_unchecked()`, and `make_entry` in `src/extraction/tests.rs` is still a struct literal. -->
  <!-- Deliberately unticked 2026-08-21: satisfied for the typed-options work, not for this entry's scope. Three in-crate callers of the deprecated loose libarchive constructor were migrated to `for_writable`, and two are kept on the loose path with recorded reasons rather than by oversight (one because `WritableFormat` cannot express `Rar`, so migrating the test would delete its subject; one to pin the loose path's back-compat behaviour). That is the CompressionOptions axis. The `ArchiveEntry` axis of this box is untouched, so the box stays open with the item it belongs to. -->

### Progress (2026-07-22, R0081 I1)

`ExtractionLimits` is done. Its fields are now private behind
`ExtractionLimits::builder()` (`ExtractionLimitsBuilder`); the raw `f64`
compression ratio and `f64::MAX` / `u64::MAX` sentinels are gone,
replaced by the typed `Cap` (`Limited(u64)` / `Unlimited`) and the exact
rational `CompressionRatio` (integer `u128` cross-multiplication). This
resolves the Problem statement's specific concern that
`max_compression_ratio` "should be finite and positive ... but [runtime
guard] does not prevent invalid construction" — an invalid ratio is now
unconstructible (`CompressionRatio::new` rejects zero operands). The SFX
ceiling (AD 0040) and `reject_unsafe_paths` (AD 0066) were folded in as
first-class validated fields at the same time. All in-crate callers,
tests, and examples were migrated to the builder / accessors.

Because this is pre-1.0, the old public fields were removed rather than
`#[deprecated]` — the deprecation-cycle framing in the Required Actions
does not apply to `ExtractionLimits`. `ArchiveEntry` (item 2) and
`CompressionOptions` (item 3) remain open.

### Progress (2026-08-21) — the two folded-in `ExtractionLimits` fields now do something

Bookkeeping, because the Progress note above records these two as "folded in as first-class
validated fields" and a reader could take that to mean they were *enforced*. They were validated and
stored; neither was read. Both are now wired, which does not advance items 2 or 3 but does remove the
worst reading of this entry — a security setter that accepts a value and ignores it.

* **`max_sfx_payload_size`** (ticgit `1dfb92d6`, closed). The real gate in `stage_sfx_payload`
  compared against a `pub(crate)` alias of the default constant, so the default happened to agree
  and only a caller who *lowered* the cap was betrayed, silently. The ceiling is now a parameter,
  and three additive entry points — `open_sfx_with_limits`, `open_with_sfx_progress_and_limits`,
  `open_at_offset_with_limits` — source it from the caller's `ExtractionLimits`. The three
  limits-free entry points keep today's default, so nothing breaks, and
  `default_sfx_cap_matches_extraction_limits_default` pins the default and the alias together. The
  plumbing question this entry's sibling register framed as "signature change across the SFX
  surface" was answered additively.
* **`reject_unsafe_paths`** (ticgit `0d98ed8c`, closed). AD 0066 had specified the behaviour down to
  the error, and this is that implementation: `check_entry_paths_safe` is the gate where the flag
  binds, running one pass over the entries about to be materialized *before* a destination directory
  is created or a byte is decoded, and reporting the offending name rather than a laundered one.
  Default `false` returns `Ok(())` immediately, so the AD 0066 lossy-repair baseline pays nothing
  and behaves exactly as before.

### Progress (2026-08-29 and 2026-09-01) — the `#[non_exhaustive]` half is complete

Recorded here because this ledger was silent on both landings and a reader would otherwise take the
entry to be where it was in August.

**2026-08-29 — five structs.** `CompressionOptions`, `ModificationOptions`, `ValidationReport`,
`ResultWithWarnings<T>` and `StreamChecksum` gained `#[non_exhaustive]`, joining `ArchiveEntry`. No
new constructor was added for any of them, because none was missing. Nothing under `src/` needed an
edit — the attribute never restricts the defining crate.

**2026-09-01 — `ExtractionOptions`, the sixth, and the one deliberately split out of that group.**
It was the largest migration of the six on its own: 9 public fields, and the one type where
`..Default::default()` was the idiomatic in-tree spelling. It now carries the attribute and, unlike
the other five, gained a constructor because it needed one:

* `ExtractionOptions::new(destination)` — the documented defaults with `destination` filled in.
* Consuming setters chaining off it, in the style of the pre-existing `.password(…)`:
  `.overwrite(bool)`, `.preserve_permissions(bool)`, `.preserve_times(bool)`, `.verify_crc32(bool)`,
  `.limits(ExtractionLimits)`, `.filter(…)` and `.progress(…)`. The last two box internally, so a
  caller passes the closure or the callback itself.
* `Default` is untouched: a bare `ExtractionOptions::default()` still compiles outside the crate,
  with `destination` at `PathBuf::from(".")`. Only the literal form is gone — including
  `..Default::default()`, which `E0639` refuses by syntax whatever the base expression is, so the
  functional-update form is not an escape hatch.
* Two shapes stay field assignment and no setter is owed for either: an already-boxed
  `Box<dyn ProgressCallback>`, which does not satisfy `impl ProgressCallback` because the trait has
  no impl for the box, and clearing an `Option` back to `None`.

**What this does and does not settle.** It buys field-addition freedom on all seven structs and
nothing else: the fields stay `pub` and assignable, so no invariant is enforced by the attribute.
The Problem statement's concern about bypassable invariants is answered for `ExtractionLimits`
(private fields since R0081 I1) and for the entry-kind invariants only insofar as `build_checked`
exists; it is not answered by `#[non_exhaustive]`. Required Action 3 — the `CompressionOptions`
deprecation/demotion timeline — is still unmade, and still blocked on the same missing
`level`/`progress` setter pair, so this entry stays OPEN for it.

**Downstream debt this created, tracked in `docs/backlog.md` under the same id:** the `manual/`
bundle's `--ignored` snippet lane now has eight red fences, its allowlist escape hatch is closed by
three separate floors in `tests/manual_snippets.rs`, and two reference pages state the opposite of
what the code now does. That is a `write-diataxis-manual` sync job, not a hand-edit — editing a page
body invalidates its `synced_hash`.

### Update (2026-09-02) — the residual is re-homed to ticgit `c1296744`; nothing is owed by the owner

Recorded because `docs/backlog.md`'s copy of this entry was discharged on 2026-09-02 as a stale
premise, and an entry that stays OPEN here while leaving the backlog needs to say where its work
went. This entry's own status is unchanged in substance: the `#[non_exhaustive]` half is complete and
the field-demotion half is not.

What changed is that the demotion half is no longer waiting on a decision from this register. Ticket
`c1296744`, filed 2026-09-01, owns it and is the fuller record — it carries acceptance criteria,
scope, out-of-scope and verification commands this entry does not, and it fixes the accessor shape
that Required Action 3 was written to collect: bare name for `Copy` values, `_ref` for references,
`has_` for boxed callbacks. The ordering constraint that made demotion impossible is stated there
too and is real in the tree: `CompressionOptions` has read accessors (`format`, `level`,
`split_size`, `password_ref`, `has_progress`) but **no** `level` or `progress` setter, so demoting
the fields today would strand both. The setters come first; the demotion follows.

One half of this entry is not API work at all and is filed where it can actually be done. Seven
English manual pages still hold `ExtractionOptions { … }` struct literals, and two reference pages
are false rather than merely stale against the tree — `options-and-defaults.md` states "All fields
are public and the struct is not `#[non_exhaustive]`", and `public-api-surface.md` states "Nine
public types are marked `#[non_exhaustive]`" against 30-plus. `manual/` is a one-way generated
bundle, so those corrections must ride a `write-diataxis-manual` sync run rather than be
hand-patched. Worth knowing before that sync is scheduled: the snippet lane has headroom but not
much — `tests/fixtures/manual/unmarked_fragments.txt` holds 32 entries against a
`MAX_UNMARKED_FRAGMENTS` of 34, so absorbing six more red fences would breach it, and the
allowlisted-block and minimum-checked-snippet ceilings close the other two escapes. The sync has to
fix the pages, not silence the lane.

### Update (2026-09-10) — the accessor half is done; only the demotion is left

The ordering constraint the 2026-09-02 update stated is discharged. `ExtractionOptions` has one read
accessor per field — `destination_ref`, `password_ref`, `overwrite`, `preserve_permissions`,
`preserve_times`, `verify_crc32`, `limits_ref`, `has_filter`, `has_progress` — and
`CompressionOptions` has the `with_level` / `with_progress` pair it was missing. Nothing is stranded
by demotion now.

**The accessor shape Required Action 3 collects cost a rename, and the reason is worth recording
because it is a property of the convention rather than an accident.** Getter and setter compete for
one name. `CompressionOptions::level` was already a getter, so that type's level setter could never
be `level`; `ExtractionOptions::overwrite` was already a setter, so that type's getter could never be
`overwrite`. One half had to move, and it was the setters: the getters are the half already released
on `CompressionOptions` and the half every external reader uses once the fields are non-`pub`.
`ExtractionOptions`' eight setters are now `with_`-prefixed. They landed after 0.4.0 was tagged, so
no released spelling changed. `CompressionOptions::password` keeps its bare name deliberately — it is
deprecated with no removal version (MADR-0027 / OI-0081-006), and renaming a spelling callers are
being told not to use buys nothing.

**The 2026-09-01 note above says two shapes "stay field assignment and no setter is owed for
either". That is withdrawn.** It was written while the fields were staying `pub`; under the demotion
it would have meant deleting two capabilities outright. Moving an already-boxed
`Box<dyn ProgressCallback>` and clearing one back to `None` both go through
`with_boxed_progress(Option<Box<dyn ProgressCallback>>)`, and the filter equivalent is
`with_boxed_filter(Option<EntryFilter>)`.

Also decided and recorded here because the ticket asks for it explicitly: **neither boxed callback
gets an accessor beyond presence.** `&Box<dyn …>` cannot call the trait's `&mut self` method and is
useless; `&mut` would let a caller drive the callback outside any extraction, so a progress report
could describe bytes nobody moved; and `take`/`into_inner` would leave the options value silently no
longer reporting — the exact failure the removed `Clone` impl caused (R0070-0068), through a
different door. `has_filter` / `has_progress` are the whole surface.

**Still open, and now unblocked:** the fields themselves. That is the remaining half of ticgit
`c1296744`, along with the entry-kind invariants folded into it from OI-0001-005.

One line of new manual drift from this change, on top of the debt the 2026-09-02 update already
records: the `with_` rename invalidates the `ExtractionOptions` setter spellings in the manual
bundle's snippets as well as its struct literals. Same sync job, same reason it is not hand-patched.

### Update (2026-09-10, second) — RESOLVED: the fields are demoted

All eight types now carry non-`pub` fields: `ArchiveEntry`, `FileAttributes`, `ExtractionOptions`,
`CompressionOptions`, `ModificationOptions`, `ValidationReport`, `ResultWithWarnings<T>` and
`StreamChecksum`. Every field has an accessor of the same name, and every field a caller can
legitimately set has a setter, so nothing that was reachable stopped being reachable.

**The visibility is `pub(crate)`, and the reason is worth stating because the ticket's scope note
assumed private.** What this entry is about is what a *caller* can assemble — the attribute half
stopped struct-literal construction and stopped nothing else, so `opts.format = …` could still turn
a validated value into a rejected one from outside the crate. `pub(crate)` closes exactly that.
Inside the crate the backends must fill a listing entry field by field from an archive's own
metadata; making the fields private would route every internal write through a consuming setter and
buy no guarantee a caller can observe. The ticket expected the in-crate call sites to be "the bulk
of the work" — under `pub(crate)` they are not, and the bulk landed instead in `tests/` and
`examples/`, which *are* external crates and did have to move (about 500 sites, all named by the
compiler).

**The cost of that choice, paid rather than hidden:** no target inside this package can distinguish
`pub(crate)` from `pub`, so the crate's own suite cannot prove the demotion is real.
`scripts/encapsulation-probe.sh` compiles a throwaway crate that depends on this one and asserts
each probe is rejected with `E0616`, plus one `E0639` probe so that a change which dropped the
attribute while keeping the visibility would still be caught. It is not a cargo test target: it
builds a second package and a build that is supposed to fail.

**Out of scope and unchanged**, as recorded on `479aa5`: `RARHeaderDataEx` and
`RAROpenArchiveDataEx` mirror a C ABI and stay open literals. `ExtractionLimits` was already
encapsulated behind a validating builder (Innovation I1).

**This entry closes.** Its remaining half was the demotion; the accessor prerequisite closed earlier
today and the manual-sync debt it created is tracked in `docs/backlog.md` and is a
`write-diataxis-manual` job, not an API one.

### Update (2026-10-09) — both boxes tick; the residual's pointer does not resolve

The two boxes 2026-08-21 left open are ticked above, each comment naming what was read. Nothing in
the API half of this entry is owed: `CompressionOptions::new` is `#[deprecated(since = "0.5.0")]`
with a 0.6.0 removal, the `ArchiveEntry` constructor migration landed 2026-08-22 in `01e65bd`, and
all eight structs parse out at zero `pub` fields.

What keeps this entry live is the third discharge condition, not a box. The sentence immediately
above says the manual-sync debt "is tracked in `docs/backlog.md`"; it is not. The entry it names was
discharged to `docs/backlog-archive.md` on 2026-09-10, and that discharge note reads "**Residual:**
none owed by this entry. The `manual/` bundle's snippets go stale against the renamed setters and the
removed field access; that is a `write-diataxis-manual` sync job, recorded on OI-0076-005 and not
hand-patchable." Each register hands the work to the other. `ti list --all --search OI-0076-005`
returns no open ticket that owns it — `c1296744`, `479aa5b8` and `deff990a` are all closed, and
`9af70b15` is open but scoped to `docs/API_REFERENCE.md`, which is a different document and has its
own filing.

The debt itself is unchanged, re-checked in the bundle today.
`manual/reference/user/en/options-and-defaults.md` still says "All fields are public and the struct
is not `#[non_exhaustive]`", now false on both halves;
`manual/reference/user/en/public-api-surface.md` still says "Nine public types are marked
`#[non_exhaustive]`"; and seven English pages under `manual/how-to/user/en/` and
`manual/tutorials/user/en/` still show `ExtractionOptions { … }` struct literals that no longer
compile outside the crate. The snippet lane's headroom is exactly what the 2026-09-02 update
measured and no more — `tests/fixtures/manual/unmarked_fragments.txt` holds 32 entries against
`MAX_UNMARKED_FRAGMENTS = 34` in `tests/manual_snippets.rs` — so the sync has to fix the pages
rather than widen the allowlist.

This entry becomes archive-eligible the moment that sync has a live owner. It is not API work and it
is not hand-patchable, so what is owed is the filing decision, not the edit.

### Update (2026-10-15) — the manual debt is paid, and a gate lane holds it

The three corrections the 2026-10-09 update listed are made. They were applied by hand, English
pages only, by the 2026-10-10 drift sweep (ticgit `1e6360b0`, `3783d441`), not by a
`write-diataxis-manual` run. Each was re-checked in the tree today:

- `manual/reference/user/en/options-and-defaults.md` now says `ExtractionOptions`,
  `CompressionOptions` and `ModificationOptions` are `#[non_exhaustive]` with `pub(crate)` fields,
  and documents their constructors, setters and accessors (`01369f6`).
- `manual/reference/user/en/public-api-surface.md` now lists every `#[non_exhaustive]` type by
  module, with the grep that re-derives the list, in place of "Nine public types" (`1e40e3f`).
- The struct literals are gone from the tutorials (`56af324`) and the how-to recipes (`09fd298`):
  `git grep -nE '(ExtractionOptions|CompressionOptions|ModificationOptions) \{' -- 'manual/**/en/*.md'`
  returns nothing.

What makes this hold beyond one cleanup is that the snippet lane this entry kept pointing at now
runs in a committed command. `scripts/release-gate.sh` lane L5b `manual-snippets` (`f6f72ee`)
builds the crate and type-checks every `rust` fence in `manual/`, so the next demotion or rename
that breaks a documented snippet fails the gate. The lane had been checking a stale crate. The
test compiles against the rlib `cargo build` leaves in the profile directory, and `cargo test`
never refreshes that copy. It now refuses a stale one. The allowlist shrank instead of growing:
30 rows against `MAX_UNMARKED_FRAGMENTS`, which is now 32 (`0bd4e54`).

Two things this entry does not own, so that nobody reads them as its residue:

- The edited pages' frontmatter `synced_hash` no longer matches their bodies. That is true of
  most of the bundle, belongs to the manual sync ritual, and is what the `#[ignore]`d
  `strict_bundle_is_in_sync` in `tests/manual_conformance.rs` reports. It is not encapsulation
  debt.
- The same drift in `docs/` has its own tickets: `afff68e3` (`docs/API_REFERENCE.md`),
  `9af70b15` (`CompressionOptions::split_size` in the same file) and `595ea346`
  (`docs/USER_MANUAL.md`, `docs/GETTING_STARTED.md`).

### Related

- R0075-0078 / R0075-0081 (builder + format-specific options shipped)
- AD 0053 (Group D architectural pass)

## OI-0001-005: `ArchiveEntryBuilder` can construct entries that violate entry-kind invariants

- **Source:** R0001-0043 (Review 0001)
- **Date:** 2026-08-09
- **Decision:** ACCEPT (user-routed `track`, Phase 2)
- **Status:** RESOLVED 2026-09-10 — builder checks in 4726550 and field demotion in db66e9f (ticgit `c1296744`); discharge verified 2026-10-19 under ticgit `67219932`.

### Problem

Every setter on `ArchiveEntryBuilder` is available for every entry kind, and `build` performs no
validation or normalisation. The advertised builder API will therefore hand back a `Directory`
carrying a payload size and a CRC32, or a regular `File` carrying a link target. The one invariant
the builder does enforce is the `permissions & !0o7777 == 0` mask (R0075-0079).

### Impact

The builder was introduced to make well-formed entries easy to construct. Downstream code that
pattern-matches on `entry_type` and then trusts the kind-appropriate fields can be handed a
contradiction by a caller who did nothing unusual.

### Required Actions

1. Choose the shape: kind-specific builders (`file()`, `directory()`, `symlink()` entry points, each
   exposing only its legal setters) or a fallible `build() -> Result<ArchiveEntry>` that enforces
   size / link-target / CRC invariants per kind.
2. Land it with its two siblings rather than alone — this is the same "make the type system carry
   the invariant" work as OI-0076-005 and OI-0081-002, and three separate passes over the same
   public surface is three separate breaking changes.
   <!-- Overtaken in part, 2026-09-01: OI-0076-005's `#[non_exhaustive]` half has now landed on its
   own, in two passes (five structs 2026-08-29, `ExtractionOptions` 2026-09-01), so the "land it
   together" advice can no longer be followed for that axis. The cost this action was trying to
   avoid is not fully incurred, though: `#[non_exhaustive]` closes external construction without
   touching field visibility or adding any invariant, so the *field-demotion* break this item cares
   about is still unspent and can still ride one pass with OI-0081-002. Re-read this action as
   "land the demotion together", not "land the attribute together". -->
3. Public API change: v0.4.

### Update (2026-09-02) — the blocker is dead, most of the work landed additively, one invariant is missing

Three separate things, kept apart because they have different consequences.

**The blocker no longer exists.** Required Action 3 says "Public API change: v0.4", and the
corresponding `docs/backlog.md` entry recorded "the v0.4 breaking-change window" as its blocker.
That window closed: 0.4.0 released 2026-08-17. The 0.5.0 window is open and in use — `CHANGELOG.md`'s
`[Unreleased]` section opens "This will be 0.5.0, and the bump is forced", `Cargo.toml` is still at
0.4.0, and five breaking commits landed into that window on 2026-09-01/02. This item was waiting for
a window that had closed while missing one that is open.

**Required Action 2 can no longer be followed, and by events rather than by argument.** Its
2026-09-01 comment already recorded half of this. The other half: OI-0081-002 / ticgit `165103b8`
closed 2026-08-21 and OI-0076-005 / ticgit `479aa5b8` closed 2026-09-01, both without the builder.
"Land it with its two siblings" is not a plan that can still be executed; the live question is
whether the remainder folds into ticket `c1296744`, which is already scheduled to take a breaking
pass over `src/entry.rs`, or takes a pass of its own — which would be the third separate pass over
this surface, the exact outcome Action 2 was written to prevent.

**Most of Required Action 1 landed additively.** `src/entry.rs` defines `build_checked()` backed by
`entry_kind_violation`, enforcing: no empty path; a `Directory` carries no size, compressed size or
link target; `Symlink` and `HardLink` must carry a link target; a `File` carries none. The
kind-specific entry points the action's first option describes exist too — `file`, `dir_at`,
`symlink_at`, `hardlink_at`, each with a fallible `try_*` form — and `CHANGELOG.md` already
advertises `.build_checked()` as the migration. Five unit tests pin the rejections.

The Verification boxes below stay **unticked**, and the reason is the difference between "rejected"
and "unconstructible". Plain `build()` is still infallible and still unchecked behind roughly 101
call sites, so a directory with a payload size remains constructible by the default path; and
`entry_kind_violation` never inspects `crc32`, so `dir_at(..).crc32(x).build_checked()` succeeds
today — the CRC half of Required Action 1 is genuinely missing, not merely unmigrated. A tick that
overstates is worse than an open box.

### Update (2026-09-10) — Required Action 1 is complete; `build()` is the checked path

The owner ruled on 2026-09-05: `ArchiveEntryBuilder::build()` becomes fallible. It does, and the
interim `build_checked()` is gone — it was the same method under a second name, added and removed
inside the same unreleased window, so no shipped spelling changed.

`entry_kind_violation` now also refuses a `crc32` on a `Directory`, which was the one rule the
2026-09-02 update recorded as genuinely missing rather than merely unmigrated. **Scoped to
`Directory` deliberately, and this is narrower than "a checksum belongs only on a file":** ZIP stores
a symlink's target as the entry's content and records a real CRC32 over those bytes, so refusing one
on a `Symlink` would reject a faithful description of an ordinary archive. Hard links carry no
payload in the formats read here, but nothing is bought by refusing a checksum a caller has and a
valid entry is lost if some format does carry one.

**What is *not* checked, stated so the tick above is not read as more than it is.** The backends do
not finish through `build()`. Each constructs `ArchiveEntry::file(path, 0)` and then overwrites
`entry_type`, `size`, `link_target` and the rest from the archive's own metadata, so validating the
half-built `File` would assert nothing about the entry that ships. They finish through a
`pub(crate) build_unchecked()` instead. Validating the *finished* listing entry would be wrong, not
merely expensive: TAR writes directory members with an explicit zero size, so a faithful listing of
one carries `size: Some(0)` and the Directory rule would refuse it. Refusing to surface an entry
because the archive disagrees with a builder invariant hides data rather than protecting anyone. The
invariant is about entries this crate is asked to *construct*; `pub(crate)` is what makes "reachable
inside the crate" and "reachable by a caller" different answers.

The third box stays unticked and is not this ticket's to tick: in-crate call sites moved because the
signature forced them to, but `ArchiveEntry`'s fields are still `pub`, so field assignment is still
the shape a caller reaches for. That closes with the field demotion — the rest of ticgit
`c1296744`.

### Verification

- [x] A directory with a payload size is unconstructible or rejected
  <!-- Ticked 2026-09-10. build() is fallible and is the only public finish; entry_kind_violation refuses a Directory carrying size, compressed_size, crc32 or link_target. The crc32 half, missing on 2026-09-02, is covered by build_rejects_a_directory_carrying_a_crc32 in src/entry.rs, and build_allows_a_crc32_on_every_kind_that_can_have_a_payload pins the deliberate scope. -->
- [x] A file with a link target is unconstructible or rejected
  <!-- Ticked 2026-09-10. Same reason: the rejection was already in entry_kind_violation, and what was missing was that the default finish did not consult it. It does now. -->
- [x] Existing `ArchiveEntryBuilder` call sites migrated
  <!-- Ticked 2026-10-19. Read every ArchiveEntry field as pub(crate), the 0.5.0 deprecations on new/directory/symlink, and the deliberate in-crate build_unchecked exception described in the 2026-09-10 update. scripts/encapsulation-probe.sh exited 0: its valid consumer compiled and all 15 E0616/E0639 probes were rejected as expected, including path reads, entry_type/crc32 writes and a struct literal. The fresh ZIP dependency/setup prerequisite was repaired under ticgit f008ed5a; no failed setup run is counted as visibility evidence. -->
  <!-- Still unticked 2026-09-10, and deliberately. The .build() call sites moved because the return type forced them to, but "migrated" here means construction stops going through field assignment, and ArchiveEntry's fields are still pub. This box moves with the field demotion in ticgit c1296744. -->

### Related

- OI-0076-005 (OPEN) — encapsulate public-field structs, v0.4. Its `#[non_exhaustive]` half is
  complete as of 2026-09-01 (`ExtractionOptions` was the last), so what it still shares with this
  entry is the *field-demotion* half, not the attribute.
- OI-0081-002 (RESOLVED 2026-08-21) — typed compression-option builder invariants; ticgit `165103b8`, closed without the entry-kind builder work this item still owns
- R0075-0078 — the builder's introduction

---

## OI-0075-004: API ergonomics & SFX/RAR internals — v0.4 backlog

- **Source:** R0075-0003, R0075-0031, R0075-0032, R0075-0034, R0075-0039, R0075-0061, R0075-0062, R0075-0071, R0075-0078, R0075-0079, R0075-0080, R0075-0081, R0075-0083, R0075-0084 (Review 0075)
- **Date:** 2026-04-29
- **Decision:** ACCEPT (Phase 2 D-H — "Fix them. Can change API, if it is ideal")
- **Status:** RESOLVED — small inline fixes done in Review 0075 (R0075-0050 attributes, R0075-0060 RAR test skip, R0075-0069 shebang, R0075-0070 ZIP local header, R0075-0072 is_confirmed structural). Phase 3 (2026-04-30): R0075-0031, R0075-0032, R0075-0034, R0075-0079. Phase 4 (2026-04-30): R0075-0003 (SFX staging progress + cancel), R0075-0061 / R0075-0062 (streaming RAR5 vint parser), R0075-0071 (SfxDetectionResult fields → pub(crate) + accessors). Phase 5 (2026-04-30): R0075-0078 (ArchiveEntryBuilder), R0075-0080 (EntryFilter→FnMut), R0075-0083 (MultipartLayout typed return), R0075-0084 (perf sentinel — fix queued behind D1 backend trait). Phase 6 (2026-04-30): R0075-0081 (per-format CompressionOptions builders). Phase 7 (2026-04-30, AD 0053 D1): `ReadBackend::extract_all(plan)` trait method; per-backend dispatch ladder retired (closes R0069-0003 in OI-0069-002). Phase 8 (2026-04-30, AD 0053 D2): `ReadArchive` + `WriteArchive` + `ModifyArchive` typed handles behind the `v2-api` cargo feature; `ModifyArchive::try_commit_changes` (R0075-0039) closes the last R0075 actionable item via a hoisted `Archive::validate_pending_commit` helper. **All 14 R0075 OI items resolved.** Remaining R0075-0084 streaming-walk perf fix is queued behind the post-D2 streaming-traversal API on the read backend. **Update 2026-08-17:** R0075-0084 is resolved — the walk landed as `ReadBackend::visit_payloads_by_listing_id` under OI-0001-009 / TicGit `82bf8fd4`, not behind the post-D2 traversal API this sentence predicted; see the R0075-0084 row and its verification box below.

### Problem

Review 0075 raised a cluster of API-shape and internals findings that
each individually have a narrow blast radius but together amount to
a v0.4 API tightening pass. They are bundled into one OI so the user
can sequence them as a batch when the v0.4 cycle opens, rather than
threading 14 separate OIs through the planning queue.

### Items

| Issue | Topic | Notes |
|---|---|---|
| R0075-0003 | SFX staging progress / cancellation | **RESOLVED 2026-04-30** — `Archive::open_with_sfx_progress(path, Option<SfxStagingProgress>)` lets callers observe (or abort) the staging copy. Returning `false` from a `with_cancel` callback surfaces `ArchiveError::Cancelled { operation: "sfx_staging" }`. `Archive::open` keeps its current shape (threads `None`). |
| R0075-0031 | Compressed-tar enum extension | **RESOLVED 2026-04-30** — Six new variants added: `TarZst` / `TarLz4` / `TarLzma` (read/extract via libarchive; create deferred to v0.4 alongside the `archive_write_add_filter_zstd/lz4/lzma` bindings) and `Zst` / `Lz4` / `Lzma` (read-only, matching the existing Gzip/Bzip2/Xz policy). Magic-byte detection now recognizes Zst (0x28 B5 2F FD) and Lz4 (0x04 22 4D 18). **Closure checked 2026-10-19:** TarZst / TarLz4 / TarLzma creation has been writable since 2026-08-04; `WritableFormat::TAR_ZST`, `TAR_LZ4` and `TAR_LZMA` are present. |
| R0075-0032 | Zip modify reader-size verification | **RESOLVED 2026-04-30** — `ZipWriter::add_file_from_reader_with_size` wraps `Read::take(size+1)` and verifies post-read length; under- and over-production both surface as typed `Format` errors. `commit_changes` now routes `EntrySource::Reader { size: Some(n) }` through this path for ZipWriter targets. |
| R0075-0034 | ZIP per-entry compression by index | **RESOLVED 2026-04-30** — `commit_changes` runs `cross_check_source_listing` before trusting the per-index compression lookup; drift between facade listing and central-directory walker surfaces as a typed `Format` error with the diverging index/path/CRC/size. Closed alongside OI-0069-002 R0069-0064. |
| R0075-0039 | `try_commit_changes(&mut self)` | **RESOLVED 2026-04-30** — `ModifyArchive::try_commit_changes(&mut self)` (under `v2-api`) runs the same dup-path namespace check + ZIP source-extras cross-check that `commit_changes` performs at its pre-write gate. On rejection the handle is unchanged; callers can fix or clear operations and retry. The shared logic is hoisted into `Archive::validate_pending_commit`, so drift between the two paths is impossible by construction. |
| R0075-0061 | RAR5 recovery record fixed prefix | **RESOLVED 2026-04-30** — `parse_rar5_recovery` now uses streaming `read_rar5_vint(&mut Read)` instead of pre-loading 50 bytes; blocks with arbitrarily-long vint fields are walked correctly. The buffer-based `decode_vint` is retired. |
| R0075-0062 | RAR5 recovery percentage heuristic | **RESOLVED 2026-04-30** — Recovery percentage scan now starts after the verified `"RR"` service-name match and inspects only the next 32 bytes (down from 64 over arbitrary header content), narrowing the false-positive window. Full spec-based extraction stays heuristic — RAR5 doesn't fix the percentage byte's offset within the service header. |
| R0075-0071 | SFX result fields public + mutable | **RESOLVED 2026-04-30** — Fields demoted to `pub(crate)`; public read access goes through `is_sfx()`, `archive_format()`, `data_offset()`, `stub_type()`, `confidence()`. External callers can no longer mutate into a contradictory state; downstream code is decoupled from the field shape. |
| R0075-0078 | `ArchiveEntry` weak invariants | **PARTIALLY RESOLVED 2026-04-30** — `ArchiveEntryBuilder` + `ArchiveEntry::file` / `dir_at` / `try_file` constructors landed. `try_file` rejects empty paths; the builder's `permissions()` setter masks off non-Unix bits. `ArchiveEntry::new` / `directory` stay non-deprecated for v0.3 (40+ internal sites would otherwise emit migration noise); v0.4 deprecates them and demotes the public fields. **RESOLVED, checked 2026-10-19:** `ArchiveEntry::new`, `directory` and `symlink` carry 0.5.0 deprecations, every entry field is `pub(crate)` (db66e9f), and `build()` is fallible (4726550). These changes belong to the unreleased 0.5.0 window, rather than the v0.4 prediction above. |
| R0075-0079 | `permissions` semantics | **RESOLVED 2026-04-30** — `ArchiveEntry::permissions` rustdoc locks the contract: `permissions & !0o7777 == 0` always holds, regardless of source archive's host platform. `tests/integration/permissions_contract.rs` pins the contract across ZIP / TAR / 7z / RAR backends. Windows-specific attributes live in `attributes.windows`. |
| R0075-0080 | `EntryFilter` requires `Fn` | **RESOLVED 2026-04-30** — `EntryFilter` is now `Box<dyn FnMut(&ArchiveEntry) -> bool + Send>`. Stateful closures work without interior-mutability shims; `Fn` closures still satisfy `FnMut` so existing call sites compile. `extract_some` / `extract_filtered` generic bounds widened to `F: FnMut`. Helper `entry_filter_from_fn` lifts plain `Fn` closures into the alias. |
| R0075-0081 | `CompressionOptions` flat bag | **RESOLVED 2026-04-30** — `ZipCompressionOptions`, `SevenZCompressionOptions`, `LibarchiveCompressionOptions` ship alongside `Archive::create_zip` / `create_seven_zip` / `create_libarchive`. Each builder surfaces only the fields the target format honours; `password` and `split_size` are absent from formats that reject them. The flat-bag `CompressionOptions` + `Archive::create` stay un-deprecated for v0.3 source-compat. **Closure checked 2026-10-19:** `CompressionOptions::new` and `Archive::create` carry 0.5.0 deprecations naming their replacements. |
| R0075-0083 | Multipart non-match singleton | **RESOLVED 2026-04-30** — `Archive::multipart_layout()` returns the typed `MultipartLayout::{Single { path }, Multi { parts }}`. Callers can no longer ignore a boolean and misinterpret a single-part archive as a one-volume set. `detect_multipart` stays for v0.3 source-compat; v0.4 will deprecate it. **Closure checked 2026-10-19:** `Archive::detect_multipart` carries a 0.5.0 deprecation naming `v2::ReadArchive::detect_multipart`. |
| R0075-0084 | Manifest digest streaming | **PARTIALLY RESOLVED 2026-04-30** — Issue acknowledged: a `#[ignore]`d perf sentinel (`tests/integration/manifest_digest_perf.rs`) builds a 1k-entry tar.gz and asserts `<= 50× baseline` ratio. The check currently fails at ~191× because libarchive reopens the archive per entry on CRC-less formats; running `cargo test -- --ignored` surfaces the limitation. Proper fix needs the streaming-walk API on the read backend and is queued behind AD 0053 D1 (backend trait abstraction). **RESOLVED 2026-08-17 (OI-0001-009 / TicGit `82bf8fd4`)** — the streaming-walk API landed as `ReadBackend::visit_payloads_by_listing_id` with a libarchive override that services every target from one handle, so the per-entry re-open is gone. The sentinel is no longer `#[ignore]`d, runs in the default lane, and passes at a measured ~2.4–2.6× against its 50× bound (was ~191×). The 2026-04-30 verdict above is kept as written; this row is its closure. |

### Verification

- [x] Per-item ADRs (or one umbrella ADR) record the chosen direction
      — closure recorded in AD 0063 (`docs/records/AD-0063-r0075-closure-and-design-positions.md`).
- [x] Each landed sub-fix references this OI in its commit message —
      RESOLVED rows above name the matching R0075 issue ID.
- [x] **R0075-0084 (Manifest digest streaming) resolved.** All other
      Group D-H items were already closed.
      <!-- Ticked 2026-08-17: the streaming-walk API this box was waiting on landed as
      `ReadBackend::visit_payloads_by_listing_id` (src/backend.rs) with the libarchive override in
      src/ffi/libarchive_wrapper/reader.rs servicing every target from a single handle via
      `BorrowedEntryReader`, driven by `Archive::resolve_crc32_single_pass`. It did NOT wait for
      AD 0053 D1 as this box predicted; it landed under OI-0001-009 / TicGit `82bf8fd4`. Verified by
      running the sentinel in the DEFAULT lane (no `--ignored`):
      `TMPDIR=/Volumes/Temp/claude cargo test --all-features --test integration_tests --
      manifest_digest_perf --test-threads=4 --nocapture` exits 0, 1 passed, printing a ~2.4× ratio
      against the 50× bound where the pre-fix behaviour measured ~191×. Also see the R0075-0084 row
      above, whose 2026-04-30 verdict is left intact with its closure appended. -->


### Related

- MADR-0027 (Encrypted archive creation reject)
- AD 0053 (Group D architectural pass — D2 split)
- AD 0058 (Feature-first footprint split)
- AD 0062 (R0069 Group A v0.3 API shaping)
- DEF-002 (Split archive creation deferral)

---


> Archived 2026-10-22. Reason: discharged — ticgit `24b6c1e6-80c1-4912-97e8-1a92f12d87c5` resolved, both verification boxes ticked; dated comments below retain earlier states.

## OI-0076-008: Misc small correctness items (residual)

- **Source:** R0076-0009, 0012, 0013, 0015, 0018, 0023, 0024, 0025, 0026, 0046, 0047, 0048, 0062, 0063, 0064, 0065, 0069, 0070, 0074, 0075, 0091, 0093 (Review 0076)
- **Date:** 2026-05-01
- **Decision:** ACCEPT (Phase 2 routing — auto mode default, residual small items deferred to keep this session bounded)
- **Status:** RESOLVED (2026-10-22); regression verification completed 2026-10-19; code resolved 2026-07-06.
- **Resolution:** ticgit:788159fe-eafa-459e-9f3e-9235e2e98b2a (regression coverage), ticgit:24b6c1e6-80c1-4912-97e8-1a92f12d87c5 (native backend matrix).
  All 22 sub-items have the test, not-applicable or moot disposition recorded below.
  The native backend matrix completed on 2026-10-22: all 21 required native scopes and
  892 selected commands exited 0 at `9bc87f6`; see the
  [verification record](../verification/2026-10-22-9bc87f6-macos.md) and its companion command ledger.
  The feature-profile repair in ticket `ca2ac0c8` is committed as `5ef0a5c`;
  all 13 native-profile Clippy checks and five focused test commands passed.
  The native record includes the isolated feature profiles as well as the
  all-features, formatting, lint, default-compile and manual-snippet prerequisites.
  Per-item disposition:
  - **0009 / 0062** — cap honoured *before* buffering via the new
    `ffi::common::read_entry_to_memory_capped` (declared > cap rejected up
    front, no over-reserve): Piz threads `max_bytes` through its memory chain
    (`extract_to_memory_with_limits`), 7z through
    `extract_to_memory_capped` + a `ReadBackend::extract_to_memory_with_limit`
    override.
  - **0012 / 0064 / 0065** — every cancellation path (extraction loop
    boundaries, mid-entry chunk copies, creation notifies) now returns the
    typed `ArchiveError::Cancelled { operation }` instead of
    `Format`/`OperationBlocked`; AD 0021 amended, `API_REFERENCE.md` updated.
    Thanks to the earlier helper consolidation this was 3 sites in
    `ffi/common.rs`, not 10 per-backend ones.
  - **0013** — `AtomicOutputFile::commit` parent-fsync failure now emits an
    `eprintln!` warning (house style; no logging dep exists) instead of
    `let _ =`. Still non-fatal per R0075-0037.
  - **0015 / 0018** — ZIP writer: `add_file_from_data_with_metadata` shares
    the chunked `write_data_chunked` notify loop; `Drop` warns on finalize
    failure (mode_split style), panic-free.
  - **0023** — investigated: `pkg-config` 0.3.32 self-emits
    `cargo:rerun-if-env-changed` for every env var it consults
    (`env_metadata: true`), so duplicating the set would force spurious
    rebuilds; documented the delegation in `build.rs` and added the one
    directly-read variable (`MAKE`).
  - **0024 / 0025 / 0026** — UnRAR vendored build: staging dir recreated
    from a clean slate; rerun-if-changed now walks sources recursively;
    `MAKE` env honoured with `make` fallback.
  - **0046 / 0047** — libarchive checksum classification centralized in
    `is_libarchive_checksum_failure` with a tested marker set;
    `copy_data` threads the caller op label (extract_all/extract_file).
  - **0048** — ZIP by-name opens resolve through the normalized
    central-directory index (`normalized_path_eq` fallback scan +
    `by_index_decrypt`), so backslash-stored entries are reachable by their
    listed name; regression test added.
  - **0063** — moot: the overflow-prone manual chunk loop was replaced by
    the shared `read_entry_to_memory_bounded` (take-bounded `read_to_end`,
    saturating length checks) during the 2026-07-05 simplify pass.
  - **0069 / 0070** — UnRAR FILETIME conversion preserves 100-ns sub-second
    precision (secs + subsec-nanos split, overflow-free); progress byte
    counter uses `saturating_add`. Three new unit tests pin the conversion.
  - **0074 / 0075** — SFX fallback failures now surface a combined
    diagnostic carrying both the original detection error and the SFX probe
    outcome, symmetrically in `Archive::open` and `Archive::open_encrypted`;
    unit tests cover both.
  - **0091** — manifest-digest streaming bounded via
    `with_hard_cap(declared size, 1 GiB fallback)` so an over-producing
    decoder errors instead of feeding unbounded bytes to the hasher.
  - **0093** — `ArchiveFormat::detect` falls back to extension detection for
    files too small to carry magic bytes (2-byte `tiny.zip` → Zip);
    normal-size precedence (magic wins) unchanged; tests updated.

  Verified: `cargo clippy --all-targets --all-features -D warnings` clean;
  full `--all-features` suite green (see also OI-0065-003 / OI-0078-001
  resolved the same day).

### Problem

Review 0076's residual small fixes are individually mechanical but
collectively significant. Grouped here so they don't get lost; each
sub-item is independently mergeable.

| Issue | Fix shape |
|---|---|
| R0076-0009 | Piz `extract_to_memory_with_max_mmap` reserves declared size before the trait-level `max_bytes` cap runs → reserve `min(declared, cap)` first |
| R0076-0012, 0064, 0065 | Cancellation returns format errors → `ArchiveError::Cancelled { operation }` (3 sites: `src/ffi/common.rs:469`, `sevenz_wrapper.rs:317`, `wrapper.rs:535/620`) |
| R0076-0013 | `AtomicOutputFile::commit` parent fsync error swallowed → `tracing::warn!` instead of `let _ =` |
| R0076-0015 | ZIP `add_file_from_data_with_metadata` not interruptible → share chunked write loop with `add_file_from_data` |
| R0076-0018 | `ZipWriter::Drop` hides finalize failures → emit warning |
| R0076-0023 | `build.rs` missing `cargo:rerun-if-env-changed` for pkg-config / libarchive override variables |
| R0076-0024 | UnRAR staging does not delete stale files → recreate / sync staging dir |
| R0076-0025 | UnRAR rerun emits only top-level files → walk recursively |
| R0076-0026 | UnRAR build hard-codes `make` → honour `MAKE` env var |
| R0076-0046 | Libarchive checksum classification stringly typed → centralize classifier with explicit tested message set |
| R0076-0047 | Libarchive `copy_data` hard-codes `EXTRACT` op → thread caller op label |
| R0076-0048 | ZIP listing/extract by-name disagree on backslash → resolve by normalized index |
| R0076-0062 | SevenZ memory reserves declared size before applying read cap → honour cap up front |
| R0076-0063 | SevenZ memory loop counter overflow → checked arithmetic |
| R0076-0069 | UnRAR FILETIME drops 100-ns precision → preserve nanos |
| R0076-0070 | UnRAR progress byte counter overflow → saturating_add |
| R0076-0074, 0075 | SFX fallback error precedence asymmetric → combined diagnostic |
| R0076-0091 | Manifest digest can stream unbounded payloads → reuse bounded stream extractor |
| R0076-0093 | Format detection skips extension fallback for tiny files → run extension check first |

### Update (2026-10-09) — two sub-item descriptions name mechanisms the tree has since dropped

Read while re-deciding the boxes (ticgit `d8f6b11a`). Both are drift in the 2026-07-06 prose, not
regressions — the properties survived the substrate changes, and the Status above is left as
written:

- **0009 / 0062** credit `piz` with threading `max_bytes` through its memory chain. DCR-009 removed
  that backend. The cap moved with it: `ZipArchive::extract_to_memory_capped`
  (`src/ffi/zip_wrapper.rs`) and `SevenZArchive::extract_to_memory_capped`
  (`src/ffi/sevenz_wrapper.rs`) both call `ffi::common::read_entry_to_memory_capped`, which still
  rejects a declared size above the cap before it reserves.
- **0023 / 0026** describe honouring `MAKE` with a `make` fallback. `build.rs` no longer invokes
  `make` at all — the vendored UnRAR sources are compiled by the `cc` crate and the vendored
  makefile "is no longer a build input" — so the `MAKE` handling is moot rather than regressed. The
  recursive rerun-if-changed walk (0025) and the pkg-config delegation (0023's other half) are both
  still in `build.rs`.

### Verification

- [x] Each sub-item has a regression where applicable — unit and integration coverage, with exceptions recorded below.  <!-- Reworded 2026-08-12: no `tests/` file references any of the 22 sub-items. Reopen also found five sub-items with no regression anywhere (R0076-0009/0062, R0076-0015 among them); those remain genuinely unverified and are NOT covered by this box. --> <!-- Still unticked 2026-10-09 (ticgit d8f6b11a): half the named gap closed, half did not. R0076-0009 / R0076-0062 now have regressions — `tests/stream_bound_test.rs`'s `cap_below_declared_size_is_refused_by_staging_backends` (test.zip + test.7z) and `cap_below_declared_size_is_refused_by_rar` assert a `Cap(4)` below the declared size is refused before the entry is staged, in the `read_entry_to_memory_capped` phrasing whose rustdoc in `src/ffi/common.rs` carries both ids. R0076-0015 is unchanged: `ZipWriter::add_file_from_data_with_metadata` does route through `write_data_chunked` (`src/ffi/zip_writer.rs`), but nothing exercises it — no test names either symbol, and since AD-0071 put every format's modification on the libarchive backend no in-crate caller does either, while `pub mod ffi` keeps the method publicly reachable, so a regression is still applicable. Two more are uncovered: R0076-0013's `eprintln!` in `AtomicOutputFile::commit` has no test, and `test_zip_writer_drop_finishes` exercises only the success path of R0076-0018's `Drop`. Box stays unticked with that half named. -->
<!-- Reviewed 2026-10-19 (ticgit 788159fe): disposition of all 22 sub-items.
0009 / 0062 covered: tests/stream_bound_test.rs,
cap_below_declared_size_is_refused_by_staging_backends (ZIP and 7z);
cap_below_declared_size_is_refused_by_rar is an additional backend control.
0012 / 0064 / 0065 covered: tests/review_0076_regressions.rs,
review_0076_loop_cancel_{zip,sevenz,tar} and review_0076_mid_cancel_{zip,tar};
tests/creation_progress_test.rs, progress_callback_break_cancels_creation_zip.
They assert the Cancelled variant and literal extract_all/create operation.
0013 not applicable to an automated warning regression here: forcing parent fsync
failure and observing stderr require fault-injection and capture seams that production
code does not have. Those seams cost more than this warning-only regression buys;
AtomicOutputFile::commit still warns and keeps the failure non-fatal, verified in source.
0015 covered: src/ffi/zip_writer.rs,
review_0076_metadata_write_can_cancel_after_first_chunk checks the first count is
65536 rather than the 262144-byte payload and asserts Cancelled/create. The leaf is
now crate-private; the internal test still protects its implementation.
0018 failure-warning half not applicable for the same fault-injection/output-capture
cost reason as 0013. Drop's warning branch was inspected; test_zip_writer_drop_finishes
covers successful finalization only and is not counted as a warning regression.
0023: pkg-config environment tracking is delegated to the dependency; validating Cargo
invalidation needs an external build-harness test, not an ordinary crate unit test,
so that part is not applicable here. Its MAKE half is moot after the cc migration.
0024 / 0026 moot: cc compiles directly into OUT_DIR; no staging-copy or make path remains.
0025 not applicable to ordinary unit regression coverage: the recursive source/header
rerun walk remains in build.rs; proving Cargo invalidation needs an external build
harness. cargo test can execute build.rs, but does not itself test that policy.
0046 covered: src/ffi/libarchive_wrapper.rs,
checksum_failure_classifier_matches_known_messages includes positive and negative cases.
0047 covered: review_0076_unknown_size_disk_cap_keeps_the_public_operation_label;
a raw-gzip fixture proves size is None, reads correctly without a cap, then reaches
copy_data's decoded-byte cap with both extract_all and extract_file operation labels.
0048 covered: src/ffi/zip_wrapper/tests.rs,
test_zip_wrapper_backslash_entry_opens_by_listed_name checks the extracted bytes.
0063 moot: the old manual counter loop was replaced by the shared bounded reader.
0069 covered: src/ffi/wrapper/tests.rs, filetime_conversion_preserves_subsecond_ticks,
filetime_conversion_none_for_zero_and_pre_epoch, filetime_conversion_whole_seconds.
0070 covered: review_0076_declared_progress_saturates and
review_0076_payload_and_reported_progress_saturate in the same unit-test module.
0074 / 0075 covered: src/archive/sfx_fallback_error_tests.rs, both open variants
assert that the original detection error and SFX failure are present.
0091 covered: tests/digest_exactness_test.rs (truncation, healthy, unknown-size and
sparse controls) and src/streaming.rs HardCapReader ceiling/exact overrun tests.
0093 covered: src/format.rs tiny ZIP/TAR extension tests and unknown-extension refusal.
Mutation checks: a single metadata write and plain RAR additions produced three
failures; Format cancellation helpers and a hard-coded copy_data operation produced
six integration failures plus one creation failure (native exit 101 in each run).
After restoring every mutation, the focused unit/integration/creation runs passed
3/6/1 tests with native exit 0. The ticket's all-features gate remains pending;
this checkbox records regression applicability, not the backend-matrix gate below.
-->
<!-- Verification completed 2026-10-19 (ticgit 788159fe): at commit 76135b4, cargo test --workspace -- --test-threads=2 and cargo test --workspace --all-features -- --test-threads=2 each passed 2356 tests, with 12 ignored and native exit 0. Evidence archives: 00456ac9f4105690 and fd029fa7364a8054. The approved Scratch TMPDIR replaces the older ticket example. Ticket 788159fe is resolved; the separate backend-matrix box remains unticked under ticket 24b6c1e6. -->

- [x] Gate green on the typical backend matrix  <!-- Reworded 2026-09-03 (AD-0070). This read "CI green ..." and was marked "cannot be satisfied ... the repository has no CI configuration at all". AD-0070 retires that: CI here means a committed recipe run on an observing host with the native exit status recorded against a fingerprint, and `scripts/release-gate.sh` is the recipe. The backend matrix is observable on the dev host, so this box is now decidable rather than blocked -- it needs a recorded run under docs/verification/, not a service. Only the Windows arm needs a different machine (OI-0065-001). --> <!-- Still unticked 2026-10-09 (ticgit d8f6b11a): the recipe half holds, the recorded-run half does not. `docs/verification/` holds four records, all 2026-09-03 (`32b19be`, `f89c938`, `7120dee`, `905628d`), and their lane tables are the pre-matrix set: fmt, clippy, clippy-no-default-features, test-all-features, test-no-default-features, check-default. The lanes that make the gate a matrix landed afterwards -- `36f7323` (2026-09-06) through `841cabd` (2026-09-08): the five format-isolation lanes, the six profile lanes and test-v2-api-only -- so no record covers them, and HEAD is 152 commits past the newest record, 53 of them in `src/`. One of those lanes cannot pass today: `benches/integrity_validation_bench.rs` lists `bench_validation_7z` in `criterion_group!` unconditionally while defining it under `#[cfg(feature = "sevenzip")]` and declares no `test = false`, so `test-v2-api-only` (`read,zip-read,rar-support,v2-api`) fails to build -- ticgit `ca2ac0`, still open, and carried live in `docs/backlog.md`. The Windows arm stays owner-held (OI-0065-001). -->

<!-- Backend-matrix verification completed 2026-10-22 (ticgit 24b6c1e6-80c1-4912-97e8-1a92f12d87c5): all 21 required native scopes at commit 9bc87f6f82b543f990a3b454ce0be76fa66885af passed; 892 selected native commands have exact argv and terminal receipts in docs/verification/2026-10-22-9bc87f6-macos.json. Thirteen complete runtime profiles each account for the library, all 65 integration targets and doctests; compile-only scopes are identified separately. The record documents two test threads, the approved Scratch temporary root, unchanged effective Cargo target directory, earlier failures and execution-context exclusions. Windows cfg, Linux cross, non-macOS runtime and strict manual synchronization remain not run under their existing holds or scope. -->

### Related

- AD 0059, AD 0064, OI-0075-001

---
