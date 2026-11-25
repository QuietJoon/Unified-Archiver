//! What the 7z backend reports when an entry's payload cannot be decoded.
//!
//! **A codec this build cannot decode (ticgit 1d8e9e75).** The sevenz-rust2
//! build this crate links has no Deflate, Deflate64, zstd, Brotli or LZ4
//! decoder. A 7z using one of them lists normally — the table of contents
//! names the method without needing it — and fails only when a read route
//! builds the block's decoder. That failure is
//! [`ArchiveError::CodecUnavailable`], on every read route, so a caller can
//! tell "this host lacks the codec" from "the archive is damaged". The
//! fixture `tests/fixtures/test_deflate_solid.7z` was made with 7-Zip 26.06:
//!
//! ```text
//! printf 'alpha: a member of a Deflate-coded solid 7z block\n' > a.txt
//! mkdir sub && printf 'bravo: the second member of the same block\n' > sub/b.txt
//! touch -t 202001010000 a.txt sub/b.txt sub
//! 7zz a -ms=on -m0=Deflate -mtc=off -mta=off test_deflate_solid.7z a.txt sub/b.txt
//! ```
//!
//! **A payload that no longer decodes (ticgit f748a5fc).** A decoder failure
//! while an entry's payload is read — lzma-rust2's "dist overflow" and "end
//! reached but not decoder finished", sevenz-rust2's
//! `ChecksumVerificationFailed` — is [`ArchiveError::Corruption`] on every
//! extraction route, whichever of them the damage produces. The archive is
//! written by this crate (libarchive's 7z writer packs every member into one
//! solid block) and damaged here by flipping one byte of its packed stream
//! at a spread of offsets. A failure reading the archive file underneath the
//! decoder stays `Io`; that half is pinned by the unit tests beside the
//! backend (`src/ffi/sevenz_wrapper/tests.rs`), which can inject one.
#![cfg(all(feature = "sevenzip", feature = "v2-api", feature = "libarchive"))]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;
use unified_archive::v2::{ReadArchive, WriteArchive};
use unified_archive::{
    ArchiveError, ArchiveFormat, CompressionOptions, ExtractionOptions, MemberFingerprintOptions,
    StreamBound,
};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

// ── 1d8e9e75: a codec this build cannot decode ──────────────────────────────

const DEFLATE_7Z: &str = "test_deflate_solid.7z";

fn assert_codec_unavailable(result: unified_archive::Result<()>, route: &str) {
    match result {
        Err(ArchiveError::CodecUnavailable {
            codec,
            format,
            install_instructions,
        }) => {
            assert_eq!(codec, "DEFLATE", "{route}: the codec names the method");
            assert_eq!(format, ArchiveFormat::SevenZip, "{route}");
            assert!(
                !install_instructions.contains("libarchive"),
                "{route}: the advice must not send the caller to libarchive, which cannot add a \
                 method to the 7z reader: {install_instructions}"
            );
        }
        other => panic!("{route}: expected CodecUnavailable for DEFLATE, got {other:?}"),
    }
}

#[test]
fn a_deflate_7z_lists_normally() {
    let archive = ReadArchive::open(fixture(DEFLATE_7Z)).expect("open");
    let entries = archive.list_files().expect("the table of contents parses");
    let names: Vec<&str> = entries.iter().map(|e| e.path()).collect();
    assert_eq!(names, ["a.txt", "sub/b.txt"]);
    assert!(
        archive.is_solid().expect("is_solid"),
        "both members share one block"
    );
}

#[test]
fn a_codec_this_build_lacks_is_codec_unavailable_on_every_read_route() {
    let dir = tempfile::tempdir().expect("temp dir");
    let archive = ReadArchive::open(fixture(DEFLATE_7Z)).expect("open");
    let second = archive.list_files().expect("list")[1].id();

    assert_codec_unavailable(
        archive
            .extract_all(ExtractionOptions::new(dir.path().join("all")))
            .map(drop),
        "extract_all",
    );
    assert_codec_unavailable(
        archive
            .extract_by_ids(&[second], ExtractionOptions::new(dir.path().join("ids")))
            .map(drop),
        "extract_by_ids",
    );
    assert_codec_unavailable(
        archive.extract_file("sub/b.txt", ExtractionOptions::new(dir.path().join("file"))),
        "extract_file",
    );
    assert_codec_unavailable(
        archive
            .extract_to_stream("a.txt", StreamBound::DeclaredSize)
            .map(drop),
        "extract_to_stream",
    );
    assert_codec_unavailable(
        archive.extract_to_memory("a.txt").map(drop),
        "extract_to_memory",
    );
    assert_codec_unavailable(archive.validate_integrity().map(drop), "validate_integrity");
}

