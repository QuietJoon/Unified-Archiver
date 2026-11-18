//! Perf-fixture correctness in the default lane (SC-010, T127b)
//!
//! ## What lives here, and what moved
//!
//! The SC-010 wall-clock comparison is **not** here any more. It is
//! `benches/extraction_ratio.rs`, run with:
//!
//! ```text
//! TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> cargo bench --bench extraction_ratio \
//!     --features read,zip-read
//! ```
//!
//! `benches/` was its documented destination (R0074-0070) and OI-0056-010
//! called the move defensible, but what forced it was a defect in the
//! measurement rather than a filing preference. `cargo test` builds with the
//! test profile, and `Cargo.toml` declares no `[profile]` section, so the lane
//! compiled this crate *and* `zip`/`flate2`/`miniz_oxide`/`crc32fast` at
//! opt-level 0 and compared them against a release-optimized, hand-ASM `7zz`.
//! It reported 5.14x against a 1.2x ceiling. Unoptimized DEFLATE inflate of
//! that fixture costs about 47 ms *on its own, with this crate absent from the
//! process* — the entire measurement. The identical assertion, with the
//! ceiling untouched, passes under `--release`. `cargo bench` uses the `bench`
//! profile, which inherits `release`, so the comparison is now built like the
//! thing it is compared against.
//!
//! ## What stays in the default lane
//!
//! * [`perf_baseline_fixture_extracts_completely`] — the perf fixture
//!   extracts completely and byte-exactly. No wall clock and no external
//!   process, so it cannot flake, and it is the half of OI-0056-010 worth
//!   running every time.
//! * [`test_performance_ratio_calculation`] — the R0002-0083 sentinel. It
//!   pins SC-010's approved ceiling so a change to the project's performance
//!   promise cannot pass silently. The value it guards now lives in
//!   `common::sc010`, shared with the bench, because a ceiling with one copy
//!   per target is a ceiling that drifts.

use super::common;
use super::common::sc010;

use std::fs;
use std::path::Path;
use std::time::Duration;

/// Members and size of the default-lane correctness fixture.
///
/// Deliberately far smaller than the bench's shapes. Proving that extraction
/// is complete and byte-exact needs several entries and a payload that is not
/// degenerate; it does not need the bench's tens of megabytes, and making the
/// default suite deflate and inflate that much incompressible data at
/// opt-level 0 every run would cost seconds to assert nothing extra.
const FIXTURE_MEMBERS: usize = 4;
const MEMBER_BYTES: usize = 64 * 1024;

/// Build the DEFLATE-compressed perf fixture in-process.
///
/// OI-0056-010: replaces `Command::new("zip").args(["-r", "-5"])`. The old
/// builder returned an `io::Error` the caller turned into a skip; this one
/// cannot fail without panicking, so the lane can never quietly vanish.
///
/// The payload comes from `sc010::incompressible`, the same generator the
/// bench uses. What it replaced was `(0..=255).cycle()` offset by `idx % 17`,
/// carrying the comment "varied enough not to be trivially compressible" —
/// which was false. That sequence has period lcm(256, 17) = 4352 bytes, so
/// each 1 MiB member was 241 copies of one block and compressed about 137:1.
fn create_performance_test_archive(archive_path: &Path) -> Vec<u8> {
    let payload = sc010::incompressible(0xA5A5, MEMBER_BYTES);
    let names: Vec<String> = (0..FIXTURE_MEMBERS).map(sc010::member_name).collect();
    let members: Vec<common::ZipMember<'_>> = names
        .iter()
        .map(|n| common::ZipMember::File(n.as_str(), &payload))
        .collect();
    common::build_zip(archive_path, &members, false);
    payload
}

/// Default-lane half: the perf fixture extracts completely and byte-exactly.
///
/// No wall clock, no external process — this is the part of the old lane
/// that was worth keeping every run, made unconditional.
#[test]
fn perf_baseline_fixture_extracts_completely() {
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let archive_path = temp_dir.path().join("perf_fixture.zip");
    let expected = create_performance_test_archive(&archive_path);

    let out = temp_dir.path().join("ua_output");
    fs::create_dir_all(&out).expect("create output dir");
    let archive = unified_archive::Archive::open(&archive_path).expect("open perf fixture");
    archive
        .extract_all(common::default_extraction_options(out.clone()))
        .expect("unified-archive must extract the perf fixture");

    for i in 0..FIXTURE_MEMBERS {
        let path = out.join(sc010::member_name(i));
        let got = fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        assert_eq!(
            got.len(),
            expected.len(),
            "{} extracted at the wrong length",
            path.display()
        );
        assert!(
            got == expected,
            "{} extracted with the wrong bytes",
            path.display()
        );
    }

    // Vacuity floor: the loop above proves nothing if the fixture is empty.
    assert_eq!(
        fs::read_dir(&out)
            .expect("read unified output dir")
            .filter_map(|e| e.ok())
            .count(),
        FIXTURE_MEMBERS,
        "the extraction must produce exactly the members the fixture carries"
    );
}

// R0074-0078 gated `test_performance_baseline_documentation` behind
// `UA_PRINT_PERF_BASELINE`; OI-0056-010 removed it. It only `println!`ed
// prose about SC-010 and asserted nothing, so it could not fail in either
// configuration — the same class R0079-0046 removed from
// `streaming_memory.rs`. The prose it printed now lives in this module's
// own documentation, where it cannot masquerade as coverage.

#[test]
fn test_throughput_calculation() {
    // Verify throughput calculation is correct
    let size_bytes: u64 = 100 * 1024 * 1024; // 100MB
    let duration_secs = 2.0;

    let throughput_mbps = (size_bytes as f64 / (1024.0 * 1024.0)) / duration_secs;

    assert!(
        (throughput_mbps - 50.0).abs() < 0.01,
        "Throughput calculation: expected 50 MB/s, got {}",
        throughput_mbps
    );
}

#[test]
fn test_performance_ratio_calculation() {
    // Test that ratio calculation works correctly
    let native_time = Duration::from_secs(10);
    let unified_time = Duration::from_secs(12);

    let ratio = unified_time.as_secs_f64() / native_time.as_secs_f64();

    // 12s / 10s = 1.2 (exactly 20% slower)
    assert!(
        (ratio - 1.2).abs() < 0.01,
        "Ratio should be 1.2, got {}",
        ratio
    );

    // R0002-0083: assert the CEILING, not just that 1.2 fits under it.
    //
    // This used to be `ratio <= sc010::MAX_RATIO` with a synthetic ratio fixed
    // at 1.2, so relaxing the constant to 2 or 10 still passed — only
    // *tightening* it was ever detected, which is the opposite of what a
    // threshold guard is for. The approved value is stated directly, so an
    // edit in either direction has to come with an edit here and a reason.
    //
    // The comparison lane this once accompanied now lives in
    // `benches/extraction_ratio.rs`. The sentinel stayed behind on purpose:
    // it is the only part that belongs in the default lane, since `cargo
    // bench` is not run on every change and a silent ceiling edit would
    // otherwise reach a release unchallenged.
    assert!(
        (sc010::MAX_RATIO - 1.2).abs() < f64::EPSILON,
        "SC-010's approved ceiling is 1.2x (20% slower than a native archiver). \
         It is now {}. Changing it is a decision about the project's performance \
         promise, not a test detail — record it in docs/records/ and update this \
         assertion deliberately.",
        sc010::MAX_RATIO
    );
}
