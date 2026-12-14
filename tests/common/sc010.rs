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

/// Discarded warm-up pairs and measured pairs per shape (R0002-0081, R0003-0064).
///
/// A pair times both sides once, and `benches/extraction_ratio.rs` alternates
/// which side goes first, so each count must be even for both orders to get
/// the same number of pairs; the assertion below enforces it.
pub const WARMUP_PAIRS: usize = 2;
pub const SAMPLE_PAIRS: usize = 6;
const _: () = assert!(
    WARMUP_PAIRS.is_multiple_of(2) && SAMPLE_PAIRS.is_multiple_of(2),
    "pairs alternate run order, so each count must be even"
);

/// Samples the baseline-startup probe takes. It times the baseline alone, so
/// it has no run order to balance.
pub const STARTUP_SAMPLES: usize = 5;

/// The container format a lane measures.
///
/// SC-010 promises "across all supported formats", and MADR-0033 defined
/// the measurement for ZIP only. These are the families a lane can build
/// without a third-party binary, which is the constraint that decides the
/// set — see [`Family::Rar`]'s absence, explained on [`SHAPES`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// DEFLATE ZIP, built in-process through the `zip` dev-dependency.
    Zip,
    /// LZMA2 7z, built by invoking the baseline archiver itself.
    ///
    /// Built by `7zz` rather than by this crate on purpose: a fixture the
    /// implementation under test also *wrote* invites the question of
    /// whether it was written in a shape that suits its own reader.
    SevenZ,
    /// Stored (uncompressed) TAR, built by the baseline archiver.
    ///
    /// Stored, not `.tar.gz`, and the reason is that the comparison would
    /// otherwise not be one: `7zz x archive.tar.gz` unwraps one layer and
    /// yields `archive.tar`, while this crate extracts the members. Plain
    /// `.tar` is the shape where both sides do the same work. What it
    /// therefore measures is per-entry and I/O cost with no decode at all,
    /// which is worth having precisely because it isolates the half the
    /// ZIP and 7z lanes cannot separate.
    Tar,
}

impl Family {
    pub fn label(self) -> &'static str {
        match self {
            Family::Zip => "zip",
            Family::SevenZ => "7z",
            Family::Tar => "tar",
        }
    }
}

/// A lane's recorded measurement and the threshold derived from it.
///
/// The two travel together because neither is interpretable alone: a
/// recorded ratio with no ceiling guards nothing, and a ceiling with no
/// recorded value cannot say what it is a regression *from*. See
/// [`RECORDED_ON`] for the host these came from.
pub struct Ratchet {
    /// The ratio measured when this lane was last recorded.
    pub recorded: f64,
    /// Failure threshold: the bench exits non-zero above this.
    ///
    /// The *ratchet*, not the promise — [`MAX_RATIO`] is the promise, and
    /// several in-scope lanes are above it (see [`Shape::meets_sc010`]).
    /// The two are deliberately separate so the bench can be a working
    /// regression guard while still reporting, every run, that the promise
    /// is unmet. Collapsing them would mean either a bench that always
    /// fails and therefore gets ignored, or a silently relaxed ceiling.
    pub ceiling: f64,
}

/// One archive shape the comparison runs against.
pub struct Shape {
    /// Stable identifier, used in the report and in ticket references.
    pub name: &'static str,
    /// Container format this lane measures.
    pub family: Family,
    pub members: usize,
    pub member_bytes: usize,
    /// Whether this shape counts toward the SC-010 promise.
    ///
    /// `false` means the shape is measured and reported but is not held to
    /// [`MAX_RATIO`], because its cost is a known per-entry charge rather than
    /// the whole-archive extraction speed SC-010 is about. It is still
    /// ratcheted, so an out-of-scope shape is not an unguarded one.
    pub in_scope: bool,
    /// The measurement this lane is held to, or `None` when none has been
    /// taken.
    ///
    /// One `Option` rather than two sentinel numbers. `recorded: 0.0` plus
    /// `ratchet: INFINITY` encoded "unrecorded" twice and printed as
    /// `recorded 0.00x   ratchet inf x`; and the two halves are not
    /// independently meaningful — "recorded but not ratcheted" is not a
    /// state this lane can be in — so pairing them makes the impossible
    /// combination unrepresentable rather than merely unused.
    pub ratchet: Option<Ratchet>,
    /// What this shape's cost is, when it is above [`MAX_RATIO`].
    pub known_gap: Option<&'static str>,
}

