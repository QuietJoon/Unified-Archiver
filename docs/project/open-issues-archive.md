---
type: Reference
title: "Open Issues — Archive"
description: "Discharged OI entries moved verbatim out of open-issues.md, kept for audit and historical context."
tags: [project-control]
generated:
  by: claude-code/claude-opus-5
  at: 2026-09-13T12:50:15Z
status: deprecated
---

# Open Issues — Archive

Entries moved verbatim from [`open-issues.md`](open-issues.md) once discharged. An entry is
discharged when its `- **Status:**` line reads `RESOLVED`/`CLOSED`/`WONTFIX`/`DUPLICATE`, **every**
`### Verification` box under it is ticked, and its body records no pending or deferred work. A
`RESOLVED` label alone is not enough — sixteen entries carrying that label stayed in the live
ledger at the 2026-09-13 move because they still had unticked boxes or pending prose.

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
