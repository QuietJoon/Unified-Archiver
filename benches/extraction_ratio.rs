//! SC-010's extraction-ratio comparison against a native 7-Zip CLI.
//!
//! This is the lane that used to live in
//! `tests/integration/performance_baseline.rs` as an `#[ignore]`d test.
//! `benches/` was always its documented destination (R0074-0070), and
//! OI-0056-010 pre-blessed the move; what forced it is that `cargo test`
//! builds at opt-level 0 — `Cargo.toml` declares no `[profile]` section — so
//! the lane compared an unoptimized build of this crate *and its
//! decompressors* against a release-optimized `7zz`. `cargo bench` uses the
//! `bench` profile, which inherits `release`, so the two sides are finally
//! built alike. That is the whole reason for the move: not tidiness, a
//! correctness fix to the measurement.
//!
//! `test = false` in the `[[bench]]` entry keeps `cargo test` from running
//! this binary. Without it a plain `cargo test` would execute the comparison
//! in a debug build again and reintroduce the artifact.
//!
//! Run it with:
//!
//! ```text
//! TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> cargo bench --bench extraction_ratio \
//!     --features read,zip-read
//! ```
//!
//! ## What it reports, and why it reports more than a ratio
//!
//! The old lane compared two medians and, on success, printed nothing at all —
//! the numbers appeared only inside the assertion's failure message, so a pass
//! discarded its own measurement and left no dispersion to judge it by. This
//! one prints, per shape, both sides' min/median/max, the ratio of medians
//! (pooled, and for each run order) and the ratio of minima, and the
//! baseline's measured process-startup cost.
//!
//! That last figure matters for reading the result honestly. The library is
//! timed in-process while the baseline is timed as a whole process, so the
//! baseline's `exec` and dynamic-link cost sits in the denominator and
//! flatters this crate. Roughly 3 ms of it, which is a large share of a
//! ten-millisecond measurement. Subtracting it would invent a number nobody
//! can reproduce from a stopwatch, so the raw ratio is what gets asserted and
//! the startup cost is printed beside it as the margin's error bar.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt::Display;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use unified_archive::{Archive, ExtractionOptions};

#[path = "../tests/common/sc010.rs"]
mod sc010;

use sc010::Shape;

/// Warm-up and measured pairs per shape (R0003-0064).
///
/// A pair times both sides once, and the order alternates: the library runs
/// first in even pairs and the baseline first in odd ones. Whatever the first
/// extraction of a pair leaves for the second — page cache, write-back of its
/// output and of that output's removal, heat, other load — therefore falls on
/// each side equally often, where a fixed order put all of it on the
/// baseline. Equal counts need an even number of pairs, so `sc010::WARMUPS`
/// and `sc010::SAMPLES` are rounded up to the next even value: 1 and 5 become
/// 2 and 6.
const WARMUP_PAIRS: usize = sc010::WARMUPS.next_multiple_of(2);
const SAMPLE_PAIRS: usize = sc010::SAMPLES.next_multiple_of(2);

/// Samples the baseline-startup probe takes.
///
/// The probe times the baseline alone, so it has no order to balance and no
/// reason to follow the rounding above. It keeps `sc010::SAMPLES`, the count
/// it has always used, as a choice of its own rather than as a side effect of
/// sharing a constant with the pairs.
const STARTUP_SAMPLES: usize = sc010::SAMPLES;

/// Seed of every fixture member's payload (with the `0x9E37_79B9` offset
/// [`fixture_payload`] adds, as the fixtures always had).
const FIXTURE_SEED: u64 = 0xA5A5;

