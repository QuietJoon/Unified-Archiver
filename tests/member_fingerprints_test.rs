//! Independent byte fixtures and observable one-traversal contracts (AD 0079).
#![cfg(all(
    feature = "v2-api",
    feature = "zip-read",
    feature = "sevenzip",
    feature = "rar-support"
))]

use std::{
    io::Write,
    ops::ControlFlow,
    path::Path,
    sync::{Arc, Mutex},
};
use unified_archive::{
    ArchiveError, Cap, CompressionRatio, ExtractionLimits, MemberFingerprintOptions,
    MemberFingerprintReport, v2::ReadArchive,
};

const DATA: [&[u8]; 3] = [b"123456789", b"abc", b"hello"];
// Standard CRC32 check value plus Python zlib oracle values, not the resolver.
const CRC: [u32; 3] = [0xcbf43926, 0x352441c2, 0x3610a686];
const NAMES: [&str; 3] = ["a/b.txt", "a/b.txt", "last.txt"];

fn octal(field: &mut [u8], value: usize) {
    let text = format!("{value:0width$o}\0", width = field.len() - 1);
    field.copy_from_slice(text.as_bytes());
}

fn tar_bytes() -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in NAMES.iter().zip(DATA) {
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        octal(&mut header[100..108], 0o644);
        octal(&mut header[108..116], 0);
        octal(&mut header[116..124], 0);
        octal(&mut header[124..136], data.len());
        octal(&mut header[136..148], 0);
        header[148..156].fill(b' ');
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let checksum: usize = header.iter().map(|&b| b as usize).sum();
        octal(&mut header[148..156], checksum);
        out.extend(header);
        out.extend(data);
        out.resize(out.len().next_multiple_of(512), 0);
    }
    out.resize(out.len() + 1024, 0);
    out
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let n = u16::try_from(data.len()).unwrap();
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255, 1];
    out.extend(n.to_le_bytes());
    out.extend((!n).to_le_bytes());
    out.extend(data);
    out.extend(crc32fast::hash(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

fn rar_block(body: &[u8]) -> Vec<u8> {
    assert!(body.len() < 128);
    let mut header = vec![body.len() as u8];
    header.extend(body);
    let mut out = crc32fast::hash(&header).to_le_bytes().to_vec();
    out.extend(header);
    out
}

fn rar_bytes() -> Vec<u8> {
    let mut out = b"Rar!\x1a\x07\x01\x00".to_vec();
    out.extend(rar_block(&[1, 0, 0]));
    for (name, data) in NAMES.iter().zip(DATA) {
        // RAR5 stored regular file, no payload hash, Unix host. All vints <128.
        let mut body = vec![
            2,
            2,
            data.len() as u8,
            0,
            data.len() as u8,
            0,
            0,
            1,
            name.len() as u8,
        ];
        body.extend(name.as_bytes());
        out.extend(rar_block(&body));
        out.extend(data);
    }
    out.extend(rar_block(&[5, 0, 0]));
    out
}

fn sevenz_bytes() -> Vec<u8> {
    // One COPY folder, three substreams, no kCRC. All 7z encoded integers <128.
    let mut header = vec![
        1, 4, 6, 0, 1, 9, 17, 0, 7, 11, 1, 0, 1, 1, 0, 12, 17, 0, 8, 13, 3, 9, 9, 3, 0, 0, 5, 3,
    ];
    let names: Vec<u8> = NAMES
        .iter()
        .flat_map(|name| name.encode_utf16().chain([0]))
        .flat_map(u16::to_le_bytes)
        .collect();
    header.extend([17, (names.len() + 1) as u8, 0]);
    header.extend(names);
    header.extend([0, 0]);
    let mut start = 17u64.to_le_bytes().to_vec();
    start.extend((header.len() as u64).to_le_bytes());
    start.extend(crc32fast::hash(&header).to_le_bytes());
    let mut out = b"7z\xbc\xaf\x27\x1c\x00\x04".to_vec();
    out.extend(crc32fast::hash(&start).to_le_bytes());
    out.extend(start);
    for data in DATA {
        out.extend(data);
    }
    out.extend(header);
    out
}

fn zip_file(path: &Path, encrypted: bool, payloads: &[&[u8]]) {
    let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    #[cfg(feature = "zip-crypto")]
    let options = if encrypted {
        options.with_aes_encryption(zip::AesMode::Aes256, "test-password")
    } else {
        options
    };
    #[cfg(not(feature = "zip-crypto"))]
    assert!(!encrypted);
    // Byte-distinct ZIP records normalize to the same path without collapsing.
    for (name, data) in [r"a\b.txt", "a/b.txt", "last.txt"].iter().zip(payloads) {
        writer.start_file(*name, options).unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap();
}

fn fixture(path: &Path, format: &str) -> ReadArchive {
    match format {
        "tar" => std::fs::write(path, tar_bytes()).unwrap(),
        "tar.gz" => std::fs::write(path, gzip(&tar_bytes())).unwrap(),
        "7z" => std::fs::write(path, sevenz_bytes()).unwrap(),
        "7z-lzma2" => {
            let mut writer = sevenz_rust2::ArchiveWriter::create(path).unwrap();
            writer.set_content_methods(vec![sevenz_rust2::EncoderMethod::LZMA2.into()]);
            let entries = NAMES
                .iter()
                .zip(DATA)
                .map(|(name, bytes)| {
                    let mut entry = sevenz_rust2::ArchiveEntry::new_file(name);
                    entry.size = bytes.len() as u64;
                    entry
                })
                .collect();
            let readers = DATA
                .iter()
                .map(|bytes| sevenz_rust2::SourceReader::new(*bytes))
                .collect();
            writer.push_archive_entries(entries, readers).unwrap();
            writer.finish().unwrap();
        }
        "rar" => std::fs::write(path, rar_bytes()).unwrap(),
        "zip" => zip_file(path, false, &DATA),
        _ => panic!("unknown fixture"),
    }
    let archive = ReadArchive::open(path).unwrap();
    let entries = archive.list_files().unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].path(), entries[1].path());
    if format != "zip" && format != "7z-lzma2" {
        assert!(entries.iter().all(|entry| entry.crc32().is_none()));
    }
    if format.starts_with("7z") {
        assert!(archive.is_solid().unwrap());
    }
    archive
}

fn assert_values(report: &MemberFingerprintReport, ids: &[usize]) {
    assert!(report.is_success(), "{report:?}");
    assert_eq!(report.entries().len(), ids.len());
    for &id in ids {
        let value = report.entries()[&id].as_ref().unwrap();
        assert_eq!(
            (value.crc32(), value.size()),
            (CRC[id], DATA[id].len() as u64)
        );
    }
}

#[test]
// UnRAR keeps process-wide state between calls, so RAR work must not overlap
// with other RAR work in this process (ticket 20e865d8; root cause b614375a).
#[serial_test::file_serial(rar)]
fn all_backends_measure_distinct_duplicate_records_and_explicit_subsets() {
    for format in ["tar", "tar.gz", "7z", "rar", "zip"] {
        let temp = tempfile::tempdir().unwrap();
        let archive = fixture(&temp.path().join(format!("input.{format}")), format);
        let default = archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default())
            .unwrap();
        assert_values(&default, if format == "zip" { &[] } else { &[0, 1, 2] });
        let selected = archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([2, 1, 2]))
            .unwrap();
        assert_values(&selected, &[1, 2]);
    }
}

