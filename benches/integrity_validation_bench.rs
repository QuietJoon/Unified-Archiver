// Performance benchmarks for archive integrity validation
// Critical for ensuring the library performs well in production

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use criterion::{Criterion, black_box, criterion_group, criterion_main};
use std::time::Duration;
use unified_archive::Archive;

fn bench_validation_zip(c: &mut Criterion) {
    let mut group = c.benchmark_group("validation_zip");
    group.measurement_time(Duration::from_secs(10));

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    group.bench_function("batch_test_zip_5_files", |b| {
        b.iter(|| {
            let report = archive
                .validate_integrity()
                .expect("Validation should succeed");
            black_box(report);
        });
    });

    group.finish();
}

// R0002-0055: a benchmark must time SUCCESSFUL, COMPLETE work.
//
// These functions used `if let Ok(...)` around both the open and the
// validation, so a build without the backend timed nothing and reported the
// group as if it had run, while a validation that failed part-way contributed
// its shortened duration as a sample. A benchmark that silently measures
// failure is worse than one that is absent: it produces a number, and numbers
// get compared.
//
// The gate is now the Cargo feature, which is the real precondition, and the
// work itself must succeed and validate the expected member count.
#[cfg(feature = "rar-support")]
fn bench_validation_rar(c: &mut Criterion) {
    let mut group = c.benchmark_group("validation_rar");
    group.measurement_time(Duration::from_secs(10));

    let archive = Archive::open("tests/fixtures/test_rar5.rar")
        .expect("the committed RAR5 fixture must open for this benchmark to mean anything");
    group.bench_function("test_rar5_1_file", |b| {
        b.iter(|| {
            let report = archive
                .validate_integrity()
                .expect("validating a valid fixture must succeed");
            assert!(
                report.failed().is_empty() && report.validated() > 0,
                "a benchmark sample must cover complete work: {report:?}"
            );
            black_box(report);
        });
    });

    group.finish();
}

#[cfg(not(feature = "rar-support"))]
fn bench_validation_rar(_c: &mut Criterion) {}

// Held to the same rule as `bench_validation_rar` (see the comment above it):
// the Cargo feature is the gate, the committed fixture must open, and every
// iteration's validation must succeed with a clean report. R0003-0039: this
// function kept `if let Ok(report)` around the validation after R0002-0055,
// so a failed validation would have been timed as a normal, faster sample.
// The report must also cover the fixture's one member exactly, which `> 0`
// alone would not check.
#[cfg(feature = "sevenzip")]
fn bench_validation_7z(c: &mut Criterion) {
    let mut group = c.benchmark_group("validation_7z");
    group.measurement_time(Duration::from_secs(10));

    // `tests/fixtures/test.7z` holds a single member, `test_file.txt`.
    const MEMBERS: usize = 1;

    let archive = Archive::open("tests/fixtures/test.7z")
        .expect("the committed 7z fixture must open for this benchmark to mean anything");
    group.bench_function("test_7z_1_file", |b| {
        b.iter(|| {
            let report = archive
                .validate_integrity()
                .expect("validating a valid fixture must succeed");
            assert!(
                report.failed().is_empty() && report.validated() == MEMBERS,
                "a benchmark sample must cover complete work: {report:?}"
            );
            black_box(report);
        });
    });

    group.finish();
}

#[cfg(not(feature = "sevenzip"))]
fn bench_validation_7z(_c: &mut Criterion) {}

fn bench_validation_repeated(c: &mut Criterion) {
    // Benchmark repeated validation calls on same archive
    let mut group = c.benchmark_group("validation_repeated");
    group.measurement_time(Duration::from_secs(10));

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    group.bench_function("10_consecutive_validations", |b| {
        b.iter(|| {
            for _ in 0..10 {
                let report = archive
                    .validate_integrity()
                    .expect("Validation should succeed");
                black_box(report);
            }
        });
    });

    group.finish();
}

fn bench_validation_vs_list_files(c: &mut Criterion) {
    // Compare validation performance vs simple listing
    let mut group = c.benchmark_group("validation_comparison");
    group.measurement_time(Duration::from_secs(10));

    let archive =
        Archive::open("tests/fixtures/batch_test.zip").expect("Failed to open batch test ZIP");

    // R0002-0071: this was labelled `list_files_only` while measuring the
    // AD-0065 CACHED listing. One `Archive` is reused across every Criterion
    // iteration, so after the first call `list_files` returns an `Arc::clone`
    // of its snapshot — while `full_validation` beside it still performs a real
    // data walk every time. The comparison read as "listing versus validation"
    // and was actually "cloning an Arc versus decompressing an archive".
    //
    // Both cases now exist under honest names: the cached access, and a cold
    // first listing on a fresh handle. The handle is built inside the timed
    // closure for the cold case because opening is part of what a first listing
    // costs — that is the number a caller experiences.
    group.bench_function("list_files_cached", |b| {
        // Prime the snapshot outside the loop so no iteration pays for it.
        archive.list_files().expect("prime the cached listing");
        b.iter(|| {
            let entries = archive.list_files().expect("List should succeed");
            black_box(entries);
        });
    });

    group.bench_function("list_files_first_call", |b| {
        b.iter(|| {
            let fresh = Archive::open("tests/fixtures/batch_test.zip")
                .expect("Failed to open batch test ZIP");
            let entries = fresh.list_files().expect("List should succeed");
            black_box(entries);
        });
    });

    group.bench_function("full_validation", |b| {
        b.iter(|| {
            let report = archive
                .validate_integrity()
                .expect("Validation should succeed");
            black_box(report);
        });
    });

    group.finish();
}

fn bench_validation_concurrent(c: &mut Criterion) {
    // Benchmark concurrent validation performance
    let mut group = c.benchmark_group("validation_concurrent");
    group.measurement_time(Duration::from_secs(15));

    group.bench_function("4_threads_same_archive", |b| {
        b.iter(|| {
            use std::thread;

            // R0002-0055: a worker that failed to open or validate contributed
            // `None` and was filtered out, so this timed however many threads
            // happened to succeed — including zero — and called it four-thread
            // throughput. Each worker now asserts its own success, and the
            // sample requires all four results.
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    thread::spawn(|| {
                        let archive = Archive::open("tests/fixtures/batch_test.zip")
                            .expect("worker must open the fixture");
                        archive
                            .validate_integrity()
                            .expect("worker must validate the fixture")
                    })
                })
                .collect();

            let results: Vec<_> = handles
                .into_iter()
                .map(|h| h.join().expect("worker thread must not panic"))
                .collect();
            assert_eq!(
                results.len(),
                4,
                "a four-thread sample must contain four completed validations"
            );

            black_box(results);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_validation_zip,
    bench_validation_rar,
    bench_validation_7z,
    bench_validation_repeated,
    bench_validation_vs_list_files,
    bench_validation_concurrent,
);

criterion_main!(benches);
