---
type: Reference
title: Creation memory measurements
description: Release measurements distinguish bounded file-payload buffering from entry-count-dependent creation metadata.
tags: [implementation]
generated:
  by: codex/gpt-6
  at: 2026-10-19T11:06:08Z
---

# Creation memory measurements

On 2026-10-19, ZIP and TAR creation used the same peak resident memory for one
1 GiB file and one 4 GiB file. Recursive creation used substantially more memory
when the number of files grew fourfold. **Creation memory is not bounded
independently of entry count for either format's recursive path.**

This supplies the missing measurement for SCN-CRE-04; it does not mark the whole
scenario complete. Defect ticket `4ef67d2e-b791-41af-ad93-ab6d98c781c1` tracks the
choice of a remedy while preserving source-set pinning and namespace checks.
The scenario's literal 10GB+ workload, 7z creation, other compression settings,
and other platforms were not measured.

## Results

The table gives all three samples in bytes and their median in MiB
(1 MiB = 1,048,576 bytes). Each sample ran in a separate process. The many-file
inputs were flat directories of 4 KiB files, totalling 64 and 256 MiB.

| Input | Format | Peak RSS samples, bytes | Median, MiB |
|---|---|---|---:|
| Empty archive baseline | ZIP | 2195456 / 2195456 / 2195456 | 2.094 |
| Empty archive baseline | TAR | 2342912 / 2342912 / 2342912 | 2.234 |
| One 1 GiB file | ZIP | 2654208 / 2654208 / 2654208 | 2.531 |
| One 4 GiB file | ZIP | 2654208 / 2654208 / 2654208 | 2.531 |
| One 1 GiB file | TAR | 2605056 / 2605056 / 2605056 | 2.484 |
| One 4 GiB file | TAR | 2605056 / 2605056 / 2605056 | 2.484 |
| 16,384 files × 4 KiB | ZIP | 24903680 / 24641536 / 24723456 | 23.578 |
| 65,536 files × 4 KiB | ZIP | 83968000 / 86851584 / 83591168 | 80.078 |
| 16,384 files × 4 KiB | TAR | 17481728 / 17252352 / 17645568 | 16.672 |
| 65,536 files × 4 KiB | TAR | 58327040 / 57655296 / 60030976 | 55.625 |

All 30 archive processes exited zero. After each process exited, independent
Python ZIP/TAR readers checked that every expected file name appeared once, every
payload byte, and the total length. All checks passed. That run's verifier
compared member names without their directory part; the current recipe compares
full member paths (see below). Creation callbacks reported the exact
cumulative payload size and `total=None`; the callback retained only two counters.

## Reproduce

From a clean checkout with the normal macOS build dependencies installed, choose
an existing project directory on a mounted scratch volume with at least 43 GiB
free, then run:

```sh
TMPDIR=/Volumes/Scratch/Temp/codex/Unified-Archiver python3 scripts/measure-creation-memory.py
```

The script refuses a missing or relative `TMPDIR`, checks free space, and creates
a unique `creation-memory-*` directory there. It retains inputs, outputs and
evidence for inspection. It does not set `CARGO_TARGET_DIR` or `--target-dir` and
does not remove existing artifacts. Generated inputs and archive outputs remain
under that explicit `TMPDIR`.

The script builds the existing example using:

```sh
cargo build --locked --release --example create_archive --message-format=json
```

It selects the executable from Cargo's artifact message and checks opt-level 3
with debug assertions disabled. A worker refuses a debug build. The script then
copies that executable into the run directory, checks the copy's SHA-256 before
every sample, and launches only the copy, so a later build into the shared
target directory cannot change what is measured. The report keeps Cargo's path
as `built_binary` and the copy's path and hash as `binary` and `binary_sha256`.
Only the executable is frozen: the copy still loads the dynamic libraries it
names, such as libarchive. Each measured command has this form, with `FORMAT`,
`SHAPE`, `SOURCE` and `OUTPUT` replaced by the recorded case values:

```text
/usr/bin/time -l <run-directory>/create_archive --memory-case FORMAT SHAPE SOURCE OUTPUT
```

The worker uses `Archive::create` and `add_file_from_path` for `single`, or
`add_directory_recursive` for `many`, followed by `finish`. ZIP uses the default
normal Deflate setting; TAR is uncompressed. This mode is explicitly requested
through `--memory-case`; ordinary `cargo test` never invokes the measurement.
`--quick --repeats 1` runs a small harness check and is not the full measurement.

