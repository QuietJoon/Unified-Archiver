//! RAR timestamps must not wrap in listings or filesystem metadata.
#![cfg(all(feature = "rar-support", feature = "v2-api"))]

mod common;

use common::{rar5_archive, rar5_block, rar5_vint};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use unified_archive::{ExtractionOptions, v2::ReadArchive};

const FILETIME_EPOCH: u64 = 116_444_736_000_000_000;
// 1969-06-15 03:30:45.500 UTC, independently encoded and checked with unrar t.
const PRE_EPOCH: u64 = 116_272_062_455_000_000;
// How far PRE_EPOCH lies before the Unix epoch: an independent oracle,
// written out by hand rather than derived through the production conversion.
#[cfg(unix)]
const PRE_EPOCH_BEFORE_UNIX: Duration = Duration::new(17_267_354, 500_000_000);
const PAYLOAD: &[u8] = b"time-test";

// Minimal stored RAR5, per https://www.rarlab.com/technote.htm.
// Both the header and payload CRCs are real. The optional time extra uses
// FILETIME (type 3, flags 2), which can encode an instant before 1970.
fn rar5(mtime: Option<u64>) -> Vec<u8> {
    rar5_entry(mtime, false)
}

fn rar5_entry(mtime: Option<u64>, directory: bool) -> Vec<u8> {
    rar5_archive(&[rar5_member(mtime, directory, b"entry.txt")])
}

fn rar5_member(mtime: Option<u64>, directory: bool, name: &[u8]) -> Vec<u8> {
    let mode = if directory { 0o040755 } else { 0o100644 };
    rar5_member_with_mode(mtime, directory, name, mode)
}

fn rar5_member_with_mode(mtime: Option<u64>, directory: bool, name: &[u8], mode: u64) -> Vec<u8> {
    let payload = if directory { &[][..] } else { PAYLOAD };
    let mut extra = Vec::new();
    if let Some(ticks) = mtime {
        extra.extend([10, 3, 2]); // extra data length, type, modification-time flag
        extra.extend(ticks.to_le_bytes());
    }
    let mut file = vec![2, if extra.is_empty() { 2 } else { 3 }];
    if !extra.is_empty() {
        file.extend(rar5_vint(extra.len() as u64));
    }
    file.extend(rar5_vint(payload.len() as u64)); // packed size
    file.push(if directory { 5 } else { 4 }); // CRC present, optional directory
    file.extend(rar5_vint(payload.len() as u64)); // unpacked size
    file.extend(rar5_vint(mode));
    file.extend(crc32fast::hash(payload).to_le_bytes());
    file.extend([0, 1]); // stored compression, Unix host
    file.extend(rar5_vint(name.len() as u64));
    file.extend(name);
    file.extend(extra);
    let mut member = rar5_block(&file);
    member.extend(payload);
    member
}

#[cfg(unix)]
#[test]
fn rar_directory_modes_and_times_are_applied_after_its_children() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("directories.rar");
    let ticks = FILETIME_EPOCH + 1_000_000_000;
    let data = rar5_archive(&[
        rar5_member_with_mode(Some(ticks), true, b"parent", 0o040555),
        rar5_member(Some(ticks), false, b"parent/child.txt"),
    ]);
    std::fs::write(&path, data).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    let expected_time = UNIX_EPOCH + Duration::from_secs(100);

    let output = tmp.path().join("preserve:metadata");
    archive
        .extract_all(ExtractionOptions::new(&output))
        .unwrap();
    let parent = output.join("parent");
    assert_eq!(std::fs::read(parent.join("child.txt")).unwrap(), PAYLOAD);
    let metadata = std::fs::metadata(&parent).unwrap();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(metadata.permissions().mode() & 0o777, 0o555);
    assert_eq!(metadata.modified().unwrap(), expected_time);

    let output = tmp.path().join("default-metadata");
    archive
        .extract_all(
            ExtractionOptions::new(&output)
                .with_preserve_times(false)
                .with_preserve_permissions(false),
        )
        .unwrap();
    let metadata = std::fs::metadata(output.join("parent")).unwrap();
    assert_ne!(metadata.permissions().mode() & 0o200, 0);
    assert_ne!(metadata.modified().unwrap(), expected_time);
}

