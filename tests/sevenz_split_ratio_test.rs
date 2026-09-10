//! The compression-ratio denominator for a split 7z set (review 0002,
//! finding R0002-0020).
//!
//! The bomb gate divides an archive's total uncompressed size by its physical
//! size. The denominator came from a `stat` of the pathname the handle was
//! opened with — one `.001` — while the numerator covers every entry in the
//! archive, which spans all the parts. A four-part set therefore read a ratio
//! about four times its real one, and healthy archives were refused.
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{
    Archive, ExtractionOptions,
    security::{CompressionRatio, ExtractionLimits},
};

/// Copy the committed split set into `dir` and return the first part.
fn split_set(dir: &std::path::Path) -> std::path::PathBuf {
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    for part in 1..=4 {
        let name = format!("test_split.7z.{part:03}");
        std::fs::copy(fixtures.join(&name), dir.join(&name)).expect("copy part");
    }
    dir.join("test_split.7z.001")
}

fn limited_to_ratio(dest: &std::path::Path, ratio: u64) -> ExtractionOptions {
    let mut options = ExtractionOptions::new(dest);
    options = options.with_limits(
        ExtractionLimits::builder()
            .max_compression_ratio(CompressionRatio::new(ratio, 1).expect("valid ratio"))
            .build(),
    );
    options
}

/// The premise, stated in numbers: this archive barely compresses at all.
///
/// Its entries total 200035 bytes and its four parts total 200225, so the real
/// ratio is under 1.01:1. Any refusal at a 2:1 limit is therefore an artifact
/// of the denominator, not a property of the archive — which is what makes the
/// next test's assertion meaningful rather than a guess.
#[test]
fn the_split_fixture_barely_compresses() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let uncompressed: u64 = Archive::open(&first)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .filter_map(|e| e.size())
        .sum();
    let physical: u64 = (1..=4)
        .map(|part| {
            std::fs::metadata(temp.path().join(format!("test_split.7z.{part:03}")))
                .expect("stat part")
                .len()
        })
        .sum();

    assert!(
        uncompressed < physical * 2,
        "the fixture must be near-incompressible for this file to test what it \
         claims ({uncompressed} uncompressed vs {physical} physical)"
    );
    // And one part alone is a badly wrong denominator: it is what produced the
    // false 3.1:1 reading.
    let first_part = std::fs::metadata(&first).expect("stat").len();
    assert!(
        uncompressed > first_part * 2,
        "part one alone must be small enough that using it as the denominator \
         breaches a 2:1 limit, or the regression cannot be observed"
    );
}

/// R0002-0020: a healthy split set extracts under a tight ratio limit.
///
/// Measured with the fix reverted: `Archive compression ratio 3.1:1 exceeds
/// limit of 2.0:1 (possible zip bomb)` — for an archive whose real ratio is
/// under 1.01:1.
#[test]
fn a_healthy_split_set_is_not_refused_as_a_bomb() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let dest = temp.path().join("out");
    Archive::open(&first)
        .expect("open")
        .extract_all(limited_to_ratio(&dest, 2))
        .expect("a near-incompressible split archive must pass a 2:1 ratio limit");
}

/// The complementary half: the bomb gate must still fire.
///
/// Without this, "use the aggregate" could be satisfied by inflating the
/// denominator or skipping the check, which would disarm the defence the gate
/// exists to provide.
#[test]
fn a_genuinely_high_ratio_archive_is_still_refused() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("compressible.7z");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        writer.set_content_methods(vec![sevenz_rust2::EncoderMethod::LZMA2.into()]);
        // A megabyte of zeros compresses to almost nothing.
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("zeros.bin"),
                Some(&vec![0u8; 1024 * 1024][..]),
            )
            .expect("push");
        writer.finish().expect("finish");
    }

    let dest = temp.path().join("out");
    let err = Archive::open(&path)
        .expect("open")
        .extract_all(limited_to_ratio(&dest, 10))
        .expect_err("a genuinely high-ratio archive must still be refused");
    assert!(
        format!("{err}").contains("ratio"),
        "expected the ratio gate to fire, got: {err}"
    );
}