/// The other half of the criterion: damage is still reported as damage. A
/// flipped byte in the CRC-protected header of the same archive is a format
/// error before any decoder is built, exactly as it was.
#[test]
fn a_damaged_header_still_reports_a_format_error() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut bytes = std::fs::read(fixture(DEFLATE_7Z)).expect("read fixture");
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    let damaged = dir.path().join("damaged_header.7z");
    std::fs::write(&damaged, &bytes).expect("write damaged copy");

    let err = ReadArchive::open(&damaged)
        .and_then(|archive| archive.list_files().map(|entries| entries.len()))
        .expect_err("a damaged header must not list");
    assert!(
        matches!(err, ArchiveError::Format { .. }),
        "header damage keeps its Format report, got {err:?}"
    );
}

// ── f748a5fc: a payload decoder failure ─────────────────────────────────────

/// Compressible text, so the LZMA stream is full of matches whose distances
/// a flipped bit can push out of range ("dist overflow").
fn text_payload(seed: u32, len: usize) -> Vec<u8> {
    const WORDS: &[&str] = &[
        "archive", "block", "solid", "member", "decoder", "stream", "cursor", "payload", "entry",
        "header", "table", "contents", "window", "range", "literal", "match",
    ];
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    while out.len() < len {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        out.extend_from_slice(WORDS[(state % WORDS.len() as u32) as usize].as_bytes());
        out.push(if state.is_multiple_of(7) { b'\n' } else { b' ' });
    }
    out.truncate(len);
    out
}

const MEMBERS: [(&str, usize); 3] = [("m0.txt", 40_000), ("m1.txt", 30_000), ("m2.txt", 50_000)];
/// The single-entry routes read the last member, so a flip anywhere in the
/// block is met either while a member before it is read through or while the
/// target itself is read.
const TARGET: &str = "m2.txt";

/// A solid 7z written by this crate: all three members in one LZMA block.
fn ua_solid_7z(dir: &Path) -> PathBuf {
    let path = dir.join("ua_solid.7z");
    let mut archive = WriteArchive::create(
        &path,
        CompressionOptions::try_new(ArchiveFormat::SevenZip).expect("7z is creatable"),
    )
    .expect("create");
    for (index, (name, len)) in MEMBERS.iter().enumerate() {
        archive
            .add_file_from_data(name, &text_payload(0x9E37_79B9 ^ index as u32, *len))
            .expect("add member");
    }
    archive.finish().expect("finish");
    path
}

/// The byte range of the content block's packed stream. The encoded header
/// is packed behind it and is left alone: damage there is header damage.
fn content_stream(path: &Path) -> std::ops::Range<usize> {
    const SIGNATURE_HEADER_LEN: u64 = 32;
    let archive = sevenz_rust2::Archive::open(path).expect("parse the intact archive");
    assert_eq!(
        archive.blocks.len(),
        1,
        "the fixture must be one solid block"
    );
    let start = SIGNATURE_HEADER_LEN + archive.pack_pos();
    let len = archive.pack_sizes()[0];
    start as usize..(start + len) as usize
}

/// Run `route` on its own thread and give up after a generous timeout: a
/// damaged stream must produce an error, and a test that hangs proves
/// nothing.
fn bounded<T: Send + 'static>(what: String, route: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(route());
    });
    rx.recv_timeout(Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("{what}: no answer within 60 s"))
}

/// One extraction route over one damaged archive, run once.
type Route = Box<dyn FnOnce() -> Result<(), ArchiveError> + Send>;

fn routes(archive: PathBuf, dest: PathBuf) -> Vec<(&'static str, Route)> {
    let open = move || ReadArchive::open(&archive);
    let (a, b, c, d) = (open.clone(), open.clone(), open.clone(), open);
    let (dest_all, dest_ids, dest_file) = (dest.join("all"), dest.join("ids"), dest.join("file"));
    vec![
        (
            "extract_all",
            Box::new(move || a()?.extract_all(ExtractionOptions::new(dest_all)).map(drop)),
        ),
        (
            "extract_by_ids",
            Box::new(move || {
                let archive = b()?;
                let id = archive
                    .list_files()?
                    .iter()
                    .find(|e| e.path() == TARGET)
                    .expect("target listed")
                    .id();
                archive
                    .extract_by_ids(&[id], ExtractionOptions::new(dest_ids))
                    .map(drop)
            }),
        ),
        (
            "extract_file",
            Box::new(move || c()?.extract_file(TARGET, ExtractionOptions::new(dest_file))),
        ),
        (
            "extract_to_stream",
            Box::new(move || {
                d()?.extract_to_stream(TARGET, StreamBound::DeclaredSize)
                    .map(drop)
            }),
        ),
    ]
}

