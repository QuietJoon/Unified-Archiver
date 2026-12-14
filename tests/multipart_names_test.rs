//! How a split archive's volume names are read: one report whatever order the
//! directory lists the volumes in (R0003-0056), and the opened volume counted
//! once whatever letter case it was opened under (R0003-0026).
//!
//! # Which file system a test needs
//!
//! Letter case means different things on the two kinds of file system. Where
//! case folds (the macOS and Windows defaults), `SET.7Z.001` opens the file
//! listed as `set.7z.001`; where it does not (most Linux file systems, a
//! case-sensitive APFS volume), the two names are two separate files. A test
//! that needs one kind probes the directory it was given and, on the other
//! kind, returns early and says why — the same probe
//! `tests/consumed_volumes_test.rs` uses. Pointing `TMPDIR` at a directory of
//! the other kind runs the other half.

use std::fs;
use std::path::{Path, PathBuf};

use unified_archive::format::multipart::{
    VolumeSetDefect, VolumeSetReport, parse_volume_set, parse_volume_set_for, regular_file_siblings,
};

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// Every ordering of `items`, by Heap's algorithm.
fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    fn heap<T: Clone>(k: usize, items: &mut [T], out: &mut Vec<Vec<T>>) {
        if k <= 1 {
            out.push(items.to_vec());
            return;
        }
        for i in 0..k - 1 {
            heap(k - 1, items, out);
            if k.is_multiple_of(2) {
                items.swap(i, k - 1);
            } else {
                items.swap(0, k - 1);
            }
        }
        heap(k - 1, items, out);
    }
    let mut items = items.to_vec();
    let mut out = Vec::new();
    heap(items.len(), &mut items, &mut out);
    out
}

// ---------------------------------------------------------------------------
// R0003-0056: the report does not depend on the order of the candidates.
// ---------------------------------------------------------------------------

/// Candidate lists in which two spellings claim the lowest numbered volume, so
/// the padding used to spell an absent volume has to choose between them.
const TIED_SETS: [&[&str]; 4] = [
    // An interior gap after a tie at volume 1.
    &["x.part1.rar", "x.part001.rar", "x.part3.rar", "y.part1.rar"],
    // A leading gap and an interior gap after a tie at volume 2.
    &["x.part2.rar", "x.part02.rar", "x.part4.rar", "x.r00"],
    // The numeric scheme, as a 7z split set is named.
    &["set.7z.1", "set.7z.001", "set.7z.3"],
    // ZIP split segments, whose lowest numbered member is volume 2.
    &["x.zip", "x.z1", "x.z01", "x.z03"],
];

/// Permuting the candidate list does not change the report — not its
/// verdict, not its set, and not the names its defects tell a reader to go
/// and find. The callers pass directory order, which differs between machines
/// and between runs.
#[test]
fn every_order_of_the_candidates_gives_the_same_report() {
    for names in TIED_SETS {
        let orders = permutations(&paths(names));
        let first = parse_volume_set(&orders[0]);
        assert!(
            first.set().is_some(),
            "the fixture must form a set: {first:?}"
        );
        for order in &orders[1..] {
            assert_eq!(
                parse_volume_set(order),
                first,
                "candidates in the order {order:?} gave a different report"
            );
            assert_eq!(
                parse_volume_set_for(&order[0], order),
                parse_volume_set_for(&order[0], &orders[0]),
                "the anchored report for {:?} changed with the order {order:?}",
                order[0]
            );
        }
    }
}

