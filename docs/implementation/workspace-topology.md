---
type: Workspace Topology
title: "Workspace Topology"
description: "Repo layout, package members, and structural conventions."
tags: [implementation]
timestamp: 2026-05-01T00:00:00Z
status: active
---

# Workspace Topology

Repo layout, package members, and structural conventions.

## Repo Layout

Selected source and documentation paths; test children and smaller helpers are omitted.
The entries marked local-only are ignored by Git and need not exist in a fresh checkout.

```
unified-archive/
├── src/
│   ├── lib.rs                      # Public crate surface
│   ├── archive.rs                  # Archive module root: ArchiveState + backend routing + finish()
│   ├── entry.rs                    # ArchiveEntry, EntryType, FileAttributes
│   ├── error.rs                    # ArchiveError enum
│   ├── format.rs                   # ArchiveFormat detection + capabilities
│   ├── format/
│   │   └── multipart.rs            # Public volume naming and VolumeSetReport API
│   ├── options.rs                  # ExtractionOptions, CompressionOptions, ProgressCallback
│   ├── options/
│   │   └── writable_format.rs      # WritableFormat, re-exported by options and the crate root
│   ├── security.rs                 # Path sanitization, ExtractionLimits
│   ├── inspection.rs               # list_files, find_entry, validate, multi-part
│   ├── extraction.rs               # extract_all, extract_file, shared sequential selective extraction, progress
│   ├── creation.rs                 # ArchiveState creation/add methods and WriteBackend
│   ├── creation/
│   │   └── manifest.rs             # Single-walk recursive source manifest and revalidation
│   ├── modification.rs             # ArchiveState modify/commit implementation
│   ├── streaming.rs                # StreamingExtractor (Read trait wrapper)
│   ├── stream_crc.rs               # Module declarations and public checksum re-exports
│   ├── stream_crc/
│   │   ├── codec.rs                # Shared framing-error classification
│   │   ├── codec/
│   │   │   ├── gzip.rs             # GZIP checksum parsing
│   │   │   ├── bzip2.rs            # BZIP2 checksum parsing
│   │   │   └── xz.rs               # XZ check parsing
│   │   ├── detect.rs               # Format probe and dispatch
│   │   └── digest.rs               # Checksum types and bit-level BZIP2 EOS search
│   ├── password.rs                 # Password newtype over secstr::SecStr
│   ├── fs_identity.rs              # Read-handle file-identity binding (DCR-014)
│   ├── payload_window.rs           # In-place SFX payload window (DCR-015)
│   ├── write_namespace.rs          # Shared write-path namespace gate (create|modify)
│   ├── volume_chain.rs             # Multi-volume 7z part chaining (sevenzip)
│   ├── backend.rs                  # ReadBackend dispatch trait
│   ├── backend/                    # Backend dispatch tests
│   ├── archive/                    # Also holds tests.rs and three *_tests.rs children
│   │   ├── facade.rs               # The public Archive type: one-line forwarders onto ArchiveState
│   │   └── mode_split.rs           # v2 typed handles (ReadArchive/WriteArchive/ModifyArchive)
│   ├── ffi.rs                      # FFI / native-backend module root (file-as-module: no mod.rs)
│   ├── ffi/
│   │   ├── common.rs               # AtomicOutputFile, path normalization, CRC helpers
│   │   ├── unrar.rs                # Raw UnRAR C FFI bindings
│   │   ├── wrapper.rs              # Safe UnRAR adapter
│   │   ├── libarchive.rs           # Raw libarchive C FFI bindings
│   │   ├── libarchive_wrapper.rs   # Safe libarchive adapter (root; reader.rs / writer.rs children)
│   │   ├── sevenz_wrapper.rs       # Native Rust 7z backend
│   │   ├── zip_wrapper.rs          # Ordinary ZIP read/extract; modify source reads use libarchive
│   │   ├── zip_writer.rs           # Native Rust ZIP creation
│   │   └── native/unrar/           # Vendored UnRAR C++ sources compiled by build.rs
│   ├── sfx.rs                     # SFX module root (re-exports submodules)
│   ├── sfx/
│   │   ├── detection.rs            # SFX detection pipeline
│   │   ├── result.rs               # SfxDetectionResult
│   │   ├── signatures.rs           # Archive signature tables
│   │   ├── stub_types.rs           # WindowsPE, LinuxELF, MacOSMachO, ScriptInterpreter, Unknown
│   │   └── limits.rs               # SFX scan/payload constants
│   ├── test_utils.rs               # Shared test utilities (#[cfg(test)] only)
│   ├── external.rs                 # External tools module root (file-as-module: no mod.rs)
│   └── external/
│       └── rar.rs                  # Optional WinRAR CLI (feature-gated); `rar/` children: argv, discovery, error, exit, runner, session, version
├── tests/
│   ├── integration/                # Integration test modules
│   │   ├── concurrency.rs
│   │   ├── creation.rs
│   │   ├── modification.rs
│   │   ├── sfx_detection.rs
│   │   └── sfx_false_positives.rs
│   ├── format_compatibility_test.rs
│   ├── password_handling_test.rs
│   ├── crc32_verification_test.rs
│   ├── streaming_test.rs
│   ├── progress_callback_test.rs
│   ├── performance_test.rs
│   ├── integrity_comprehensive_test.rs
│   ├── property_tests.rs
│   └── ...
├── examples/                       # 8 usage examples
│   ├── inspect_archive.rs
│   ├── extract_archive.rs
│   ├── create_archive.rs
│   ├── modify_archive.rs
│   ├── streaming_extract.rs
│   └── ...
├── benches/                        # Three Criterion benchmarks and one standalone ratio runner
│   ├── archive_operations.rs
│   ├── integrity_validation_bench.rs
│   ├── sfx_detection.rs
│   └── extraction_ratio.rs         # SC-010: extraction time ratio against 7-Zip; own main()
├── specs/001-unified-archive/      # Feature specification
│   ├── spec.md
│   ├── plan.md
│   ├── data-model.md
│   ├── tasks.md
│   ├── contracts/                  # Six historical API contract documents; signatures have drifted
│   │   ├── archive.md
│   │   ├── inspection.md
│   │   ├── extraction.md
│   │   ├── progress.md
│   │   ├── streaming.md
│   │   └── errors.md
│   └── ...
├── docs/                           # Design-first-architecture docs
│   ├── architecture/
│   ├── implementation/
│   ├── project/
│   ├── records/                    # Unified AD / MADR / DCR / DD / IG decision store
│   ├── verification/               # Per-platform release-gate evidence
│   ├── log.md                      # Documentation change log
│   └── ...
├── reviews/                        # Local-only incoming and completed review slots
├── issues/                         # Local-only historical issue tracking
├── Cargo.toml
├── build.rs
├── README.md
├── CLAUDE.md                       # Local-only agent instructions
├── CONTRIBUTING.md
└── SECURITY.md
```

