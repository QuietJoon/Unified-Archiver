---
type: Design Analysis
title: "Why UnRAR's `File` class bridges the knowledge graph, and what that coupling means for the RAR wrapper"
description: "Graph-insight trace (2026-10-15) of UnRAR file opens, staging and global errors. The original five findings came from source reading; a dated F5 update records the executed timestamp probes and the listing repair."
tags: [design-analysis, architecture, insight, unrar, ffi, ADR-0019, ADR-0039, DCR-014]
timestamp: 2026-10-16T00:00:00Z
status: advisory
---

# Why UnRAR's `File` class bridges the knowledge graph

**Status: advisory.** This is an analysis, not a decision. Nothing in it changes a record, and no
code was changed to produce it. Where it says a record or a code comment is wrong, the fix is an
owner decision (records are content-immutable and take dated amendments).

## The question

The graphify knowledge graph of this repository (`graphify-out/`, incrementally updated 2026-10-15
at commit `1001c21`) listed this first among its suggested questions, as its top (sampled) bridge
node:

> Why does `File` connect `UnRAR File I/O` to `unrar/arcread.cpp`, `UnRAR Extraction Command`,
> … `unrar/rdwrfn.hpp · rdwrfn.cpp`?

(The report names all eleven communities; the list is abbreviated here.)

`File` here is UnRAR's own C++ class, declared in `src/ffi/native/unrar/file.hpp` inside the
vendored UnRAR 7.13 tree. It is not a Rust type. The graph gave it 78 edges: 64 stay inside its own
community (57 to its members and methods, 6 to type stubs it references, 1 from `file.hpp`), and 14
reach 11 other communities — archive reading, header reading, compressed-data I/O, extraction, four
recovery-volume fragments, and a system-header hub.

## Short answer

