//! Observable error contracts for the Review 0076 residual fixes.
#![cfg(all(
    feature = "v2-api",
    feature = "zip-read",
    feature = "zip-write",
    feature = "sevenzip",
    feature = "libarchive"
))]

use std::{
    io::Write,
    ops::ControlFlow,
    path::Path,
    sync::{Arc, Mutex},
};
use unified_archive::{
    ArchiveError, Cap, CompressionOptions, ExtractionLimits, ExtractionOptions, WritableFormat,
    v2::{ReadArchive, WriteArchive},
};

fn payload(len: usize) -> Vec<u8> {
    let mut state = 0x1234_5678_u32;
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .collect()
}

fn fixture(path: &Path, format: WritableFormat) -> ReadArchive {
    let mut writer = WriteArchive::create(path, CompressionOptions::for_writable(format)).unwrap();
    writer
        .add_file_from_data("payload.bin", &payload(256 * 1024))
        .unwrap();
    writer.add_file_from_data("later.txt", b"later").unwrap();
    writer.finish().unwrap();
    let archive = ReadArchive::open(path).unwrap();
    assert_eq!(archive.list_files().unwrap().len(), 2);
    archive
}

fn loop_boundary_cancellation(extension: &str, format: WritableFormat) {
    let temp = tempfile::tempdir().unwrap();
    let archive = fixture(&temp.path().join(format!("input.{extension}")), format);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&calls);
    let destination = temp.path().join("out");
    let error = archive
        .extract_all(
            ExtractionOptions::new(&destination).with_progress(move |bytes, _| {
                observed.lock().unwrap().push(bytes);
                ControlFlow::Break(())
            }),
        )
        .unwrap_err();
    assert!(
        matches!(
            error,
            ArchiveError::Cancelled {
                operation: "extract_all"
            }
        ),
        "{extension}: {error:?}"
    );
    assert_eq!(
        *calls.lock().unwrap(),
        vec![0],
        "{extension}: first boundary must cancel before payload copying"
    );
    assert!(!destination.join("payload.bin").exists());
    assert!(!destination.join("later.txt").exists());
}

#[test]
fn review_0076_loop_cancel_zip() {
    loop_boundary_cancellation("zip", WritableFormat::ZIP);
}

#[test]
fn review_0076_loop_cancel_sevenz() {
    loop_boundary_cancellation("7z", WritableFormat::SEVEN_ZIP);
}

#[test]
fn review_0076_loop_cancel_tar() {
    loop_boundary_cancellation("tar", WritableFormat::TAR);
}

fn mid_entry_cancellation(extension: &str, format: WritableFormat) {
    let temp = tempfile::tempdir().unwrap();
    let archive = fixture(&temp.path().join(format!("input.{extension}")), format);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&calls);
    let destination = temp.path().join("out");
    let error = archive
        .extract_all(
            ExtractionOptions::new(&destination).with_progress(move |bytes, _| {
                observed.lock().unwrap().push(bytes);
                if bytes > 0 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            }),
        )
        .unwrap_err();
    assert!(
        matches!(
            error,
            ArchiveError::Cancelled {
                operation: "extract_all"
            }
        ),
        "{extension}: {error:?}"
    );
    let recorded = calls.lock().unwrap();
    let first_nonzero = recorded
        .iter()
        .copied()
        .find(|&bytes| bytes > 0)
        .expect("copy must report a nonempty chunk");
    assert!(
        first_nonzero < 256 * 1024,
        "{extension}: cancelled only after the entire entry: {recorded:?}"
    );
    assert!(!destination.join("payload.bin").exists());
    assert!(!destination.join("later.txt").exists());
}

#[test]
fn review_0076_mid_cancel_zip() {
    mid_entry_cancellation("zip", WritableFormat::ZIP);
}

#[test]
fn review_0076_mid_cancel_tar() {
    mid_entry_cancellation("tar", WritableFormat::TAR);
}

#[test]
fn review_0076_unknown_size_disk_cap_keeps_the_public_operation_label() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("raw.gz");
    let data = payload(4096);
    // Gzip with one final uncompressed DEFLATE block. Header, lengths and
    // trailer are explicit so no archive writer can supply a declared size.
    let mut gzip = std::fs::File::create(&path).unwrap();
    gzip.write_all(&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255, 1])
        .unwrap();
    let len = u16::try_from(data.len()).unwrap();
    gzip.write_all(&len.to_le_bytes()).unwrap();
    gzip.write_all(&(!len).to_le_bytes()).unwrap();
    gzip.write_all(&data).unwrap();
    gzip.write_all(&crc32fast::hash(&data).to_le_bytes())
        .unwrap();
    gzip.write_all(&(data.len() as u32).to_le_bytes()).unwrap();
    drop(gzip);
    let archive = ReadArchive::open(&path).unwrap();
    let entries = archive.list_files().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].size(),
        None,
        "fixture must bypass declared-size preflight"
    );
    assert_eq!(archive.extract_to_memory(entries[0].path()).unwrap(), data);
    for operation in ["extract_all", "extract_file"] {
        let limits = ExtractionLimits::builder()
            .max_file_size(Cap::Limited(16))
            .build();
        let destination = temp.path().join(operation);
        let options = ExtractionOptions::new(&destination).with_limits(limits);
        let error = if operation == "extract_all" {
            archive.extract_all(options).unwrap_err()
        } else {
            archive
                .extract_file(entries[0].path(), options)
                .unwrap_err()
        };
        assert!(
            matches!(&error, ArchiveError::OperationBlocked { operation: label, reason }
            if label == operation && reason.contains("Decoded payload") && reason.contains("16 bytes")),
            "{error:?}"
        );
        assert!(!destination.join(entries[0].path()).exists());
    }
}
