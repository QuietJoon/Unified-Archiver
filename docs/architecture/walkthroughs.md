---
type: Walkthroughs
title: "Walkthroughs"
description: "End-to-end architectural walkthroughs for all 27 mandatory scenarios, with current ownership, failures, and verification limits."
tags: [architecture, scenarios, ADR-0015, ADR-0033, ADR-0060]
timestamp: 2026-10-19T00:00:00Z
status: active
---

# Walkthroughs

Each of the 27 scenarios in [the scenario matrix](scenario-matrix.md) has an
explicit section below. This fills the documentation coverage gap without changing
scenario membership, verification flags, or the design baseline. Test coverage and
its limits remain in [the verification matrix](verification-matrix.md); a walkthrough
is not evidence that a test or performance target passed.

The public typed handles (`ReadArchive`, `WriteArchive`, `ModifyArchive`) own
`ArchiveState` directly. The legacy `Archive` facade reaches the same state methods;
its names remain in these traces where they identify existing compatibility routes.
Typed handles require `v2-api`, which also enables modification and libarchive.
Backend availability still depends on the selected format features.

## Happy-Path Walkthroughs

### 1. Archive Inspection (SCN-INS-01)

**Trigger:** `Archive::open("document.zip")` then `archive.list_files()`

1. `Archive::open` uses the ordinary 512-byte magic window for this ZIP input;
   SFX detection instead uses one larger bounded buffer (see SCN-SFX-01).
2. `ArchiveFormat::detect` matches `PK\x03\x04` -> `ArchiveFormat::Zip`
3. Backend selection: ZIP -> `ArchiveBackend::Read(ReadArchiveBackend::ZipReader(...))` (the sole ZIP read backend since DCR-009)
4. `ZipArchive` initially stores the path and optional password; its first content
   operation populates a mutex-protected `RawZipArchive<File>`, the listing and raw
   central-directory caches, and a file-identity binding. Later operations reuse
   that descriptor; any necessary reopen checks the binding.
5. `list_files()` checks `entry_cache` (OnceCell) — empty on first call
6. `ZipArchive::list_files` opens the file with `std::fs::File`, iterates the central directory, reads each entry's stored CRC32, and memoises the listing
7. Returns `&[ArchiveEntry]` with normalized paths (forward slashes), sizes, timestamps, CRC32
8. Result cached in `entry_cache` for subsequent calls
9. Caller iterates entries through accessors such as `path()`, `size()`, and `crc32()`;
   unknown sizes or unavailable CRC32 values remain optional, rather than becoming zero.

**Ownership transitions:** Caller -> Archive (path) -> ZipReader (`File`) -> ArchiveEntry vec -> backend listing cell + entry_cache (both hold the same `Arc`, owned by Archive) -> caller (&[ArchiveEntry])

### 2. Archive Extraction (SCN-EXT-01)

**Trigger:** `archive.extract_all(options)` with `ExtractionOptions::new(destination)`

1. The public handle calls `ArchiveState::extract_all` in `src/extraction.rs`.
   A supplied filter delegates to the selective extraction path.
2. Validate the CRC-verification request, then reopen with the supplied password if any.
3. **Metadata pre-scan:** `list_files_for_limits_budgeted` lists entries without
   libarchive's payload CRC computation and enforces the entry-count budget.
4. **Safety checks:** `check_extraction_safe_with_archive` checks entry sizes,
   total size, archive-wide expansion ratio, and the requested unsafe-path policy.
5. **Destination and conflicts:** `ensure_destination` creates the destination,
   then overwrite/case-collision preflight runs. This all-entry route may leave
   the destination directory behind when that later preflight refuses the operation.
6. **Backend dispatch:** `dispatch_extract_core` builds an `ExtractionPlan` and
   calls `dispatch_read_archive`, which invokes the selected `ReadBackend::extract_all`.
