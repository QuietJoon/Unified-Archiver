//! A member-fingerprint scan of a RAR volume set keeps the UnRAR handle's own
//! callback context between members (ticgit e14287ce).
//!
//! The scan decodes each selected member through a temporary callback and puts
//! the handle's own callback back afterwards. The walk calls between members —
//! a header read, or a skip past a split entry — answer UnRAR's volume requests
//! through that restored callback, and it can only record which volume UnRAR
//! asked for when it is restored together with the handle's context. Without
//! the context the walk still fails, but the error can no longer name the
//! volume, and its fallback wording describes a different situation (something
//! that is not a regular file standing at the next volume's name).
//!
//! Each test here removes a volume once the first selected member has been
//! read, so the walk to the next selected member meets the gap.
//!
//! # Fixture
//!
//! `test_multivol_gap.part1..3.rar`, made by hand with RAR 7.23 from the inputs
//! `scripts/generate-rar-fixtures.sh` writes for the other volume sets
//! (`test_file.txt`, `volume_payload.bin`, `tail_marker.txt`):
//!
//! ```text
//! rar a -m0 -ma5 -v20k -ep -idq test_multivol_gap.rar test_file.txt volume_payload.bin tail_marker.txt
//! ```
//!
//! Argument order is storage order. Volume 1 holds all of `test_file.txt` and
//! the start of `volume_payload.bin`; volume 2 continues `volume_payload.bin`;
//! volume 3 ends it and holds all of `tail_marker.txt`. `unrar t` passes. The
//! committed sets cannot show the defect: `test_multivol` and
//! `test_multivol_tail` start with the split entry, so no member is decoded
//! before the walk crosses a volume, and in `test_multivol_boundary` the entry
//! after the first file is the last one, so a scan that reaches it decodes it
//! rather than walking past it.
//!
//! rar 7 ends a non-final volume with a split-after header, so the walk call
//! that meets the gap here is a skip. The other walk call, a header read at an
//! end-of-archive header, reaches the same handle callback; its shape is
//! derived by byte-patching in `tests/consumed_volumes_test.rs`.

#![cfg(all(feature = "v2-api", feature = "rar-support"))]

#[path = "common/mod.rs"]
mod common;

use std::fs;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use unified_archive::v2::ReadArchive;
use unified_archive::{ArchiveError, MemberFingerprintOptions, MemberFingerprintReport};

const GAP_PARTS: [&str; 3] = [
    "test_multivol_gap.part1.rar",
    "test_multivol_gap.part2.rar",
    "test_multivol_gap.part3.rar",
];

/// Entry 0, wholly inside volume 1.
const HEAD: &[u8] = b"Hello, RAR World!\n";
/// Entry 2, wholly inside volume 3.
const TAIL: &[u8] = b"tail marker after the split file\n";

/// Copy the set into a fresh directory; return it and the path of volume 1.
fn stage_gap_set() -> (PathBuf, PathBuf) {
    let dir = common::temp_test_dir();
    for name in GAP_PARTS {
        fs::copy(common::fixture(name), dir.join(name))
            .unwrap_or_else(|e| panic!("staging {name}: {e}"));
    }
    let first = dir.join(GAP_PARTS[0]);
    (dir, first)
}

/// Open the staged set and check the listing is the fixture's construction.
fn open_gap_set(first: &Path) -> ReadArchive {
    let archive = ReadArchive::open(first).expect("open volume 1");
    let names: Vec<String> = archive
        .list_files()
        .expect("list the complete set")
        .iter()
        .map(|entry| entry.path().to_string())
        .collect();
    assert_eq!(
        names,
        ["test_file.txt", "volume_payload.bin", "tail_marker.txt"],
        "the fixture changed shape"
    );
    archive
}

/// Assert that `id` was measured with `data`'s CRC32 and length.
fn assert_measured(report: &MemberFingerprintReport, id: usize, data: &[u8]) {
    let value = report.entries()[&id]
        .as_ref()
        .unwrap_or_else(|e| panic!("entry {id} failed: {e:?}"));
    assert_eq!(
        (value.crc32(), value.size()),
        (crc32fast::hash(data), data.len() as u64),
        "entry {id}"
    );
}

/// Scan entries 0 and 2 of the gap set, removing `GAP_PARTS[removed]` as soon
/// as entry 0's payload has been delivered, and check that the scan fails with
/// the missing volume named.
///
/// The scan is first run on the complete set, so the failure cannot be a setup
/// problem or a route that never worked.
fn check_volume_removed_after_first_member(removed: usize) {
    let (dir, first) = stage_gap_set();
    let archive = open_gap_set(&first);

    let complete = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([0, 2]))
        .expect("complete-set control");
    assert!(complete.is_success(), "{complete:?}");
    assert_measured(&complete, 0, HEAD);
    assert_measured(&complete, 2, TAIL);

    let missing = dir.join(GAP_PARTS[removed]);
    let removed_now = Arc::new(AtomicBool::new(false));
    let options = {
        let missing = missing.clone();
        let removed_now = Arc::clone(&removed_now);
        MemberFingerprintOptions::default()
            .entry_ids([0, 2])
            .progress(Box::new(move |processed, _| {
                // Entry 0 is the only member decoded before entry 2, so the
                // running total reaches its length exactly when it is done.
                if processed >= HEAD.len() as u64 && !removed_now.swap(true, Ordering::SeqCst) {
                    fs::remove_file(&missing).expect("remove the volume mid-scan");
                }
                ControlFlow::Continue(())
            }))
    };
    let report = archive
        .resolve_member_fingerprints(options)
        .expect("a pass error is reported in the report");

    assert!(
        removed_now.load(Ordering::SeqCst) && !missing.exists(),
        "the volume must disappear during the scan"
    );
    assert_eq!(report.entries().len(), 1, "{report:?}");
    assert_measured(&report, 0, HEAD);
    assert_eq!(report.unvisited_ids(), [2]);
    match report.pass_error() {
        Some(
            error @ ArchiveError::MissingVolume {
                archive,
                volume,
                reason,
            },
        ) => {
            assert_eq!(archive, &first);
            assert_eq!(volume.as_ref(), Some(&missing), "{error}");
            assert!(
                !reason.contains("directory") && !reason.contains("did not ask"),
                "UnRAR asked for the volume by name, so the reason must not say otherwise: {reason}"
            );
            assert!(
                error
                    .to_string()
                    .contains(&format!("missing volume `{}`", missing.display())),
                "{error}"
            );
        }
        other => panic!("expected ArchiveError::MissingVolume, got {other:?}"),
    }

    common::cleanup(&dir);
}

/// Volume 2 gone: the skip past `volume_payload.bin`, which starts in volume 1,
/// is the walk call that asks for it.
#[test]
#[serial_test::file_serial(rar)]
fn a_volume_removed_after_the_first_selected_member_is_named() {
    check_volume_removed_after_first_member(1);
}

/// Volume 3 gone: the walk first opens volume 2 through the same restored
/// callback, then asks for volume 3 while skipping the continuation header —
/// so the context has to survive more than one walk call after the decode.
#[test]
#[serial_test::file_serial(rar)]
fn a_later_volume_removed_after_the_first_selected_member_is_named() {
    check_volume_removed_after_first_member(2);
}