fn main() {
    let run_dir = create_run_dir();
    let scratch = run_dir.path().to_path_buf();

    let baseline = Baseline::locate().unwrap_or_else(|| {
        panic!(
            "no native 7-Zip CLI found (tried {:?}) — install it with \
             `brew install sevenzip` or `apt install p7zip-full`. SC-010 names \
             the 7zip command-line tool specifically, so `unzip` is not a \
             substitute and an absent baseline is a setup error, not a pass.",
            sc010::BASELINE_CANDIDATES
        )
    });

    println!("SC-010 extraction ratio");
    println!("  baseline:     {} ({})", baseline.cli, baseline.version);
    println!("  profile:      {}", build_profile());
    println!("  destination:  {}", scratch.display());
    println!(
        "  sampling:     {} warm-up + {} measured pairs, medians compared; pairs \
         alternate library-first and baseline-first, {} of each",
        WARMUP_PAIRS,
        SAMPLE_PAIRS,
        SAMPLE_PAIRS / 2
    );
    println!(
        "  promise:      {}x on in-scope shapes (SC-010)",
        sc010::MAX_RATIO
    );
    println!(
        "  baseline startup: {:.2} ms measured on a 1-byte archive, included in \
         the denominator",
        baseline.startup(&scratch).as_secs_f64() * 1e3
    );
    println!();

    let full_scale = std::env::var_os(sc010::FULL_SCALE_ENV).is_some();
    if full_scale {
        println!(
            "  full scale:   ON ({} set) — the {} GiB lanes `research.md` prescribes are \
             included. They are reported and never ratcheted; no value has been recorded \
             at this scale.",
            sc010::FULL_SCALE_ENV,
            sc010::FULL_SCALE[0].total_bytes() / (1024 * 1024 * 1024),
        );
    } else {
        println!(
            "  full scale:   off — set {} to add the 1 GiB lanes `research.md` prescribes. \
             They need several GiB of free space at the destination, which is why they are \
             not on by default.",
            sc010::FULL_SCALE_ENV
        );
    }
    println!();

    let mut unmet = Vec::new();
    let mut regressed = Vec::new();

    // One list, built once, used for both the measurement loop and the
    // in-scope denominator below. They were two expressions before —
    // `SHAPES.chain(FULL_SCALE)` here and `SHAPES` alone in the count — so
    // an opted-in full-scale run could report "NOT MET on 9/6 in-scope
    // shapes": nine lanes measured against a denominator that only counted
    // the default set.
    let lanes: Vec<&sc010::Shape> = sc010::SHAPES
        .iter()
        .chain(sc010::FULL_SCALE.iter().filter(|_| full_scale))
        .collect();
    let in_scope_total = lanes.iter().filter(|s| s.in_scope).count();

    for shape in &lanes {
        let report = run_shape(shape, &baseline, &scratch);
        report.print(shape);
        if !shape.meets_sc010(report.ratio) {
            unmet.push((*shape, report.ratio));
        }
        // An unrecorded lane cannot regress: there is nothing to be worse
        // than. `Option` is what makes that a case the compiler asks about
        // rather than one an infinite sentinel silently answered.
        if let Some(ratchet) = &shape.ratchet
            && report.ratio > ratchet.ceiling
        {
            regressed.push((*shape, report.ratio));
        }
        println!();
    }

    // The promise and the ratchet are reported separately on purpose. Two
    // in-scope shapes sit above SC-010's ceiling today, so tying the exit
    // status to the promise would make this bench fail every run — and a lane
    // that always fails is a lane nobody reads, which is how the previous one
    // came to compare against nothing for months without anyone noticing.
    // Non-zero therefore means "worse than recorded", while an unmet promise
    // is stated in full every run and cannot be mistaken for a pass.
    if unmet.is_empty() {
        println!(
            "SC-010 MET on all in-scope shapes (ceiling {}x)",
            sc010::MAX_RATIO
        );
    } else {
        println!(
            "SC-010 NOT MET on {}/{} in-scope shapes:",
            unmet.len(),
            in_scope_total
        );
        for (shape, ratio) in &unmet {
            println!(
                "  {}: {:.2}x against the {}x promise",
                shape.label(),
                ratio,
                sc010::MAX_RATIO
            );
        }
        println!(
            "  This is the project's stated performance promise, not a test detail. \
             The ceiling is deliberately NOT relaxed to accommodate the measurement."
        );
    }

    println!("Ratchets recorded on: {}", sc010::RECORDED_ON);

    // R0003-0033: the run's directory is removed here, explicitly, on both
    // remaining paths. `TempDir`'s destructor would discard a removal error,
    // and the regression path below ends in `process::exit`, which runs no
    // destructors at all. A panic anywhere above unwinds through `main`, and
    // the destructor removes the directory on that path.
    let removed = run_dir.close();

    if !regressed.is_empty() {
        eprintln!();
        eprintln!(
            "REGRESSION — {} shape(s) worse than recorded:",
            regressed.len()
        );
        for (shape, ratio) in &regressed {
            eprintln!(
                "  {}: {:.2}x, recorded {:.2}x, ratchet {:.2}x",
                shape.label(),
                ratio,
                shape.ratchet.as_ref().map_or(f64::NAN, |r| r.recorded),
                shape.ratchet.as_ref().map_or(f64::NAN, |r| r.ceiling)
            );
        }
        eprintln!(
            "Re-record the ratchet only with a reason; otherwise this is a real \
             slowdown in the extraction path."
        );
        if let Err(e) = &removed {
            eprintln!(
                "Also could not remove this run's directory {}: {e}",
                scratch.display()
            );
        }
        std::process::exit(1);
    }
    if let Err(e) = removed {
        panic!(
            "could not remove this run's directory {}: {e}",
            scratch.display()
        );
    }
}