/// The three payload decoder failures ticket f748a5fc lists.
const DECODER_FAILURES: [&str; 3] = [
    "dist overflow",
    "end reached but not decoder finished",
    "ChecksumVerificationFailed",
];

/// Which decoder failure a `Corruption`'s details name, if one of the three
/// the ticket lists.
fn decoder_failure(details: &str) -> Option<&'static str> {
    DECODER_FAILURES
        .into_iter()
        .find(|marker| details.contains(marker))
}

#[test]
fn member_fingerprints_classify_damage_in_selected_and_skipped_members() {
    let dir = tempfile::tempdir().expect("temp dir");
    let intact = ua_solid_7z(dir.path());
    let stream = content_stream(&intact);
    let mut damaged = std::fs::read(&intact).expect("read archive");
    damaged[stream.start + 200] ^= 0x55;
    let path = dir.path().join("damaged.7z");
    std::fs::write(&path, damaged).expect("write damaged copy");

    let archive = ReadArchive::open(&path).expect("open archive");
    let entries = archive.list_files().expect("list archive");
    let first = entries.iter().find(|e| e.path() == MEMBERS[0].0).unwrap();
    let last = entries.iter().find(|e| e.path() == TARGET).unwrap();
    let selected = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([first.id()]))
        .expect("report for the selected member");
    assert!(
        matches!(
            selected.entries().get(&first.id()),
            Some(Err(ArchiveError::Corruption { path, .. })) if path == first.path()
        ),
        "{selected:?}"
    );
    let skipped = archive
        .resolve_member_fingerprints(MemberFingerprintOptions::default().entry_ids([last.id()]))
        .expect("report for the later member");
    assert!(
        matches!(
            skipped.pass_error(),
            Some(ArchiveError::Corruption { path, .. }) if path == first.path()
        ),
        "{skipped:?}"
    );
    assert_eq!(skipped.unvisited_ids(), &[last.id()]);
}

#[test]
fn a_payload_that_no_longer_decodes_is_corruption_on_every_extraction_route() {
    let dir = tempfile::tempdir().expect("temp dir");
    let intact = ua_solid_7z(dir.path());
    let stream = content_stream(&intact);
    let bytes = std::fs::read(&intact).expect("read archive");

    // Sixty-odd offsets spread over the whole content stream, the last
    // bytes included: the range coder's tail is where "end reached but not
    // decoder finished" comes from.
    let step = (stream.len() / 60).max(1);
    let mut offsets: BTreeSet<usize> = (stream.start + 8..stream.end).step_by(step).collect();
    offsets.extend(stream.end.saturating_sub(48)..stream.end);

    let mut seen: BTreeSet<&'static str> = BTreeSet::new();
    for offset in offsets {
        let mut damaged = bytes.clone();
        damaged[offset] ^= 0x55;
        let path = dir.path().join(format!("flip_{offset}.7z"));
        std::fs::write(&path, &damaged).expect("write damaged copy");

        for (route, run) in routes(path.clone(), dir.path().join(format!("out_{offset}"))) {
            match bounded(format!("{route} at offset {offset}"), run) {
                Err(ArchiveError::Corruption { path, details }) => {
                    assert!(
                        MEMBERS.iter().any(|(name, _)| *name == path),
                        "{route} at offset {offset}: Corruption must name the entry, got \
                         '{path}' ({details})"
                    );
                    seen.extend(decoder_failure(&details));
                }
                // A flip the decoder absorbs without changing a byte is
                // possible in principle; the CRC would then pass, so it is
                // not a misreport. Anything else is.
                Ok(()) => {}
                Err(other) => panic!(
                    "{route} at offset {offset}: a payload decoder failure must be Corruption, \
                     got {other:?}"
                ),
            }
        }
    }

    for expected in DECODER_FAILURES {
        assert!(
            seen.contains(expected),
            "the scan must reach the '{expected}' decoder failure to show it is classified; \
             reached {seen:?}"
        );
    }
}
