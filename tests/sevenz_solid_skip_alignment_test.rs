//! Solid-block behaviour of the 7z backend (review 0002, findings R0002-0002
//! and R0002-0001).
//!
//! The two findings are one story and are tested together because neither is
//! observable without the other being fixed.
//!
//! **R0002-0002 — the compressed size of a solid member.** `sevenz-rust2`
//! credits a block's whole pack size to that block's *first* file (`reader.rs`,
//! "set `compressed_size` of first file in block") and leaves every other file
//! at the `Default` `0`. This crate published that `0` as `Some(0)`, and
//! `SecurityLimits::check_ratio` reads zero-compressed-with-nonzero-
//! uncompressed as an undefined compression ratio and refuses the operation
//! (R0069-0015). So the field did not merely misinform: every member of a solid
//! block after the first was **unextractable**, through every path that gates
//! on the ratio.
//!
//! **R0002-0001 — the cursor a skipped entry leaves behind.** `sevenz-rust2`
//! layers every entry's reader over ONE decoder per block, that bounded view is
//! advanced only by reading, and the crate defines no `Drop` for it — the sole
//! `impl Drop` in the crate is `AutoFinisher`, a writer facility. A walk
//! callback that returns `Ok(true)` without consuming therefore leaves the
//! shared cursor parked before that entry's bytes, and the next member of the
//! block decodes its predecessor's payload as its own. Upstream's own solid
//! `read_file` shows the discipline: it `read_to_end`s every entry it walks
//! past and discards the bytes.
//!
//! **Why the suite was blind to both.** Every committed `.7z` fixture is
//! non-solid — one block per file — where a member is always the sole member of
//! its block. `compressed_size` is then genuinely that entry's, and skipping is
//! free because the next block's decoder is built from scratch and re-seeks.
//! Nothing here reproduces without an archive that actually packs several
//! entries into one block, which is what `solid_7z` below builds.
#![cfg(all(feature = "sevenzip", feature = "read", feature = "integrity"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ExtractionOptions};

const A: (&str, u8, usize) = ("a.txt", b'A', 3000);
const B: (&str, u8, usize) = ("b.txt", b'B', 5000);
const C: (&str, u8, usize) = ("c.txt", b'C', 4000);

fn payload((_, byte, len): (&str, u8, usize)) -> Vec<u8> {
    vec![byte; len]
}

/// Three entries packed into ONE block — a genuinely solid archive.
///
/// `push_archive_entries` is upstream's solid API; the ordinary
/// `push_archive_entry` gives each entry its own block and reproduces nothing.
/// The three lengths differ on purpose: under the old behaviour `c.txt`'s
/// bounded view reads `A.2` bytes of 'A' and then the head of 'B', so a failure
/// names itself instead of just comparing unequal.
fn solid_7z(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("solid.7z");
    let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
    writer.set_content_methods(vec![sevenz_rust2::EncoderMethod::LZMA2.into()]);

    let payloads = [payload(A), payload(B), payload(C)];
    let entries: Vec<_> = [A, B, C]
        .iter()
        .zip(payloads.iter())
        .map(|((name, _, _), bytes)| {
            let mut entry = sevenz_rust2::ArchiveEntry::new_file(name);
            entry.size = bytes.len() as u64;
            entry
        })
        .collect();
    let readers: Vec<sevenz_rust2::SourceReader<&[u8]>> = payloads
        .iter()
        .map(|b| sevenz_rust2::SourceReader::new(b.as_slice()))
        .collect();

    writer
        .push_archive_entries(entries, readers)
        .expect("push solid block");
    writer.finish().expect("finish 7z");
    path
}

/// The same three entries, one block each — the shape every existing fixture
/// has. Exists to hold the other half of each assertion.
fn non_solid_7z(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("non_solid.7z");
    let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
    writer.set_content_methods(vec![sevenz_rust2::EncoderMethod::LZMA2.into()]);
    for spec in [A, B, C] {
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file(spec.0),
                Some(&payload(spec)[..]),
            )
            .expect("push entry");
    }
    writer.finish().expect("finish 7z");
    path
}

fn describe(bytes: &[u8]) -> String {
    let distinct: std::collections::BTreeSet<u8> = bytes.iter().copied().collect();
    format!(
        "{} bytes over distinct values {:?}",
        bytes.len(),
        distinct.iter().map(|b| *b as char).collect::<Vec<_>>()
    )
}

/// The fixture must actually be solid, or every other test here proves nothing.
///
/// A silent change in how `push_archive_entries` blocks its input would turn
/// this whole file into three tests of the non-solid path that pass for the
/// wrong reason.
#[test]
fn the_fixture_is_actually_solid() {
    let temp = tempfile::tempdir().expect("tempdir");
    let solid = Archive::open(solid_7z(temp.path())).expect("open solid");
    assert!(
        solid.is_solid().expect("is_solid"),
        "solid_7z must pack its three entries into one block"
    );

    let plain = Archive::open(non_solid_7z(temp.path())).expect("open non-solid");
    assert!(
        !plain.is_solid().expect("is_solid"),
        "non_solid_7z must give each entry its own block"
    );
}

