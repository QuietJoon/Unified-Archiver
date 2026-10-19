---
type: Reference
title: Cargo features and MSRV
description: Every Cargo feature of unified-archive with its platform gate, licence consequence, and disabled behaviour, plus the crate's edition, MSRV, and dependency set.
tags: [build, api, platform]
audience: developer
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-06T23:41:13Z
sources:
  - { id: manifest, resource: Cargo.toml }
  - { id: crate-root, resource: src/lib.rs }
  - { id: facade, resource: src/archive/facade.rs }
  - { id: typed-handles, resource: src/archive/mode_split.rs }
  - { id: external-rar, resource: src/external/rar.rs }
  - { id: external-mod, resource: src/external.rs }
  - { id: rar-discovery, resource: src/external/rar/discovery.rs }
  - { id: build-script, resource: build.rs }
  - { id: api-reference, resource: docs/API_REFERENCE.md }
synced_hash: 49cb05f95e5f3e6155371ee6c359d164e5831954627f2aab10c806d5254ebf78
---

# Cargo features and MSRV

## Package identity

All ten keys the manifest's `[package]` table declares, in manifest order:

| Manifest key | Value |
|---|---|
| `name` | `unified-archive` |
| `version` | `0.4.0` |
| `edition` | `2024` |
| `rust-version` | `1.93` |
| `authors` | `YongJoon Joe <developer@yongjoon.net>` |
| `license` | `MIT` |
| `description` | `Unified archive library for Rust — read and extract ZIP/7z/RAR/TAR (gz/bz2/xz/zst/lz4/lzma)/ISO and standalone .gz/.bz2/.xz/.zst/.lz4/.lzma; create ZIP/7z/TAR (gz/bz2/xz/zst/lz4/lzma) and modify ZIP/7z. RAR is read-only via the main facade (creation requires the optional external-rar-create feature on Windows).` |
| `repository` | `https://github.com/QuietJoon/unified-archive` |
| `keywords` | `archive`, `7zip`, `compression`, `extraction`, `unified` |
| `categories` | `compression`, `filesystem` |

The `description` string is the manifest's own text. Its creation list agrees with
`ArchiveFormat::can_create`: TAR.ZST, TAR.LZ4, and TAR.LZMA creation landed on 2026-08-04 and
the description was brought into step on 2026-08-06.

The manifest declares no `[[bin]]` target and no `[lints]` table. The repository
contains no `rust-toolchain` / `rust-toolchain.toml` file, so the toolchain used is
whichever one invokes Cargo.

## Edition and MSRV

`edition = "2024"` and `rust-version = "1.93"`. Edition 2024 requires every `extern`
block to be written `unsafe extern`, and requires explicit `unsafe` blocks inside
`unsafe fn` bodies; the FFI declarations in `src/ffi/libarchive.rs` and
`src/ffi/unrar.rs` are written in that form. `rust-version` is a Cargo-level floor: a
toolchain older than 1.93 is rejected by Cargo before compilation. Note the floor is
not set by the edition: edition 2024 needs only 1.85. It is 1.93 because `sevenz-rust2`
0.21 raised its own floor to 1.93, and 0.21 is the first release carrying the fix for a
panic on a malformed LZMA coder (raised 2026-09-09, review 0002 R0002-0008/0013).