#[cfg(unix)]
#[test]
// UnRAR keeps process-wide state between calls, so RAR work must not overlap
// with other RAR work in this process (ticket 20e865d8; root cause b614375a).
#[serial_test::file_serial(rar)]
fn all_backends_keep_one_open_traversal_after_the_path_disappears() {
    for format in ["tar.gz", "7z", "7z-lzma2", "rar", "zip"] {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join(format!("input.{format}"));
        let archive = fixture(&path, format);
        let moved = path.with_extension("moved");
        let original = path.clone();
        let mut renamed = false;
        let options = MemberFingerprintOptions::default()
            .entry_ids([0, 1, 2])
            .progress(Box::new(move |bytes, _| {
                if bytes > 0 && !renamed {
                    std::fs::rename(&original, &moved).unwrap();
                    renamed = true;
                }
                ControlFlow::Continue(())
            }));
        let report = archive.resolve_member_fingerprints(options).unwrap();
        assert!(
            !path.exists(),
            "fixture mutation must happen during the walk"
        );
        assert_values(&report, &[0, 1, 2]);
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
    }
}

#[test]
// UnRAR keeps process-wide state between calls, so RAR work must not overlap
// with other RAR work in this process (ticket 20e865d8; root cause b614375a).
#[serial_test::file_serial(rar)]
fn cancellation_retains_completed_members_and_marks_the_current_one_unvisited() {
    for format in ["tar.gz", "7z", "7z-lzma2", "rar", "zip"] {
        let temp = tempfile::tempdir().unwrap();
        let archive = fixture(&temp.path().join(format!("input.{format}")), format);
        let options = MemberFingerprintOptions::default()
            .entry_ids([0, 1, 2])
            .progress(Box::new(|bytes, _| {
                if bytes > 9 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            }));
        let report = archive.resolve_member_fingerprints(options).unwrap();
        assert!(!report.is_success());
        assert_eq!(report.entries().len(), 1, "{format}: {report:?}");
        assert_eq!(report.entries()[&0].as_ref().unwrap().crc32(), CRC[0]);
        assert_eq!(report.unvisited_ids(), [1, 2]);
        assert!(matches!(
            report.pass_error(),
            Some(ArchiveError::Cancelled {
                operation: "resolve_member_fingerprints"
            })
        ));
    }
}