## Workspace / Package Members

| Package | Type | Path | Notes |
|---|---|---|---|
| `unified-archive` | Library crate | `/` (root) | The only package. No workspace. |

## Binary / Process Directories

None. This is a library-only crate.

## Shared Package Directories

Not applicable (single crate).

## Contract / Codegen Output Locations

| Location | Content |
|---|---|
| `specs/001-unified-archive/contracts/` | Six historical API contract documents; consult current Rust definitions and `docs/API_REFERENCE.md` for supported signatures and behavior |
| `src/lib.rs` | Public API re-exports (the actual Rust contract surface) |
| `src/archive/facade.rs`, `src/archive/mode_split.rs`, `src/error.rs` | Legacy and typed public handles, method signatures, and current error variants |

## Build Artifacts

| Artifact | Source | Notes |
|---|---|---|
| `build.rs` | Native link orchestration | Compiles/links the UnRAR SDK (static) only under `rar-support`; discovers and links libarchive only under `libarchive` (Homebrew first on macOS, then optional pkg-config). Neither runs in the `read-minimal` profile (`--no-default-features --features read,zip-read`), which needs no system C library at build time. |
| Cargo target directory | `/Volumes/Scratch/cargo_target/ua` | Set by `.cargo/config.toml`; preserve the operator-managed target configuration |
