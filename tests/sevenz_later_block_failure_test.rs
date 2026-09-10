//! A single-target 7z read must not fail because a *later* block is broken
//! (review 0002, finding R0002-0021).
//!
//! `ArchiveReader::for_each_entries` loops the blocks and discards
//! `BlockDecoder::for_each_entries`'s stop flag, so a callback returning
//! `Ok(false)` ends only the current block — the next block's decode stack is
//! still built. R0079-0024 already noted that and made the wrapper's callback
//! short-circuit; what remained was the *error*. If a later block is
//! unsupported, credential-requiring or structurally broken, its construction
//! fails, and that failure came back as the walk's error long after the
//! caller's entry had been produced and its CRC verified.
//!
//! Measured on the archive below with the fix reverted: `extract_file` wrote
//! the correct `AAAAA` to disk and *then* returned
//! `Extract: Other("LZMA properties too short")` — a complaint about the other
//! entry's block, reported as the failure of an operation that had succeeded.
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ExtractionOptions};

// ── A two-block 7z, assembled by hand ────────────────────────────────────────
//
// `sevenz_rust2::ArchiveWriter` cannot produce this: every block it writes is
// one it can also read. The point here is an archive whose SECOND block cannot
// have a decoder built for it while the first is perfectly fine, so the header
// is written directly.
//
// Block 0 is a COPY coder over five bytes — no compression, so the "compressed"
// bytes are literal. Block 1 declares an LZMA coder with a two-byte properties
// field; `get_lzma_dic_size` needs five, so building that block's decode stack
// fails. Verified against the reference implementation: `7zz l` reports
// `Blocks = 2`, `Method = Copy LZMA:0m`, and both entries.

const SIGNATURE: [u8; 6] = [0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C];

const K_END: u8 = 0x00;
const K_HEADER: u8 = 0x01;
const K_MAIN_STREAMS_INFO: u8 = 0x04;
const K_FILES_INFO: u8 = 0x05;
const K_PACK_INFO: u8 = 0x06;
const K_UNPACK_INFO: u8 = 0x07;
const K_SUB_STREAMS_INFO: u8 = 0x08;
const K_SIZE: u8 = 0x09;
const K_FOLDER: u8 = 0x0B;
const K_CODERS_UNPACK_SIZE: u8 = 0x0C;
const K_NAME: u8 = 0x11;

const FIRST: &[u8] = b"AAAAA";
const SECOND: &[u8] = b"BBBBB";

/// 7z variable-length number. Every value here is below 0x80, which encodes
/// as a single byte.
fn num(value: usize) -> u8 {
    assert!(value < 0x80, "multi-byte 7z numbers are not needed here");
    value as u8
}

/// kName: an `external` flag byte followed by NUL-terminated UTF-16LE names.
fn names_property(names: &[&str]) -> Vec<u8> {
    let mut body = vec![0u8]; // external = 0 (names are inline)
    for name in names {
        for unit in name.encode_utf16() {
            body.extend_from_slice(&unit.to_le_bytes());
        }
        body.extend_from_slice(&[0, 0]); // UTF-16 NUL terminator
    }
    let mut out = vec![K_NAME, num(body.len())];
    out.extend_from_slice(&body);
    out
}

