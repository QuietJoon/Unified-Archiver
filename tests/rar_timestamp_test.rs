//! RAR timestamps must not acquire a wrapped DOS fallback (ticgit 5ac89b21).
#![cfg(all(feature = "rar-support", feature = "v2-api"))]

use std::time::{Duration, UNIX_EPOCH};
use unified_archive::{ExtractionOptions, v2::ReadArchive};

const FILETIME_EPOCH: u64 = 116_444_736_000_000_000;
// 1969-06-15 03:30:45.500 UTC, independently encoded and checked with unrar t.
const PRE_EPOCH: u64 = 116_272_062_455_000_000;
const PAYLOAD: &[u8] = b"time-test";

fn vint(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while value >= 128 {
        out.push((value as u8 & 127) | 128);
        value >>= 7;
    }
    out.push(value as u8);
    out
}

fn block(body: &[u8]) -> Vec<u8> {
    let mut data = vint(body.len() as u64);
    data.extend_from_slice(body);
    let mut out = crc32fast::hash(&data).to_le_bytes().to_vec();
    out.extend(data);
    out
}

// Minimal stored RAR5, per https://www.rarlab.com/technote.htm.
// Both the header and payload CRCs are real. The optional time extra uses
// FILETIME (type 3, flags 2), which can encode an instant before 1970.
fn rar5(mtime: Option<u64>) -> Vec<u8> {
    let mut extra = Vec::new();
    if let Some(ticks) = mtime {
        extra.extend([10, 3, 2]); // extra data length, type, modification-time flag
        extra.extend(ticks.to_le_bytes());
    }
    let mut file = vec![2, if extra.is_empty() { 2 } else { 3 }];
    if !extra.is_empty() {
        file.extend(vint(extra.len() as u64));
    }
    file.extend(vint(PAYLOAD.len() as u64)); // packed size
    file.push(4); // file flags: CRC present, no low-resolution Unix time
    file.extend(vint(PAYLOAD.len() as u64)); // unpacked size
    file.extend(vint(0o100644));
    file.extend(crc32fast::hash(PAYLOAD).to_le_bytes());
    file.extend([0, 1, 9]); // stored compression, Unix host, name length
    file.extend(b"entry.txt");
    file.extend(extra);
    let mut archive = b"Rar!\x1a\x07\x01\x00".to_vec();
    archive.extend(block(&[1, 0, 0])); // main header, no flags
    archive.extend(block(&file));
    archive.extend(PAYLOAD);
    archive.extend(block(&[5, 0, 0])); // final end-of-archive header
    archive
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