Before the build, the report records the SHA-256 of every file under `src/`
(which holds the vendored UnRAR sources) and of `Cargo.toml`, `Cargo.lock`,
`build.rs`, `.cargo/config.toml`, `examples/create_archive.rs` and the script
(`source_sha256`, `null` for an absent file), plus one combined
`source_fingerprint`. After the last sample it computes the fingerprint again.
If any input changed, the run fails and the report lists the changed paths in
`source_changed`. On a modified working tree these hashes identify the bytes
that were measured, where `git status` names only the changed paths.

After each sample, independent Python ZIP/TAR readers compare every member's
full relative path with the generated layout: `large.bin` for the single file,
or the source directory's own entry and its files under that directory's name
for the recursive case. Missing, repeated, unexpected and non-normalized members
fail the run, as do a non-zero payload byte and a wrong payload length.

Each command runs in its own process group. If the driver fails or is
interrupted while a command runs, it sends that group SIGTERM, then SIGKILL after
10 seconds or at a second interrupt, reaps the command, and records
`interrupted`, the signals sent and the native status. Records are replaced
atomically, so a failed write leaves the previous record in place.
`python3 -I -B scripts/test_measure_creation_memory.py`, with `TMPDIR` set as
above, checks these behaviours with stub processes and never starts Cargo.

The actual invocation used
`TMPDIR=/Volumes/Scratch/Temp/codex/Unified-Archiver/resolve-20261019` and the same
path for `UNIFIED_ARCHIVE_TEMP_DIR`. The [committed sample data](creation-memory-2026-10-19.json)
contains the exact command, input bytes/count, native status and peak for each
sample, plus build and executable identity. The original run directory is
`creation-memory-57q3ennv` under that `TMPDIR`; its `report.json`, individual
process records, stdout and stderr are retained locally. That run used the
first report schema: it hashed only `Cargo.toml`, `Cargo.lock`, the example and
the script, and launched the executable from the shared target path. The
private executable copy, the hashes of every build input and the full-path
member check came later. The run's tracked inputs were clean at the recorded
revision.

## Measurement conditions and controls

- Revision: `72f0a3d6e97acbff294779f0485685c5224ad3b1`; tracked inputs were clean.
- Host: Apple M4 Pro, 64 GiB RAM, arm64 macOS 26.7.1 (25G241), Darwin 25.6.0.
- Toolchain: rustc 1.99.1 (`58cf8f9c3`, 2026-10-13), LLVM 23.1.1.
- Profile: release, default Cargo features, existing target directory
  `/Volumes/Scratch/cargo_target/ua`.
- Linked libarchive: `/opt/homebrew/opt/libarchive/lib/libarchive.13.dylib`,
  Mach-O current version 22.10.0, compatibility version 22.0.0.
- Executable SHA-256:
  `53e06ea95f2f3e325c8d557d72c472944a4ae95f1a65b48276935fddf6ba73a5`.
- Metric: macOS `/usr/bin/time -l` maximum resident set size, in bytes. It covers
  the worker's Rust and native allocations, allocator caching and resident code;
  it is not a live-heap counter. The compiler, input generator and archive verifier
  ran outside the measured worker.
- Controls: separate Python children with zero and 128 MiB byte arrays. The probe
  had to detect at least 96 MiB of additional RSS before archive measurements ran.
  Both native statuses and observed values are in the sample data.
- Conditions: three sequential samples per case, no cache flush, zero-filled
  sparse single-file inputs and ordinary zero-filled small files. This is a
  compressible workload, not a worst-case compressor test. The host was shared;
  load averages before the run were 10.41 / 7.85 / 8.24 and after it were
  10.26 / 11.02 / 9.71. No speed claim is made.
- Completion: the driver and release build exited zero; native terminal output
  archive `9d94412938b0d92f`. There are no omitted or failed archive samples.

No creation-specific numeric ceiling has been approved. The extraction-only
100 MB target is not applied here. Flat RSS over these two single-file sizes is
evidence for the measured route and workload, not proof for every archive size,
codec, platform or input distribution.

## Why file count changes the result

The source supports an entry-metadata explanation for the observed growth:

- `src/creation/manifest.rs` retains `SourceManifest.entries` as
  `Vec<ManifestEntry>` for the complete recursive source set.
- `src/write_namespace.rs` retains file paths, directory paths and emitted
  directory names in `NamespaceTracker` hash sets.
- The locked `zip` 2.4.2 writer retains central-directory data in
  `IndexMap<Box<str>, ZipFileData>` until finalization.

These are source-backed explanations, not an allocation-profile attribution of
each measured byte. Removing them would affect source pinning, collision checks,
rollback or ZIP finalization. The follow-up compares disk-backed metadata, an
explicit creation resource budget, a revised memory guarantee, and a staged
budget-plus-spill approach. It awaits a contract decision; this measurement does
not authorize dropping those correctness guarantees.
