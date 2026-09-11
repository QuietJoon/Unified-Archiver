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
//! TMPDIR=/Volumes/Temp/claude cargo bench --bench extraction_ratio --features read,zip-read
//! ```
//!
//! ## What it reports, and why it reports more than a ratio
//!
//! The old lane compared two medians and, on success, printed nothing at all —
//! the numbers appeared only inside the assertion's failure message, so a pass
//! discarded its own measurement and left no dispersion to judge it by. This
//! one prints, per shape, both sides' min/median/max, the ratio of medians and
//! the ratio of minima, and the baseline's measured process-startup cost.
//!
//! That last figure matters for reading the result honestly. The library is
//! timed in-process while the baseline is timed as a whole process, so the
//! baseline's `exec` and dynamic-link cost sits in the denominator and
//! flatters this crate. Roughly 3 ms of it, which is a large share of a
//! ten-millisecond measurement. Subtracting it would invent a number nobody
//! can reproduce from a stopwatch, so the raw ratio is what gets asserted and
//! the startup cost is printed beside it as the margin's error bar.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use unified_archive::{Archive, ExtractionOptions};

#[path = "../tests/common/sc010.rs"]
mod sc010;

use sc010::Shape;

fn main() {
    let scratch = scratch_root();
    fs::create_dir_all(&scratch).expect("create bench scratch dir");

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
        "  sampling:     {} warm-up + {} interleaved samples, medians compared",
        sc010::WARMUPS,
        sc010::SAMPLES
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
        std::process::exit(1);
    }
}

/// Where fixtures and extractions go.
///
/// `TMPDIR` is honoured so the caller controls the destination — SC-010's
/// original wording asked for an "identical output destination" on both sides,
/// and both sides here write under this one root.
fn scratch_root() -> PathBuf {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("ua-sc010-bench")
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
    fn startup(&self, scratch: &Path) -> Duration {
        let archive = scratch.join("startup_probe.zip");
        build_zip(&archive, 1, 1, 0);
        let mut samples = Vec::new();
        for i in 0..sc010::SAMPLES {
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
fn build_fixture(shape: &Shape, path: &Path, dir: &Path, baseline: &Baseline) {
    match shape.family {
        sc010::Family::Zip => build_zip(path, shape.members, shape.member_bytes, 0xA5A5),
        sc010::Family::SevenZ => build_with_baseline(shape, path, dir, baseline, "-t7z"),
        sc010::Family::Tar => build_with_baseline(shape, path, dir, baseline, "-ttar"),
    }
}

/// Stage `members` payload files and have the baseline pack them.
///
/// The staging directory is removed afterwards: for `single_large` it holds
/// a second 32 MiB copy of the payload, and the whole point of the shape
/// sizing is that peak disk stays bounded.
fn build_with_baseline(
    shape: &Shape,
    path: &Path,
    dir: &Path,
    baseline: &Baseline,
    type_switch: &str,
) {
    let staging = dir.join("staging");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).expect("create fixture staging dir");

    let payload = sc010::incompressible(0xA5A5_u64.wrapping_add(0x9E37_79B9), shape.member_bytes);
    for i in 0..shape.members {
        fs::write(staging.join(sc010::member_name(i)), &payload).expect("write fixture member");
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

/// Build a DEFLATE ZIP of `members` x `member_bytes` incompressible bytes.
fn build_zip(path: &Path, members: usize, member_bytes: usize, seed: u64) {
    use std::io::Write as _;

    let payload = sc010::incompressible(seed.wrapping_add(0x9E37_79B9), member_bytes);
    let file = fs::File::create(path).expect("create zip fixture");
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for i in 0..members {
        writer
            .start_file(sc010::member_name(i), options)
            .expect("start zip entry");
        writer.write_all(&payload).expect("write zip entry");
    }
    writer.finish().expect("finish zip fixture");
}

struct Report {
    library: Vec<Duration>,
    baseline: Vec<Duration>,
    ratio: f64,
    ratio_of_minima: f64,
    archive_bytes: u64,
}

impl Report {
    fn print(&self, shape: &Shape) {
        let stats = |xs: &[Duration]| -> (f64, f64, f64) {
            let mut v = xs.to_vec();
            v.sort_unstable();
            (
                v[0].as_secs_f64() * 1e3,
                v[v.len() / 2].as_secs_f64() * 1e3,
                v[v.len() - 1].as_secs_f64() * 1e3,
            )
        };
        let (lo_l, mid_l, hi_l) = stats(&self.library);
        let (lo_b, mid_b, hi_b) = stats(&self.baseline);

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
    let dir = scratch.join(format!("{}_{}", shape.family.label(), shape.name));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create shape dir");

    let archive = dir.join(format!("fixture.{}", shape.family.label()));
    build_fixture(shape, &archive, &dir, baseline);
    let archive_bytes = fs::metadata(&archive).expect("stat fixture").len();

    // Each output directory is removed after its sample, outside the timer,
    // so peak disk stays near one fixture plus one extraction rather than
    // (WARMUPS + SAMPLES) * 2 copies of the payload.
    let timed = |which: &str, i: usize, run: &mut dyn FnMut(&Path) -> Duration| -> Duration {
        let out = dir.join(format!("{which}_{i}"));
        let _ = fs::remove_dir_all(&out);
        let d = run(&out);
        let _ = fs::remove_dir_all(&out);
        d
    };

    for i in 0..sc010::WARMUPS {
        timed("lib_warm", i, &mut |out| measure_library(&archive, out));
        timed("base_warm", i, &mut |out| baseline.extract(&archive, out));
    }

    let mut library = Vec::with_capacity(sc010::SAMPLES);
    let mut base = Vec::with_capacity(sc010::SAMPLES);
    for i in 0..sc010::SAMPLES {
        library.push(timed("lib", i, &mut |out| measure_library(&archive, out)));
        base.push(timed("base", i, &mut |out| baseline.extract(&archive, out)));
    }

    let mut l = library.clone();
    let mut b = base.clone();
    let ratio = median(&mut l).as_secs_f64() / median(&mut b).as_secs_f64();

    l.sort_unstable();
    b.sort_unstable();
    let ratio_of_minima = l[0].as_secs_f64() / b[0].as_secs_f64();

    let _ = fs::remove_dir_all(&dir);

    Report {
        library,
        baseline: base,
        ratio,
        ratio_of_minima,
        archive_bytes,
    }
}

fn median(xs: &mut [Duration]) -> Duration {
    xs.sort_unstable();
    xs[xs.len() / 2]
}

fn human_bytes(n: usize) -> String {
    if n >= 1024 * 1024 {
        format!("{} MiB", n / (1024 * 1024))
    } else {
        format!("{} KiB", n / 1024)
    }
}