#[test]
fn cancellation_is_checked_before_listing_and_during_a_large_member() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("large.zip");
    zip_file(&path, false, &[&vec![42; 256 * 1024], b"later", b"last"]);
    let archive = ReadArchive::open(&path).unwrap();
    let error = archive
        .resolve_member_fingerprints(
            MemberFingerprintOptions::default().progress(Box::new(|_, _| ControlFlow::Break(()))),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        ArchiveError::Cancelled {
            operation: "resolve_member_fingerprints"
        }
    ));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&seen);
    let report = archive
        .resolve_member_fingerprints(
            MemberFingerprintOptions::default()
                .entry_ids([0, 1, 2])
                .progress(Box::new(move |bytes, _| {
                    observed.lock().unwrap().push(bytes);
                    if bytes > 0 {
                        ControlFlow::Break(())
                    } else {
                        ControlFlow::Continue(())
                    }
                })),
        )
        .unwrap();
    assert!(report.entries().is_empty());
    assert_eq!(report.unvisited_ids(), [0, 1, 2]);
    assert_eq!(*seen.lock().unwrap().last().unwrap(), 65536);
}

#[test]
fn unknown_sizes_are_measured_and_runtime_limits_are_pass_errors() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("raw.gz");
    std::fs::write(&path, gzip(DATA[0])).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(archive.list_files().unwrap()[0].size(), None);
    assert_values(
        &archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default())
            .unwrap(),
        &[0],
    );
    for limits in [
        ExtractionLimits::builder()
            .max_file_size(Cap::Limited(8))
            .build(),
        ExtractionLimits::builder()
            .max_total_size(Cap::Limited(8))
            .build(),
        ExtractionLimits::builder()
            .max_compression_ratio(CompressionRatio::new(1, 100).unwrap())
            .build(),
    ] {
        let report = archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default().limits(limits))
            .unwrap();
        assert!(report.entries().is_empty());
        assert_eq!(report.unvisited_ids(), [0]);
        assert!(
            matches!(report.pass_error(), Some(ArchiveError::OperationBlocked { operation, .. }) if operation == "resolve_member_fingerprints")
        );
    }
}