fn two_block_archive() -> Vec<u8> {
    let mut header = vec![K_HEADER, K_MAIN_STREAMS_INFO];

    // Two pack streams, five bytes each.
    header.extend_from_slice(&[K_PACK_INFO, num(0), num(2)]);
    header.extend_from_slice(&[K_SIZE, num(FIRST.len()), num(SECOND.len())]);
    header.push(K_END);

    // Two folders (blocks), one coder each.
    header.push(K_UNPACK_INFO);
    header.extend_from_slice(&[K_FOLDER, num(2), 0x00]); // 2 folders, inline
    header.extend_from_slice(&[num(1), 0x01, 0x00]); // folder 0: COPY
    header.extend_from_slice(&[num(1), 0x23]); // folder 1: id_size 3, has attrs
    header.extend_from_slice(&[0x03, 0x01, 0x01]); // coder id = LZMA
    header.extend_from_slice(&[num(2), 0x00, 0x00]); // properties: two bytes
    header.extend_from_slice(&[K_CODERS_UNPACK_SIZE, num(FIRST.len()), num(SECOND.len())]);
    header.push(K_END);

    // Default sub-streams: one per folder.
    header.extend_from_slice(&[K_SUB_STREAMS_INFO, K_END]);
    header.push(K_END); // end of streams info

    header.extend_from_slice(&[K_FILES_INFO, num(2)]);
    header.extend_from_slice(&names_property(&["first.txt", "second.txt"]));
    header.push(K_END); // end of files-info properties
    header.push(K_END); // end of header

    let mut packed = Vec::new();
    packed.extend_from_slice(FIRST);
    packed.extend_from_slice(SECOND);

    // The start header describes where the next header lives, relative to the
    // end of the 32-byte signature header, and carries CRCs for itself and for
    // that header. Both must be right or the archive is rejected before any
    // block is reached — which would make this test pass for the wrong reason.
    let mut start = [0u8; 20];
    start[0..8].copy_from_slice(&(packed.len() as u64).to_le_bytes());
    start[8..16].copy_from_slice(&(header.len() as u64).to_le_bytes());
    start[16..20].copy_from_slice(&crc32fast::hash(&header).to_le_bytes());

    let mut out = Vec::new();
    out.extend_from_slice(&SIGNATURE);
    out.extend_from_slice(&[0x00, 0x04]); // format version
    out.extend_from_slice(&crc32fast::hash(&start).to_le_bytes());
    out.extend_from_slice(&start);
    out.extend_from_slice(&packed);
    out.extend_from_slice(&header);
    out
}

fn write_fixture(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("two_block.7z");
    std::fs::write(&path, two_block_archive()).expect("write fixture");
    path
}

/// The premise: both entries list, so the archive is structurally sound and
/// the second block's problem is confined to decoding it.
///
/// If this ever stops holding, the archive is being rejected outright and the
/// assertions below would be measuring nothing.
#[test]
fn both_entries_list() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(write_fixture(temp.path())).expect("open");
    let listed: Vec<String> = archive
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(listed, vec!["first.txt", "second.txt"]);
}

/// R0002-0021: the entry in the healthy block reads, to memory and to disk.
#[test]
fn an_entry_in_a_healthy_block_reads_despite_a_broken_later_block() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = write_fixture(temp.path());
    let archive = Archive::open(&path).expect("open");

    let in_memory = archive
        .extract_to_memory("first.txt")
        .expect("the first block is a plain COPY coder and must read");
    assert_eq!(in_memory, FIRST);

    let dest = temp.path().join("out");
    archive
        .extract_file("first.txt", ExtractionOptions::new(&dest))
        .expect("extract_file must not report the later block's failure");
    assert_eq!(
        std::fs::read(dest.join("first.txt")).expect("read extracted"),
        FIRST,
        "the bytes were always written correctly; the bug was reporting an \
         error next to them"
    );
}

/// The complementary half: the entry that really is unreadable must still
/// fail, and say why.
///
/// Without this, "ignore the walk error" could be satisfied by ignoring it
/// always, turning a genuinely undecodable entry into a silent empty success.
#[test]
fn the_entry_in_the_broken_block_still_fails() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(write_fixture(temp.path())).expect("open");

    let err = archive
        .extract_to_memory("second.txt")
        .expect_err("a block whose decoder cannot be built must not read as success");
    assert!(
        format!("{err}").contains("properties"),
        "the error should name the coder problem, got: {err}"
    );
}

/// `extract_all` is deliberately not covered by the fix: it walks every block
/// on purpose, so a later block failing is exactly the news it exists to
/// deliver.
#[test]
fn extract_all_still_reports_the_broken_block() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(write_fixture(temp.path())).expect("open");

    let dest = temp.path().join("all");
    let err = archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect_err("extracting everything must report a block it cannot decode");
    assert!(
        format!("{err}").contains("properties"),
        "expected the coder failure, got: {err}"
    );
}
