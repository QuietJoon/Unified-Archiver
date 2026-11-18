//! Thread-safety tests (FR-020, FR-021, T120/T120a)
//!
//! Verifies that unified-archive supports:
//! - FR-020: Thread-safe APIs for concurrent archive operations on different files
//! - FR-021: Multiple archive handles used concurrently without blocking

#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use super::common;

#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::fs;
#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::path::Path;
#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::sync::Arc;
#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::thread;
#[cfg_attr(
    not(any(feature = "create", feature = "modify")),
    allow(unused_imports)
)]
use std::time::{Duration, Instant};

#[cfg(feature = "create")]
/// Build input independently of the optional production ZIP writer.
fn create_test_zip(path: &Path, content: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut writer = zip::ZipWriter::new(std::fs::File::create(path)?);
    writer
        .start_file("test.txt", zip::write::SimpleFileOptions::default())
        .map_err(std::io::Error::other)?;
    writer.write_all(content.as_bytes())?;
    writer.finish().map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(feature = "create")]
#[test]
fn test_concurrent_archive_open() {
    // T120a: Test concurrent Archive::open() calls on different files
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");

    // Create multiple test archives
    let num_archives = 8;
    let archive_paths: Vec<_> = (0..num_archives)
        .map(|i| {
            let path = temp_dir.path().join(format!("test_{}.zip", i));
            create_test_zip(&path, &format!("Content for archive {}", i))
                .expect("Failed to create test ZIP");
            path
        })
        .collect();

    // Track successful opens
    let success_count = Arc::new(AtomicUsize::new(0));

    // Open all archives concurrently from multiple threads
    let handles: Vec<_> = archive_paths
        .iter()
        .map(|path| {
            let path = path.clone();
            let counter = Arc::clone(&success_count);
            thread::spawn(move || {
                match unified_archive::Archive::open(&path) {
                    Ok(archive) => {
                        // Verify we can list files
                        if archive.list_files().is_ok() {
                            counter.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to open {:?}: {}", path, e);
                    }
                }
            })
        })
        .collect();

    // Wait for all threads
    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    // All opens should succeed
    assert_eq!(
        success_count.load(Ordering::SeqCst),
        num_archives,
        "All concurrent opens should succeed"
    );
}

#[cfg(feature = "create")]
#[test]
fn test_concurrent_list_files() {
    // Test that multiple threads can list files from different archives concurrently
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");

    // Create test archives
    let num_archives = 4;
    let archives: Vec<_> = (0..num_archives)
        .map(|i| {
            let path = temp_dir.path().join(format!("list_test_{}.zip", i));
            create_test_zip(&path, &format!("File content {}", i)).expect("Failed to create ZIP");
            unified_archive::Archive::open(&path).expect("Failed to open archive")
        })
        .collect();

    let results = Arc::new(std::sync::Mutex::new(Vec::new()));

    // List files from all archives concurrently
    let handles: Vec<_> = archives
        .into_iter()
        .enumerate()
        .map(|(i, archive)| {
            let results = Arc::clone(&results);
            thread::spawn(move || {
                let entries = archive.list_files().expect("Should list files");
                results.lock().unwrap().push((i, entries.len()));
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    let final_results = results.lock().unwrap();
    assert_eq!(
        final_results.len(),
        num_archives,
        "All list operations should complete"
    );
}

#[cfg(feature = "create")]
#[test]
fn test_concurrent_extraction_different_archives() {
    // Test extracting from different archives concurrently
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");

    // Create test archives
    let num_archives = 4;
    let archive_data: Vec<_> = (0..num_archives)
        .map(|i| {
            let archive_path = temp_dir.path().join(format!("extract_test_{}.zip", i));
            let extract_path = temp_dir.path().join(format!("output_{}", i));
            fs::create_dir_all(&extract_path).expect("Failed to create output dir");

            create_test_zip(&archive_path, &format!("Extract content {}", i))
                .expect("Failed to create ZIP");

            (archive_path, extract_path)
        })
        .collect();

    // Extract all archives concurrently
    let handles: Vec<_> = archive_data
        .iter()
        .cloned()
        .enumerate()
        .map(|(worker, (archive_path, extract_path))| {
            thread::spawn(move || -> Result<(), String> {
                let archive = unified_archive::Archive::open(&archive_path)
                    .map_err(|e| format!("worker {worker}: open: {e:?}"))?;
                let options = common::default_extraction_options(extract_path);
                archive
                    .extract_all(options)
                    .map_err(|e| format!("worker {worker}: extract_all: {e:?}"))?;
                Ok(())
            })
        })
        .collect();

    for (worker, handle) in handles.into_iter().enumerate() {
        let outcome = handle
            .join()
            .unwrap_or_else(|_| panic!("worker {worker} panicked"));
        if let Err(message) = outcome {
            panic!("{message}");
        }
    }

    // R0003-0044: an `Ok` from every worker is not enough — a no-op
    // extraction, or one that writes worker A's payload into worker B's
    // directory, also returns `Ok`. Every archive holds the same member name
    // with a different payload, so each output directory must hold exactly
    // that one file carrying its own archive's bytes.
    for (worker, (_, extract_path)) in archive_data.iter().enumerate() {
        let mut names: Vec<_> = fs::read_dir(extract_path)
            .unwrap_or_else(|e| panic!("worker {worker}: read_dir {extract_path:?}: {e}"))
            .map(|entry| {
                entry
                    .map(|entry| entry.file_name())
                    .unwrap_or_else(|e| panic!("worker {worker}: read_dir entry: {e}"))
            })
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["test.txt"],
            "worker {worker}: output directory must hold exactly test.txt"
        );
        let bytes = fs::read(extract_path.join("test.txt"))
            .unwrap_or_else(|e| panic!("worker {worker}: reading extracted test.txt: {e}"));
        assert_eq!(
            bytes,
            format!("Extract content {worker}").as_bytes(),
            "worker {worker}: extracted bytes differ from its own archive's payload"
        );
    }
}

#[cfg_attr(not(any(feature = "create", feature = "modify")), allow(dead_code))]
/// Entry metadata compared across threads — enough of `ArchiveEntry` to
/// catch a backend that hands one thread another thread's listing, or a
/// partially-populated one (R0001-0092).
type EntryFacts = (String, Option<u64>, Option<u32>, unified_archive::EntryType);

#[cfg_attr(not(any(feature = "create", feature = "modify")), allow(dead_code))]
fn entry_facts(entries: &[unified_archive::ArchiveEntry]) -> Vec<EntryFacts> {
    entries
        .iter()
        .map(|e| (e.path().to_string(), e.size(), e.crc32(), e.entry_type()))
        .collect()
}

#[cfg(feature = "create")]
#[test]
fn test_no_data_races_on_repeated_access() {
    // Test that repeated concurrent access doesn't cause data races
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let archive_path = temp_dir.path().join("race_test.zip");
    create_test_zip(&archive_path, "Race test content").expect("Failed to create ZIP");

    // R0001-0092: the previous body discarded `list_files()` and bumped the
    // counter unconditionally, so forty consecutive listing failures — or
    // forty mutually inconsistent listings — still reached
    // `assert_eq!(count, 40)`. Capture the expected listing once,
    // sequentially, then require every threaded listing to match it exactly
    // and propagate the first divergence out through the join.
    let baseline_archive =
        unified_archive::Archive::open(&archive_path).expect("Baseline open should succeed");
    let baseline = entry_facts(
        baseline_archive
            .list_files()
            .expect("Baseline list should succeed"),
    );
    drop(baseline_archive);
    assert_eq!(
        baseline.len(),
        1,
        "Fixture ZIP should hold exactly one entry, got {baseline:?}"
    );

    let archive_path = Arc::new(archive_path);
    let baseline = Arc::new(baseline);

    // Multiple threads opening and listing the same archive path
    // (different Archive instances)
    let handles: Vec<_> = (0..4)
        .map(|thread_id| {
            let path = Arc::clone(&archive_path);
            let expected = Arc::clone(&baseline);
            thread::spawn(move || -> Result<usize, String> {
                let mut completed = 0usize;
                for iteration in 0..10 {
                    let archive = unified_archive::Archive::open(path.as_ref())
                        .map_err(|e| format!("thread {thread_id} iter {iteration}: open: {e}"))?;
                    let entries = archive.list_files().map_err(|e| {
                        format!("thread {thread_id} iter {iteration}: list_files: {e}")
                    })?;
                    let observed = entry_facts(entries);
                    if observed != *expected {
                        return Err(format!(
                            "thread {thread_id} iter {iteration}: listing diverged: \
                             {observed:?} != {expected:?}"
                        ));
                    }
                    completed += 1;
                }
                Ok(completed)
            })
        })
        .collect();

    let mut iteration_count = 0usize;
    for handle in handles {
        match handle.join().expect("Thread panicked") {
            Ok(completed) => iteration_count += completed,
            Err(message) => panic!("{message}"),
        }
    }

    // All 40 iterations (4 threads * 10 iterations) should complete
    assert_eq!(iteration_count, 40);
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_concurrent_rar_open_and_list() {
    // UnRAR has process-wide global state. Without serialization,
    // concurrent open/list across different RAR archives corrupts results.
    // After Phase A.2 (process-wide UNRAR_LOCK), zero CRC mismatches are expected.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    // OI-0056-010: both names are tracked fixtures, so an absent one is a
    // broken checkout, not a reason to skip. `.filter(exists)` followed by
    // an `is_empty()` skip let this lane pass having opened nothing — and
    // silently degrade to a single-fixture run if only one was missing.
    let names = ["test.rar", "test_rar5.rar"];
    let rar_paths: Vec<_> = names.iter().map(|n| fixtures.join(n)).collect();
    for p in &rar_paths {
        assert!(
            p.exists(),
            "tracked RAR fixture {} is missing; this lane cannot run without it",
            p.display()
        );
    }
    assert_eq!(
        rar_paths.len(),
        names.len(),
        "the fixture set must be non-empty and complete before anything below is asserted"
    );

    // Capture expected entry counts sequentially first.
    let expected: Vec<usize> = rar_paths
        .iter()
        .map(|p| {
            let archive =
                unified_archive::Archive::open(p).expect("Sequential RAR open should succeed");
            archive
                .list_files()
                .expect("Sequential RAR list should succeed")
                .len()
        })
        .collect();

    // Run 20 iterations of 8 parallel threads each, alternating between fixtures.
    for iter in 0..20 {
        let mismatches = Arc::new(AtomicUsize::new(0));
        let handles: Vec<_> = (0..8)
            .map(|t| {
                let idx = t % rar_paths.len();
                let path = rar_paths[idx].clone();
                let want = expected[idx];
                let mismatches = Arc::clone(&mismatches);
                thread::spawn(move || match unified_archive::Archive::open(&path) {
                    Ok(archive) => match archive.list_files() {
                        Ok(entries) => {
                            if entries.len() != want {
                                mismatches.fetch_add(1, Ordering::SeqCst);
                            }
                        }
                        Err(_) => {
                            mismatches.fetch_add(1, Ordering::SeqCst);
                        }
                    },
                    Err(_) => {
                        mismatches.fetch_add(1, Ordering::SeqCst);
                    }
                })
            })
            .collect();

        for handle in handles {
            handle.join().expect("Thread panicked");
        }

        assert_eq!(
            mismatches.load(Ordering::SeqCst),
            0,
            "Iteration {}: concurrent RAR access produced mismatched listings (UNRAR_LOCK regression?)",
            iter
        );
    }
}

#[cfg(feature = "create")]
#[test]
fn test_concurrent_performance_no_excessive_blocking() {
    // Test that concurrent operations don't block excessively
    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");

    // Create test archives, recording the inventory each one is known to
    // hold: `create_test_zip` writes exactly one file, `test.txt`.
    let num_archives = 4;
    let archives: Vec<_> = (0..num_archives)
        .map(|i| {
            let path = temp_dir.path().join(format!("perf_test_{}.zip", i));
            let content = format!("Performance test content {}", i);
            create_test_zip(&path, &content).expect("Failed to create ZIP");
            let expected: Vec<EntryFacts> = vec![(
                "test.txt".to_string(),
                Some(content.len() as u64),
                Some(crc32fast::hash(content.as_bytes())),
                unified_archive::EntryType::File,
            )];
            (path, expected)
        })
        .collect();

    let start = Instant::now();

    // Run operations concurrently
    let handles: Vec<_> = archives
        .iter()
        .enumerate()
        .map(|(worker, (path, _))| {
            let path = path.clone();
            thread::spawn(move || -> Result<Vec<EntryFacts>, String> {
                let archive = unified_archive::Archive::open(&path)
                    .map_err(|e| format!("worker {worker}: open: {e:?}"))?;
                let entries = archive
                    .list_files()
                    .map_err(|e| format!("worker {worker}: list_files: {e:?}"))?;
                Ok(entry_facts(entries))
            })
        })
        .collect();

    let outcomes: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().expect("Thread panicked"))
        .collect();

    let elapsed = start.elapsed();

    // R0003-0072: the previous body discarded `list_files()`, so listings
    // that failed fast made the time bound easier to meet. Every listing
    // must succeed and match its archive's inventory before the timing
    // means anything.
    for (worker, (outcome, (_, expected))) in outcomes.into_iter().zip(&archives).enumerate() {
        let observed = outcome.unwrap_or_else(|message| panic!("{message}"));
        assert_eq!(
            observed, *expected,
            "worker {worker}: listing differs from the archive's known inventory"
        );
    }

    // Concurrent operations should complete in reasonable time
    // (much less than sequential would take)
    assert!(
        elapsed < Duration::from_secs(10),
        "Concurrent operations took too long: {:?}",
        elapsed
    );
}
