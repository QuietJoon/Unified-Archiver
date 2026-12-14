//! Benchmark for SFX detection performance (SC-017)
//!
//! Verifies that detection completes in <100ms for typical SFX files.
//!
//! Performance targets:
//! - Non-executable files: <1ms (early exit)
//! - Shell script SFX: 15-50ms (full scan)
//! - Binary executable SFX: 20-70ms (whole fixed ELF/PE/Mach-O header validated from
//!   the 4 KiB prefix — R0001-0066 / R0001-0067 — plus the 1 MiB signature scan)

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use std::io::Write;
use tempfile::NamedTempFile;
use unified_archive::Archive;

/// The shell-script stub every test SFX starts with.
const STUB: &[u8] = b"#!/bin/sh\necho 'SFX'\n";

/// The ZIP local-file-header signature the scan looks for.
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";

/// The detector's signature-scan window, `MAX_SCAN_SIZE` in
/// `src/sfx/limits.rs` (crate-private, so restated here). A signature is
/// found only when all of its bytes lie in the first this-many bytes.
const SCAN_WINDOW: usize = 1_048_576;

/// The largest offset at which a ZIP signature still lies wholly inside the
/// scan window: its last byte is the window's last byte.
const LAST_DETECTABLE_OFFSET: usize = SCAN_WINDOW - ZIP_MAGIC.len();

/// Create a test SFX whose ZIP signature starts at exactly `stub_size`,
/// followed by `archive_size` bytes of archive data.
///
/// R0003-0035: the padding used to be `stub_size - 23` behind a 21-byte stub,
/// which put every signature two bytes before the offset its case was named
/// for. It is now derived from the stub's real length, and a `stub_size`
/// shorter than the stub is refused rather than clamped.
fn create_test_sfx(stub_size: usize, archive_size: usize) -> NamedTempFile {
    let mut temp = NamedTempFile::new().unwrap();

    temp.write_all(STUB).unwrap();

    // Padding to reach stub_size
    let padding = stub_size.checked_sub(STUB.len()).unwrap_or_else(|| {
        panic!(
            "a {stub_size}-byte stub cannot hold the {}-byte script",
            STUB.len()
        )
    });
    temp.write_all(&vec![0u8; padding]).unwrap();

    temp.write_all(ZIP_MAGIC).unwrap();

    // Archive data
    let archive_data = vec![0u8; archive_size];
    temp.write_all(&archive_data).unwrap();

    temp.flush().unwrap();
    temp
}

/// Detect `file` and require it to be an SFX whose payload starts at
/// `offset`, so a case's label and the offset it measures cannot drift apart.
fn assert_sfx_at(file: &NamedTempFile, offset: usize) {
    let result = Archive::detect_sfx(black_box(file.path())).unwrap();
    assert!(result.is_sfx(), "signature at {offset} must be detected");
    assert_eq!(result.data_offset(), Some(offset as u64));
}

/// Detect `file` and require it NOT to be an SFX: its signature at `offset`
/// is not wholly inside the scan window.
fn assert_no_sfx_at(file: &NamedTempFile, offset: usize) {
    let result = Archive::detect_sfx(black_box(file.path())).unwrap();
    assert!(
        !result.is_sfx(),
        "a signature at {offset} is not wholly inside the scan window"
    );
}

/// Create a non-executable file for early-exit testing
fn create_text_file(size: usize) -> NamedTempFile {
    let mut temp = NamedTempFile::new().unwrap();
    let text = vec![b'A'; size];
    temp.write_all(&text).unwrap();
    temp.flush().unwrap();
    temp
}