/// The tie rule itself: when two spellings claim the lowest numbered volume,
/// the narrower padding spells the missing names.
#[test]
fn a_tie_at_the_lowest_volume_spells_names_with_the_narrowest_padding() {
    let report = parse_volume_set(&paths(TIED_SETS[0]));
    assert_eq!(report.set().map(|set| set.width), Some(1));
    assert_eq!(
        report.defects(),
        [
            VolumeSetDefect::MissingVolumes {
                first: 2,
                last: 2,
                expected_first: "x.part2.rar".to_string(),
            },
            VolumeSetDefect::DuplicateVolume {
                number: 1,
                paths: paths(&["x.part001.rar", "x.part1.rar"]),
            },
        ]
    );

    let report = parse_volume_set(&paths(TIED_SETS[1]));
    assert_eq!(
        report.defects(),
        [
            VolumeSetDefect::FirstVolumeMissing {
                first_present: 2,
                expected_first: "x.part1.rar".to_string(),
            },
            VolumeSetDefect::MissingVolumes {
                first: 3,
                last: 3,
                expected_first: "x.part3.rar".to_string(),
            },
            VolumeSetDefect::DuplicateVolume {
                number: 2,
                paths: paths(&["x.part02.rar", "x.part2.rar"]),
            },
        ]
    );

    let report = parse_volume_set(&paths(TIED_SETS[2]));
    assert_eq!(
        report.defects().first(),
        Some(&VolumeSetDefect::MissingVolumes {
            first: 2,
            last: 2,
            expected_first: "set.7z.2".to_string(),
        })
    );

    let report = parse_volume_set(&paths(TIED_SETS[3]));
    assert_eq!(
        report.defects().first(),
        Some(&VolumeSetDefect::MissingVolumes {
            first: 3,
            last: 3,
            expected_first: "x.z2".to_string(),
        })
    );
}

// ---------------------------------------------------------------------------
// R0003-0026: the opened volume is counted once, whatever its letter case.
// ---------------------------------------------------------------------------

/// A fresh directory under `TMPDIR`, removed when the guard drops.
fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("ua-multipart-names-")
        .tempdir()
        .expect("create a scratch directory")
}

/// Whether `dir` folds letter case: a file created as `case-probe` opens as
/// `CASE-PROBE`.
fn folds_case(dir: &Path) -> bool {
    let probe = dir.join("case-probe");
    fs::write(&probe, b"probe").expect("write the case probe");
    let folds = dir
        .join("CASE-PROBE")
        .try_exists()
        .expect("look the case probe up under another case");
    fs::remove_file(&probe).expect("remove the case probe");
    folds
}

fn write_files(dir: &Path, files: &[(&str, &[u8])]) {
    for (name, bytes) in files {
        fs::write(dir.join(name), bytes).unwrap_or_else(|e| panic!("write {name}: {e}"));
    }
}

