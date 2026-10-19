---
type: Tutorial
title: Building and testing unified-archive from source
description: A first pass through the contributor workflow: prerequisites, cargo build, the test suite, the lint gates, and one example run.
tags: [build, platform, getting-started]
audience: developer
language: en
generated:
  by: claude-code/claude-opus-5
  at: 2026-08-05T14:29:24Z
sources:
  - { id: contributing, resource: CONTRIBUTING.md }
  - { id: readme, resource: README.md }
  - { id: build-script, resource: build.rs }
  - { id: manifest, resource: Cargo.toml }
  - { id: test-layout, resource: tests/README.md }
  - { id: architecture-overview, resource: docs/architecture/README.md }
synced_hash: 806038c397ecb9ab23b17156f678d505a7a79f133b3266ae669e9736c99a3ae0
---

# Building and testing unified-archive from source

By the end of this lesson you will have compiled `unified-archive` 0.4.0 from a fresh clone, run
its test suite, passed both lint gates, run one of its examples against an archive that ships in
the repository, and produced a build that leaves the RAR backend out. Most of the elapsed time is
the first compile.

The commands cover macOS and Linux. Only macOS has recorded verification runs for specific
revisions; Linux and Windows remain unverified. The default Windows build also has a
known libarchive writer compile blocker and requires external link configuration —
[How to satisfy the native build dependencies](../../../how-to/operator/en/install-native-dependencies.md)
covers it.

You also need Rust 1.93 or newer. Edition 2024 alone would only need 1.85; the floor is 1.93
because `sevenz-rust2` 0.21+ requires it (raised 2026-09-09). Check:

```bash
rustc --version
```

```
rustc 1.93.0 (or newer)
```

Any version at or above `1.93.0` is fine. If yours is older, update your toolchain before going
on.

## Step 1 — install the native prerequisites

The crate links against the system libarchive and compiles a vendored UnRAR C++ source tree, so
you need libarchive's development files, `pkg-config`, and a C++ compiler. Run the line for your
system:

```bash
# Debian / Ubuntu
sudo apt-get install libarchive-dev pkg-config g++

# Fedora / RHEL
sudo dnf install libarchive-devel pkgconf-pkg-config gcc-c++

# macOS
brew install libarchive pkg-config
```

You do not need `make`: `build.rs` compiles the vendored UnRAR sources through the `cc` crate,
which drives your C++ compiler directly.

## Step 2 — clone the repository

```bash
git clone https://github.com/QuietJoon/unified-archive
cd unified-archive
```

## Step 3 — build

```bash
cargo build
```

The first run compiles the dependency tree and roughly fifty vendored C++ translation units, so
expect it to take a while. A green run ends like this:

```
   Compiling unified-archive v0.4.0 (/home/you/unified-archive)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 47s
```

Cargo hides the build script's own progress messages unless the build fails. To watch them, run
`cargo build -vv` and look for lines such as
`unified-archive: building vendored UnRAR (cc) for target_os=linux`.

If libarchive is missing, the build script stops with a message naming the package to install,
for example `libarchive not found. Install it with: brew install libarchive` on macOS. Go back to
Step 1, then run `cargo build` again.

## Step 4 — run the whole test suite

```bash
cargo test
```

This is a large suite. Cargo discovers standalone Rust test files directly under `tests/`; two
entry points (`tests/integration_tests.rs` and `tests/contract_tests.rs`) pull in the whole
`tests/integration/` and `tests/contract/` trees, and on top of that cargo runs the unit tests
compiled into `src/` and every documentation example. Plan for several minutes.

Each of those becomes its own test binary and reports separately: a `running N tests` line, one
character per test as it finishes, then a summary line of this shape:

```
test result: ok. N passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
```

A green run is one where every binary ends in `test result: ok.` with `0 failed`, and the
`cargo test` command itself exits with status `0`.

Install `gzip` and either `7zz` or `7z` before running the suite. The gzip CRC oracle in
`tests/stream_crc_test.rs` and the directory-carrying 7z fixtures in
`tests/integration/directory_entry_single_file.rs` and
`tests/integration/single_entry_defense_parity.rs` fail when their CLI is absent.
They do not silently skip.