/// Benchmark: Detection of non-executable files (should be very fast)
fn bench_non_executable_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("sfx_non_executable");

    for size in [1024, 10_240, 102_400].iter() {
        let file = create_text_file(*size);

        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}KB", size / 1024)),
            size,
            |b, _| {
                b.iter(|| {
                    let result = Archive::detect_sfx(black_box(file.path())).unwrap();
                    assert!(!result.is_sfx());
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Detection of shell script SFX files
fn bench_shell_script_sfx_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("sfx_shell_script");

    // Test with different archive offsets
    for offset in [512, 4096, 65536].iter() {
        let file = create_test_sfx(*offset, 1024);

        group.bench_with_input(
            BenchmarkId::from_parameter(format!("offset_{}B", offset)),
            offset,
            |b, &offset| {
                b.iter(|| assert_sfx_at(&file, offset));
            },
        );
    }

    group.finish();
}

/// Benchmark: Detection with large stub (scan more data)
fn bench_large_stub_sfx_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("sfx_large_stub");

    // Stub sizes approaching the 1 MiB scan limit. The largest is the last
    // offset whose whole signature is still inside the window; a "1 MiB"
    // stub would put the signature past it (R0003-0035), and the cases
    // around that edge are `bench_scan_window_boundary`'s.
    for offset in [102_400, 524_288, LAST_DETECTABLE_OFFSET].iter() {
        let file = create_test_sfx(*offset, 1024);

        group.bench_with_input(
            BenchmarkId::from_parameter(format!("offset_{offset}B")),
            offset,
            |b, &offset| {
                b.iter(|| assert_sfx_at(&file, offset));
            },
        );
    }

    group.finish();
}

/// Benchmark: Signatures at the edge of the 1 MiB scan window (R0003-0035)
///
/// Checks the detector's boundary once per run, outside the timer: a
/// signature whose last byte is the window's last byte is found, and one that
/// crosses the edge or starts past it is not, because the scan only matches a
/// signature that lies wholly inside the window.
///
/// Only one case is timed, a full-window scan with no match. Every
/// not-detected case reads and scans the same bytes, so timing each of them
/// would repeat one measurement, and the detected edge case is already
/// timed by `sfx_large_stub`'s `offset_{LAST_DETECTABLE_OFFSET}B`.
fn bench_scan_window_boundary(c: &mut Criterion) {
    let past_limit = create_test_sfx(SCAN_WINDOW, 1024);

    for (offset, detected) in [
        (LAST_DETECTABLE_OFFSET, true),
        (LAST_DETECTABLE_OFFSET + 1, false),
        (LAST_DETECTABLE_OFFSET + 2, false),
        (LAST_DETECTABLE_OFFSET + 3, false),
    ] {
        let file = create_test_sfx(offset, 1024);
        if detected {
            assert_sfx_at(&file, offset);
        } else {
            assert_no_sfx_at(&file, offset);
        }
    }
    assert_no_sfx_at(&past_limit, SCAN_WINDOW);

    let mut group = c.benchmark_group("sfx_scan_window_boundary");

    group.bench_with_input(
        BenchmarkId::from_parameter(format!("offset_{SCAN_WINDOW}B_past_limit")),
        &SCAN_WINDOW,
        |b, &offset| {
            b.iter(|| assert_no_sfx_at(&past_limit, offset));
        },
    );

    group.finish();
}

/// Benchmark: Stub extraction performance
fn bench_stub_extraction(c: &mut Criterion) {
    let mut group = c.benchmark_group("sfx_stub_extraction");

    for stub_size in [4096, 65536, 524_288].iter() {
        let file = create_test_sfx(*stub_size, 1024);
        let detection = Archive::detect_sfx(file.path()).unwrap();

        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}KB", stub_size / 1024)),
            stub_size,
            |b, _| {
                b.iter(|| {
                    let stub = Archive::extract_stub(black_box(file.path()), black_box(&detection))
                        .unwrap();
                    assert_eq!(stub.len(), *stub_size);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Detection with no archive signature (full scan, no match)
fn bench_executable_without_archive(c: &mut Criterion) {
    let mut temp = NamedTempFile::new().unwrap();

    // Shell script without archive
    let script = b"#!/bin/sh\necho 'Not an SFX'\n";
    let padding = vec![0u8; 100_000]; // 100KB of data, no archive
    temp.write_all(script).unwrap();
    temp.write_all(&padding).unwrap();
    temp.flush().unwrap();

    c.bench_function("sfx_no_archive_full_scan", |b| {
        b.iter(|| {
            let result = Archive::detect_sfx(black_box(temp.path())).unwrap();
            assert!(!result.is_sfx());
        });
    });
}

/// Benchmark: Multiple signatures (worst case: scan finds multiple matches)
fn bench_multiple_signatures(c: &mut Criterion) {
    let mut temp = NamedTempFile::new().unwrap();

    // Shell script stub
    temp.write_all(b"#!/bin/sh\n").unwrap();

    // Multiple signatures at different offsets
    for _i in 0..10 {
        let padding = vec![0u8; 1000];
        temp.write_all(&padding).unwrap();
        temp.write_all(b"PK\x03\x04").unwrap(); // ZIP signature
        let data = vec![0u8; 100];
        temp.write_all(&data).unwrap();
    }

    temp.flush().unwrap();

    c.bench_function("sfx_multiple_signatures", |b| {
        b.iter(|| {
            let result = Archive::detect_sfx(black_box(temp.path())).unwrap();
            assert!(result.is_sfx());
        });
    });
}

/// Benchmark: Signature at different alignments (512-byte chunks)
fn bench_signature_alignment(c: &mut Criterion) {
    let mut group = c.benchmark_group("sfx_signature_alignment");

    // Test signatures at aligned and unaligned positions
    for offset in [512, 513, 1024, 1025, 2048].iter() {
        let file = create_test_sfx(*offset, 1024);

        group.bench_with_input(
            BenchmarkId::from_parameter(format!("offset_{}", offset)),
            offset,
            |b, &offset| {
                b.iter(|| assert_sfx_at(&file, offset));
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_non_executable_detection,
    bench_shell_script_sfx_detection,
    bench_large_stub_sfx_detection,
    bench_scan_window_boundary,
    bench_stub_extraction,
    bench_executable_without_archive,
    bench_multiple_signatures,
    bench_signature_alignment,
);

criterion_main!(benches);
