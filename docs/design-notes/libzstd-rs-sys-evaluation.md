---
type: Design Note
title: "libzstd-rs-sys (Trifecta Tech Foundation) — adoption evaluation"
description: "Status: research note, evaluated 2026-06-10."
tags: [design-note, R0075-0031, OI-0058-001]
timestamp: 2026-06-10T00:00:00Z
status: active
---

# libzstd-rs-sys (Trifecta Tech Foundation) — adoption evaluation

**Status:** research note, evaluated 2026-06-10. **Verdict: hold — no adoption path today; re-evaluate on the triggers in §7.** No code change, no dependency change.

**Scope update, 2026-10-19:** `.tar.zst` creation has shipped through libarchive.
Standalone `.zst` creation is out of scope under AD-0018, reaffirmed 2026-09-05;
it is not pending v0.4 work. The external-library maturity observations below
remain the dated June research snapshot, not a current reassessment.

## 1. What was evaluated

- Repository: <https://github.com/trifectatechfoundation/libzstd-rs-sys>
- Announcement: <https://trifectatech.org/blog/announcing-zstandard-in-rust/> (published 2026-06-01)
- Question: is this library worth adopting in `unified-archive`?

`libzstd-rs-sys` is the Trifecta Tech Foundation's memory-safe Rust reimplementation of the Zstandard (zstd) compression library — the third in their compression series after `zlib-rs` (production-grade, ships inside `flate2`, 30M+ downloads) and `libbzip2-rs`. The starting point is a `c2rust` translation of upstream C zstd, incrementally cleaned into safe, idiomatic Rust, validated against the upstream implementation at every step.

## 2. Maturity snapshot (as of 2026-06-10)

| Component | State |
|---|---|
| Version | `0.0.1-prerelease.2` (released 2026-06-01 — nine days old at evaluation) |
| crates.io | **Not published.** Cannot be added as a normal Cargo dependency. |
| Decoder | Cleaned up from the c2rust output, "mostly safe". README: *"ready for experimental use, but not yet battle-tested."* |
| Encoder | **Exists and is functional**, but is *"still mostly just the raw c2rust translation and hence full of unsafe code."* Cleanup is the project's Milestone 4 (future work). |
| Dictionary builder | Complete (NLnet + Sovereign Tech Agency funded). |
| Testing | Upstream reference suite (`zstreamtest.c` from Meta), 3 fuzz targets (decompression, dictionary ops, Huffman), Miri on nightly. CI green as of 2026-06-09. |
| Performance | Decoder ~3 % slower than C by default; parity with the `unsafe-performance-experimental` feature flag (disables 4 bounds checks). |
| Backing | Chainguard, Astral, NLnet Foundation, Sovereign Tech Agency. Credible, funded team with a strong track record (`zlib-rs`). |

> Note: one early research pass claimed "the encoder is not yet implemented." That is wrong — adversarial re-verification against the repository README confirmed the encoder exists and functions; Milestone 4 is encoder *cleanup*, not initial implementation. Recorded here so the error is not repeated.

## 3. Consumption model

`libzstd-rs-sys` is a **C-ABI drop-in**, not an idiomatic Rust crate:

- `cargo build --features=export-symbols` produces a static `liblibzstd_rs_sys.a` exporting the C `ZSTD_*` symbol surface. C projects (or anything that links libzstd) link against it instead of system libzstd.
- The safe-Rust consumption path is Trifecta's **fork of the `zstd` crate** at <https://github.com/trifectatechfoundation/zstd-rs>, which swaps the C backend for `libzstd-rs-sys`. The fork is **not upstreamed** to `gyscos/zstd-rs` and not published.

## 4. Why there is no insertion point in unified-archive today

The crate's zstd capabilities (`.zst` and `.tar.zst` read/extract, plus
`.tar.zst` creation) use libarchive:

```
unified-archive ──build.rs/pkg-config──▶ system libarchive (dylib=archive)
                                              └──▶ system C libzstd (.dylib)
```

- `Cargo.lock` contains **no `zstd` or `zstd-sys` crate** anywhere in the tree (verified by grep). `sevenz-rust2` and `zip` pull none in our feature configuration. (`piz` was evaluated and is not a dependency — DCR-009 left the `zip` crate as the sole ZIP backend.) There is zero Rust-level zstd code to swap.
- A Cargo `[patch]` cannot help: it only redirects Rust crates in our dependency graph. The system `libarchive.dylib` was compiled and dynamically linked against C libzstd long before our build runs; nothing at the Cargo level changes that.
- The only way to put `libzstd-rs-sys` underneath this crate is to **rebuild libarchive from source** against the Rust static `.a` — abandoning the pkg-config/Homebrew system-library model for a vendored per-platform libarchive build, all to obtain a slightly slower, not-yet-battle-tested decoder. The risk/reward is upside-down.

## 5. Creation routes: shipped compound format and historical alternative

`.tar.zst` creation shipped through `archive_write_add_filter_zstd` in
`src/ffi/libarchive_wrapper/writer.rs`. Standalone `.zst` remains read-only by
AD-0018's scope decision; its former creation deferral is closed. The two routes
considered in the June evaluation therefore have different present status:

- **Route A (shipped for TAR.ZST):** the existing libarchive FFI layer selects
  the zstd write filter. No Rust zstd dependency was added.
- **Route B (historical alternative):** bypass libarchive with a Rust zstd
  implementation. This is not live standalone-creation work. Any future backend
  proposal would first need a new architecture decision; standalone creation
  would additionally require the owner to change AD-0018's scope ruling.

The June evaluation also rejected Route B on maturity grounds: creation needed
the encoder, then described as mostly raw c2rust output. That observation is
historical evidence to recheck if a future proposal is authorized, not a current
claim about the external library.

Existing pure-Rust alternative for comparison: `ruzstd` (decoder-focused, 1.4–3.5× slower than C, no encoder parity). Not compelling for either route.

## 6. License

- `Cargo.toml` declares **BSD-3-Clause**; the repo also carries a GPL-2.0 `COPYING` file — the same *BSD OR GPLv2* dual-licensing inherited from upstream Facebook/Meta zstd.
- Taking the BSD-3-Clause option is compatible with this crate's MIT license. **Not a blocker**, but any future adoption PR should state the BSD election explicitly in the dependency-license inventory.

## 7. Decision and re-evaluation triggers

**Hold.** No dependency adoption is authorized by this note. Route A already
serves TAR.ZST creation; there is no remaining standalone-create plan of record.

Re-evaluate when **both** of these become true:

1. **Architecture motivation:** the project authorizes investigation of a Rust
   backend for an offered zstd capability. A standalone-creation proposal also
   needs an owner change to AD-0018; technical feasibility does not reopen scope.
   Compare the available safe APIs and their supported operations at that time.
2. **Library maturity:** `libzstd-rs-sys` ships a tagged stable release on crates.io with a **cleaned-up encoder** (Milestone 4 done), and/or the Trifecta backend is upstreamed into the mainline `zstd` crate.

Bellwether to watch: `zlib-rs` reached production via exactly this path (clean-up → crates.io → adopted as a `flate2` backend). zstd-rs is on the same trajectory but is at the start of it.

## Related

- AD-0018 — standalone compressor creation remains out of scope; R0075-0031's
  creation deferral closed while TAR.ZST creation shipped (`src/format.rs`,
  `TarZst` / `Zst` docs, and `src/ffi/libarchive_wrapper/writer.rs`)
- `build.rs` — pkg-config discovery and `dylib=archive` linkage (the sole zstd entry point)
- OI-0058-001 — feature-first footprint split (a future facade-crate split would change where a pure-Rust zstd backend could slot in)