1. **As a graph signal, the bridge is mostly an artifact.** About 93% of `File`'s exact betweenness
   comes from shortest paths between the vendored C++ and the Rust/doc graph, and every such path
   runs through one of five spurious edges. Remove them and `File` falls from rank 9 to rank 93.
   The report's figure ("High betweenness centrality (0.104)", listed ahead of `String` at 0.089)
   is a sampled estimate that does not reproduce. See [Part 1](#part-1--the-graph-signal).
2. **The 11 communities are really four subsystems, and one of them is dead code in this build.**
   Three of the four recovery-volume communities point at code that `build.rs` does not compile.
   The fourth (`CalcFileSum`) is compiled, but its only callers are in that uncompiled code, and
   `RARDLL` compiles out the call sites that would enter recovery. The live couplings are archive
   reading, compressed-data I/O, and extraction output. See
   [Part 2](#part-2--what-file-actually-couples-in-this-build).
3. **The couplings that matter to the wrapper have no edge in the graph at all.** The graph has
   no edges across the FFI boundary and no knowledge of preprocessor conditionals. What `File`
   actually carries for this project is: the archive and every continuation volume opened *by
   name*, the extraction staging file created and written *by name* by UnRAR, and every read,
   write, seek or close failure reported through one *process-global, sticky* error object (a
   failed open comes back as a return value).
4. **Tracing that coupling surfaced five correctness findings** about the RAR wrapper — error
   isolation under `UNRAR_LOCK`, write-side error labels, FILECOPY entries that are never extracted,
   the recovery-percentage parser, and timestamp conversion — and a record (AD-0019) whose stated
   rationale does not match the vendored source. See [Part 3](#part-3--findings-for-the-rar-wrapper).
   All of them come from reading source. None was executed.

## Method and evidence classes

Five independent tracers each took one lens — archive reading and volumes, extraction and the write
side, recovery volumes, the Rust/UnRAR boundary, and the graph structure itself. Each tracer's
findings then went to a separate adversarial verifier instructed to refute them against the source.
This document uses the verified form of every claim: where a verifier corrected a detail, the
correction is what appears here; claims a verifier refuted are left out.

Every claim carries one of four evidence classes:

| Tag | Meaning |
|---|---|
| **[source]** | Read in the code that does it. This is not runtime verification. |
| **[executed]** | Demonstrated by running something. Here that means only graph computations, a heuristic regex scan of the vendored source, and `git` commands — no build, test, or archive was run. |
| **[inferred]** | Reasoned from source; the end-to-end behaviour was not observed. |
| **[graph]** | Read from `graphify-out/graph.json` only. |

The vendored tree is UnRAR 7.13, a release rather than a beta (`version.hpp`: `RARVER_BETA` 0, dated
2025-07-28), with `RAR_DLL_VERSION` 9 in `dll.hpp`. Git records no code change to it since import
**[executed]**; it has not been diffed against the upstream release. Every UnRAR behaviour below is
therefore the behaviour of the imported tree — upstream 7.13 if the import was pristine, which is
unverified — and a version bump can change any of it.

The hermetic build (`build.rs`, AD-0039) defines `RARDLL` on every target, plus `SILENT` on Windows;
on Unix `os.hpp` turns `SILENT` on whenever `RARDLL` is set **[source]**. Those two macros decide
most of what follows.

## Part 1 — the graph signal

### The headline number does not reproduce

graphify's report computes betweenness with `k=100` sampling. Rerunning that exact call on the saved
`graph.json` gives `File` 0.089, not 0.104, and puts `String` ahead of it **[executed]**. Under five
random node orders with the same `k` and seed, `File`'s sampled value ranged from 0.048 to 0.089,
and `File` led the filtered bridge list in only two of five **[executed]**. Exact betweenness is
0.081, rank 9 of 8,751 nodes; among the non-file, non-concept nodes the report ranks, it is rank 2
behind `String` **[executed]**. The report's ordering, `File` ahead of `String`, is sampling noise;
quote the exact figure if any.

### Five artifact edges carry most of it

The vendored UnRAR subgraph is 2,121 nodes, 24% of the graph. It connects to the Rust and document
graph through exactly five edges, all spurious **[executed]**:

- three `implements` edges from the Rust error types `ArgvError`, `ProgramVetError` and `RarCliError`
  (their `impl std::error::Error`) to UnRAR's field `FindData::Error` (`bool Error;`), a name
  mis-resolution;
- two shared stub nodes, `io` and `time`, that stand both for `os.hpp`'s `#include <io.h>` /
  `<time.h>` and for Rust's `std::io` / `std::time`.

A sixth artifact sits inside UnRAR: `os.hpp`'s `#include <sys/file.h>` resolved to the `File` class.
It is `File`'s only `imports` edge and its only edge to the "System Header Imports" community.

Pairs that the five boundary edges separate carry 92.7% of `File`'s exact betweenness; only 4.5%
comes from UnRAR-to-UnRAR pairs **[executed]**. (Split by endpoint class instead, 80.4% comes from
pairs with one UnRAR endpoint and one non-UnRAR endpoint, but empty-source stubs sit on both sides of
the boundary, so that split understates what the edges carry.) Removing the five boundary edges
leaves `File` in a 2,584-node island and drops it from 0.081 to 0.0059, rank 93 **[executed]**.
Inside that island, `File` is a real but secondary hub: rank 7 (0.068), behind `rar.hpp`, `Unpack`,
`ComprDataIO`, `Archive`, `unpack.hpp` and `RAROptions`. If the internal `sys/file.h` artifact edge
is also removed, it is rank 10 (0.061), with `model.hpp`, `RarTime` and `dll.hpp` also ahead of it
**[executed]**.

The same artifacts explain why vendored C++ takes three of the graph's exact top-10 betweenness slots
(`os.hpp` #1, `rar.hpp` #2, `File` #9, with the shared stub `io` #3). With the artifact edges
removed, only `rar.hpp` stays in the top ten **[executed]**.

### The bridges are type mentions, and the communities are fragments

Every one of the 13 non-import cross-community edges is a type mention, not a call: a member
declaration (`File *SrcFile;` in `RawRead` and `ComprDataIO`, `File *SrcFile[256];` in
`RecVolumes3`, `File *f;` in `RecVolItem`), a parameter type (`RawRead::RawRead`,
`ComprDataIO::SetFiles`, `Archive::ReadSubData`, `CmdExtract::ExtractFileCopy`,
`CmdExtract::ExtrCreateFile`, `FileCreate`, `CalcFileSum`, `RecVolumes5::ReadHeader`), or the one
real inheritance, `class Archive:public File` **[source]**.

Clustering split the vendored tree finely: 84 of the 408 communities contain UnRAR nodes, and 53 of
its 98 source stems are spread over more than one community **[executed]**. Of `File`'s 11 neighbour
communities, four are recovery-volume fragments, two are pieces of `rdwrfn`, and two are pieces of
the archive class **[executed]**. Grouped by subsystem they are four: archive reading (including raw
header reading), compressed-data I/O, extraction, and recovery volumes — plus the header-import
artifact **[inferred]**. The grouping is this analysis's judgement, not something the graph computes.

### What the graph cannot see

- **The FFI boundary.** Each Rust `extern` function in `src/ffi/unrar.rs` is a separate node from
  its `dll.cpp` definition, and the two `#[repr(C)]` structs are separate from their `dll.hpp`
  counterparts, with no edge between any of them (eight function pairs, two struct pairs)
  **[executed]**. Adding the eight function edges after removing the six artifact edges leaves
  `File` minor (rank 78), and `dll.cpp` and the two `RARReadHeaderEx` nodes join the top bridges
  behind `super`, `_` and `rar.hpp`; added to the unmodified graph, the same edges leave `File` at
  rank 9 **[executed]**. Even in the cleaned counterfactual the FFI-to-`File` paths run through the
  include hub (`dll.cpp` → `rar.hpp` → `file.hpp`); the real chain — `dll.cpp`'s `DataSet` holds
  `Archive Arc`, and `Archive` is a `File` — has no graph edge.
- **Most of `File`'s real users.** A heuristic regex scan of the source finds 59 type uses of `File`
  in 24 files outside `file.cpp`/`file.hpp`; the graph has 13 genuine in-edges from 10 files
  **[executed]**. Missing are
  the uses this project depends on: `CmdExtract::ExtractCurrentFile`'s `File CurFile` (the
  extraction output), `QuickOpen`'s reads through the archive, and the by-name `Open`/`Close` calls
  in `dll.cpp` and `volume.cpp`'s `MergeArchive` **[source]**.
- **Preprocessor conditionals.** The graph keeps `calls` edges from `ExtractCurrentFile` and
  `MergeArchive` to `RecVolumesRestore`, but both call sites are compiled out under `RARDLL`
  **[source]**.

**Consequence for graph use on this repository.** Before treating graphify's bridge, god-node or
"surprising connection" output as architectural evidence, exclude `src/ffi/native/unrar/` from the
corpus or suppress the six artifact edges. No contract should be argued from a graph path between
Rust code and UnRAR C++.

## Part 2 — what `File` actually couples, in this build

### Archive reading: one `File` per handle, opened by name

`RAROpenArchiveEx` allocates one `DataSet { CommandData Cmd; Archive Arc; CmdExtract Extract; }` per
handle and opens the archive with `Arc.Open(ArcName, FMF_OPENSHARED)` **[source]**. `Archive::Open`
unloads its quick-open cache and calls `File::Open` **[source]**. The descriptor lives inside the
opaque handle; no DLL export exposes it, so the Rust side can only `stat` the *path* around an open
it cannot observe **[source]**. That is the sliver DCR-014 already records as "accepted-permanent
for the path-only backends".

`RAROpenArchiveEx` opens **only the named file**. It reads the named file's headers up to the first
file header and seeks back. Because the Rust side never passes a comment buffer (a split comment
would reach `MergeArchive`) or a mark-of-the-web list (on Windows that would also read the archive's
Zone.Identifier stream), nothing else is opened and `MergeArchive` is never called **[source]**.

Continuation volumes are opened later, **by UnRAR itself, by name**, inside `MergeArchive`: close the
current volume, derive `NextName` from the current file name by string manipulation, open it; if that
fails, try an old-style numbering alternate name; only then ask the callback (`RAR_VOL_ASK`)
**[source]**. After a successful open it checks the file is a RAR, then notifies the callback with
`RAR_VOL_NOTIFY` (wide, then narrow) and the name it actually opened, whether or not `RAR_VOL_ASK`
was used **[source]**. `MergeArchive` runs from `RARReadHeaderEx` at an end-of-archive marker, from
`RAR_SKIP` of a split header, and from `ComprDataIO::UnpRead` in the middle of decoding a split
entry **[source]** — so each walk reopens every continuation volume it reaches: the listing walk,
`extract_all` and `test_integrity` reach every volume, and a single-entry extraction reaches the
volumes up to its target.

`RawRead` reads headers through a `File*` that is the `Archive` itself, so header bytes go through
`Archive::Read`, which serves a read from the RAR5 quick-open copy when one is loaded and the read
falls inside a cached header record, and otherwise reads the file **[source]**.

### Compressed-data I/O and the extraction output

When the Rust side extracts a RAR entry to disk, UnRAR's `File` class writes the file
**[source]**. `unrar_extract_atomic` creates a sibling `NamedTempFile` and calls `RARProcessFile`
(`RARProcessFileW` on Windows) with `RAR_EXTRACT` and the temp path as the destination name;
`dll.cpp` puts it in `DllDestName`; `ExtractCurrentFile` uses it as the output name and calls
`ExtrCreateFile` → `FileCreate` → `File::Create` **[source]**. The memory and stream extraction
APIs stage through the same function into a temporary directory, so they write to disk too
**[source]**. (DEF-004 itself was closed on 2026-09-05 once the `UCM_PROCESSDATA` sink route
existed; `docs/project/stub-manifest.md` records this staging as the cost of the pull-shaped API, not
as an open deferral.)

UnRAR creates the staged file itself, writes the decoded data into it, and then applies the
archive's modification time and mode to it **[source]**. Rust owns everything around that: the
overwrite decision, path sanitising, the final `fsync`-then-rename, and the `preserve_*` opt-outs
**[source]**. `AtomicOutputFile` is not used for RAR, because UnRAR holds the write descriptor
**[source]**. Two UnRAR settings hold the contract up: `OVERWRITE_ALL` (so UnRAR truncates the
staged temp instead of skipping it) and `KeepBroken = false` (so `File`'s destructor deletes a
partial file after a CRC failure or an abort) **[source]**. Changing either would break staging
silently **[inferred]**.

`ComprDataIO::UnpWrite` calls the `UCM_PROCESSDATA` callback *before* `DestFile->Write` and before the
hash update **[source]**. A Rust cap or cancel therefore stops the crossing block before it reaches
disk. Only `stream_payload_to_sink_by_listing_id` and `test_integrity` use `RAR_TEST`, where the
output `File` is never opened and the bytes reach Rust only through the callback — before UnRAR
compares the CRC **[source]**.

### Recovery volumes: present in the source, absent from the build

`recvol.cpp` — the only file that `#include`s `recvol3.cpp` and `recvol5.cpp` — is in neither of
`build.rs`'s source lists, matching the upstream makefile's library target **[source]**. Every
`RecVolumesTest`/`RecVolumesRestore` call site in `extract.cpp` and `volume.cpp` is under
`!defined(RARDLL)` **[source]**. `CalcFileSum` is compiled (in `filefn.cpp`) but its only callers are
in the uncompiled `recvol3.cpp`/`recvol5.cpp` **[source]**. So three of the four recovery bridges
point at recovery-volume types whose definitions are not compiled — their `recvol.hpp` declarations
still reach every translation unit through `rar.hpp`, but generate no code — and one points at
compiled code nothing calls. No symbol check on the built library was run **[inferred for the
binary]**.

The recovery information the crate reports does not use that code either. `has_recovery_record`
reads the `ROADF_RECOVERY` flag that `RAROpenArchiveEx` sets from the main header **[source]**.
`recovery_percentage` is computed by Rust, which reopens the archive with `std::fs::File` and walks
the headers itself; UnRAR's computed percentage is not exposed by the DLL API **[source]**.

### The channel the graph does not show: errors

`File` keeps no global state of its own, but it reports failures through UnRAR's single
process-global `ErrorHandler ErrHandler` (`global.hpp`) **[source]**. A failed read records
`RARX_READ` and, in this `SILENT` build, the read returns 0 instead of throwing; a failed close
records `RARX_FATAL`; a failed write throws `RARX_WRITE` **[source]**. A failed open is different:
`File::Open` just returns false, and the caller handles it **[source]**. `RARReadHeaderEx` and
`RARProcessFile` return `RarErrorToDll(ErrHandler.GetErrorCode())` whenever the handle's own
`Cmd.DllError` is 0, so the global decides their result, and the only reset reachable through the
DLL is `ErrHandler.Clean()` in `RAROpenArchiveEx` **[source]**. This is the coupling that matters
most for the wrapper, and the graph has no edge for it.

## Part 3 — findings for the RAR wrapper

Ordered by how much they bear on the crate's contracts. "Mechanism" and "consequence" are tagged
separately where they differ. None of these was reproduced by running code; the table after the
findings gives the smallest probe that would confirm each.

### F1. `UNRAR_LOCK` serialises UnRAR calls but does not isolate their error state

- **Mechanism [source].** `ErrHandler`'s exit code is sticky. `SetErrorCode` never clears it: a
  warning or user break sticks only over success, `RARX_CRC` replaces anything but `RARX_BADPWD`,
  `RARX_FATAL` replaces only success or a warning, and every other code overwrites whatever is
  there. Thrown errors set it before throwing, and only `RAROpenArchiveEx` clears it. On success,
  `RARReadHeaderEx` and `ProcessFile` both return `RarErrorToDll(ErrHandler.GetErrorCode())`. The
  per-handle `Cmd.DllError` is sticky too: only `ProcessFile` resets it, so the next
  `RARReadHeaderEx` on the same handle returns whatever the last `ProcessFile` left. The Rust side
  takes `UNRAR_LOCK` around each FFI call, not around a walk.
- **Consequences [inferred].** After one CRC failure, every later call that reaches the common
  return, on *any* handle, returns `ERAR_BAD_DATA` until some thread opens an archive or a later
  read, open, write or create error replaces the code. That covers every successful header read,
  every test or extract, and a skip of an entry that is not split; the end-of-archive return and the
  skip of a split entry return early and are not affected. `test_integrity` on a
  damaged entry most likely ends in `OperationBlocked` ("could not advance past a damaged entry")
  instead of a per-entry report, and its recovery `RAR_SKIP` would skip the *next* entry even if it
  succeeded, because `ProcessFile` has already advanced. Across threads, a healthy archive's walk
  can fail with a false `Corruption`, and any thread's open (every `fresh_handle` does one) can wipe
  another walk's pending error. A cancel, cap or sink abort (a `-1` from the `UCM_PROCESSDATA`
  callback), or a missing password for an archive with encrypted headers
  (`Archive::RequestArcPassword`), leaves `RARX_USERBREAK` behind, which maps to `ERAR_UNKNOWN` on
  later calls; a missing password for an encrypted file entry sets only that handle's `DllError`.
- **Record mismatch [source].** AD-0019 names "file-pointer registries and codec scratch buffers" as
  the global state; the vendored 7.13 has no such registry (`File::RemoveCreated` survives only as a
  declaration in `file.hpp`; nothing in the vendored tree defines it). The lazily initialised state
  the lock actually serialises is `ErrHandler`, the Rijndael tables built on first use, and the RAR3
  decode tables filled on first use in `Unpack::Unpack29`. The `consio` statics are compiled, but
  only command-line parsing writes them, and no DLL entry point reaches it. AD-0019 also says each
  FFI call is self-contained; the sticky codes contradict that. The `UNRAR_LOCK` doc comment in
  `src/ffi/wrapper.rs` ("error codes", "encryption tables") is closer to the source.
- **To confirm.** A non-solid RAR with three or more entries and a flipped payload byte in entry 2,
  through `test_integrity`; then a two-thread run (damaged archive extracting, healthy one listing).
  The repository has no RAR fixture with a damaged payload, and the RAR tests are `file_serial(rar)`,
  so the current suite cannot expose this.

### F2. Write-side errors name the wrong file, and some faults look retryable

- **Mechanism [source].** `unrar_extract_atomic` maps `ERAR_ECREATE` and `ERAR_EWRITE` with the
  archive path, though they concern the destination. A failed close of the destination records
  `RARX_FATAL`, which `RarErrorToDll` maps to `ERAR_EREAD`, reported as an archive *read* error.
  `RARX_FATAL` also covers deterministic faults (unknown encryption version, seek errors), so they
  reach Rust as retryable-looking I/O. `RARX_WARNING` and `RARX_USERBREAK` map to 21, and codes 21,
  23 and 25 fall through to a generic "UnRAR error code: N".
- **Missing volume during extraction [source, except where marked].** With an extract context
  installed (`extract_all`, and memory or stream extraction with a byte cap), a missing volume gets
  the typed missing-volume diagnostic. `extract_file_with_options` and uncapped memory or stream
  extraction install no context; the handle callback then records the abort where
  `unrar_extract_atomic` never looks, so the error is `ERAR_EOPEN` naming the opened volume. On the
  Unix directory-at-next-name branch the callback is never asked, and the failure surfaces as
  `ERAR_BAD_DATA` **[inferred]**.
- **Consequence [inferred].** Callers that classify retryability or blame by path get the wrong
  answer for disk-full and close failures. `unrar_extract_atomic` knows both the temp and the final
  path and could relabel.

### F3. FILECOPY entries are dropped as hard links

- **Mechanism [source].** `parse_header_named` maps RAR5 redirection type 5 (`FSREDIR_FILECOPY`,
  what RAR's `-oi` switch, "Save identical files as references", produces) to `EntryType::HardLink`.
  `extract_all` reports `SkippedHardLink` and skips it; single-entry paths reject it.
  `ExtractFileCopy` — one of the graph's bridges — is therefore unreachable, and UnRAR's reference
  machinery is only populated by `ExtractArchive`, which the DLL never calls.
- **Consequence [inferred].** A FILECOPY entry is a regular file whose content repeats an earlier
  one; `unrar x` produces it, the crate does not. Materialising it would have to be a Rust-side copy.
  No record mentions FILECOPY handling. Product decision.

### F4. `recovery_percentage` is a second reader with its own gaps

- **Mechanism [source].** `parse_rar5_recovery` returns at the *first* RAR5 service header: if it is
  not `RR`, the answer is `None`. `parse_rar4_recovery` reads the 8 bytes after a `0x78` block's base
  header as two counts, but UnRAR's `ProtectHeader` lays those bytes out as `DataSize`, `Version`,
  `RecSectors` and part of `TotalBlocks`; the 100% cap hides the result. The synthetic RAR4 tests
  build the Rust layout, and every real recovery fixture is RAR5.
- **Consequences [inferred].** A RAR5 archive with both a comment and a recovery record plausibly
  reports `has_recovery_record() == true` and `recovery_percentage() == None`. RAR4 percentages are
  unverified against any real archive.

### F5. Timestamps come from two different conversions

- **[source].** The on-disk mtime of an extracted RAR file or directory is set by UnRAR from the
  header time; DD-020-002's FILETIME conversion applies only to the listing. Only mtime is requested.
- **[inferred].** For a pre-1970 entry the listing falls back to DOS time, whose 7-bit year field
  wraps for years before 1980 (1969 lists as 2097), while the extracted file gets the true time.
  Sub-second precision depends on `UNIX_TIME_NS`, which needs `_POSIX_C_SOURCE` or Apple arm64; Intel
  macOS plausibly gets whole seconds. Neither was checked by building.

**Executed update, 2026-10-19 (ticgit `5ac89b21`).** The original inference above
was partly wrong. A valid RAR5 member storing 1969-06-15 03:30:45.5 UTC listed a
2042 date; a member without mtime listed a 2057 date. Removing the DOS fallback
makes both list `None`, as the existing FILETIME policy requires. The real-archive
regressions fail before the change and pass after it; a post-epoch half-second
control remains exact. The SDK populates the FILETIME fields for every supported
RAR generation, including DOS-based RAR4 headers.

Extraction did not preserve the true historical time either: the stock 7.23
tool produced a 2554 date on the Temp volume, while the library's Scratch-volume
probe reached the signed-nanosecond ceiling. `RarTime::GetUnixNS` subtracts the
epoch offset unsigned. Ticket `b8767f9b` owns this separate filesystem metadata
repair; it is not fixed by the listing change.

Preprocessing `rar.hpp` with the actual build defines confirms `UNIX_TIME_NS` on
arm64 macOS and its absence on x86_64 macOS. This is a compile-time observation:
the current host rejects x86_64 execution. Ticket `b81fcef0` retains the Intel
runtime/precision check pending a suitable execution environment. The tests and
fixture layout are in `tests/rar_timestamp_test.rs`.

#### F5 filesystem repair — 2026-10-19

Ticket `b8767f9b` repairs the separate extraction defect described above.
The private header reader retains a nonzero pre-1970 FILETIME on Unix. Bulk and
single-file extraction pass it to staged-file finalization; directories use the
same checked restoration helper after the bulk walk has installed all children.
Rust subtracts the FILETIME offset from `UNIX_EPOCH`, sets the mtime through the
open file handle, and reads it back. A failed conversion, setter, or exact readback
returns `ArchiveError::Io`. Files fail before the atomic install; directories can
already exist when metadata restoration fails. Listing timestamps remain `None`.

This uses the existing Rust finalization boundary instead of changing the SDK's
shared time arithmetic and ignored-syscall policy. It also keeps timestamp opt-out
outside historical-time validation: an unrepresentable archived time can still be
extracted with `with_preserve_times(false)`. Vendored source is unchanged. Ordinary
post-epoch timestamps continue through the native path, so this does not resolve
the separately blocked Intel precision question.

On arm64 macOS with the Scratch filesystem, the regression first failed with the
future signed-nanosecond ceiling, then passed for bulk, single-file, and empty
directory extraction. Both the independent 1969 half-second oracle and the 100 ns
instant before 1970 were preserved exactly. A direct filesystem probe could not
round-trip 1601-01-01 plus 100 ns; extraction now returns an I/O error without
installing the staged file, while timestamp opt-out succeeds with current mtime.
The populated-directory regression also failed before moving restoration past
child installation. All seven timestamp tests passed, including unchanged listing
and post-epoch controls. These observations establish this host/filesystem's behavior; no new
non-macOS or Intel runtime result is claimed.

### Windows-specific observations (deferred)

Per the standing owner policy, these are recorded but not pursued: `Archive::ReadSubData` is live on
Windows through NTFS stream extraction (`ExtractStreams`) while it is dead on Unix **[source]**; the
Windows-only `UNRAR` macro in `build.rs` is not referenced by any vendored source **[source]**.

## What would turn these into executed evidence

| Finding | Smallest probe |
|---|---|
| F1 | Damaged-payload non-solid RAR (≥3 entries) through `test_integrity`; two-thread damaged/healthy run |
| F2 | `extract_file_with_options` onto a full filesystem; a multi-volume extract with a missing part through `extract_file_with_options` and through `extract_all` — check the error kind and the path it names |
| F3 | `rar a -oi` archive with duplicate files, then `extract_all` |
| F4 | `rar -rr -z` RAR5 archive; a real RAR4 archive with a recovery record |
| F5 | Extract a RAR5 entry with a pre-1970 mtime and compare the listed `modified` with the on-disk mtime; on Intel macOS, check whether `UNIX_TIME_NS` is defined |
| Recovery dead code | `nm` on the built UnRAR static library: expect no `RecVolumes3`/`RecVolumes5` symbols, and `CalcFileSum` defined (in `filefn.o`) with no undefined reference to it from any other member |
| Provenance | Diff `src/ffi/native/unrar/` against the upstream unrarsrc 7.13 release |

## Related records

- [AD-0019: UnRAR process-wide mutex](../../records/AD-0019-unrar-process-wide-mutex.md) — F1
- [AD-0039: hermetic UnRAR build](../../records/AD-0039-hermetic-unrar-build-and-artifact-purge.md) — the build that decides which code exists
- [DCR-014: read handle bound to archive file identity](../../records/DCR-014-read-handle-bound-to-archive-file-identity.md) — the first-volume identity check described in Part 2
- [DD-020-002: UnRAR FILETIME epoch offset](../../records/DD-020-002-unrar-filetime-epoch-offset.md) — F5

## Provenance

- Graph: `graphify-out/graph.json` (git-ignored, not committed), built at commit `1001c21` — a
  2026-10-15 incremental update over a 2026-09-22 full build. The Part 1 figures are reproducible
  only from that local artifact or a rebuild, and a rebuild may differ.
- Source traced: the working tree at commit `4646f5b`; no file under `src/ffi/`, `build.rs` or the
  vendored tree changed between the two commits.
- Five lens tracers and five adversarial verifiers (2026-10-15). Verifiers corrected details in about
  half the findings and refuted one tracer inference (that UnRAR does not write extraction output);
  only verified forms are used here.
- The finished text was then reviewed claim by claim by five further reviewers against the source,
  the graph and the verified findings (2026-10-16); their corrections are applied.
