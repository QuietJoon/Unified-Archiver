//! Performance benchmarks for archive operations
//!
//! Measures throughput and overhead for core operations:
//! - Archive opening
//! - Entry listing
//! - File extraction
//! - Stream setup for a small entry

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use std::io::Read;
use std::path::PathBuf;
use unified_archive::{Archive, StreamBound};

/// Helper to get test fixtures directory
fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Benchmark: Archive opening overhead
///
/// Measures time to open archive and detect format (no listing or extraction).
fn bench_archive_open(c: &mut Criterion) {
    let mut group = c.benchmark_group("archive_open");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);

        group.bench_with_input(
            BenchmarkId::from_parameter(format_name),
            &path,
            |b, path| {
                b.iter(|| {
                    let archive = Archive::open(black_box(path)).unwrap();
                    black_box(archive);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Entry listing throughput
///
/// Measures time to list all entries in archive (tests Phase 1 caching).
fn bench_entry_listing(c: &mut Criterion) {
    let mut group = c.benchmark_group("entry_listing");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);
        let archive = Archive::open(&path).unwrap();

        group.bench_with_input(
            BenchmarkId::new("first_call", format_name),
            &archive,
            |b, _archive| {
                b.iter(|| {
                    // Drop and reopen to test uncached performance
                    let fresh_archive = Archive::open(black_box(&path)).unwrap();
                    let entries = fresh_archive.list_files().unwrap();
                    black_box(entries);
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("cached", format_name),
            &archive,
            |b, archive| {
                // First call to populate cache
                let _ = archive.list_files().unwrap();

                // Now benchmark cached access
                b.iter(|| {
                    let entries = archive.list_files().unwrap();
                    black_box(entries);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Small file extraction to memory
///
/// Measures extraction throughput for small files.
fn bench_extract_small_file(c: &mut Criterion) {
    let mut group = c.benchmark_group("extract_small_file");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    let file_to_extract = "test_file.txt";

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);

        group.bench_with_input(
            BenchmarkId::from_parameter(format_name),
            &path,
            |b, path| {
                b.iter(|| {
                    let archive = Archive::open(black_box(path)).unwrap();
                    let data = archive
                        .extract_to_memory(black_box(file_to_extract))
                        .unwrap();
                    black_box(data);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Stream setup for a small entry
///
/// Measures what it costs to get a small entry through `extract_to_stream`:
/// open the archive, create the stream, allocate a read buffer, read the
/// entry and see end-of-stream. It is not a streaming-throughput benchmark.
/// The entry, `test_file.txt`, is 18 bytes in all three committed fixtures,
/// so the first read returns all of it and the second returns end-of-stream
/// whatever the buffer size.
///
/// R0003-0065: this group was `streaming_extraction`, parameterised by chunk
/// sizes of 64 to 8192 bytes. With an 18-byte entry those sizes could change
/// nothing but the buffer allocation, yet the results read as a comparison of
/// chunk sizes. The size axis is gone; every format uses one 8 KiB buffer,
/// the size `std::io::BufReader` defaults to. Measuring chunked streaming
/// needs an entry much larger than the largest buffer, and none of these
/// fixtures has one.
fn bench_small_entry_stream_setup(c: &mut Criterion) {
    let mut group = c.benchmark_group("small_entry_stream_setup");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    let file_to_extract = "test_file.txt";
    const BUFFER_SIZE: usize = 8192;

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);

        group.bench_with_input(
            BenchmarkId::from_parameter(format_name),
            &path,
            |b, path| {
                b.iter(|| {
                    let archive = Archive::open(black_box(path)).unwrap();
                    let mut stream = archive
                        .extract_to_stream(black_box(file_to_extract), StreamBound::DeclaredSize)
                        .unwrap();

                    // R0002-0055: a read error used to `break` exactly like
                    // end-of-stream, so a decode that failed part-way
                    // recorded its partial byte count as a completed sample
                    // — a faster number for less work, which is the worst
                    // shape a benchmark result can take. The error is now
                    // fatal to the sample.
                    let mut buffer = vec![0u8; BUFFER_SIZE];
                    let mut total = 0;

                    loop {
                        match stream.read(&mut buffer) {
                            Ok(0) => break,
                            Ok(n) => total += n,
                            Err(e) => panic!("streaming read failed mid-sample: {e}"),
                        }
                    }
                    assert!(total > 0, "a streaming sample must move bytes");

                    black_box(total);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Entry lookup performance
///
/// Measures time to find specific entries (tests find_entry vs manual filtering).
fn bench_entry_lookup(c: &mut Criterion) {
    let mut group = c.benchmark_group("entry_lookup");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    let search_path = "test_file.txt";

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);
        let archive = Archive::open(&path).unwrap();

        // Pre-populate cache
        let _ = archive.list_files().unwrap();

        group.bench_with_input(
            BenchmarkId::new("find_entry", format_name),
            &archive,
            |b, archive| {
                b.iter(|| {
                    let entry = archive.find_entry(black_box(search_path)).unwrap();
                    black_box(entry);
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("manual_filter", format_name),
            &archive,
            |b, archive| {
                b.iter(|| {
                    let entries = archive.list_files().unwrap();
                    let entry = entries.iter().find(|e| e.path() == black_box(search_path));
                    black_box(entry);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Format detection overhead
///
/// Measures time to detect archive format from magic bytes.
fn bench_format_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("format_detection");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);

        group.bench_with_input(
            BenchmarkId::from_parameter(format_name),
            &path,
            |b, path| {
                b.iter(|| {
                    let format = unified_archive::ArchiveFormat::detect(black_box(path)).unwrap();
                    black_box(format);
                });
            },
        );
    }

    group.finish();
}

/// Benchmark: Validation overhead
///
/// Measures time to validate archive integrity.
fn bench_validation(c: &mut Criterion) {
    let mut group = c.benchmark_group("validation");

    let test_files = vec![("RAR", "test.rar"), ("ZIP", "test.zip"), ("7z", "test.7z")];

    for (format_name, filename) in test_files {
        let path = fixtures_dir().join(filename);
        let archive = Archive::open(&path).unwrap();

        group.bench_with_input(
            BenchmarkId::from_parameter(format_name),
            &archive,
            |b, archive| {
                b.iter(|| {
                    let report = archive.validate_integrity().unwrap();
                    black_box(report);
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_archive_open,
    bench_entry_listing,
    bench_extract_small_file,
    bench_small_entry_stream_setup,
    bench_entry_lookup,
    bench_format_detection,
    bench_validation
);

criterion_main!(benches);