/// File names of `listed`, sorted, for an order-independent comparison.
fn names_of(listed: &[PathBuf]) -> Vec<String> {
    let mut names: Vec<String> = listed
        .iter()
        .map(|p| {
            p.file_name()
                .expect("a file name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The report the inspection path builds for `source`: the source first,
/// then its siblings.
fn report_for(source: &Path) -> VolumeSetReport {
    let mut candidates = vec![source.to_path_buf()];
    candidates.extend(regular_file_siblings(source).expect("list the siblings"));
    parse_volume_set_for(source, &candidates)
}

/// The volume numbers of `report`'s set, or none when it has no set.
fn numbers_of(report: &VolumeSetReport) -> Vec<u32> {
    report
        .set()
        .map(|set| set.volumes.iter().map(|v| v.number).collect())
        .unwrap_or_default()
}

/// Opening the first volume as `SET.7Z.001` where the directory lists
/// `set.7z.001` names the same file, so the listing must leave it out exactly
/// as it does under the stored spelling. Kept in, the caller's own spelling
/// joins it and volume 1 is claimed twice, which reports a complete set as a
/// duplicate.
#[test]
fn a_first_volume_opened_under_another_case_is_not_listed_twice() {
    let dir = scratch_dir();
    let dir = dir.path();
    if !folds_case(dir) {
        eprintln!(
            "skipped: {} does not fold case, so `SET.7Z.001` names no file there",
            dir.display()
        );
        return;
    }
    write_files(
        dir,
        &[
            ("set.7z.001", b"one"),
            ("set.7z.002", b"two"),
            ("set.7z.003", b"three"),
        ],
    );
    let stored = dir.join("set.7z.001");
    let variant = dir.join("SET.7Z.001");

    for source in [&stored, &variant] {
        assert_eq!(
            names_of(&regular_file_siblings(source).expect("list the siblings")),
            ["set.7z.002", "set.7z.003"],
            "the siblings of {}",
            source.display()
        );
    }

    let report = report_for(&variant);
    assert!(report.is_complete(), "{report:?}");
    let set = report.set().expect("a complete report carries a set");
    assert_eq!(
        set.paths(),
        [
            variant.clone(),
            dir.join("set.7z.002"),
            dir.join("set.7z.003")
        ],
        "volume 1 is the caller's own path, once"
    );

    let stored_report = report_for(&stored);
    assert!(stored_report.is_complete(), "{stored_report:?}");
    assert_eq!(
        numbers_of(&stored_report),
        numbers_of(&report),
        "either spelling numbers the same volumes"
    );
}

/// Where case does not fold, `SET.7Z.001` and `set.7z.001` are two files, and
/// a listing for either keeps the other: two files claiming volume 1 is a
/// real duplicate, and the report says so.
#[test]
fn separate_files_whose_names_differ_only_in_case_are_both_kept() {
    let dir = scratch_dir();
    let dir = dir.path();
    if folds_case(dir) {
        eprintln!(
            "skipped: {} folds case, so `SET.7Z.001` and `set.7z.001` cannot be two files there",
            dir.display()
        );
        return;
    }
    write_files(
        dir,
        &[
            ("set.7z.001", b"lower"),
            ("SET.7Z.001", b"upper"),
            ("set.7z.002", b"two"),
        ],
    );
    let lower = dir.join("set.7z.001");
    let upper = dir.join("SET.7Z.001");

    assert_eq!(
        names_of(&regular_file_siblings(&upper).expect("list the siblings")),
        ["set.7z.001", "set.7z.002"]
    );
    assert_eq!(
        names_of(&regular_file_siblings(&lower).expect("list the siblings")),
        ["SET.7Z.001", "set.7z.002"]
    );

    for source in [&upper, &lower] {
        let report = report_for(source);
        assert_eq!(
            report.defects(),
            [VolumeSetDefect::DuplicateVolume {
                number: 1,
                paths: vec![upper.clone(), lower.clone()],
            }],
            "opened as {}",
            source.display()
        );
    }
}

/// The listing keeps every other volume under the spelling its directory
/// uses, whatever spelling the open volume was given — the UnRAR backend
/// respells the volumes it reports from this listing.
#[test]
fn every_other_volume_keeps_its_directory_spelling() {
    let dir = scratch_dir();
    let dir = dir.path();
    write_files(
        dir,
        &[
            ("x.part1.rar", b"one"),
            ("X.PART2.RAR", b"two"),
            ("x.Part3.rar", b"three"),
        ],
    );
    let mut sources = vec![dir.join("x.part1.rar")];
    if folds_case(dir) {
        sources.push(dir.join("X.PART1.RAR"));
    }
    for source in &sources {
        assert_eq!(
            names_of(&regular_file_siblings(source).expect("list the siblings")),
            ["X.PART2.RAR", "x.Part3.rar"],
            "the siblings of {}",
            source.display()
        );
    }
}

/// End to end: a real split set opened under a case-variant spelling reads
/// and reports exactly as it does under the spelling its directory stores.
#[cfg(all(feature = "v2-api", any(feature = "sevenzip", feature = "rar-support")))]
mod opened {
    use super::*;
    use unified_archive::v2::ReadArchive;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    fn stage(dir: &Path, pairs: &[(&str, &str)]) {
        for (fixture_name, staged) in pairs {
            fs::copy(fixture(fixture_name), dir.join(staged))
                .unwrap_or_else(|e| panic!("staging {fixture_name} as {staged}: {e}"));
        }
    }

    fn listing_of(archive: &ReadArchive) -> Vec<(String, Option<u64>)> {
        let mut entries: Vec<(String, Option<u64>)> = archive
            .list_files()
            .expect("list")
            .iter()
            .map(|e| (e.path().to_string(), e.size()))
            .collect();
        entries.sort();
        entries
    }

    /// Open the set under the spelling its directory stores and under a
    /// case variant, and check the variant reads and reports as the stored
    /// spelling does: the same listing, a complete volume-set report, and
    /// the volume numbers `volumes`. Returns both handles, stored first, for
    /// the caller's `consumed_volumes` checks.
    fn open_both_spellings(
        stored_path: &Path,
        variant_path: &Path,
        volumes: &[u32],
    ) -> (ReadArchive, ReadArchive) {
        let stored = ReadArchive::open(stored_path).expect("open the stored spelling");
        let variant = ReadArchive::open(variant_path).expect("open a case-variant spelling");

        assert_eq!(listing_of(&variant), listing_of(&stored));
        let stored_report = stored.volume_set_report().expect("report, stored");
        let variant_report = variant.volume_set_report().expect("report, variant");
        assert!(variant_report.is_complete(), "{variant_report:?}");
        assert_eq!(numbers_of(&variant_report), numbers_of(&stored_report));
        assert_eq!(numbers_of(&variant_report), volumes);
        (stored, variant)
    }

    /// A 7z `.001` set: the extraction path and the inspection path both build
    /// their candidate list from the sibling listing.
    #[cfg(feature = "sevenzip")]
    #[test]
    fn a_7z_split_set_opened_under_another_case_reads_as_stored() {
        let dir = scratch_dir();
        let dir = dir.path();
        if !folds_case(dir) {
            eprintln!(
                "skipped: {} does not fold case, so a case-variant name opens nothing",
                dir.display()
            );
            return;
        }
        let parts = [
            "test_split.7z.001",
            "test_split.7z.002",
            "test_split.7z.003",
            "test_split.7z.004",
        ];
        stage(dir, &parts.map(|name| (name, name)));

        let variant_path = dir.join("TEST_SPLIT.7Z.001");
        let (stored, variant) =
            open_both_spellings(&dir.join(parts[0]), &variant_path, &[1, 2, 3, 4]);

        // The chain read every part, volume 1 under the caller's spelling and
        // the rest as their directory lists them.
        let mut expected = vec![variant_path];
        expected.extend(parts[1..].iter().map(|name| dir.join(name)));
        assert_eq!(variant.consumed_volumes(), expected);
        assert_eq!(
            stored.consumed_volumes(),
            parts.map(|name| dir.join(name)),
            "the control: the stored spelling reads the same four parts"
        );
    }

    /// A RAR set: the inspection path reports it complete, and the volumes
    /// UnRAR reports opening still take the spelling their directory lists,
    /// though the listing no longer carries the open volume's stored entry.
    #[cfg(feature = "rar-support")]
    #[test]
    #[serial_test::file_serial(rar)]
    fn a_rar_set_opened_under_another_case_reads_as_stored() {
        let dir = scratch_dir();
        let dir = dir.path();
        if !folds_case(dir) {
            eprintln!(
                "skipped: {} does not fold case, so a case-variant name opens nothing",
                dir.display()
            );
            return;
        }
        stage(
            dir,
            &[
                ("test_multivol.part1.rar", "x.part1.rar"),
                ("test_multivol.part2.rar", "x.part2.rar"),
                ("test_multivol.part3.rar", "X.Part3.rar"),
            ],
        );

        let variant_path = dir.join("X.PART1.RAR");
        let (_stored, variant) =
            open_both_spellings(&dir.join("x.part1.rar"), &variant_path, &[1, 2, 3]);

        // UnRAR names the next volumes after the open one — `X.PART2.RAR`,
        // `X.PART3.RAR` — and each is reported as its directory spells it.
        assert_eq!(
            variant.consumed_volumes(),
            [
                variant_path,
                dir.join("x.part2.rar"),
                dir.join("X.Part3.rar")
            ]
        );
    }
}