#[test]
fn empty_payload_is_a_measured_zero_and_explicit_empty_selection_reads_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("empty.zip");
    zip_file(&path, false, &[b"", b"abc", b"hello"]);
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(archive.list_files().unwrap()[0].size(), Some(0));
    let report = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([0]))
        .unwrap();
    assert!(report.is_success(), "{report:?}");
    let value = report.entries()[&0].as_ref().unwrap();
    assert_eq!((value.crc32(), value.size()), (0, 0));
    std::fs::remove_file(&path).unwrap();
    let empty = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([]))
        .unwrap();
    assert_values(&empty, &[]);
}

#[test]
fn empty_gzip_has_no_member_to_fingerprint_in_the_backend_listing() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("empty.gz");
    std::fs::write(&path, gzip(b"")).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert!(archive.list_files().unwrap().is_empty());
    assert_values(
        &archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default())
            .unwrap(),
        &[],
    );
}

#[test]
fn non_file_ids_and_unsafe_paths_are_rejected_before_reading_payloads() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("unsafe.zip");
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    writer.add_directory("dir/", options).unwrap();
    writer.start_file("../outside", options).unwrap();
    writer.write_all(DATA[0]).unwrap();
    writer.finish().unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    let entries = archive.list_files().unwrap();
    assert!(entries[0].is_directory());
    assert!(entries[1].path().contains(".."));
    assert!(matches!(
        archive.resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([0])),
        Err(ArchiveError::OperationBlocked { .. })
    ));
    assert!(
        archive
            .resolve_member_fingerprints(
                MemberFingerprintOptions::default().entry_ids([1]).limits(
                    ExtractionLimits::builder()
                        .reject_unsafe_paths(true)
                        .build()
                )
            )
            .is_err()
    );
    let repaired = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([1]))
        .unwrap();
    assert!(repaired.is_success(), "{repaired:?}");
    assert_eq!(repaired.entries()[&1].as_ref().unwrap().crc32(), CRC[0]);
    assert!(!temp.path().join("outside").exists());
}

#[test]
fn short_and_overproducing_members_fail_exact_size_without_losing_prior_results() {
    for declared in [2u32, 4] {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("bad-size.zip");
        zip_file(&path, false, &DATA);
        let mut bytes = std::fs::read(&path).unwrap();
        let central = bytes
            .windows(4)
            .enumerate()
            .filter_map(|(i, value)| (value == b"PK\x01\x02").then_some(i))
            .nth(1)
            .unwrap();
        let local = bytes
            .windows(4)
            .enumerate()
            .filter_map(|(i, value)| (value == b"PK\x03\x04").then_some(i))
            .nth(1)
            .unwrap();
        bytes[central + 24..central + 28].copy_from_slice(&declared.to_le_bytes());
        bytes[local + 22..local + 26].copy_from_slice(&declared.to_le_bytes());
        std::fs::write(&path, bytes).unwrap();
        let archive = ReadArchive::open(&path).unwrap();
        assert_eq!(
            archive.list_files().unwrap()[1].size(),
            Some(declared as u64)
        );
        let report = archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([0, 1, 2]))
            .unwrap();
        assert_eq!(report.entries()[&0].as_ref().unwrap().crc32(), CRC[0]);
        assert!(
            report.entries()[&1].is_err(),
            "declared {declared}: {report:?}"
        );
        assert!(report.pass_error().is_none());
        assert_eq!(report.unvisited_ids(), [2]);
    }
}

#[test]
fn metadata_limits_count_the_whole_listing_and_reject_invalid_ids() {
    let temp = tempfile::tempdir().unwrap();
    let archive = fixture(&temp.path().join("input.tar"), "tar");
    for options in [
        MemberFingerprintOptions::default().entry_ids([100]),
        MemberFingerprintOptions::default().entry_ids([1]).limits(
            ExtractionLimits::builder()
                .max_entry_count(Cap::Limited(2))
                .build(),
        ),
        MemberFingerprintOptions::default().limits(
            ExtractionLimits::builder()
                .max_file_size(Cap::Limited(8))
                .build(),
        ),
        MemberFingerprintOptions::default().limits(
            ExtractionLimits::builder()
                .max_total_size(Cap::Limited(16))
                .build(),
        ),
    ] {
        let error = archive.resolve_member_fingerprints(options).unwrap_err();
        assert!(
            matches!(error, ArchiveError::OperationBlocked { operation, .. } if operation == "resolve_member_fingerprints")
        );
    }
}

