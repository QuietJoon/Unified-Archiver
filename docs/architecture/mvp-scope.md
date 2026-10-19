---
type: MVP Scope
title: "MVP Scope: unified-archive"
description: "List archive contents with metadata via unified API (ZIP, RAR/RAR5, 7z, TAR variants, ISO)"
tags: [architecture, ADR-0021, ADR-0040, ADR-0053, R0071-0020, R0070-0001, R0070-0002, OI-0057-003]
timestamp: 2026-04-30T00:00:00Z
status: active
---

# MVP Scope: unified-archive

> Baselined for v0.1.0 and kept current through v0.4.0.

## In-Scope Scenarios

Scenario identifiers link each bullet to the corresponding row in the
[scenario matrix](scenario-matrix.md); their order and scope are unchanged.

### User Story 1 — Archive Inspection (P1, MVP)
- `SCN-INS-01` — List archive contents with metadata via unified API (ZIP, RAR/RAR5, 7z, TAR variants, ISO)
- `SCN-INS-02` — Inspect password-protected archive metadata without password. Caveat: header-encrypted archives (e.g., RAR5 with header encryption) may require a password even for metadata listing; this is a format-level limitation, not a library gap.
- `SCN-INS-03` — Validate archive integrity via CRC32
- `SCN-INS-04` — Inspect multi-part archives (RAR multi-volume; ZIP/7z multi-part detection only). **Updated 2026-09-05 (OI-0080-004):** 7z numeric volume sets are also *read* end to end as one concatenated archive; routing them through the volume-set parser is still the open question R0080-0093.
- `SCN-INS-05` — Filter large archive listings by path patterns or attributes

### User Story 2 — Archive Extraction (P2, MVP)
- `SCN-EXT-01` — Extract all files via unified API across all formats
- `SCN-EXT-02` — Extract password-protected archives (RAR, RAR5, ZIP, 7z)
- `SCN-EXT-03` — Extract multi-layer compressed archives (TAR.GZ, TAR.BZ2, TAR.XZ)
- `SCN-EXT-04` — Handle corrupted archives with clear errors
- `SCN-EXT-05` — Monitor extraction progress via callbacks

### User Story 3 — Archive Creation (P3)
- `SCN-CRE-01` — Create archives in multiple formats (ZIP, 7z, TAR variants)
- `SCN-CRE-02` — Create with configurable compression levels (Store through Ultra)
- `SCN-CRE-03` — ~~Create password-protected archives (ZIP)~~ — **Rejected per MADR-0027:** `Archive::create` with a password returns `OperationBlocked` for every format; encrypted *reading* remains supported via `open_encrypted()`.
- `SCN-CRE-04` — Create from large datasets. ZIP and TAR stream file payloads, but recursive creation memory grows with entry count. The [2026-10-19 release measurement](../implementation/creation-memory-measurement.md) found flat RSS for one 1/4 GiB file and higher RSS for 16,384/65,536 small files in both formats. Entry-count-independent memory remains unmet; ticket `4ef67d2e` tracks the remedy decision. 7z creation was not measured.
  - **Resolved:** cumulative creation progress callbacks with `total=None` (OI-025-003, AD 0021); current writers notify at chunk boundaries.
- `SCN-CRE-05` — Create with compression level control for pre-compressed content

### User Story 4 — Archive Modification (P4)
- `SCN-MOD-01` — Add files to existing archives (ZIP, 7z)
- `SCN-MOD-02` — Remove entries from archives
- `SCN-MOD-03` — Replace files in archives
- `SCN-MOD-04` — Modify archives via copy-on-write full rewrite (minimal-temp optimization deferred to future release)

### User Story 5 — SFX Detection (P5)
- `SCN-SFX-01` — Detect Windows PE SFX (ZIP, RAR, 7z)
- `SCN-SFX-02` — Detect WinRAR SFX executables
- `SCN-SFX-03` — Detect 7-Zip SFX executables
- `SCN-SFX-04` — Detect Linux ELF SFX
- `SCN-SFX-05` — Detect ScriptInterpreter SFX (shebang-based self-extractors)
- `SCN-SFX-06` — Reject standard archives (not SFX) correctly
- `SCN-SFX-07` — Reject non-archive executables correctly
- `SCN-SFX-08` — Reject SFX with unknown/custom stubs at Stage 1 — a `StubType::Unknown` header returns `not_sfx()` before the signature scan (R0070-0076, AD-0060), superseding the earlier heuristic-scan resolution under OI-027-001

## Out-of-Scope (Explicit Non-Goals)