/// Create this run's own directory, where fixtures and extractions go.
///
/// `TMPDIR` is honoured so the caller controls the destination — SC-010's
/// original wording asked for an "identical output destination" on both sides,
/// and both sides here write under this one directory.
///
/// R0003-0033: every run used to work in the same `<TMPDIR>/ua-sc010-bench`,
/// with fixed shape names beneath it, and cleared each shape directory before
/// using it — so a second run on the same `TMPDIR` deleted the first run's
/// fixtures and outputs while it was measuring them. Each run now gets a
/// directory of its own, with a random suffix and created exclusively (an
/// existing name is never reused), and owns it until `main` removes it; the
/// fixed shape names live beneath it.
fn create_run_dir() -> tempfile::TempDir {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&base).expect("create bench scratch root");
    tempfile::Builder::new()
        .prefix("ua-sc010-bench-")
        .tempdir_in(&base)
        .unwrap_or_else(|e| {
            panic!(
                "create this run's scratch directory in {}: {e}",
                base.display()
            )
        })
}

fn build_profile() -> &'static str {
    if cfg!(debug_assertions) {
        "DEBUG — debug_assertions on. This measurement is not valid for SC-010; \
         the baseline is a release binary. Run under `cargo bench`."
    } else {
        "optimized (bench/release)"
    }
}

struct Baseline {
    cli: &'static str,
    version: String,
}

impl Baseline {
    fn locate() -> Option<Self> {
        for cli in sc010::BASELINE_CANDIDATES {
            if let Ok(out) = Command::new(cli).arg("--help").output()
                && (out.status.success() || !out.stdout.is_empty())
            {
                let version = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .find(|l| l.contains("7-Zip"))
                    .unwrap_or("version unknown")
                    .trim()
                    .to_string();
                return Some(Self { cli, version });
            }
        }
        None
    }

    /// Time one extraction, whole-process.
    ///
    /// R0002-0056: 7-Zip's output switch is `-o<dir>` — one argv entry. Its
    /// parser declares `o` as `SWFRM_STRING_SINGL(1)`, so the value must be a
    /// non-empty suffix on the same argument; `-o` and the directory passed
    /// separately is a malformed invocation that 7-Zip rejects with "Too short
    /// switch". Built as an `OsString` so a non-UTF-8 destination survives.
    fn extract(&self, archive: &Path, out: &Path) -> Duration {
        fs::create_dir_all(out).expect("create baseline output dir");

        let mut out_switch = OsString::from("-o");
        out_switch.push(out);

        let start = Instant::now();
        let status = Command::new(self.cli)
            .args(["x", "-y"])
            .arg(&out_switch)
            .arg(archive)
            .output()
            .expect("run baseline archiver");
        let elapsed = start.elapsed();

        assert!(
            status.status.success(),
            "baseline archiver failed on {}: {}",
            archive.display(),
            String::from_utf8_lossy(&status.stderr)
        );
        elapsed
    }