#[test]
fn a_damaged_member_has_its_own_error_and_does_not_erase_prior_results() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.zip");
    zip_file(&path, false, &DATA);
    let mut bytes = std::fs::read(&path).unwrap();
    let at = bytes.windows(3).position(|part| part == b"abc").unwrap();
    bytes[at] ^= 0xff;
    std::fs::write(&path, bytes).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    let report = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([0, 1, 2]))
        .unwrap();
    assert_eq!(report.entries().len(), 2, "{report:?}");
    assert_eq!(report.entries()[&0].as_ref().unwrap().crc32(), CRC[0]);
    assert!(report.entries()[&1].is_err());
    assert!(report.pass_error().is_none());
    assert_eq!(report.unvisited_ids(), [2]);
    assert!(!report.is_success());
}

#[test]
fn collapsed_zip_cannot_claim_default_coverage_even_with_no_visible_crcless_member() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("collapsed.zip");
    zip_file(&path, false, &DATA);
    let mut bytes = std::fs::read(&path).unwrap();
    let mut patched = 0;
    for i in 0..=bytes.len() - 7 {
        if &bytes[i..i + 7] == br"a\b.txt" {
            bytes[i + 1] = b'/';
            patched += 1;
        }
    }
    assert_eq!(
        patched, 2,
        "local and central directory names must both change"
    );
    std::fs::write(&path, bytes).unwrap();
    let archive = ReadArchive::open(&path).unwrap();
    assert_eq!(archive.list_files().unwrap().len(), 2);
    assert!(
        archive
            .list_files()
            .unwrap()
            .iter()
            .all(|entry| entry.crc32().is_some())
    );
    assert_eq!(archive.collapsed_names().unwrap(), ["a/b.txt"]);
    assert!(
        matches!(archive.resolve_member_fingerprints(MemberFingerprintOptions::default()), Err(ArchiveError::OperationBlocked { operation, .. }) if operation == "resolve_member_fingerprints")
    );
    assert_values(
        &archive
            .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([]))
            .unwrap(),
        &[],
    );
}

#[test]
fn a_broken_container_header_is_a_pass_error_with_unvisited_ids() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("bad.tar");
    let archive = fixture(&path, "tar");
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[1024] ^= 1; // invalidate the second header checksum, keeping length/inode
    std::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .write_all(&bytes)
        .unwrap();
    let report = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default())
        .unwrap();
    assert_eq!(report.entries().len(), 1, "{report:?}");
    assert_eq!(report.entries()[&0].as_ref().unwrap().crc32(), CRC[0]);
    assert!(report.pass_error().is_some());
    assert_eq!(report.unvisited_ids(), [1, 2]);
}

#[cfg(feature = "zip-crypto")]
#[test]
fn ae2_default_selection_measures_payload_and_reports_missing_password_per_member() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("aes.zip");
    zip_file(&path, true, &DATA);
    let locked = ReadArchive::open(&path).unwrap();
    assert!(
        locked
            .list_files()
            .unwrap()
            .iter()
            .all(|entry| entry.crc32().is_none())
    );
    let failed = locked
        .resolve_member_fingerprints(MemberFingerprintOptions::default())
        .unwrap();
    assert!(matches!(
        failed.entries()[&0],
        Err(ArchiveError::Password { .. })
    ));
    assert_eq!(failed.unvisited_ids(), [1, 2]);
    assert!(failed.pass_error().is_none());
    let unlocked = ReadArchive::open_encrypted(&path, "test-password").unwrap();
    assert_values(
        &unlocked
            .resolve_member_fingerprints(MemberFingerprintOptions::default())
            .unwrap(),
        &[0, 1, 2],
    );
}
