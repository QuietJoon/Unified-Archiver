//! Archive creation and modification from a caller's reader retry an
//! interrupted read (review 0003, R0003-0023).
//!
//! `std::io::ErrorKind::Interrupted` is the one read error the standard
//! library documents as "try again": nothing was read, and the same call can
//! succeed. Readers backed by pipes, sockets and terminals return it in
//! ordinary operation, and `read_exact`, `read_to_end` and `io::copy` all
//! retry it. Each loop that drains a caller's reader used to turn it into a
//! failed entry (and, on the writers, a poisoned writer) instead:
//!
//! - the ZIP writer's copy loop (`common::copy_with_progress`): ZIP creation
//!   and a ZIP modify commit;
//! - the libarchive writer's stream loop: 7z and TAR creation, and a 7z modify
//!   commit of a reader entry with a declared size;
//! - the modify commit's staging drain: a reader entry added without a size,
//!   in either modifiable format (ZIP, 7z).
//!
//! Each test feeds a reader that returns `Interrupted` before its first byte
//! and again in the middle of the payload, and checks that the entry is
//! written and reads back intact. The creation tests also check that the
//! progress callback sees only real bytes (no notification for a failed
//! attempt), and every declared-size route passes only if the copy counted
//! exactly the real bytes. An error of any other kind still fails the call
//! with the `Io` operation its route always reported.
#![cfg(all(feature = "zip-write", feature = "zip-read", feature = "v2-api"))]

use std::io::{ErrorKind, Read};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::{Arc, Mutex};
use unified_archive::ffi::libarchive_wrapper::LibarchiveArchive;
use unified_archive::ffi::zip_writer::ZipWriter;
use unified_archive::v2::{ModifyArchive, ReadArchive, WriteArchive};
use unified_archive::{ArchiveError, ArchiveFormat, CompressionOptions};

/// Larger than one 64 KiB copy chunk, so the second interruption lands
/// between chunks of the same entry.
const PAYLOAD_LEN: usize = 200_000;

fn payload() -> Vec<u8> {
    (0..PAYLOAD_LEN).map(|i| (i * 7 % 251) as u8).collect()
}

/// A reader that fails each listed offset once — with `Interrupted`, or with
/// `failure` when one is set — before handing out the bytes from there.
struct ScriptedReader {
    data: Vec<u8>,
    pos: usize,
    /// Offsets still to fail at, in ascending order.
    fail_at: Vec<usize>,
    failure: ErrorKind,
    failures_returned: Arc<Mutex<usize>>,
}

impl ScriptedReader {
    fn interrupted(data: Vec<u8>, at: &[usize]) -> Self {
        Self {
            data,
            pos: 0,
            fail_at: at.to_vec(),
            failure: ErrorKind::Interrupted,
            failures_returned: Arc::default(),
        }
    }

    fn failing(data: Vec<u8>, at: usize, kind: ErrorKind) -> Self {
        Self {
            failure: kind,
            ..Self::interrupted(data, &[at])
        }
    }
}

impl Read for ScriptedReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.fail_at.first() == Some(&self.pos) {
            self.fail_at.remove(0);
            *self.failures_returned.lock().unwrap() += 1;
            return Err(std::io::Error::new(self.failure, "scripted read failure"));
        }
        // Never read across the next failure point, so it is reached
        // exactly at its offset.
        let stop = self.fail_at.first().copied().unwrap_or(self.data.len());
        let n = buf.len().min(stop - self.pos);
        buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// Every `processed` value the creation callback reported, in order.
type Reports = Arc<Mutex<Vec<u64>>>;

/// Creation options for `format` whose progress callback records every report.
fn options_with_progress(format: ArchiveFormat) -> (CompressionOptions, Reports) {
    let reports: Reports = Arc::default();
    let sink = Arc::clone(&reports);
    let options = CompressionOptions::try_new(format)
        .expect("the format is creatable")
        .with_progress(move |processed: u64, _total: Option<u64>| {
            sink.lock().unwrap().push(processed);
            ControlFlow::Continue(())
        });
    (options, reports)
}