    /// Fixed process cost, measured on an archive with nothing in it worth
    /// extracting. Reported, never subtracted.
    ///
    /// Its output is not checked the way a shape's is: it is not part of any
    /// ratio, and the exit status is all this probe needs.
    fn startup(&self, scratch: &Path) -> Duration {
        let archive = scratch.join("startup_probe.zip");
        build_zip(&archive, 1, &fixture_payload(0, 1));
        let mut samples = Vec::new();
        for i in 0..STARTUP_SAMPLES {
            let out = scratch.join(format!("startup_{i}"));
            samples.push(self.extract(&archive, &out));
            let _ = fs::remove_dir_all(&out);
        }
        let _ = fs::remove_file(&archive);
        median(&mut samples)
    }
}

/// Time one extraction through the library, **including the open**.
///
/// R0002-0057: the timer used to start after `Archive::open` returned, while
/// the baseline necessarily pays process start, open and metadata parse. The
/// open turns out to cost about 0.02 ms here, so including it barely moves the
/// number — what it changes is whether the number means anything.
fn measure_library(archive: &Path, out: &Path) -> Duration {
    fs::create_dir_all(out).expect("create library output dir");

    let start = Instant::now();
    let handle = Archive::open(archive).expect("open perf fixture");
    handle
        .extract_all(ExtractionOptions::new(out.to_path_buf()))
        .expect("unified-archive must extract the perf fixture");
    start.elapsed()
}

/// Build the fixture for `shape` at `path`, using `dir` for any staging.
///
/// ZIP is built in-process through the `zip` dev-dependency, as it always
/// was. 7z and TAR are built by invoking the **baseline archiver**, for two
/// reasons that point the same way. This crate cannot write 7z without
/// libarchive and writes TAR through it too, so building fixtures with the
/// implementation under test would make the fixture a product of the thing
/// being measured — and 7-Zip's own writer is the neutral choice precisely
/// because it is the other side of the comparison.
///
/// Every member of every family is `payload`, the same bytes each
/// extraction is later checked against (R0003-0034).
fn build_fixture(shape: &Shape, payload: &[u8], path: &Path, dir: &Path, baseline: &Baseline) {
    match shape.family {
        sc010::Family::Zip => build_zip(path, shape.members, payload),
        sc010::Family::SevenZ => build_with_baseline(shape, payload, path, dir, baseline, "-t7z"),
        sc010::Family::Tar => build_with_baseline(shape, payload, path, dir, baseline, "-ttar"),
    }
}

/// One fixture member's bytes: `len` incompressible bytes from `seed`.
fn fixture_payload(seed: u64, len: usize) -> Vec<u8> {
    sc010::incompressible(seed.wrapping_add(0x9E37_79B9), len)
}

/// Stage `members` payload files and have the baseline pack them.
///
/// The staging directory is removed afterwards: for `single_large` it holds
/// a second 32 MiB copy of the payload, and the whole point of the shape
/// sizing is that peak disk stays bounded.
fn build_with_baseline(
    shape: &Shape,
    payload: &[u8],
    path: &Path,
    dir: &Path,
    baseline: &Baseline,
    type_switch: &str,
) {
    let staging = dir.join("staging");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).expect("create fixture staging dir");

    for i in 0..shape.members {
        fs::write(staging.join(sc010::member_name(i)), payload).expect("write fixture member");
    }

    // `-mx1` on 7z: the fixture is incompressible, so a higher preset buys
    // nothing but build time. The *extraction* side is what is timed, and
    // LZMA2's decoder does the same work either way on data that does not
    // compress.
    let mut cmd = Command::new(baseline.cli);
    cmd.args(["a", "-y", type_switch]);
    if shape.family == sc010::Family::SevenZ {
        cmd.arg("-mx1");
    }
    cmd.arg(path);
    cmd.arg(staging.join("*"));

    let out = cmd
        .output()
        .expect("run baseline archiver to build a fixture");
    assert!(
        out.status.success(),
        "baseline archiver could not build the {} fixture: {}",
        shape.label(),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&staging);
}

/// Build a DEFLATE ZIP of `members` copies of `payload`.
fn build_zip(path: &Path, members: usize, payload: &[u8]) {
    use std::io::Write as _;

    let file = fs::File::create(path).expect("create zip fixture");
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for i in 0..members {
        writer
            .start_file(sc010::member_name(i), options)
            .expect("start zip entry");
        writer.write_all(payload).expect("write zip entry");
    }
    writer.finish().expect("finish zip fixture");
}