7. Backend iterates entries, sanitizes each path via `security::sanitize_entry_path`, writes to destination
8. Progress callbacks fire (rate-limited to ~60 Hz via `RateLimiter` on libarchive and UnRAR; ZIP and SevenZ invoke the callback per entry or chunk without throttling)
9. Extraction uses each backend's decoding/write path and checksum behavior; it does
   not first run `validate_integrity` or universally materialize each member in memory.
   UnRAR extracts through its SDK, ZIP copies decoded data to files, SevenZ streams
   decoded entries to files, and libarchive reads blocks. Explicit integrity scans
   have a separate path described under SCN-INS-03.
10. **Warning collection:** non-fatal outcomes accumulate in a `Vec<ArchiveWarning>` instead of aborting the run — the overwrite/conflict preflight contributes `OutputPathCaseCollision`, and every backend contributes `SkippedSymlink` / `SkippedHardLink` at each link entry it refuses to materialise (FR-022 — link skips are a deliberate safety gate, not a failure)
11. Returns `Result<ResultWithWarnings<()>>` (R0001-0095). Callers inspect
    `result.warnings()` for skipped entries and other nonfatal outcomes, including
    unsupported special-entry warnings. The warning channel is the contract in
    `docs/records/MADR-0010-r052-extraction-warnings-result-with-warnings.md` and
    `docs/records/AD-0033-restore-result-with-warnings-dispatch.md`.
    `extract_some`, `extract_files`, and `extract_by_ids` use the same result shape;
    single-entry `extract_file` rejects non-file entries and returns `Result<()>`.