impl Shape {
    pub fn total_bytes(&self) -> usize {
        self.members * self.member_bytes
    }

    /// Report label: family and shape, so two lanes over the same shape
    /// in different formats cannot be confused for each other.
    pub fn label(&self) -> String {
        format!("{}/{}", self.family.label(), self.name)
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
     destination /Volumes/Temp (HFS+ on a RAM disk); ZIP lanes 2026-09-09, \
     7z and tar lanes 2026-09-10";

/// The defined SC-010 fixture set.
///
/// Sizes are bounded deliberately. The bench extracts each shape once per
/// side in every warm-up and measured pair, so it writes
/// `total_bytes * (WARMUP_PAIRS + SAMPLE_PAIRS) * 2`:
/// sixteen copies of each shape with today's constants. It is normally run
/// against `/Volumes/Temp`, so a 1 GiB shape — which `research.md` prescribes
/// for the full-scale measurement — would exhaust the destination before it
/// finished. Each output directory is removed between samples, outside the
/// timer, so peak usage stays near one fixture plus one extraction.
///
/// The ratio is a function of average entry size, which the original
/// single-shape fixture could not see: at ten entries the per-entry cost is
/// under 5% of the measurement, inside the baseline's own startup noise. That
/// made the lane a guard which could not fail for the right reason, so the set
/// now spans four orders of magnitude of entry size.
///
/// ## Why RAR is not here
///
/// SC-010 says "across all supported formats" and this set covers three of
/// four. RAR is absent because **this crate cannot create a RAR archive** —
/// the reader is the vendored UnRAR library and creation needs a third-party
/// WinRAR install on one platform — so a RAR lane would need a committed
/// fixture, and the project's RAR fixtures are produced by
/// `scripts/generate-rar-fixtures.sh`, a standalone script that is
/// deliberately not part of any build, test or bench. A fixed-size committed
/// fixture also could not span the entry-size axis that the shapes exist to
/// cover. RAR extraction speed is therefore unmeasured against SC-010, and
/// saying so is more useful than a lane built on the one archive shape that
/// happens to be checked in.
///
/// ## What the non-ZIP lanes are for
///
/// Only `single_large` and `ten_mib` are repeated per family. The per-entry
/// shapes (`many_small`, `tiny_swarm`) are deliberately ZIP-only: their cost
/// is this crate's own durability policy — two `fcntl(F_FULLFSYNC)` per entry
/// plus atomic tempfile staging — which is format-independent by construction,
/// so repeating them per family would triple the runtime to re-measure one
/// number. The `tar` lanes are the ones that isolate it from the other side:
/// stored TAR has no decode at all, so whatever ratio it shows is per-entry
/// and I/O cost with the decoder taken out of the picture.
/// The two in-scope shapes, named once so the per-family lanes cannot
/// drift apart. `SHAPES`'s own doc explains why they are repeated per
/// family: a family's number is only comparable with ZIP's if the fixture
/// is the same, and that was previously a copy-paste convention rather
/// than something the file enforced.
const SINGLE_LARGE: (usize, usize) = (1, 32 * 1024 * 1024);
const TEN_MIB: (usize, usize) = (10, 1024 * 1024);

pub const SHAPES: [Shape; 8] = [
    Shape {
        name: "single_large",
        family: Family::Zip,
        members: SINGLE_LARGE.0,
        member_bytes: SINGLE_LARGE.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 1.27,
            ceiling: 1.50,
        }),
        known_gap: Some(
            "one entry, so per-entry cost is not the cause: this is the decode \
             and write path itself. `miniz_oxide`'s inflate against 7-Zip's \
             hand-optimized one, plus two fcntl(F_FULLFSYNC) the baseline never \
             performs. Above SC-010's ceiling.",
        ),
    },
    Shape {
        name: "ten_mib",
        family: Family::Zip,
        members: TEN_MIB.0,
        member_bytes: TEN_MIB.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 1.35,
            ceiling: 1.60,
        }),
        known_gap: Some(
            "same decode-path cost as `single_large` with ten entries' worth of \
             per-entry charge added. Above SC-010's ceiling.",
        ),
    },
    Shape {
        name: "many_small",
        family: Family::Zip,
        members: 500,
        member_bytes: 64 * 1024,
        in_scope: false,
        ratchet: Some(Ratchet {
            recorded: 4.37,
            ceiling: 5.00,
        }),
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
        family: Family::Zip,
        members: 2000,
        member_bytes: 1024,
        in_scope: false,
        ratchet: Some(Ratchet {
            recorded: 5.31,
            ceiling: 6.50,
        }),
        known_gap: Some(
            "the per-entry floor with almost no payload to amortise it over. \
             Same cause as `many_small`; this shape exists to keep that cost \
             visible and ratcheted rather than to gate the promise.",
        ),
    },
    // ── Beyond ZIP (ticgit `19bf87`) ─────────────────────────────────────
    //
    // Same two in-scope shapes, so a family's number is comparable with
    // ZIP's rather than being read on its own.
    Shape {
        name: "single_large",
        family: Family::SevenZ,
        members: SINGLE_LARGE.0,
        member_bytes: SINGLE_LARGE.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 1.41,
            ceiling: 1.65,
        }),
        known_gap: Some(
            "the worst in-scope lane, and the one whose cause is NOT known. \
             The `tar` lanes rule out the write path — with the decoder taken \
             out this crate is faster than the baseline at this shape — and \
             the earlier `-mmt1/2/4/12` sweep ruled out a threading gap, so \
             `set_thread_count(1)` is not the explanation either. What is \
             left is LZMA2 decode itself. Above SC-010's ceiling.",
        ),
    },
    Shape {
        name: "ten_mib",
        family: Family::SevenZ,
        members: TEN_MIB.0,
        member_bytes: TEN_MIB.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 1.11,
            ceiling: 1.35,
        }),
        known_gap: None,
    },
    Shape {
        name: "single_large",
        family: Family::Tar,
        members: SINGLE_LARGE.0,
        member_bytes: SINGLE_LARGE.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 0.73,
            ceiling: 0.90,
        }),
        known_gap: None,
    },
    Shape {
        name: "ten_mib",
        family: Family::Tar,
        members: TEN_MIB.0,
        member_bytes: TEN_MIB.1,
        in_scope: true,
        ratchet: Some(Ratchet {
            recorded: 1.09,
            ceiling: 1.30,
        }),
        known_gap: None,
    },
];