/// Which extractor a sample timed.
#[derive(Clone, Copy)]
enum Side {
    Library,
    Baseline,
}

impl Side {
    /// The name a failed output check reports.
    fn label(self) -> &'static str {
        match self {
            Side::Library => "unified-archive",
            Side::Baseline => "baseline",
        }
    }

    /// Prefix of a sample's output directory.
    fn dir_prefix(self) -> &'static str {
        match self {
            Side::Library => "lib",
            Side::Baseline => "base",
        }
    }
}

/// Which side of a pair ran first (R0003-0064).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    LibraryFirst,
    BaselineFirst,
}

impl Order {
    const BOTH: [Order; 2] = [Order::LibraryFirst, Order::BaselineFirst];

    /// AB/BA: even pairs run the library first, odd pairs the baseline.
    fn of_pair(i: usize) -> Self {
        if i.is_multiple_of(2) {
            Order::LibraryFirst
        } else {
            Order::BaselineFirst
        }
    }

    fn label(self) -> &'static str {
        match self {
            Order::LibraryFirst => "library first",
            Order::BaselineFirst => "baseline first",
        }
    }
}

/// One measured pair: both sides' times and the order they ran in.
struct Pair {
    order: Order,
    library: Duration,
    baseline: Duration,
}

/// Ratio of the library's median to the baseline's, over every pair or only
/// over the pairs that ran in `order`.
fn ratio_of_medians(pairs: &[Pair], order: Option<Order>) -> f64 {
    let chosen = || {
        pairs
            .iter()
            .filter(move |p| order.is_none_or(|o| p.order == o))
    };
    let mut l: Vec<Duration> = chosen().map(|p| p.library).collect();
    let mut b: Vec<Duration> = chosen().map(|p| p.baseline).collect();
    median(&mut l).as_secs_f64() / median(&mut b).as_secs_f64()
}

struct Report {
    pairs: Vec<Pair>,
    ratio: f64,
    ratio_of_minima: f64,
    archive_bytes: u64,
}

impl Report {
    fn print(&self, shape: &Shape) {
        let stats = |side: fn(&Pair) -> Duration| -> (f64, f64, f64) {
            let mut v: Vec<Duration> = self.pairs.iter().map(side).collect();
            let mid = median(&mut v);
            (
                v[0].as_secs_f64() * 1e3,
                mid.as_secs_f64() * 1e3,
                v[v.len() - 1].as_secs_f64() * 1e3,
            )
        };
        let (lo_l, mid_l, hi_l) = stats(|p| p.library);
        let (lo_b, mid_b, hi_b) = stats(|p| p.baseline);

        // SC-010 is worded in MB/s while this compares durations. For a
        // fixed fixture the two are the same statement — throughput is
        // `bytes / time`, so the ratio of throughputs is the reciprocal of
        // the ratio of times and the constant cancels. Both are printed so
        // the criterion's own unit is answerable without arithmetic, and so
        // that a reader can see the absolute rate rather than only a
        // comparison (ticgit `19bf87`).
        let mib = shape.total_bytes() as f64 / (1024.0 * 1024.0);
        let mbps = |ms: f64| mib / (ms / 1e3);

        println!(
            "{} — {} x {} = {:.1} MiB uncompressed, {:.1} KiB archived",
            shape.label(),
            shape.members,
            human_bytes(shape.member_bytes),
            mib,
            self.archive_bytes as f64 / 1024.0,
        );
        // One row printer for both sides. Written out twice, the alignment
        // was hand-padded spaces inside two format strings with no shared
        // source of truth, so widening one silently misaligned the other.
        for (who, lo, mid, hi) in [
            ("unified-archive", lo_l, mid_l, hi_l),
            ("baseline", lo_b, mid_b, hi_b),
        ] {
            println!(
                "  {who:<16} min {lo:8.3} ms  median {mid:8.3} ms  max {hi:8.3} ms  \
                 ({:.0} MiB/s at the median)",
                mbps(mid)
            );
        }
        println!(
            "  ratio of medians {:.2}x   ratio of minima {:.2}x   [{}]",
            self.ratio,
            self.ratio_of_minima,
            if shape.in_scope {
                "in scope for SC-010"
            } else {
                "out of scope, ratcheted only"
            }
        );
        // R0003-0064: the pooled ratio above is the one SC-010 and the
        // ratchet judge; the split shows whether the run order moved it.
        let by_order: Vec<String> = Order::BOTH
            .iter()
            .map(|&o| {
                let n = self.pairs.iter().filter(|p| p.order == o).count();
                let ratio = ratio_of_medians(&self.pairs, Some(o));
                format!("{} {ratio:.2}x (n={n})", o.label())
            })
            .collect();
        println!("  by run order: {}", by_order.join("   "));
        let verdict = if shape.in_scope {
            if self.ratio <= sc010::MAX_RATIO {
                " MET   "
            } else {
                " NOT MET"
            }
        } else {
            " (n/a) "
        };
        match &shape.ratchet {
            Some(r) => println!(
                "  promise {}x{}   recorded {:.2}x   ratchet {:.2}x",
                sc010::MAX_RATIO,
                verdict,
                r.recorded,
                r.ceiling
            ),
            // Says what is true instead of printing `recorded 0.00x
            // ratchet inf x`, which is what the sentinels rendered as.
            None => println!(
                "  promise {}x{}   unrecorded — reported, never ratcheted",
                sc010::MAX_RATIO,
                verdict
            ),
        }
        if let Some(gap) = shape.known_gap {
            println!("  known gap: {gap}");
        }
    }
}

