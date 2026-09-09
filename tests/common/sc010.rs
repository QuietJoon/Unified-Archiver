//! SC-010's measurement criteria, in one place.
//!
//! This file is included from two targets and must stay dependency-free so
//! both can take it:
//!
//! * `tests/integration/performance_baseline.rs` reaches it as
//!   `common::sc010` and uses [`MAX_RATIO`] for the R0002-0083 sentinel that
//!   pins the ceiling in the default lane.
//! * `benches/extraction_ratio.rs` includes it with `#[path]` and uses the
//!   whole module to run the comparison.
//!
//! Keeping one definition is the point. The ceiling used to live beside the
//! comparison lane, so moving the lane to `benches/` would have left the
//! sentinel guarding a copy — the exact drift R0002-0083 exists to prevent.
//!
//! ## Why the criteria are stated here at all
//!
//! SC-010 reads "within 20% of native 7zip command-line tool for identical
//! operations across all supported formats (measured by extraction throughput
//! in MB/s)" and labels itself a target rather than a validated criterion. As
//! written it does not say which build profile, which baseline binary, whether
//! the baseline's process startup counts, or what archive shape is
//! representative — and every one of those changes the number by more than the
//! 20% the criterion is about.
//!
//! The worked example: the comparison ran for months under `cargo test`, which
//! builds at opt-level 0 with no `[profile]` override in `Cargo.toml`. That
//! pitted an unoptimized `miniz_oxide` inflate loop — ~47 ms on its own for
//! the old fixture, with this crate absent from the process entirely — against
//! a release-optimized `7zz`, and reported 5.14x. The same assertion with the
//! same ceiling passes under `--release`. The measurement was wrong, not the
//! implementation, and nothing in SC-010's wording forbade the wrong
//! measurement. Hence the fields below.

#![allow(dead_code)] // Only the bench uses most of this; the sentinel uses MAX_RATIO.

/// SC-010's ceiling: unified-archive within 20% of the native baseline.
///
/// R0002-0083 pins this value in the default test lane. Changing it is a
/// decision about the project's performance promise — record it and update
/// that sentinel in the same change, or the default suite goes red.
pub const MAX_RATIO: f64 = 1.2;

/// The baseline binary, in preference order.
///
/// SC-010 names "native 7zip command-line tool", so `unzip` is **not** a
/// substitute. The comparison lane used to fall back to it silently, which is
/// how a malformed `7zz` invocation went unnoticed: `-o` and the directory
/// were passed as separate argv entries, 7-Zip rejected the bare switch, the
/// measurement returned `None`, and the fallback quietly answered a different
/// question. An absent baseline is now a setup error.
pub const BASELINE_CANDIDATES: [&str; 2] = ["7zz", "7z"];

/// Samples per side, and discarded warm-up passes (R0002-0081).
pub const WARMUPS: usize = 1;
pub const SAMPLES: usize = 5;

/// One archive shape the comparison runs against.
pub struct Shape {
    /// Stable identifier, used in the report and in ticket references.
    pub name: &'static str,
    pub members: usize,
    pub member_bytes: usize,
    /// Whether this shape counts toward the SC-010 promise.
    ///
    /// `false` means the shape is measured and reported but is not held to
    /// [`MAX_RATIO`], because its cost is a known per-entry charge rather than
    /// the whole-archive extraction speed SC-010 is about. It is still
    /// ratcheted, so an out-of-scope shape is not an unguarded one.
    pub in_scope: bool,
    /// The ratio measured when this shape was last recorded. See
    /// [`RECORDED_ON`].
    pub recorded: f64,
    /// Failure threshold: the bench exits non-zero above this.
    ///
    /// This is the *ratchet*, not the promise. [`MAX_RATIO`] is the promise,
    /// and two in-scope shapes are currently above it — see [`Shape::meets_sc010`].
    /// The two are deliberately separate so the bench can be a working
    /// regression guard while still reporting, every run, that the promise is
    /// unmet. Collapsing them would mean either a bench that always fails and
    /// therefore gets ignored, or a silently relaxed ceiling.
    pub ratchet: f64,
    /// What this shape's cost is, when it is above [`MAX_RATIO`].
    pub known_gap: Option<&'static str>,
}

impl Shape {
    pub fn total_bytes(&self) -> usize {
        self.members * self.member_bytes
    }