**Ownership transitions:** Caller -> extraction orchestrator (options owned) -> security layer (path validation) -> backend (file writes) -> filesystem. Warnings travel the reverse path: backend skip sites -> extraction orchestrator (`Vec<ArchiveWarning>`, merged with the preflight's own) -> caller, wrapped in `ResultWithWarnings<()>`.

### 3. Archive Creation (SCN-CRE-01)

**Trigger:** `Archive::create("output.zip", options)` then `creator.add_file_from_path(...)` then `creator.finish()`

1. `Archive::create` sets mode to `ArchiveMode::Write`
2. Validate options before output creation, then select the backend from `CompressionOptions::format()`:
   - ZIP -> `ZipWriter` (native Rust via `zip` crate)
   - 7z, TAR variants -> `LibarchiveArchive` write mode
3. `add_file_from_path`: reads file, adds to archive with format-appropriate compression
4. `add_file_from_data`: adds in-memory bytes as archive entry
5. `add_directory_recursive`: walks directory tree via `walkdir`, adds each file
6. `finish()`:
   - ZipWriter: writes central directory, flushes, closes file
   - Libarchive: calls `archive_write_close` + `archive_write_free`
7. `WriteArchive::finish` consumes the typed handle and reports finalization errors.
   Dropping an unfinished handle attempts best-effort finalization and can only warn;
   callers must use `finish` to observe success or failure. Ordinary creation is
   exclusive at the destination but is not an atomic copy-on-write transaction.

### 4. Archive Modification (SCN-MOD-01)

**Trigger:** `Archive::modify("archive.zip")` then `modifier.add_entry(...)` then `modifier.commit_changes()`

**Preconditions:** `Archive::modify` rejects encrypted archives (password-aware modification is not yet supported) and formats that do not support modification (e.g., RAR).

1. `Archive::modify` (or `ModifyArchive::open`) opens Modify mode, takes an exclusive
   advisory lock and source-identity binding, and creates a `ModificationTracker`.
2. `add_entry` / `remove_entry` / `replace_entry` queue operations in `ModificationTracker`
3. `commit_changes()` (takes `self`, no options parameter):
   a. Validates the queued namespace, rewrite options, source identity, and ZIP
      metadata sidecar before creating a private temporary archive beside the source
   b. Opens source archive for reading (libarchive)
   c. Creates new archive for writing (creation API)
   d. Copies non-removed entries from source to new archive
   e. Adds new/replaced entries from tracker
   f. Closes both archives
   g. Rechecks the locked source identity, optionally creates the requested backup,
      then atomically replaces the original. The default does not create a backup.

**Preservation and ownership:** the handle owns the lock, queued operations and
staging cleanup through commit. With metadata preservation enabled, retained regular
files replay supported timestamps and Unix permissions; directories replay modification
time and Unix permissions. ZIP comments and supported compression methods use a
validated sidecar. These are specific preservation rules, not byte-for-byte fidelity.
Retained links/special entries can be dropped; `commit_changes_with_warnings()` exposes
those outcomes, while `commit_changes()` discards the successful warning list.
Failure before installation leaves the original archive in place and cleans up owned
staging files. See [SCN-MOD-04](#scn-mod-04--modify-a-large-archive) for resource costs.

### 5. SFX Detection (SCN-SFX-01)

**Trigger:** `Archive::detect_sfx("installer.exe")`

1. **Stage 1 — Stub type detection:** A single read pulls the first 1 MiB (plus a small probe tail) into one buffer; `StubType::detect` classifies the first 4 KiB of it. Classification is done **in-crate from header fields only** — a newline-terminated shebang (`#!`) line yields `ScriptInterpreter`, and prefix/header-field checks over the ELF, PE, and Mach-O identification structures yield `LinuxELF` / `WindowsPE` / `MacOSMachO`. There is **no binary-parsing dependency**: `goblin` was named here in error and is not in `Cargo.toml` at all (R0001-0080). Its whole-file parsers chase section/import tables that sit far past a 4 KiB window, so every real stub classified as `Unknown`; the header-field checks replaced them (R0079-0010). See `src/sfx/stub_types.rs` for the current field set.
   - Anything unrecognised is `StubType::Unknown`, and detection **stops here** with `is_sfx = false` — a real SFX must carry a recognised executable stub ahead of its payload (R0070-0076, `docs/records/AD-0060-r0070-broad-modular-triage-closure.md`). Stage 2 is never reached for unknown stubs; see SCN-SFX-08.
2. **Stage 2 — Signature scan (heuristic):** Scan the first 1MB, collecting every candidate offset for the active signature table (`src/sfx/signatures.rs`):
   - `PK\x03\x04` (ZIP), `Rar!\x1a\x07\x00` (RAR), `Rar!\x1a\x07\x01\x00` (RAR5), `7z\xbc\xaf\x27\x1c` (7z), `\x1f\x8b` (gzip), `BZh` (bzip2), `\xfd7zXZ\x00` (xz)
   - Correction (R0001-0080): AD 0015 removed the ZIP **central-directory** signature (`PK\x01\x02`) and TAR's fixed-offset `ustar` from this table. gzip, bzip2, and xz were never removed and are still scanned for.
   - This is a heuristic search with known limitations (e.g., signatures embedded in data sections may produce false positives; archives beyond the 1MB window are missed). It is not exhaustive validation.
3. **Stage 3 — Heuristic offset screening:** ZIP and raw compression candidates
   receive header-field probes; RAR, RAR5 and 7z candidates receive remaining-length
   gates. Each format has its own minimum (R0070-0075). A passing strong-magic
   candidate outranks gzip's weak two-byte signature regardless of position, with
   offset as the tiebreak within a strength class (R0079-0031). The result records
   the stub and signature evidence and `SfxConfidence::Probable`. Confidence is an
   enum, not a float. No production detector path returns `Confirmed`; the caller
   must open and validate the payload through its backend separately.
4. Returns `SfxDetectionResult { is_sfx: true, archive_format: Some(Zip), data_offset: Some(offset), stub_type: WindowsPE, confidence: SfxConfidence::Probable, evidence: [..] }`
5. If no signature found within 1MB -> `SfxDetectionResult { is_sfx: false, .. }`

**Design-goal note:** The target latency is <100ms for files up to 10MB (1MB scan limit). No benchmark artifact currently validates this target; treat it as a design goal, not a contractual guarantee.

## Failure-Path Walkthroughs

> **Note:** The following scenarios illustrate representative backend error paths. Not every backend maps errors identically; the examples below show the most common mapping for each scenario.

### F1. Extract a Password-Protected Archive (SCN-EXT-02)

**Successful path:** open through `ReadArchive::open_encrypted` with the correct
password, or supply a password in extraction options when metadata can be opened
without one. The extraction orchestrator passes credentials to the selected ZIP,
7z or UnRAR backend and then follows SCN-EXT-01's safety and output path. The caller
owns the destination files and must inspect the returned warnings.

**Missing-password example:**

1. `Archive::open("secret.rar")` succeeds (metadata accessible without password for most RAR archives)
2. `archive.is_encrypted()` returns `Ok(true)` — checks entry encryption flags
3. `archive.extract_all(options)` without password:
   - UnRAR backend returns `ERAR_MISSING_PASSWORD`
   - Mapped to `ArchiveError::Password` with the backend's diagnostic
4. Caller receives clear, actionable error

### F2. Corrupted Archive (SCN-EXT-04)

1. `Archive::open("corrupted.zip")` may succeed if header is intact
2. `archive.extract_all(options)`:
   - Backend encounters CRC mismatch during extraction
   - UnRAR: `ERAR_BAD_DATA` maps to `ArchiveError::Corruption`
   - Other backends may surface `Corruption`, `Format`, or an I/O error according
     to the failure site; a checksum error is not mapped identically everywhere.
3. Extraction stops; partial files may remain at destination

### F3. Path Traversal Attack (Security)

1. Archive contains entry with path `../../etc/passwd`
2. During extraction, `security::sanitize_entry_path` called:
   a. **Normalize entry path:** strip non-normal components (`.`, `..`, root prefixes) — `../../etc/passwd` becomes `etc/passwd`
   b. **Join** normalized path to destination — `<destination>/etc/passwd`
   c. **Find the deepest existing ancestor**, without creating directories
   d. **Canonicalize that ancestor** to resolve symlinks and relative segments
   e. **Verify** it starts with the canonicalized destination prefix
   f. **Check for symlink escape** on the final path itself
3. Under the default repair policy, the normalized output name is
   `<destination>/etc/passwd`. `reject_unsafe_paths` instead refuses the unsafe
   spelling during preflight. Sanitization itself creates no directories.
   After validation, backend writes create parents through
   `create_parent_dirs_verified`, which checks containment again after creation.
4. An entry whose path consists *only* of traversal components (e.g., `../../..`) normalizes to an empty path and is rejected with `ArchiveError::InvalidPath { path: "../../..", reason: "Path contains only traversal components" }`. A symlink escape (destination itself contains a symlink that redirects outside) is similarly rejected.
5. Partial outputs from previously extracted entries may exist on disk

The second containment check narrows the path-replacement race; it does not claim
the protection of descriptor-relative writes against every concurrent symlink swap.

## Additional Inspection Walkthroughs

### SCN-INS-02 — Inspect password-protected metadata

**Trigger:** open an encrypted ZIP, RAR or 7z archive and call `list_files()`.

1. The selected backend attempts its metadata parse; encryption does not imply
   that filenames are hidden. Ordinary encrypted ZIP and RAR metadata can be visible.
2. Header-encrypted RAR/7z requires credentials during opening or listing. A missing
   or rejected password returns an error; an empty listing is not the substitute.
3. The caller retries with `ReadArchive::open_encrypted`, then borrows the cached
   entries through accessors. Reading visible metadata does not decrypt file content.

**Ownership/failure:** the handle owns credentials and cached metadata; listing
does not write output files. Payload access still needs a usable password.

### SCN-INS-03 — Validate archive integrity

**Trigger:** `ReadArchive::validate_integrity()` with `integrity` enabled.

1. `ArchiveState` obtains the listing and counts regular files separately from
   all entries, then dispatches `ReadBackend::test_integrity`.
2. The backend decodes/tests payloads using its supported checksum and framing
   checks. Listing CRC32 metadata alone does not establish payload integrity.
3. A completed scan yields `ValidationReport`; inspect `is_valid()`, `validated()`,
   and `failed()`. Member failures can be inside an `Ok(report)`.
4. A listing or pass-level failure instead returns `Err`; interrupted coverage can
   surface as `IntegrityScanAborted`. It must not be presented as a completed pass.

**Ownership/limit:** this is a read operation with no extraction destination.
Absent stored checksums and damage that the format cannot detect limit the claim.

### SCN-INS-04 — Inspect a multipart archive

**Trigger:** open the first RAR/RAR5 volume, then request the listing.

1. UnRAR opens the initial volume; its callback discovers subsequent volumes as
   headers or payload processing needs them. The library keeps callback state alive
   for the handle's operations.
2. Listing records logical entries and the volume information actually observed.
   `consumed_volumes()` describes listing coverage, not a guarantee that every later
   payload volume is already available.
3. A missing part returns `MissingVolume`; detection may happen during listing or
   a later read, and the missing-volume path may be unavailable.

**Ownership/limit:** volumes remain input files. ZIP split inputs are unsupported;
this walkthrough does not promise multipart support for every format.

### SCN-INS-05 — Filter a large listing

**Trigger:** `list_files()` on an archive with many entries, followed by a caller predicate.

1. The backend builds its listing and `ArchiveState` caches the resulting metadata.
2. The caller iterates the borrowed slice and filters by accessors such as `path()`
   or `entry_type()`. There is no separate paginated inspection-filter API.
3. Keep entry IDs when a later selection must distinguish repeated paths. Clone
   entries only when they must outlive the borrowed handle.

**Ownership/limit:** filtering does not extract payloads or avoid the initial full
metadata listing; caller-side filtering is not a constant-memory listing guarantee.

## Additional Extraction Walkthroughs

### SCN-EXT-03 — Extract a compressed TAR

**Trigger:** open TAR.GZ, TAR.BZ2 or TAR.XZ and call `extract_all`.

1. Format detection selects the libarchive reader, with the outer compression
   filter and inner TAR container handled by that backend.
2. Metadata preflight and path/limit checks run as in SCN-EXT-01.
3. libarchive decodes the filter and yields TAR members to the extraction loop,
   which writes each validated member beneath the destination.
4. Read failures propagate rather than being treated as end-of-archive success;
   completed extraction returns its warnings.

**Ownership/limit:** the library does not unpack the outer layer into a caller-visible
intermediate archive. This is a supported container/filter pairing, not recursive
extraction of arbitrary nested archive files.

### SCN-EXT-05 — Monitor or cancel extraction

**Trigger:** install a boxed `ProgressCallback` with `ExtractionOptions::with_progress`.

1. The orchestrator moves options into an `ExtractionPlan` and passes the callback
   to the backend. Updates carry processed bytes and an optional total.
2. The caller handles `None` and zero totals without inventing a percentage.
   libarchive and UnRAR throttle notifications; ZIP and SevenZ have different
   entry/chunk cadences. No exact universal callback frequency is promised.
3. `ControlFlow::Continue(())` permits more work; `ControlFlow::Break(())` requests
   cancellation and is surfaced as `ArchiveError::Cancelled`.

**Ownership/failure:** callbacks run synchronously during the operation. Cancellation
does not roll back files already extracted; the caller owns destination cleanup.

## Additional Creation Walkthroughs

### SCN-CRE-02 — Request maximum compression

**Trigger:** configure `CompressionLevel::Maximum` before `WriteArchive::create`.

1. Validate the requested writable format and options before creating the output.
2. ZIP maps `Maximum` to Deflate level 8; `Ultra` is the distinct level-9 option.
   libarchive writers apply the format/filter-specific compression setting.
3. Add inputs and explicitly `finish()` the writer, reporting any option or write
   error rather than silently switching to another backend.

**Ownership/limit:** the writer owns the output descriptor. A named level controls
the compressor setting; it does not guarantee the smallest possible output for
every input or equal ratios across formats.

### SCN-CRE-03 — Reject password-protected creation

**Trigger:** pass a nonempty creation password through the legacy compression options.

1. `CompressionOptions::validate_for_format` runs at the creation boundary.
2. The library-owned creation route rejects encryption with `OperationBlocked`
   before it creates an output, for every supported writable format.
3. The caller receives a refusal rather than a silently unencrypted archive.

**Ownership/scope:** encrypted reading is separate and remains supported. The optional
Windows external-RAR bridge is also a separate API. This section preserves the
rejection behavior; it does not resolve the existing disagreement between scenario
documents' verification flags for this ID.

### SCN-CRE-04 — Create from a large dataset with progress

**Trigger:** use file-backed additions with a creation progress callback.

1. The facade validates input kinds, archive-internal names and output self-ingestion
   before dispatching each addition; recursive additions also preflight their manifest.
2. Both ZIP and libarchive report progress during chunked file/byte copying;
   small entries can fit in one chunk, and empty entries still notify. Creation
   has no precomputed aggregate total, so the callback receives `total=None`.
3. A break returns typed creation cancellation. A writer that has failed during
   emission is poisoned against further additions; partial output may remain.
4. On success, `finish()` finalizes the container and reports its terminal result.

**Ownership/limit:** file-backed inputs avoid a caller-built payload buffer, whereas
`add_file_from_data` starts with one. [Release measurements](../implementation/creation-memory-measurement.md)
found flat single-file RSS at 1/4 GiB but growth with recursive entry count for ZIP
and TAR (ticket `4ef67d2e`). Chunked copying does not bound retained metadata; the
literal 10GB+ case remains unmeasured.

### SCN-CRE-05 — Control compression overhead

**Trigger:** choose a level for precompressed or poorly compressible files.

1. The caller selects the level before constructing the writer.
2. ZIP `Store` selects the Stored method; other levels select Deflate settings.
   libarchive interprets levels per codec, so `Store` is not a universal promise
   to remove a compressed TAR format's filter.
3. The normal add/finalize flow produces the archive. The caller measures the
   resulting size and time for representative input before choosing a policy.

**Ownership/limit:** changing compression settings does not change which inputs or
entry names the caller owns, and does not enable encrypted or split creation.

## Additional Modification Walkthroughs

### SCN-MOD-02 — Remove entries

**Trigger:** `ModifyArchive::open`, `remove_entry`, then a consuming commit.

1. The handle takes its source lock and creates a modification tracker.
2. `remove_entry` compares separator-normalized names and records every matching
   source ID, returning the match count (zero is accepted). `remove_entry_by_id`
   selects one occurrence explicitly. A directory's trailing slash remains significant.
3. Commit validates the pending plan, then copies only retained entries into the
   staging archive and performs SCN-MOD-01's final installation sequence.

**Ownership/failure:** queuing a removal does not edit the original file. A full
rewrite is required; compressed output size is not guaranteed to decrease by the
removed entry's reported compressed size.

### SCN-MOD-03 — Replace an entry

**Trigger:** queue replacement bytes, a source path, or a stream for an existing entry.

1. The tracker queues removal of every matching source identity and adds the
   replacement. A zero-match replacement acts as an addition.
2. Preflight checks the resulting namespace and compression-format compatibility.
   `try_commit_changes` permits correction after preflight rejection without losing
   the typed handle; a consuming commit does not.
3. The session copies retained entries, writes the replacement payload through the
   selected writer, and installs the complete new archive after successful finalization.

**Ownership/limit:** owned replacement bytes and streams belong to the queued operation;
file-backed sources are read at commit. This is an archive rewrite, not an in-place
patch to compressed bytes. Metadata behavior follows the chosen replacement API
and modification options.

### SCN-MOD-04 — Modify a large archive

**Trigger:** queue a small change against a large modifiable ZIP or 7z archive.

1. Commit retains the source lock and allocates a private staging archive beside it.
   The source is read through libarchive; ZIP-specific metadata comes from its sidecar.
2. Retained file payloads stream to the output writer. A writer needing an exact
   header size stages an unknown-size source to a temporary file, learns its length,
   then replays it; staging enforces its own byte cap.
3. The output grows into a full replacement. Optional backup creation adds another
   archive-sized disk cost before the final atomic replacement.
4. Failure before installation leaves the source intact and removes owned staging;
   success transfers the new file to the source pathname and releases the handle.

**Ownership/limit:** disk usage scales with a complete rewrite, plus any backup or
unknown-size staging. Listing/tracker metadata and compressor state also consume
memory. This trace makes no measured throughput or peak-memory claim for “large”.

## Additional SFX Walkthroughs

These scenarios share SCN-SFX-01's bounded read and three-stage detector. Detection
reads bytes only; it never executes the stub. All positive results are `Probable`,
not `Confirmed`; backend opening and payload validation remain separate operations.

### SCN-SFX-02 — Detect WinRAR SFX

1. The caller passes a WinRAR executable to `Archive::detect_sfx`.
2. Header classification recognizes `WindowsPE`; the shared scan finds RAR or RAR5 magic.
3. The candidate's remaining-length gate must pass before the detector returns its
   format, payload offset and `Probable` confidence. This is not a RAR header CRC check.
4. A subsequent offset/open operation uses UnRAR when enabled and may still report
   a password, missing volume, or malformed-payload error.

### SCN-SFX-03 — Detect 7-Zip SFX

1. The caller supplies a PE stub followed by a 7z payload.
2. The detector classifies the stub, finds 7z magic in its scan window, and applies
   the candidate's remaining-length gate.
3. A passing candidate returns a probable 7z offset; opening at that offset uses
   the native SevenZ reader and performs the actual archive parse.
4. A signature beyond the scan window is not detected. No temporary payload copy
   is required by the SevenZ offset-opening backend.

### SCN-SFX-04 — Detect an ELF SFX

1. The caller supplies file bytes containing a recognized ELF identification header
   and an embedded archive signature within the scan window.
2. `StubType::detect` returns `LinuxELF` using header fields; no external executable
   parser or Linux process is launched.
3. Signature screening chooses a passing payload candidate and returns a probable
   result with its archive format and offset, or `NotSfx` when none passes.

**Verification limit:** synthetic ELF-byte detection on a macOS host does not verify
Linux builds or Linux runtime behavior.

### SCN-SFX-05 — Detect a script-interpreter SFX

1. A newline-terminated shebang identifies `ScriptInterpreter` in the header window.
2. The scanner considers the active ZIP, RAR/RAR5, 7z, gzip, bzip2 and xz signatures;
   it does not scan for TAR's fixed-offset `ustar` or ZIP central-directory magic.
3. Per-format screening rejects implausible candidates. A passing strong signature
   outranks gzip's weak two-byte magic, with offset ordering within each strength class.
4. The returned probable offset is data for a later backend open; the script is never run.

### SCN-SFX-06 — Reject a standard archive

1. The caller invokes SFX detection on an ordinary ZIP, RAR or 7z file.
2. The shared bounded read still occurs, but the header has no recognized executable
   or script stub and is classified `Unknown`.
3. Detection returns `NotSfx` before signature scanning. The caller can use ordinary
   archive opening; an SFX rejection does not mean the archive itself is corrupt.

### SCN-SFX-07 — Reject an executable without a payload

1. The header classifies as a recognized executable or script stub.
2. The signature scan finds no candidate, or every candidate fails its format screen.
3. Detection returns `NotSfx` without opening an archive backend or creating output.
   An actual open/read failure instead propagates as an error.

### SCN-SFX-08 — Reject an unknown stub

1. The bounded read contains an unrecognized custom prefix, possibly followed by
   valid-looking archive magic.
2. Stage 1 returns `StubType::Unknown`, and detection immediately returns `NotSfx`.
   Stage 2 does not run; incidental magic cannot override the stub requirement.
3. A caller that independently knows the payload offset may explicitly use
   `open_at_offset`, accepting backend validation and feature requirements there.

This preserves R0070-0076's rejection rule in AD-0060, which superseded the earlier
unknown-stub acceptance expectation. The detector owns only its temporary scan buffer
and input handle; no payload staging or output ownership begins during detection.

## Implementation pointers

- Handle ownership and public entry points: `src/archive/mode_split.rs`,
  `src/archive/facade.rs`, and `src/archive.rs`.
- Inspection and integrity reports: `src/inspection.rs`, `src/backend.rs`, and
  the backend wrappers in `src/ffi/`.
- Extraction preflight and containment: `src/extraction.rs` and `src/security.rs`.
- Creation, level mapping and callback behavior: `src/creation.rs`,
  `src/creation/manifest.rs`, `src/ffi/zip_writer.rs`,
  `src/ffi/libarchive_wrapper/writer.rs`, and `src/ffi/common.rs`.
- Modification planning, staging and replacement: `src/modification.rs`.
- SFX header classification, signatures and screening: `src/sfx/detection.rs`,
  `src/sfx/stub_types.rs`, `src/sfx/signatures.rs`, and `src/sfx/limits.rs`.