fn run_shape(shape: &Shape, baseline: &Baseline, scratch: &Path) -> Report {
    // `scratch` is this run's own directory (R0003-0033), so the shape
    // directory cannot exist yet; `create_dir` fails rather than reuse one.
    let dir = scratch.join(format!("{}_{}", shape.family.label(), shape.name));
    fs::create_dir(&dir).expect("create shape dir");

    // Built once per shape and used twice: to build the fixture, and to
    // check every extraction of it (R0003-0034).
    let payload = fixture_payload(FIXTURE_SEED, shape.member_bytes);

    let archive = dir.join(format!("fixture.{}", shape.family.label()));
    build_fixture(shape, &payload, &archive, &dir, baseline);
    let archive_bytes = fs::metadata(&archive).expect("stat fixture").len();

    // Each output directory is checked and then removed after its sample,
    // both outside the timer, so peak disk stays near one fixture plus one
    // extraction rather than (warm-up + measured) * 2 copies of the payload.
    // Warm-up outputs are checked too, so the step before every measured
    // extraction is the same: check, then remove.
    let sample = |side: Side, stage: &str, i: usize| -> Duration {
        let out = dir.join(format!("{}{stage}_{i}", side.dir_prefix()));
        let elapsed = match side {
            Side::Library => measure_library(&archive, &out),
            Side::Baseline => baseline.extract(&archive, &out),
        };
        verify_extraction(side, shape, &out, &payload);
        let _ = fs::remove_dir_all(&out);
        elapsed
    };
    let pair = |stage: &str, i: usize| -> Pair {
        let order = Order::of_pair(i);
        let (library, base) = match order {
            Order::LibraryFirst => {
                let library = sample(Side::Library, stage, i);
                let base = sample(Side::Baseline, stage, i);
                (library, base)
            }
            Order::BaselineFirst => {
                let base = sample(Side::Baseline, stage, i);
                let library = sample(Side::Library, stage, i);
                (library, base)
            }
        };
        Pair {
            order,
            library,
            baseline: base,
        }
    };

    for i in 0..WARMUP_PAIRS {
        pair("_warm", i);
    }
    let pairs: Vec<Pair> = (0..SAMPLE_PAIRS).map(|i| pair("", i)).collect();

    let ratio = ratio_of_medians(&pairs, None);
    let fastest = |side: fn(&Pair) -> Duration| {
        pairs
            .iter()
            .map(side)
            .min()
            .expect("at least one measured pair")
    };
    let ratio_of_minima =
        fastest(|p| p.library).as_secs_f64() / fastest(|p| p.baseline).as_secs_f64();

    let _ = fs::remove_dir_all(&dir);

    Report {
        pairs,
        ratio,
        ratio_of_minima,
        archive_bytes,
    }
}

