//! Progress and cancellation while a selective 7z extraction reads through
//! the solid-block members it does not write.
//!
//! In a solid 7z the members share one decoder, so reaching a selected member
//! means decoding every member in front of it in the same block, written or
//! not. The progress callback is consulted after every 64 KiB chunk of that
//! decoding, as it is for a member being written, so a
//! [`ControlFlow::Break`] ends the call at the next chunk with
//! [`ArchiveError::Cancelled`]. `processed` does not move while such a member
//! is read — it counts only what is written — so those calls repeat the
//! current total.
#![cfg(all(feature = "sevenzip", feature = "v2-api", feature = "libarchive"))]

use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use unified_archive::v2::{ReadArchive, WriteArchive};
use unified_archive::{ArchiveError, ArchiveFormat, CompressionOptions, ExtractionOptions};

/// Read through, not written: thirty-two 64 KiB chunks.
const SKIPPED: (&str, usize) = ("skipped.txt", 2 * 1024 * 1024);
/// Written: larger than one chunk, so writing it calls back mid-entry.
const WANTED: (&str, usize) = ("wanted.txt", 100 * 1024);

/// Text with matches, so the block compresses but stays far inside the
/// default compression-ratio limit.
fn text_payload(seed: u32, len: usize) -> Vec<u8> {
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        out.extend_from_slice(format!("{:08x} ", state % 4096).as_bytes());
    }
    out.truncate(len);
    out
}

/// `skipped.txt` then `wanted.txt`, both in the one solid block this crate's
/// 7z writer produces.
fn solid_7z(dir: &Path) -> PathBuf {
    let path = dir.join("solid.7z");
    let mut archive = WriteArchive::create(
        &path,
        CompressionOptions::try_new(ArchiveFormat::SevenZip).expect("7z is creatable"),
    )
    .expect("create");
    archive
        .add_file_from_data(SKIPPED.0, &text_payload(1, SKIPPED.1))
        .expect("add the skipped member");
    archive
        .add_file_from_data(WANTED.0, &text_payload(2, WANTED.1))
        .expect("add the wanted member");
    archive.finish().expect("finish");
    path
}

fn wanted_id(archive: &ReadArchive) -> usize {
    let entries = archive.list_files().expect("list");
    assert_eq!(
        entries.iter().map(|e| e.path()).collect::<Vec<_>>(),
        [SKIPPED.0, WANTED.0],
        "the skipped member must come first in the block"
    );
    entries[1].id()
}

/// Every `processed` value the callback saw, in order.
type Calls = Arc<Mutex<Vec<u64>>>;

/// A callback that records each call and votes `Break` on call number
/// `break_on` (1-based), if given.
fn recording_callback(
    break_on: Option<usize>,
) -> (
    Calls,
    impl FnMut(u64, Option<u64>) -> ControlFlow<()> + Send + 'static,
) {
    let calls: Calls = Arc::default();
    let sink = Arc::clone(&calls);
    let callback = move |processed: u64, _total: Option<u64>| {
        let mut calls = sink.lock().unwrap();
        calls.push(processed);
        if Some(calls.len()) == break_on {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    (calls, callback)
}

#[test]
fn the_fixture_is_one_solid_block() {
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = ReadArchive::open(solid_7z(dir.path())).expect("open");
    assert!(archive.is_solid().expect("is_solid"));
    wanted_id(&archive);
}

/// The callback is consulted while the unselected member is decoded, and the
/// selected member still comes out byte for byte: reading through the
/// skipped member keeps the shared decoder aligned.
#[test]
fn a_selective_extraction_reports_while_it_reads_through_a_skipped_member() {
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = ReadArchive::open(solid_7z(dir.path())).expect("open");
    let id = wanted_id(&archive);
    let dest = dir.path().join("out");

    let (calls, callback) = recording_callback(None);
    archive
        .extract_by_ids(&[id], ExtractionOptions::new(&dest).with_progress(callback))
        .expect("extract the wanted member");

    assert_eq!(
        std::fs::read(dest.join(WANTED.0)).expect("wanted member written"),
        text_payload(2, WANTED.1),
        "the member after the skipped one decodes as itself"
    );
    assert!(!dest.join(SKIPPED.0).exists());

    let calls = calls.lock().unwrap();
    let while_skipping = calls
        .iter()
        .take_while(|processed| **processed == 0)
        .count();
    let chunks = SKIPPED.1.div_ceil(64 * 1024);
    assert!(
        while_skipping >= chunks,
        "the callback must be consulted per chunk of the skipped member ({chunks} chunks), \
         but it was called {while_skipping} times before anything was written: {calls:?}"
    );
    assert!(
        calls.windows(2).all(|w| w[0] <= w[1]),
        "processed never goes backwards: {calls:?}"
    );
    assert_eq!(calls.last().copied(), Some(WANTED.1 as u64));
}

/// A `Break` returned while the skipped member is being decoded ends the
/// call at that chunk: nothing after it is decoded or written.
#[test]
fn a_break_while_a_skipped_member_is_read_ends_the_extraction_at_that_chunk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = ReadArchive::open(solid_7z(dir.path())).expect("open");
    let id = wanted_id(&archive);
    let dest = dir.path().join("out");

    // Call 1 is the boundary before the skipped member; calls 2 and 3 come
    // from its first two chunks.
    let (calls, callback) = recording_callback(Some(3));
    let err = archive
        .extract_by_ids(&[id], ExtractionOptions::new(&dest).with_progress(callback))
        .expect_err("a Break must cancel the extraction");

    assert!(
        matches!(
            err,
            ArchiveError::Cancelled {
                operation: "extract_all"
            }
        ),
        "got {err:?}"
    );
    let calls = calls.lock().unwrap();
    assert_eq!(
        *calls,
        [0, 0, 0],
        "the Break is honoured at the chunk it was returned for, before anything is written"
    );
    let left: Vec<_> = match std::fs::read_dir(&dest) {
        Ok(dir) => dir.map(|e| e.expect("dir entry").file_name()).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("cannot list the destination: {e}"),
    };
    assert!(
        left.is_empty(),
        "nothing is left in the destination: {left:?}"
    );
}