/// Full-scale lanes, run only when `SC010_FULL_SCALE` is set.
///
/// `research.md` prescribes a 1 GB fixture for this measurement and the
/// shipped shapes top out at 32 MiB, chosen so a run does not exhaust
/// `/Volumes/Temp`. These are the prescribed scale, kept out of the default
/// set rather than out of the tree: a lane that needs several gigabytes of
/// destination cannot be on by default on a machine whose scratch volume is
/// a RAM disk, and pretending the small shapes *are* the prescribed
/// measurement is how the gap between what a criterion says and what is run
/// stops being visible.
///
/// They carry no `recorded` or `ratchet` value, because none has been taken:
/// the bench reports them and never fails on them. Recording one means
/// running it on a machine with the room and committing the number with the
/// host it came from, the same way [`RECORDED_ON`] does for the rest.
/// One 1 GiB lane, for `family`.
///
/// A constructor rather than three near-identical literals: the three
/// entries differed only in `family`, so the size, the scope flag and the
/// "unrecorded" marking were written out three times and a future edit had
/// to be applied identically to all three or the lanes would silently
/// diverge.
const fn full_scale(family: Family) -> Shape {
    Shape {
        name: "one_gib",
        family,
        members: 1,
        member_bytes: 1024 * 1024 * 1024,
        in_scope: true,
        // `None` is the whole of "unrecorded". It used to be a `recorded`
        // of 0.0 plus a `ceiling` of infinity plus a `known_gap` string
        // saying the same thing a third time, and it printed as
        // `recorded 0.00x   ratchet inf x`.
        ratchet: None,
        known_gap: None,
    }
}

pub const FULL_SCALE: [Shape; 3] = [
    full_scale(Family::Zip),
    full_scale(Family::SevenZ),
    full_scale(Family::Tar),
];

/// Environment variable that opts a run in to [`FULL_SCALE`].
pub const FULL_SCALE_ENV: &str = "SC010_FULL_SCALE";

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