/// Check that one extraction wrote the shape's whole payload (R0003-0034).
///
/// The library's `Ok` and the baseline's zero exit status say only that
/// neither side reported a failure. A side that wrote less — nothing, a short
/// file, a skipped member — would post a faster time, while `Report::print`
/// still divides the full shape size by it. So, outside the timer and before
/// the output is removed, `out` must hold exactly the shape's members: each a
/// regular file, `member_bytes` long and equal byte for byte to the payload
/// the fixture was built from. Anything else panics with the side, the shape
/// and the first difference, and the sample is never kept.
fn verify_extraction(side: Side, shape: &Shape, out: &Path, payload: &[u8]) {
    let mut missing: BTreeSet<String> = (0..shape.members).map(sc010::member_name).collect();
    let mut buf = vec![0u8; payload.len().clamp(1, 1 << 20)];

    let entries = fs::read_dir(out)
        .unwrap_or_else(|e| incomplete(side, shape, format!("cannot list {}: {e}", out.display())));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| {
            incomplete(side, shape, format!("cannot list {}: {e}", out.display()))
        });
        let path = entry.path();
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|n| missing.remove(n))
        {
            incomplete(side, shape, format!("unexpected entry {}", path.display()));
        }
        let meta = fs::symlink_metadata(&path).unwrap_or_else(|e| {
            incomplete(side, shape, format!("cannot stat {}: {e}", path.display()))
        });
        if !meta.is_file() {
            incomplete(
                side,
                shape,
                format!("{} is not a regular file", path.display()),
            );
        }
        if meta.len() != payload.len() as u64 {
            incomplete(
                side,
                shape,
                format!(
                    "{} is {} bytes, expected {}",
                    path.display(),
                    meta.len(),
                    payload.len()
                ),
            );
        }
        let differs = first_difference(&path, payload, &mut buf).unwrap_or_else(|e| {
            incomplete(side, shape, format!("cannot read {}: {e}", path.display()))
        });
        if let Some(at) = differs {
            incomplete(
                side,
                shape,
                format!("{} differs from the payload at byte {at}", path.display()),
            );
        }
    }
    if let Some(first) = missing.first() {
        incomplete(
            side,
            shape,
            format!(
                "{} of {} members missing (first: {first})",
                missing.len(),
                shape.members
            ),
        );
    }
}

/// Fail a sample whose output did not match the shape.
fn incomplete(side: Side, shape: &Shape, difference: impl Display) -> ! {
    panic!(
        "{} extraction of {} did not write the expected payload: {difference}",
        side.label(),
        shape.label()
    )
}

/// Offset of the first byte at which the file at `path` differs from
/// `expected`, read through `buf`, or `None` if the two are equal. A file
/// that is shorter or longer differs where the shorter of the two ends.
fn first_difference(
    path: &Path,
    expected: &[u8],
    buf: &mut [u8],
) -> std::io::Result<Option<usize>> {
    let mut file = fs::File::open(path)?;
    let mut pos = 0;
    loop {
        let n = file.read(buf)?;
        if n == 0 {
            return Ok((pos != expected.len()).then_some(pos));
        }
        let end = (pos + n).min(expected.len());
        let (got, want) = (&buf[..end - pos], &expected[pos..end]);
        if got != want {
            let i = got.iter().zip(want).position(|(a, b)| a != b);
            return Ok(Some(pos + i.expect("unequal slices of one length differ")));
        }
        if end < pos + n {
            return Ok(Some(end));
        }
        pos = end;
    }
}

/// The median; for an even count, the mean of the two middle values.
///
/// R0003-0064 made the measured count even, and `xs[len / 2]` alone would
/// then be the upper of the two middle values rather than the median.
fn median(xs: &mut [Duration]) -> Duration {
    xs.sort_unstable();
    let mid = xs.len() / 2;
    if xs.len().is_multiple_of(2) {
        (xs[mid - 1] + xs[mid]) / 2
    } else {
        xs[mid]
    }
}

fn human_bytes(n: usize) -> String {
    if n >= 1024 * 1024 {
        format!("{} MiB", n / (1024 * 1024))
    } else {
        format!("{} KiB", n / 1024)
    }
}