    /// Whether `ratio` satisfies SC-010's promise for this shape.
    ///
    /// Only meaningful for in-scope shapes; an out-of-scope shape is measured
    /// and ratcheted but makes no claim against the promise.
    pub fn meets_sc010(&self, ratio: f64) -> bool {
        !self.in_scope || ratio <= MAX_RATIO
    }
}

/// Provenance of the [`Shape::recorded`] figures.
///
/// Wall-clock ratios are host-specific, so a ratchet is only interpretable
/// next to the machine that set it. Re-record deliberately, in a commit that
/// says why, rather than nudging a number until the bench goes green.
pub const RECORDED_ON: &str = "Apple arm64, macOS 25.6; 7-Zip 26.03 (arm64); \
     destination /Volumes/Temp (HFS+ on a RAM disk); 2026-09-09";

/// The defined SC-010 fixture set.
///
/// Sizes are bounded deliberately: the comparison writes
/// `total_bytes * (WARMUPS + SAMPLES) * 2` and is normally run against
/// `/Volumes/Temp`, so a 1 GiB shape — which `research.md` prescribes for the
/// full-scale measurement — would exhaust the destination before it finished.
/// Each output directory is removed between samples, outside the timer, so
/// peak usage stays near one fixture plus one extraction.
///
/// The ratio is a function of average entry size, which the original
/// single-shape fixture could not see: at ten entries the per-entry cost is
/// under 5% of the measurement, inside the baseline's own startup noise. That
/// made the lane a guard which could not fail for the right reason, so the set
/// now spans four orders of magnitude of entry size.
pub const SHAPES: [Shape; 4] = [
    Shape {
        name: "single_large",
        members: 1,
        member_bytes: 32 * 1024 * 1024,
        in_scope: true,
        recorded: 1.27,
        ratchet: 1.50,
        known_gap: Some(
            "one entry, so per-entry cost is not the cause: this is the decode \
             and write path itself. `miniz_oxide`'s inflate against 7-Zip's \
             hand-optimized one, plus two fcntl(F_FULLFSYNC) the baseline never \
             performs. Above SC-010's ceiling.",
        ),
    },
    Shape {
        name: "ten_mib",
        members: 10,
        member_bytes: 1024 * 1024,
        in_scope: true,
        recorded: 1.35,
        ratchet: 1.60,
        known_gap: Some(
            "same decode-path cost as `single_large` with ten entries' worth of \
             per-entry charge added. Above SC-010's ceiling.",
        ),
    },
    Shape {
        name: "many_small",
        members: 500,
        member_bytes: 64 * 1024,
        in_scope: false,
        recorded: 4.37,
        ratchet: 5.00,
        known_gap: Some(
            "per-entry cost dominates: two fcntl(F_FULLFSYNC) per entry (payload \
             file plus parent directory) that the baseline never performs, plus \
             per-entry atomic tempfile+rename staging. A durability policy this \
             crate chose and 7-Zip did not, so it is tracked as a decision \
             rather than a regression.",
        ),
    },
    Shape {
        name: "tiny_swarm",
        members: 2000,
        member_bytes: 1024,
        in_scope: false,
        recorded: 5.31,
        ratchet: 6.50,
        known_gap: Some(
            "the per-entry floor with almost no payload to amortise it over. \
             Same cause as `many_small`; this shape exists to keep that cost \
             visible and ratcheted rather than to gate the promise.",
        ),
    },
];

/// Deterministic, incompressible payload of `len` bytes.
///
/// The old fixture used `(0..=255).cycle()` offset by `idx % 17`, documented as
/// "varied enough not to be trivially compressible". Its period is
/// lcm(256, 17) = 4352 bytes, so a 1 MiB member was 241 copies of one block and
/// compressed about 137:1 — ten identical members of it made a 78 KiB archive
/// that expanded to 10 MiB. That measures LZ77 match-copy and filesystem
/// syscalls, not decode: the implied rates were 7.8 MiB/s of DEFLATE *input*
/// against 1068 MiB/s of *output*.
///
/// xorshift64* keeps the fixture reproducible without a dependency, and its
/// output does not compress, so the decode side of the comparison is real.
pub fn incompressible(seed: u64, len: usize) -> Vec<u8> {
    let mut state = seed | 1;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        out.extend_from_slice(&state.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes());
    }
    out.truncate(len);
    out
}

/// Member name for index `i`.
pub fn member_name(i: usize) -> String {
    format!("perf_test_{i:04}.bin")
}