No feature raises or lowers the declared MSRV. `sevenzip` selects the optional
`sevenz-rust2` dependency; `zip-read` and `zip-write` select the optional `zip`
dependency; `zip-crypto` enables its `aes-crypto` feature (see
[Feature declarations](#feature-declarations)).

## Feature declarations

The manifest's `[features]` table has fifteen entries since the AD-0058 Stage 1
split (2026-09-07): two aggregates (`default`, `full`), four operation features
(`read`, `integrity`, `create`, `modify`) — what the crate can do — seven format
features (`zip-read`, `zip-write`, `zip-crypto`, `sevenzip`, `rar-support`,
`libarchive`, `sfx`) — what it can do it to — plus `v2-api` (API surface) and
`external-rar-create` (external-tool bridge).

| Feature | In default set | Declared value | Compiled when |
|---|---|---|---|
| `default` | — | the twelve features marked "yes" below | always, unless the consumer sets `default-features = false` |
| `full` | **no** | the same twelve | the feature is enabled. It expands to what `default` expands to, but `default` does not list `full`, so `cfg(feature = "full")` is false in a default build |
| `read` | yes | `[]` | the feature is enabled |
| `integrity` | yes | `["read"]` | the feature is enabled |
| `create` | yes | `[]` | the feature is enabled |
| `modify` | yes | `["read", "create", "libarchive"]` | the feature is enabled |
| `zip-read` | yes | `["dep:zip"]` | the feature is enabled |
| `zip-write` | yes | `["dep:zip"]` | the feature is enabled |
| `zip-crypto` | yes | `["zip/aes-crypto", "zip-read"]` | the feature is enabled |
| `sevenzip` | yes | `["dep:sevenz-rust2"]` | the feature is enabled |
| `rar-support` | yes | `[]` | the feature is enabled, on every target |
| `libarchive` | yes | `[]` | the feature is enabled |
| `sfx` | yes | `["read"]` | the feature is enabled |
| `v2-api` | yes | `["read", "integrity", "create", "modify"]` | the feature is enabled, on every target |
| `external-rar-create` | no | `["create"]` | the feature is enabled **and** `target_os = "windows"` |

`default` and `full` currently *expand to* the identical twelve-feature set: `full`
is defined as everything except `external-rar-create`, and `external-rar-create` was
never in `default`. They remain distinct features — `default` does not list `full` —
so `cfg(feature = "full")` is false in a default build even though the selected set is
the same. `--all-features` also selects `external-rar-create`; consumers can select
that feature explicitly too, although its API is compiled only on Windows.

The dependency graph varies with the selected features. `zip-read` and `zip-write`
enable `zip`, `sevenzip` enables `sevenz-rust2`, and `zip-crypto` enables the ZIP AES
stack. `rar-support` and `libarchive` each switch a native step of the build script.
Compare a locked consumer dependency graph with `cargo tree --locked -e normal
--no-default-features --features read,zip-read` and `cargo tree --locked -e normal`.
Counts depend on the lockfile, target, and other workspace members' feature selections.

**At least one backend feature must be selected.** `src/lib.rs` carries a
`compile_error!` under
`#[cfg(not(any(feature = "zip-read", feature = "zip-write", feature = "sevenzip", feature = "rar-support", feature = "libarchive")))]`,
so a bare `--no-default-features` build is rejected with a message naming the fix. The
minimum useful configuration is `--features read,zip-read`, AD-0058's `read-minimal`
profile; it links no native library and needs no C toolchain.

### Operation features

`read` is a profile marker: omitting it does not remove listing, entry lookup,
extraction or streaming methods. Its source uses are dead-code lint allowances;
the format features decide which backends those methods can use. `integrity` gates
`validate_integrity`, `calculate_archive_crc`, the manifest and content-multiset
digests, and the recovery-record accessors. `create` gates `Archive::create` and the
add/finish surface. `modify` gates `Archive::modify` and `commit_changes`.

`modify` declares `libarchive` because AD-0071 puts modification on the libarchive
backend for *every* format, ZIP included — so there is no libarchive-free `modify`
build. `NamespaceTracker`, the file/directory conflict gate both write paths share,
lives in `src/write_namespace.rs` under `any(create, modify)` so the two write
operations stay independently selectable.

### Format features

`zip-read` and `zip-write` split the pure-Rust ZIP backend; `read,zip-read` is the
minimal profile with no C toolchain requirement.
`zip-crypto` adds WinZip-AES *reading*. `sevenzip` gives 7z **read** only — 7z
creation and modification route through libarchive's `archive_write_set_format_7zip`,
so a build with `sevenzip` and without `libarchive` reads 7z and cannot write it.
`libarchive` covers the TAR family, ISO and the standalone compressed streams, plus
all creation other than ZIP and all modification. `sfx` gates self-extracting-archive
detection and offset opening.

A format compiled out reports `Support::BehindFeature { feature }` from
`ArchiveFormat::availability()`. `ArchiveFormat::capabilities()` stays
build-independent by design (R0001-0063) and never returns that variant.

### `rar-support` (in the default set)

Turns on:

- The vendored UnRAR build in `build.rs`. The `build_unrar` step is compiled under
  `#[cfg(feature = "rar-support")]`; it compiles the C++ sources under
  `src/ffi/native/unrar` with the `cc` crate into a static `unrar` library in
  `OUT_DIR` and emits `cargo:rustc-link-search=native=<OUT_DIR>` plus
  `cargo:rustc-link-lib=static=unrar`. The gate is the feature only, not the host, so
  the step runs for Windows, macOS, and Linux targets alike.
- The FFI modules `crate::ffi::unrar` (raw bindings) and `crate::ffi::wrapper`
  (`UnrarArchive`), both declared under the feature in `src/ffi.rs`.
- The internal `ArchiveBackend::Unrar` variant in `src/archive.rs`, the
  `ReadBackend` implementation for `UnrarArchive` in `src/backend.rs`, and the RAR
  arms of the facade dispatch ladders: `Archive::open`/`open_as_format`,
  `Archive::open_encrypted`, `is_solid`, `has_recovery_record`,
  `recovery_percentage`, the single-file extraction path in `src/extraction.rs`, and
  the write-finalize ladder.

Platform gate: none.

Dependencies: no crate is added. A build-time C++ toolchain is required for the
vendored sources; the details are in
[Build environment](../../../reference/operator/en/build-environment.md).

Licence consequence: the crate itself is MIT (`LICENSE`). The vendored UnRAR sources
carry the UnRAR licence (`src/ffi/native/unrar/license.txt`), whose terms state that
the source may be used in any software to handle RAR archives free of charge, but may
not be used to develop a RAR (WinRAR) compatible archiver or to re-create the RAR
compression algorithm, and that distribution of the source — separately or as part of
other software — must reproduce that paragraph in the licence, in the documentation,
and in source comments. Building with `rar-support` statically links object code
derived from those sources into the consuming binary.

With the feature off:

- No UnRAR source is compiled and no `unrar` library is linked.
- `Archive::open` (through `open_as_format`) and `Archive::open_encrypted` return
  `ArchiveError::unsupported` for `ArchiveFormat::Rar` and `ArchiveFormat::Rar5`,
  with the reason ``RAR/RAR5 support is disabled in this build (enable the
  `rar-support` Cargo feature to include UnRAR)``.
- `ArchiveFormat::Rar` / `ArchiveFormat::Rar5` still
  exist, magic-byte and extension detection in `src/format.rs` still identify RAR,
  and SFX detection, when the separate `sfx` feature is enabled, still classifies
  RAR payloads. The backend refusal happens when the archive is opened.

### `external-rar-create`

Turns on the `external` module, gated
`#[cfg(all(target_os = "windows", feature = "external-rar-create"))]` in `src/lib.rs`
and again in `src/external.rs`. It re-exports `RarCreator`, `RarCliError`, `ArgvError`,
`ProgramVetError`, `CommandOutcome`, `CommandRunner`, `SystemRunner`, `RarExit`,
`RarFlavor`, `RarVersion`, and `MINIMUM_RAR_VERSION`. Its public `rar` module also
exposes `argv`, `discovery`, `error`, `exit`, `runner`, `session`, and `version`:

- `unified_archive::external::RarCreator` (`src/external/rar.rs`), which creates RAR
  archives by spawning the WinRAR command-line tool. Constructors `RarCreator::new`
  (locates `rar.exe` first, then rejects an existing output path) and
  `RarCreator::with_rar_exe_path` (bypasses discovery, requires the given path to be
  an absolute path to a regular file, rejecting `.bat` and `.cmd`). Constructors
  and the consuming `create` return `Result<_, RarCliError>`. Other methods include
  `set_compression_level`, `set_password`, `add_file`, `add_directory`, `entry_count`,
  `rar_exe_path`, `with_command_runner`, `check_availability`, `probe_version`, and
  `preview_argv`.
- Discovery walks `PATH` in-process, skipping empty and relative entries. It then
  checks `WinRAR` under `%ProgramFiles%` and `%ProgramFiles(x86)%`, falling back to
  `C:\Program Files` and `C:\Program Files (x86)` when those variables are absent or
  empty. There is no `where.exe` helper. Custom installations can be found through
  an absolute `PATH` entry or supplied through `with_rar_exe_path`.
- The spawned argument vector is `a`, the `-mN` level flag (`Store` → `-m0`,
  `Fastest` → `-m1`, `Fast` → `-m2`, `Normal` → `-m3`, `Maximum` → `-m4`,
  `Ultra` → `-m5`), `-hp<password>` when a password is set, `-r`, the `--`
  end-of-switches sentinel, the output path, then the entry paths, with any
  leading-dash entry re-rooted under `.`.

Platform gate: Windows targets only. Enabling the feature for any other target
compiles nothing — `unified_archive::external` does not exist there.

Dependencies: no crate is added.

Licence consequence: the crate ships no RAR compression code. Creating RAR archives
through this path requires a licensed WinRAR installation on the machine that runs
the program, subject to WinRAR's own licence terms.

Security consequence recorded in the source: with a password set, `-hp<password>` is
part of the child process's argument vector and is therefore visible to anything that
can list running processes for as long as `rar.exe` lives. The `Password` type only
protects the value inside this process's address space.

This surface is independent of `Archive::create`, which never produces RAR and which
rejects password-protected creation for every format.

With the feature off (or on a non-Windows target): `unified_archive::external` does
not exist, and the crate spawns no external process.

### `v2-api`

Turns on the typed-handle module:

- `unified_archive::v2`, declared `#[cfg(feature = "v2-api")]` in `src/lib.rs`,
  re-exporting `ModifyArchive`, `ReadArchive`, and `WriteArchive` from
  `crate::archive::mode_split`.
- `crate::archive::mode_split` itself (`src/archive/mode_split.rs`), gated at the
  module declaration and again by an inner `#![cfg(feature = "v2-api")]`.
- `WriteArchive`'s `Drop` calls the internal `ArchiveState::finalize_write_on_drop`
  for best-effort finalization when the caller omits `finish`.

The handles own `ArchiveState` directly, independently of the legacy facade.
`ReadArchive` holds the state directly; `WriteArchive` and `ModifyArchive` hold
`Option<ArchiveState>` so terminal operations can take ownership. They narrow the
operation set by mode at compile time. `WriteArchive::finish` consumes the handle.
The method-by-method surface is in
[Public API surface](../../../reference/user/en/public-api-surface.md).

Platform gate: none. The feature enables `read`, `integrity`, `create`, and `modify`.
Because `modify` enables `libarchive`, every `v2-api` build requires libarchive,
even when the caller uses only `ReadArchive`.

Version status: the typed handles have been **on by default since 2026-09-03** (owner
ruling); the manifest comment and the rustdoc on `unified_archive::v2` record the
flip. The legacy `Archive` type remains available; 65 facade methods carry 0.5.0
deprecations. Five legacy-only methods lack typed replacements, so facade removal
remains a separate migration decision.

With the feature off: `unified_archive::v2` does not exist and `mode_split` is not
compiled.

### Effect of `default-features = false`

The default set contains twelve features. A dependency declared with
`default-features = false` and **no** explicit feature list does not compile at all:
no backend is selected and `src/lib.rs` raises its `compile_error!`. Name a feature
set explicitly — `features = ["read", "zip-read"]` for the minimal floor, or the
twelve-entry list above to reproduce the default.

Turning features off changes the dependency set as described above. To exclude
libarchive, omit `libarchive`, `modify`, `v2-api`, and `full`, and disable defaults.
The minimal ZIP profile uses the legacy facade; adding typed handles enables
libarchive again.

## Dependency set

### Always compiled

These are declared unconditionally in `[dependencies]`; no feature adds or removes
any of them.

| Crate | Version requirement | Declared features | Role in the crate |
|---|---|---|---|
| `once_cell` | `1.20` | default | `OnceCell` for lazily initialised per-handle state (the ZIP listing cache, the modification entry cache, and similar memoised metadata) |
| `crc32fast` | `1.4` | default | CRC32 computation and verification |
| `secstr` | `0.5` | default | backing store for `Password` |
| `walkdir` | `2.4` | default | directory traversal for `add_directory_recursive` |
| `tempfile` | `3.0` | default | atomic output files and modification temp paths |
| `fs4` | `1` | default | advisory file locking for Modify mode |

### Optional dependencies

| Crate | Version requirement | Enabled by | Declared features and role |
|---|---|---|---|
| `sevenz-rust2` | `0.22` | `sevenzip` | default features; 7z read/extract backend |
| `zip` | `~2.4.2` | `zip-read` or `zip-write` | defaults disabled, `deflate`; native Rust ZIP reader/writer |

`zip-crypto` additionally enables `zip/aes-crypto` and `zip-read`. This crate does
not request ZIP's other optional codecs; Cargo can unify additional features
requested by other dependencies. A `read,libarchive` consumer selection enables
neither optional dependency. The ZIP version requirement excludes the later 2.x
releases whose duplicate-name behavior differs from the supported backend.

### Target-gated

| Crate | Target predicate | Version | Use and current limitation |
|---|---|---|---|
| `libc` | `cfg(windows)` | `0.2` | used by the Windows libarchive writer. Its current `_open_osfhandle` and `_close` calls use names absent from the Rust crate, which exports `open_osfhandle` and `close`; the default Windows build remains blocked before linking |

### Build dependencies

Used only by `build.rs`, never linked into the library:

| Crate | Version | Use |
|---|---|---|
| `pkg-config` | `0.3` | `probe_library("libarchive")` on non-Windows targets |
| `cc` | `1` | compiling the vendored UnRAR C++ sources under `rar-support` |

### Dev dependencies

Compiled only when building the source tree's own tests, benches, and examples; not
compiled for consumers of the published crate:

| Crate | Version | Declared features |
|---|---|---|
| `criterion` | `0.5` | default |
| `proptest` | `1.4` | default |
| `serial_test` | `3` | `file_locks` |
| `zip` | `~2.4.2` | `default-features = false`, `deflate` |

`zip` appears in both `[dependencies]` and `[dev-dependencies]`; the dev entry exists
for integration tests that inspect ZIP metadata directly.

### Native libraries

Neither libarchive nor UnRAR is a Cargo dependency. libarchive is a system library
located and linked by the build script; UnRAR is compiled from vendored sources under
`rar-support`. Both are described in
[Build environment](../../../reference/operator/en/build-environment.md), and the
system requirements are listed in
[How to satisfy the native build dependencies](../../../how-to/operator/en/install-native-dependencies.md).

## Manifest targets

- Library: the crate root is `src/lib.rs`. There is no binary target, so the crate is
  consumed as a library.
- Examples: six explicit `[[example]]` sections — `inspect_archive`,
  `extract_archive`, `create_archive` (requires `create`), `modify_archive`
  (`modify`), `detect_sfx` (`sfx`), and `archive_crc` (`integrity`). Cargo also
  auto-discovers `stream_checksum.rs` and `streaming_extract.rs` in `examples/`.
- Benches: four explicit sections, each with `harness = false` —
  `archive_operations` and `integrity_validation_bench` (require `integrity`),
  `sfx_detection` (`sfx`), and `extraction_ratio`
  (`read,zip-read,sevenzip,libarchive`). `extraction_ratio` also sets `test = false`
  so it runs through `cargo bench`, not an unoptimized `cargo test` invocation.

## Format coverage by feature

RAR and RAR5 read and extract require `rar-support`. RAR creation is never available
through `Archive::create` and exists only through `external::RarCreator` on Windows
under `external-rar-create`. ZIP reading requires `zip-read`; 7z reading requires
`sevenzip`; the TAR family, standalone compressed streams, and ISO require
`libarchive`. ZIP creation requires `create,zip-write`; 7z and TAR creation require
`create,libarchive`. Modification requires `modify`, which enables libarchive.
Missing backend features appear as `Support::BehindFeature` in
`ArchiveFormat::availability()`; installed libarchive codecs can further limit
the enabled formats. The per-format detail is in
[Format support matrix](../../../reference/user/en/format-support-matrix.md).