#[test]
fn rar_directory_extraction_preserves_an_existing_file() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("directory.rar");
    std::fs::write(&path, rar5_entry(None, true)).unwrap();
    let output = tmp.path().join("entry.txt");
    std::fs::write(&output, b"keep this file").unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    let error = archive
        .extract_all(ExtractionOptions::new(tmp.path()))
        .expect_err("a directory cannot replace an occupied file");
    assert!(matches!(
        error,
        unified_archive::ArchiveError::OperationBlocked { .. }
    ));
    assert_eq!(std::fs::read(output).unwrap(), b"keep this file");
}

#[cfg(unix)]
#[test]
fn historical_directory_time_survives_extracting_its_children() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("nested.rar");
    let data = rar5_archive(&[
        rar5_member(Some(PRE_EPOCH), true, b"parent"),
        rar5_member(Some(PRE_EPOCH), false, b"parent/child.txt"),
    ]);
    std::fs::write(&path, data).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(archive.list_files().unwrap().len(), 2);
    let dest = tmp.path().join("out");
    archive.extract_all(ExtractionOptions::new(&dest)).unwrap();
    assert_eq!(
        std::fs::read(dest.join("parent/child.txt")).unwrap(),
        PAYLOAD
    );
    assert_eq!(
        std::fs::metadata(dest.join("parent"))
            .unwrap()
            .modified()
            .unwrap(),
        UNIX_EPOCH - PRE_EPOCH_BEFORE_UNIX,
    );
}

