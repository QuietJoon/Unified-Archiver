//! libarchive write-path cadence, teardown checking, and fallible memory
//! growth (review 0002, findings R0002-0032, R0002-0031 and R0002-0036).
// Every test here creates an archive, so the write surface is required.
#![cfg(all(feature = "libarchive", feature = "create"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ArchiveFormat, CompressionOptions};

/// R0002-0032: an in-memory member must report progress more than once.
///
/// `EntryDataSource::Bytes` handed the whole slice to `archive_write_data` in
/// one native call and notified once afterwards, so a multi-gigabyte member
/// was compressed with nothing observed until it returned. The stream arm and
/// the native ZIP writer both already chunked, so choosing the in-memory API
/// silently changed cancellation latency from "one chunk" to "one entry" for
/// identical content.
///
/// The assertion is on the *number* of callbacks, not on their spacing: what
/// broke was that there was only ever one.
#[test]
fn a_large_buffered_entry_reports_progress_more_than_once() {
    use std::sync::{Arc, Mutex};

    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("buffered.tar");

    let ticks = Arc::new(Mutex::new(0usize));
    let counter = Arc::clone(&ticks);
    let mut options = CompressionOptions::try_new(ArchiveFormat::Tar).expect("TAR is creatable");
    options = options.with_boxed_progress(Some(Box::new(
        move |_done: u64, _total: Option<u64>| -> std::ops::ControlFlow<()> {
            *counter.lock().unwrap() += 1;
            std::ops::ControlFlow::Continue(())
        },
    )));

    let mut archive = Archive::create(&path, options).expect("create");
    // Comfortably more than one 64 KiB chunk.
    archive
        .add_file_from_data("big.bin", &vec![b'z'; 512 * 1024])
        .expect("add a buffered entry");
    archive.finish().expect("finish");

    let observed = *ticks.lock().unwrap();
    assert!(
        observed > 1,
        "a 512 KiB buffered entry produced {observed} progress callback(s); \
         one means the whole member went to the compressor in a single native \
         call, and cancellation could not be observed until it returned"
    );
}

/// The complementary half: an empty entry must still produce exactly one
/// callback.
///
/// Chunking an empty slice yields no chunks, so the per-entry notification
/// R0071-0007 requires had to be kept explicitly. Without this, "notify per
/// chunk" would silently drop the callback for every empty file.
#[test]
fn an_empty_buffered_entry_still_reports_progress() {
    use std::sync::{Arc, Mutex};

    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("empty.tar");

    let ticks = Arc::new(Mutex::new(0usize));
    let counter = Arc::clone(&ticks);
    let mut options = CompressionOptions::try_new(ArchiveFormat::Tar).expect("TAR is creatable");
    options = options.with_boxed_progress(Some(Box::new(
        move |_done: u64, _total: Option<u64>| -> std::ops::ControlFlow<()> {
            *counter.lock().unwrap() += 1;
            std::ops::ControlFlow::Continue(())
        },
    )));

    let mut archive = Archive::create(&path, options).expect("create");
    archive
        .add_file_from_data("empty.bin", b"")
        .expect("add an empty entry");
    archive.finish().expect("finish");

    assert_eq!(
        *ticks.lock().unwrap(),
        1,
        "an empty entry must still fire its per-entry progress callback"
    );
}

/// Chunking must not change what lands in the archive.
#[test]
fn chunked_buffered_writes_produce_the_same_bytes() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("roundtrip.tar");
    let payload: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();

    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Tar).expect("TAR is creatable"),
        )
        .expect("create");
        archive
            .add_file_from_data("payload.bin", &payload)
            .expect("add");
        archive.finish().expect("finish");
    }

    assert_eq!(
        Archive::open(&path)
            .expect("open")
            .extract_to_memory("payload.bin")
            .expect("extract"),
        payload,
        "a chunked write must round-trip byte for byte"
    );
}

/// R0002-0031: a successful extraction now tears the disk writer down through
/// a checked path.
///
/// The failure this guards is not reachable from a test — it needs libarchive
/// to fail during its own deferred directory fixups, which are applied at
/// teardown and which no crafted archive triggers reliably on this host. What
/// is asserted here is that the checked path is on the success route and does
/// not itself break extraction, including for archives with nested directories
/// where the deferred fixups actually have work to do.
#[test]
fn a_directory_bearing_archive_extracts_through_the_checked_teardown() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("tree");
    std::fs::create_dir_all(source.join("a/b/c")).expect("create source tree");
    std::fs::write(source.join("a/b/c/leaf.txt"), b"leaf").expect("write");
    std::fs::write(source.join("a/top.txt"), b"top").expect("write");

    let path = temp.path().join("tree.tar");
    {
        let mut archive = Archive::create(
            &path,
            CompressionOptions::try_new(ArchiveFormat::Tar).expect("TAR is creatable"),
        )
        .expect("create");
        archive.add_directory_recursive(&source).expect("build");
        archive.finish().expect("finish");
    }

    let dest = temp.path().join("out");
    Archive::open(&path)
        .expect("open")
        .extract_all(unified_archive::ExtractionOptions::new(&dest))
        .expect("extraction must succeed through the checked teardown");

    assert_eq!(
        std::fs::read(dest.join("tree/a/b/c/leaf.txt")).expect("read leaf"),
        b"leaf"
    );
    assert!(dest.join("tree/a/b/c").is_dir());

    // And the single-file route, which has its own teardown site.
    let one = temp.path().join("one");
    Archive::open(&path)
        .expect("open")
        .extract_file(
            "tree/a/top.txt",
            unified_archive::ExtractionOptions::new(&one),
        )
        .expect("single-file extraction must succeed too");
    assert_eq!(
        std::fs::read(one.join("tree/a/top.txt")).expect("read"),
        b"top"
    );
}