Ordinary timing assertions run without an environment opt-in.
`UA_PRINT_PERF_BASELINE=1` only enables diagnostic printing in `tests/performance_test.rs`;
it does not enable its assertions. The integration performance baseline has no such gate.
The contract spot-check `contract_list_files_performance` is marked `#[ignore]` and runs with
`cargo test --test contract_tests -- --ignored contract_list_files_performance`.
The former `UA_RUN_PERF_CONTRACT_TEST` switch is gone. The real external-RAR contract is
also ignored by default and requires `UA_RAR_EXE` when explicitly selected; absence then
fails the test. An ignored test's absence from a default run is not a passed check.

## Step 5 — run just one test file

While you are working on a change you rarely want the full suite. Every file directly under
`tests/` is its own cargo test target, named after the file with `.rs` removed:

```bash
cargo test --test extraction_test
```

```
running 7 tests
.......

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
```

That file holds seven tests, all of them RAR cases, so all seven run as long as the default
feature set is in effect. Only the timing changes between runs.

The end-to-end suites under `tests/integration/` all run through the single `integration_tests`
target, and the public-API contract suites under `tests/contract/` through `contract_tests`:

```bash
cargo test --test integration_tests
```

Add a filter after `--` to narrow it further, for example
`cargo test --test integration_tests -- extraction`.

## Step 6 — pass the lint gate

```bash
cargo clippy --all-targets
```

`--all-targets` makes clippy look at the tests, examples, and benchmarks as well as the library.
A green run prints `Finished` and no line beginning with `warning:`.

## Step 7 — pass the formatting gate

```bash
cargo fmt --check
```

A green run prints nothing at all and exits `0`. If it prints a diff, run `cargo fmt` to apply it.

## Step 8 — run an example

The crate is a library with no binary of its own, but `examples/` holds runnable programs. Point
the inspector at a fixture archive that is already in the repository:

```bash
cargo run --example inspect_archive -- tests/fixtures/test.zip
```

```
Archive: tests/fixtures/test.zip
Format:  Zip
Entries: 1

Path                                                       Size   Compressed      CRC32
----------------------------------------------------------------------------------------
test_file.txt                                                18           18   054607BC
```

That single stored 18-byte entry is the whole fixture. Seeing the format detected as `Zip` and
the CRC32 read out of the central directory means the library, the backends you just built, and
your linkage against libarchive are all working together.

## Step 9 — build without RAR support

`rar-support` is in the crate's default feature set, which is why Step 3 compiled the vendored
UnRAR sources. Build once without it:

```bash
cargo build --no-default-features --features read,integrity,create,modify,zip-read,zip-write,zip-crypto,sevenzip,libarchive,sfx,v2-api
```

That is the default (`full`) feature set with `rar-support` removed. A *bare*
`cargo build --no-default-features` is **not** a valid build: since the AD-0058 operation split
every backend is feature-gated, and `src/lib.rs` raises a `compile_error!` unless at least one
of `zip-read`, `zip-write`, `sevenzip`, `rar-support` or `libarchive` is named.

This compile skips the C++ sources entirely, so it is markedly faster. In the resulting build,
`Archive::open` on a RAR or RAR5 file returns an `Unsupported` error saying RAR/RAR5 support is
disabled in this build; every other format behaves exactly as before. libarchive is still
required: the list names it directly, and both `modify` and `v2-api` enable it transitively.
To build without either native backend, use a complete selection that also omits those
features and `full`, for example:

```bash
cargo build --no-default-features --features read,integrity,create,zip-read,zip-write,zip-crypto,sevenzip,sfx
```

That selection retains ZIP reading/writing and 7z reading through the legacy facade.
It omits the TAR family, ISO, standalone compressed streams, 7z writing, modification,
and typed handles. Adding `v2-api` enables libarchive again.

You now have a working development loop. When you change something, the sequence is Step 3,
Step 5 for the file you touched, Step 4 before you commit, then Steps 6 and 7.

## Where to go next

- Every feature flag, what it turns on, and the MSRV policy:
  [Cargo features and MSRV](../../../reference/developer/en/cargo-features.md).
- The full list of tools, libraries, and environment variables the build consults:
  [Build environment](../../../reference/operator/en/build-environment.md).
- Platform-by-platform prerequisite recipes, including Windows and the libarchive codec check:
  [How to satisfy the native build dependencies](../../../how-to/operator/en/install-native-dependencies.md).
- How a change you make gets recorded, and where the decision records and review findings live:
  [How this project records decisions](../../../explanation/developer/en/decision-records-and-reviews.md).