#[cfg(unix)]
#[test]
fn historical_rar_mtime_is_restored_for_bulk_single_and_directory_extraction() {
    // These are independent Unix-time oracles, not the production FILETIME
    // conversion. The 100 ns case checks the negative fractional boundary.
    for (ticks, expected) in [
        (PRE_EPOCH, UNIX_EPOCH - PRE_EPOCH_BEFORE_UNIX),
        (FILETIME_EPOCH - 1, UNIX_EPOCH - Duration::from_nanos(100)),
    ] {
        for route in ["bulk", "single", "directory"] {
            let tmp = tempfile::tempdir().unwrap();
            let probe = std::fs::File::create(tmp.path().join("probe")).unwrap();
            probe.set_modified(expected).unwrap();
            assert_eq!(probe.metadata().unwrap().modified().unwrap(), expected);
            let path = tmp.path().join("historical.rar");
            std::fs::write(&path, rar5_entry(Some(ticks), route == "directory")).unwrap();
            let archive = ReadArchive::open(&path).unwrap();
            assert_eq!(archive.list_files().unwrap()[0].modified(), None);
            let dest = tmp.path().join("out");
            let options = ExtractionOptions::new(&dest);
            if route == "single" {
                archive.extract_file("entry.txt", options).unwrap();
            } else {
                archive.extract_all(options).unwrap();
            }
            let output = dest.join("entry.txt");
            if route == "directory" {
                assert!(output.is_dir());
            } else {
                assert_eq!(std::fs::read(&output).unwrap(), PAYLOAD);
            }
            assert_eq!(
                std::fs::metadata(&output).unwrap().modified().unwrap(),
                expected,
                "route={route}, FILETIME={ticks}"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn unrepresentable_historical_rar_mtime_is_not_published_as_success() {
    let tmp = tempfile::tempdir().unwrap();
    let expected = UNIX_EPOCH - Duration::new(11_644_473_599, 999_999_900);
    let probe = std::fs::File::create(tmp.path().join("probe")).unwrap();
    let supported = probe.set_modified(expected).is_ok()
        && probe.metadata().unwrap().modified().unwrap() == expected;
    let path = tmp.path().join("earliest.rar");
    std::fs::write(&path, rar5(Some(1))).unwrap(); // 1601-01-01 plus 100 ns
    let archive = ReadArchive::open(&path).unwrap();
    let dest = tmp.path().join("out");
    let result = archive.extract_all(ExtractionOptions::new(&dest));
    let output = dest.join("entry.txt");
    if supported {
        result.unwrap();
        assert_eq!(std::fs::read(&output).unwrap(), PAYLOAD);
        assert_eq!(
            std::fs::metadata(&output).unwrap().modified().unwrap(),
            expected
        );
    } else {
        assert!(
            matches!(result, Err(unified_archive::ArchiveError::Io { .. })),
            "{result:?}"
        );
        assert!(
            !output.exists(),
            "failed metadata must not install the staged file"
        );
    }
    // The opt-out must also work for a date this filesystem cannot represent.
    let start = SystemTime::now() - Duration::from_secs(1);
    archive
        .extract_all(ExtractionOptions::new(&dest).with_preserve_times(false))
        .unwrap();
    let disk = std::fs::metadata(&output).unwrap().modified().unwrap();
    assert!(disk >= start && disk <= SystemTime::now());
    assert_eq!(std::fs::read(&output).unwrap(), PAYLOAD);
}

#[test]
fn rar_disk_time_opt_out_and_post_epoch_preservation_are_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("postepoch.rar");
    std::fs::write(&path, rar5(Some(FILETIME_EPOCH + 123_450_000_000))).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    for preserve in [true, false] {
        let dest = tmp
            .path()
            .join(if preserve { "preserved" } else { "current" });
        let start = SystemTime::now() - Duration::from_secs(1);
        archive
            .extract_all(ExtractionOptions::new(&dest).with_preserve_times(preserve))
            .unwrap();
        let output = dest.join("entry.txt");
        assert_eq!(std::fs::read(&output).unwrap(), PAYLOAD);
        let disk = std::fs::metadata(&output).unwrap().modified().unwrap();
        if preserve {
            assert_eq!(disk, UNIX_EPOCH + Duration::from_secs(12_345));
        } else {
            assert!(disk >= start && disk <= SystemTime::now());
        }
    }
}

#[test]
fn pre_epoch_rar_mtime_is_not_replaced_by_a_wrapped_dos_year() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("pre1970.rar");
    std::fs::write(&path, rar5(Some(PRE_EPOCH))).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    let listed = archive.list_files().unwrap()[0].modified();
    let dest = tmp.path().join("out");
    archive.extract_all(ExtractionOptions::new(&dest)).unwrap();
    let output = dest.join("entry.txt");
    assert_eq!(std::fs::read(&output).unwrap(), PAYLOAD);
    let disk = std::fs::metadata(&output).unwrap().modified().unwrap();
    // UnRAR's independent Unix-time conversion can wrap on extraction too.
    // This ticket takes the explicit None branch of its listing contract.
    assert_eq!(listed, None, "listed={listed:?}, extracted mtime={disk:?}");
}

#[test]
fn missing_rar_mtime_stays_absent() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("undated.rar");
    std::fs::write(&path, rar5(None)).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(archive.list_files().unwrap()[0].modified(), None);
    assert_eq!(archive.extract_to_memory("entry.txt").unwrap(), PAYLOAD);
}

#[test]
fn post_epoch_rar_mtime_keeps_subsecond_precision() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("postepoch.rar");
    let offset = Duration::new(12_345, 500_000_000);
    std::fs::write(&path, rar5(Some(FILETIME_EPOCH + 123_455_000_000))).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(
        archive.list_files().unwrap()[0].modified(),
        Some(UNIX_EPOCH + offset)
    );
    assert_eq!(archive.extract_to_memory("entry.txt").unwrap(), PAYLOAD);
}