/// R0002-0001: every member of a solid block extracts its OWN bytes.
///
/// `a.txt` passed even before the fix — it is the first member, so nothing is
/// skipped ahead of it. The finding lives entirely in `b` and `c`.
#[test]
fn every_solid_member_extracts_its_own_bytes() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(solid_7z(temp.path())).expect("open solid");

    for spec in [A, B, C] {
        let got = archive
            .extract_to_memory(spec.0)
            .unwrap_or_else(|e| panic!("extract_to_memory({}) failed: {e}", spec.0));
        assert_eq!(
            got,
            payload(spec),
            "'{}' decoded {} — a solid member that is not drained past reads its \
             predecessor's payload",
            spec.0,
            describe(&got)
        );
    }
}

/// R0002-0001 through the selective on-disk path, which skips by selection
/// rather than by target id — a different skip site in the same walk.
#[test]
fn selective_extraction_from_a_solid_block_lands_the_right_bytes() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(solid_7z(temp.path())).expect("open solid");

    let dest = temp.path().join("selected");
    archive
        .extract_files(&[C.0], ExtractionOptions::new(&dest))
        .expect("extract_files");

    let got = std::fs::read(dest.join(C.0)).expect("read extracted c.txt");
    assert_eq!(got, payload(C), "c.txt landed as {}", describe(&got));
    assert!(
        !dest.join(A.0).exists() && !dest.join(B.0).exists(),
        "draining a skipped entry must not also write it to disk"
    );
}

/// R0002-0001 through the streaming path, which has its own walk and its own
/// skip site.
#[test]
fn streaming_a_late_solid_member_yields_its_own_bytes() {
    use std::io::Read as _;

    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(solid_7z(temp.path())).expect("open solid");

    let mut stream = archive
        .extract_to_stream(C.0, unified_archive::streaming::StreamBound::Unbounded)
        .expect("extract_to_stream");
    let mut got = Vec::new();
    stream.read_to_end(&mut got).expect("read stream");

    assert_eq!(got, payload(C), "streamed c.txt as {}", describe(&got));
}

/// The integrity walk reads every member in order, so it never skipped a file
/// entry — but it did skip non-file entries, and it is the check that would
/// report a misalignment as archive corruption.
#[test]
fn integrity_passes_on_a_healthy_solid_archive() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(solid_7z(temp.path())).expect("open solid");

    let report = archive.validate_integrity().expect("validate_integrity");
    assert!(
        report.failed().is_empty(),
        "healthy solid archive reported failures: {:?}",
        report.failed()
    );
    assert_eq!(report.validated(), 3, "all three members validated");
}

/// R0002-0002: a solid member has no compressed size of its own to report.
///
/// The members share one compressed stream — that is what solid *means* — so
/// no division of its bytes among them exists. `None` is the honest answer,
/// and it is already a supported state: `check_single_entry_safe` falls back to
/// the archive-level ratio gate for entries without one (R0071-0003), so the
/// decompression-bomb defence stays armed.
#[test]
fn solid_members_report_no_per_entry_compressed_size() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(solid_7z(temp.path())).expect("open solid");

    for entry in archive.list_files().expect("list") {
        assert_eq!(
            entry.compressed_size(),
            None,
            "'{}' shares one compressed stream with the rest of its block, so it \
             has no compressed size of its own; the previous value was the whole \
             block's pack size for the first member and a fabricated 0 for the \
             others",
            entry.path()
        );
    }
}

/// The complementary half, and the reason the fix is a census rather than a
/// blanket `None`: a non-solid entry IS the sole member of its block, so the
/// block's pack size is genuinely its own compressed size and must still be
/// reported.
///
/// Without this, "publish `None` for solid members" could be satisfied by
/// publishing `None` for everything, which would drop per-entry ratio
/// enforcement for every 7z archive in existence and weaken the bomb gate to
/// its archive-level fallback.
#[test]
fn non_solid_entries_still_report_their_own_compressed_size() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(non_solid_7z(temp.path())).expect("open non-solid");

    for entry in archive.list_files().expect("list") {
        let reported = entry.compressed_size().unwrap_or_else(|| {
            panic!(
                "'{}' is the sole member of its block, so its block's pack size is \
                 its own compressed size and must be reported",
                entry.path()
            )
        });
        assert!(
            reported > 0,
            "'{}' reported a zero compressed size, which the ratio gate refuses as \
             an undefined ratio (R0069-0015)",
            entry.path()
        );
    }
}

/// Non-solid extraction keeps working, and keeps working *cheaply*.
///
/// The cost guard matters: draining unconditionally would make extracting one
/// small entry decode every entry ahead of it, turning a constant-cost
/// operation on a non-solid archive into a linear one.
#[test]
fn non_solid_extraction_is_unaffected() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(non_solid_7z(temp.path())).expect("open non-solid");

    for spec in [A, B, C] {
        let got = archive
            .extract_to_memory(spec.0)
            .unwrap_or_else(|e| panic!("extract_to_memory({}) failed: {e}", spec.0));
        assert_eq!(
            got,
            payload(spec),
            "'{}' decoded {}",
            spec.0,
            describe(&got)
        );
    }
}