| Item | Reason |
|---|---|
| ISO format creation | Read-only via libarchive; no write support in scope |
| In-place `open_at_offset` for every backend | **Mostly shipped.** ZIP landed 2026-08-21 (ticket `1ddc37ec`); RAR and 7z landed 2026-09-01 (ticket `5858e17b`). For all three, a payload behind an SFX stub is opened where it lies — no tempfile copy, and the AD 0040 ceiling does not apply. Each arrives differently: ZIP and RAR relocate themselves (the `zip` crate resolves prepended data from the end-of-central-directory record; UnRAR's own `IsArchive` scans for the first marker), while 7z is reached through `crate::payload_window::PayloadWindow`, a `Read + Seek` view that makes the payload offset look like byte 0. **libarchive (TAR family, ISO, raw streams) still stages**, and that is a decision rather than an omission: its formats carry no strong magic at the payload offset — plain tar's `ustar` sits at +257, gzip's is two bytes — so a gate cheap enough to run would admit garbage, and committing to an open that then failed format bidding would need a fall-back-after-failed-open path `try_open_in_place` deliberately does not have. Tracked as ticket `05e2dea4`, which carries the design; the constituency it costs is makeself `.run` installers, which are stub + tar.gz and routinely multi-GB. `Archive::payload_access()` reports which path a handle took. |
| ~~SecStr migration for all password fields~~ | **Resolved 2026-04-17** (OI-0057-003): `ExtractionOptions.password` and `CompressionOptions.password` are `Option<SecStr>` with zeroize-on-drop; decoded only at the FFI boundary. |
| Split archive creation | `split_size` exists but is **rejected, not ignored** — `Some(_)` returns `OperationBlocked` for every format (DEF-002); multi-part creation remains deferred (originally targeted v0.2.0; the v0.2.0 release shipped without it — R0071-0020). |
| Incremental pull readers for ZIP, 7z and RAR | `extract_to_stream` still buffers entries into a `Cursor` on these backends, including encrypted ZIP. **Narrowed 2026-10-19:** DEF-004 closed 2026-09-05 (AD-0035 amendment, `1f1cdd7`) with `stream_payload_to_sink_by_listing_id` on every backend; that separate caller-supplied sink route needs no whole-entry buffer or tempfile. |
| ~~Backend trait abstraction~~ | **Landed in v0.2.0**: `src/backend.rs` provides `ReadBackend` plus mode-aware `dispatch_read_archive` / `dispatch_read_backend` helpers (R0070-0001 / R0070-0002, R0071-0020). Further `WriteBackend` / `ModifyBackend` traits remain deferred — see AD 0053. |
| Interactive password prompts | Password must be provided programmatically before extraction |
| Full cross-platform production support | See platform status below |
| GZIP/BZIP2/XZ standalone creation | Library creates these only as TAR compression layers |

### Platform Status

| Platform | Status | Notes |
|---|---|---|
| macOS (aarch64/x86_64) | First-class, verified | The one platform with a recorded release-gate run under `docs/verification/`; all backends exercised |
| Linux (x86_64) | Unverified — no verification record | The UnRAR `wchar_t` layout issue (IG-020-003) was reopened and fixed in Review 0080 via the `RarWchar` alias. Per AD-0070 no record exists under `docs/verification/` for a Linux host yet. |
| Windows | Unverified — no verification record | Build expected to work. Per AD-0070 a platform is release-verified only once a `docs/verification/` record produced on it exists; none does. libarchive is additionally not auto-discovered there (OI-0065-001). |

## Deferred Integrations

| Integration | Reason for Deferral |
|---|---|
| External WinRAR CLI (`rar.exe`) | RAR creation. Windows-only, requires licensed WinRAR. Behind `external-rar-create` feature flag. |
| ZIP-native modify pipeline | **Accepted as permanent, owner ruling 2026-09-02 (was: "Planned: use zip crate for ZIP modification").** Modify mode reads ZIP through libarchive and will keep doing so. The row described a plan nobody had committed to, which is worse than a documented split: a reader could not tell whether the current shape was a stopgap or the answer. It is the answer. The split is ugly rather than harmful — every other ZIP path in the crate goes through the `zip` crate — and migrating means rewriting the commit path for no user-visible gain on its own. What the ruling does NOT do is settle DEF-005's three caveats (ZIP64 above 4 GiB, encrypted-ZIP re-encryption, crash-recovery journaling); those stay a standing caveat list against the libarchive rewriter rather than questions awaiting a migration that is now not coming. |

## Allowed DEFERRED Placeholders

| Placeholder | Location | Justification |
|---|---|---|
| In-place `open_at_offset` for the staging backends | `src/archive.rs` (`Archive::try_open_in_place`) | DEF-001 closed 2026-04-18 with a tempfile-backed implementation (16 GiB payload ceiling per AD 0040). Ticket `1ddc37ec` (2026-08-21) removed the copy for ZIP; ticket `5858e17b` (2026-09-01) removed it for RAR and 7z. **Two things remain deferred, for unrelated reasons, and conflating them has caused confusion before.** (1) *libarchive* — ticket `05e2dea4`. Blocked on gate policy, not on FFI: the formats have no strong magic at the offset, so the gate would have to run the AD 0052 eager first-header probe and decline on failure, which is new policy and wants its own review. **Superseded 2026-09-05 (DCR-015 amendment, which names this row):** "in-place opening is for ZIP, RAR and 7z. libarchive-backed payloads stage a copy, and that is the answer, not a pending item." Ticket `05e2dea4` is closed by that decision rather than by implementation. (2) *The SFX-shaped-path gate itself*, which every arm still carries. Its cause is elsewhere entirely: the password-aware extraction reopen in `src/extraction.rs` resolves an embedded payload only through the SFX route, so an in-place handle with a password would fail where staging succeeded. Lifting it needs an offset-aware encrypted reopen, tracked as ticket `32ae28`. **That reopen landed 2026-09-10, so this cause is discharged — and the gate is kept anyway, for a cause that is not the one recorded above.** Lifting it now would make `open_at_offset` serve any pathname in place, and for those callers `payload_access()` flips from `Staged` to `InPlace` and the private copy's immunity to a concurrent rewrite of the source is given up. Both are documented behaviours, so the lift is a decision rather than the mechanical consequence `32ae28` unblocked; it is re-filed as its own ticket. Still not part of the libarchive work. |
| `split_size` | `src/options.rs` (CompressionOptions) | Field reserved for future multi-part creation; not currently honored by writers |