fn zip_writer_with_progress(path: &Path) -> (ZipWriter, Reports) {
    let (mut options, reports) = options_with_progress(ArchiveFormat::Zip);
    let writer = ZipWriter::create(path, &mut options).expect("create the ZIP");
    (writer, reports)
}

/// The formats the libarchive writer creates that this build can also read
/// back: TAR always (libarchive reads it), 7z when the native 7z reader is
/// compiled in.
fn libarchive_formats() -> Vec<(ArchiveFormat, &'static str)> {
    [
        Some((ArchiveFormat::Tar, "tar")),
        cfg!(feature = "sevenzip").then_some((ArchiveFormat::SevenZip, "7z")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The formats a modify commit accepts that this build can also read back:
/// ZIP, and 7z when the native 7z reader is compiled in.
fn modify_formats() -> Vec<(ArchiveFormat, &'static str)> {
    [
        Some((ArchiveFormat::Zip, "zip")),
        cfg!(feature = "sevenzip").then_some((ArchiveFormat::SevenZip, "7z")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Create `path` in `format` holding one entry, `kept.txt`, for a modify
/// commit to retain.
fn base_archive(path: &Path, format: ArchiveFormat) {
    let mut base = WriteArchive::create(
        path,
        CompressionOptions::try_new(format).expect("the format is creatable"),
    )
    .expect("create");
    base.add_file_from_data("kept.txt", b"kept")
        .expect("add the retained entry");
    base.finish().expect("finish");
}

fn read_back(path: &Path, name: &str) -> Vec<u8> {
    ReadArchive::open(path)
        .expect("reopen")
        .extract_to_memory(name)
        .expect("the entry reads back")
}

/// `err` is `Io` with `operation`, keeping the reader's error kind as its
/// source.
fn assert_io_failure(err: ArchiveError, operation: &str, kind: ErrorKind) {
    match err {
        ArchiveError::Io {
            operation: actual,
            source,
            ..
        } => {
            assert_eq!(actual, operation, "{kind:?}");
            assert_eq!(
                source.kind(),
                kind,
                "the reader's error is kept as the source"
            );
        }
        other => panic!("{kind:?}: expected Io {{ operation: {operation:?} }}, got {other:?}"),
    }
}

/// The callback saw real data only: strictly increasing totals that end at
/// the payload length. A notification for the failed attempt would repeat a
/// total; a byte counted twice would overshoot.
fn assert_progress_counts_real_bytes(reports: &Reports) {
    let reports = reports.lock().unwrap();
    assert!(
        reports.windows(2).all(|w| w[0] < w[1]),
        "progress must advance only on real data, got {reports:?}"
    );
    assert_eq!(reports.last().copied(), Some(PAYLOAD_LEN as u64));
}

#[test]
fn an_interrupted_read_is_retried_when_the_size_is_not_declared() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("unsized.zip");
    let mut reader = ScriptedReader::interrupted(payload(), &[0, 70_000]);
    let interruptions = Arc::clone(&reader.failures_returned);

    let (mut writer, reports) = zip_writer_with_progress(&path);
    writer
        .add_file_from_reader("data.bin", &mut reader)
        .expect("an interrupted read is retried, not reported");
    writer.finish().expect("finish");

    assert_eq!(
        *interruptions.lock().unwrap(),
        2,
        "both interruptions were served"
    );
    assert_eq!(read_back(&path, "data.bin"), payload());
    assert_progress_counts_real_bytes(&reports);
}

#[test]
fn an_interrupted_read_is_retried_when_the_size_is_declared() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("sized.zip");
    let mut reader = ScriptedReader::interrupted(payload(), &[0, 70_000]);
    let interruptions = Arc::clone(&reader.failures_returned);

    let (mut writer, reports) = zip_writer_with_progress(&path);
    writer
        .add_file_from_reader_with_size("data.bin", &mut reader, PAYLOAD_LEN as u64)
        .expect("an interrupted read is retried and the declared size still holds");
    writer.finish().expect("finish");

    assert_eq!(
        *interruptions.lock().unwrap(),
        2,
        "both interruptions were served"
    );
    assert_eq!(read_back(&path, "data.bin"), payload());
    assert_progress_counts_real_bytes(&reports);
}

/// The public modify route: a reader-source entry with a declared size goes
/// through the same ZIP copy loop on commit.
#[test]
fn an_interrupted_read_is_retried_by_a_zip_modify_commit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("modified.zip");
    let mut base = WriteArchive::create(
        &path,
        CompressionOptions::try_new(ArchiveFormat::Zip).expect("ZIP is creatable"),
    )
    .expect("create");
    base.add_file_from_data("kept.txt", b"kept")
        .expect("add the retained entry");
    base.finish().expect("finish");

    let mut archive = ModifyArchive::open(&path).expect("open for modification");
    archive
        .add_entry_from_reader(
            "added.bin",
            ScriptedReader::interrupted(payload(), &[0, 70_000]),
            Some(PAYLOAD_LEN as u64),
        )
        .expect("queue the reader entry");
    archive
        .commit_changes()
        .expect("an interrupted read is retried during the commit");

    assert_eq!(read_back(&path, "added.bin"), payload());
    assert_eq!(read_back(&path, "kept.txt"), b"kept");
}

/// Only `Interrupted` is retried: any other read error fails the entry with
/// the same `Io { operation: "read" }` it always did, keeping its kind.
#[test]
fn a_read_error_other_than_interrupted_still_fails_as_io_read() {
    let dir = tempfile::tempdir().expect("temp dir");
    for kind in [ErrorKind::Other, ErrorKind::BrokenPipe, ErrorKind::TimedOut] {
        let path = dir.path().join(format!("failing-{kind:?}.zip"));
        let (mut writer, _reports) = zip_writer_with_progress(&path);
        let mut reader = ScriptedReader::failing(payload(), 70_000, kind);

        let err = writer
            .add_file_from_reader("data.bin", &mut reader)
            .expect_err("a non-Interrupted read error must fail the entry");
        assert_io_failure(err, "read", kind);
    }
}

/// 7z and TAR creation stream a caller's reader through the libarchive
/// writer's copy loop, against the size the caller declared.
#[test]
fn an_interrupted_read_is_retried_by_libarchive_creation() {
    let dir = tempfile::tempdir().expect("temp dir");
    for (format, ext) in libarchive_formats() {
        let path = dir.path().join(format!("created.{ext}"));
        let mut reader = ScriptedReader::interrupted(payload(), &[0, 70_000]);
        let interruptions = Arc::clone(&reader.failures_returned);

        let (mut options, reports) = options_with_progress(format);
        let mut writer = LibarchiveArchive::create(&path, format, &mut options).expect("create");
        writer
            .add_file_from_reader("data.bin", &mut reader, PAYLOAD_LEN as u64)
            .unwrap_or_else(|e| {
                panic!(
                    "{format:?}: an interrupted read is retried and the declared size \
                     still holds, got {e:?}"
                )
            });
        writer.close_write().expect("finish");

        assert_eq!(
            *interruptions.lock().unwrap(),
            2,
            "{format:?}: both interruptions were served"
        );
        assert_eq!(read_back(&path, "data.bin"), payload(), "{format:?}");
        assert_progress_counts_real_bytes(&reports);
    }
}

/// A 7z modify commit streams a reader entry with a declared size through the
/// same libarchive copy loop. (A ZIP commit uses the ZIP writer's loop, covered
/// above; TAR is not modifiable.)
#[cfg(feature = "sevenzip")]
#[test]
fn an_interrupted_read_is_retried_by_a_7z_modify_commit() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("modified.7z");
    base_archive(&path, ArchiveFormat::SevenZip);
    let reader = ScriptedReader::interrupted(payload(), &[0, 70_000]);
    let interruptions = Arc::clone(&reader.failures_returned);

    let mut archive = ModifyArchive::open(&path).expect("open for modification");
    archive
        .add_entry_from_reader("added.bin", reader, Some(PAYLOAD_LEN as u64))
        .expect("queue the reader entry");
    archive
        .commit_changes()
        .expect("an interrupted read is retried and the declared size still holds");

    assert_eq!(
        *interruptions.lock().unwrap(),
        2,
        "both interruptions were served"
    );
    assert_eq!(read_back(&path, "added.bin"), payload());
    assert_eq!(read_back(&path, "kept.txt"), b"kept");
}

/// A reader entry added without a size is drained into a staging file by the
/// modify commit before the writer sees it, in either format. On 7z the
/// drained count becomes the declared size the libarchive copy then checks,
/// so the commit passes only if the drain counted exactly the real bytes.
#[test]
fn an_interrupted_read_is_retried_when_a_modify_commit_stages_an_unsized_reader() {
    let dir = tempfile::tempdir().expect("temp dir");
    for (format, ext) in modify_formats() {
        let path = dir.path().join(format!("staged.{ext}"));
        base_archive(&path, format);
        let reader = ScriptedReader::interrupted(payload(), &[0, 70_000]);
        let interruptions = Arc::clone(&reader.failures_returned);

        let mut archive = ModifyArchive::open(&path).expect("open for modification");
        archive
            .add_entry_from_reader("added.bin", reader, None)
            .expect("queue the reader entry");
        archive.commit_changes().unwrap_or_else(|e| {
            panic!("{format:?}: an interrupted read is retried while staging, got {e:?}")
        });

        assert_eq!(
            *interruptions.lock().unwrap(),
            2,
            "{format:?}: both interruptions were served"
        );
        assert_eq!(read_back(&path, "added.bin"), payload(), "{format:?}");
        assert_eq!(read_back(&path, "kept.txt"), b"kept", "{format:?}");
    }
}

/// Only `Interrupted` is retried on the libarchive and staging routes too:
/// any other read error fails with the `Io` operation each route always
/// reported, keeping its kind.
#[test]
fn a_read_error_other_than_interrupted_keeps_its_io_operation_on_the_other_routes() {
    let dir = tempfile::tempdir().expect("temp dir");
    for kind in [ErrorKind::Other, ErrorKind::BrokenPipe, ErrorKind::TimedOut] {
        for (format, ext) in libarchive_formats() {
            let path = dir.path().join(format!("failing-{kind:?}.{ext}"));
            let mut options = CompressionOptions::try_new(format).expect("creatable");
            let mut writer =
                LibarchiveArchive::create(&path, format, &mut options).expect("create");
            let mut reader = ScriptedReader::failing(payload(), 70_000, kind);

            let err = writer
                .add_file_from_reader("data.bin", &mut reader, PAYLOAD_LEN as u64)
                .expect_err("a non-Interrupted read error must fail the entry");
            assert_io_failure(err, "read_stream", kind);
        }

        let path = dir.path().join(format!("failing-staged-{kind:?}.zip"));
        base_archive(&path, ArchiveFormat::Zip);
        let mut archive = ModifyArchive::open(&path).expect("open for modification");
        archive
            .add_entry_from_reader(
                "added.bin",
                ScriptedReader::failing(payload(), 70_000, kind),
                None,
            )
            .expect("queue the reader entry");
        let err = archive
            .commit_changes()
            .expect_err("a non-Interrupted read error must fail the commit");
        assert_io_failure(err, "modify_stage_read", kind);
        assert_eq!(
            read_back(&path, "kept.txt"),
            b"kept",
            "a failed commit leaves the archive as it was"
        );
    }
}
