//! 7z timestamp coverage and NT-time range (review 0002, findings R0002-0062
//! and R0002-0063).
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::Archive;

/// R0002-0062: creation and access times are reported when the archive
/// carries them.
///
/// Both were left `None` while the mtime beside them was converted, and a
/// comment blamed the dependency. It was wrong — `has_creation_date` /
/// `creation_date` and `has_access_date` / `access_date` sit next to the
/// modification pair the code already read — so the fields were simply unbuilt.
#[test]
fn creation_and_access_times_are_reported_when_present() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("stamped.7z");

    // Distinct instants so a field cannot pass by accidentally holding
    // another's value: mtime 2001-09-09, created 1990-01-01, accessed
    // 2020-06-15, expressed as NT 100-ns ticks since 1601-01-01.
    const NT_1990: u64 = 116_444_736_000_000_000 + 631_152_000 * 10_000_000;
    const NT_2001: u64 = 116_444_736_000_000_000 + 1_000_000_000 * 10_000_000;
    const NT_2020: u64 = 116_444_736_000_000_000 + 1_592_179_200 * 10_000_000;

    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        let mut entry = sevenz_rust2::ArchiveEntry::new_file("stamped.txt");
        entry.has_last_modified_date = true;
        entry.last_modified_date = NT_2001.into();
        entry.has_creation_date = true;
        entry.creation_date = NT_1990.into();
        entry.has_access_date = true;
        entry.access_date = NT_2020.into();
        writer
            .push_archive_entry(entry, Some(&b"payload"[..]))
            .expect("push");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries.first().expect("one entry");

    let secs = |t: std::time::SystemTime| {
        t.duration_since(std::time::UNIX_EPOCH)
            .expect("post-epoch")
            .as_secs()
    };

    assert_eq!(
        entry.modified().map(secs),
        Some(1_000_000_000),
        "modification time"
    );
    assert_eq!(
        entry.created().map(secs),
        Some(631_152_000),
        "creation time must be reported, and must not be the mtime"
    );
    assert_eq!(
        entry.accessed().map(secs),
        Some(1_592_179_200),
        "access time must be reported, and must not be the mtime"
    );
}

/// The complementary half: a field with no presence flag must stay `None`.
///
/// Without this, "populate created and accessed" could be satisfied by
/// converting whatever happens to be in the field — which for an archive that
/// records no creation date is a fabricated instant, and worse than admitting
/// the archive does not say.
#[test]
fn absent_timestamps_stay_none() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("bare.7z");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        let mut entry = sevenz_rust2::ArchiveEntry::new_file("bare.txt");
        entry.has_last_modified_date = false;
        entry.has_creation_date = false;
        entry.has_access_date = false;
        writer
            .push_archive_entry(entry, Some(&b"payload"[..]))
            .expect("push");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let entry = entries.first().expect("one entry");
    assert_eq!(entry.created(), None, "no creation date was recorded");
    assert_eq!(entry.accessed(), None, "no access date was recorded");
}

/// R0002-0063: a timestamp beyond 2554 must survive the conversion.
///
/// The converter did `delta_nt.checked_mul(100)` to reach nanoseconds, which
/// requires the whole interval to fit a `u64` of nanoseconds — about 584 years
/// either side of 1970. A valid instant past roughly 2554 was therefore
/// dropped as unrepresentable, even though `Duration` holds it easily: its
/// seconds field is a `u64` in its own right.
///
/// Year 3000 is comfortably past the old ceiling and comfortably inside
/// `Duration`'s range.
#[test]
fn a_far_future_timestamp_is_representable() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("future.7z");

    // 3000-01-01T00:00:00Z = 32503680000 seconds after the Unix epoch.
    const SECS_3000: u64 = 32_503_680_000;
    const NT_3000: u64 = 116_444_736_000_000_000 + SECS_3000 * 10_000_000;
    // The fixture must lie beyond what the old conversion could hold, or this
    // test proves nothing. The old code reached nanoseconds by multiplying the
    // whole tick count by 100; for year 3000 that product does not fit a
    // `u64`, so `checked_mul` returned `None` and the timestamp was dropped.
    // (Writing the product out directly here overflows at compile time, which
    // is the same fact from the other side.)
    const TICKS_3000: u64 = SECS_3000 * 10_000_000;
    assert!(
        TICKS_3000.checked_mul(100).is_none(),
        "year 3000 must overflow the old nanosecond conversion"
    );

    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        let mut entry = sevenz_rust2::ArchiveEntry::new_file("future.txt");
        entry.has_last_modified_date = true;
        entry.last_modified_date = NT_3000.into();
        writer
            .push_archive_entry(entry, Some(&b"payload"[..]))
            .expect("push");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let modified = entries
        .first()
        .expect("one entry")
        .modified()
        .expect("a year-3000 timestamp is representable and must not be dropped");
    assert_eq!(
        modified
            .duration_since(std::time::UNIX_EPOCH)
            .expect("post-epoch")
            .as_secs(),
        SECS_3000
    );
}

/// And a pre-epoch instant still works — the R0001-0059 behaviour this
/// conversion already had must survive the rewrite.
#[test]
fn a_pre_epoch_timestamp_still_works() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("past.7z");

    // 1650-01-01, between the NT epoch (1601) and the Unix epoch.
    const NT_1650: u64 = 15_465_600_000_000_000;
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        let mut entry = sevenz_rust2::ArchiveEntry::new_file("past.txt");
        entry.has_last_modified_date = true;
        entry.last_modified_date = NT_1650.into();
        writer
            .push_archive_entry(entry, Some(&b"payload"[..]))
            .expect("push");
        writer.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let entries = archive.list_files().expect("list");
    let modified = entries
        .first()
        .expect("one entry")
        .modified()
        .expect("a pre-epoch instant is valid and must be reported (R0001-0059)");
    assert!(
        modified < std::time::UNIX_EPOCH,
        "1650 precedes the Unix epoch"
    );
}
