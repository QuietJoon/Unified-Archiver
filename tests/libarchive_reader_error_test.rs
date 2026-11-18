//! A failed libarchive entry read stays failed (R0003-0011).
//!
//! `std::io::Read` lets a caller retry a read that returned an error. The
//! libarchive entry reader stops calling libarchive once a read has failed,
//! so a retry has to report that same failure: an `Ok(0)` there reads as the
//! clean end of the entry, and a damaged payload passes as a short, complete
//! one.
//!
//! Every fixture is written here byte for byte. The gzip streams are built
//! from stored (uncompressed) deflate blocks, which puts the decoder failure
//! exactly where a test wants it without needing a compressor.

#![cfg(all(feature = "v2-api", feature = "libarchive"))]

mod common;

use std::io::{ErrorKind, Read};
use unified_archive::{StreamBound, v2::ReadArchive};

/// The largest payload one stored deflate block can carry.
const STORED_BLOCK: usize = 65_535;

/// Decoded bytes in each fixture. Format bidding reads ahead before the
/// first header is returned (`mtree` takes up to 1 MiB of a newline-free
/// stream), and damage that bidding meets fails the open instead of the
/// read, so the damage sits well past that.
const PAYLOAD: usize = 4 * 1024 * 1024;

/// Append one stored deflate block header (BTYPE 00, byte-aligned).
fn stored_block_header(out: &mut Vec<u8>, last: bool, len: usize) {
    let len = u16::try_from(len).expect("a stored block holds at most 65535 bytes");
    out.push(u8::from(last));
    out.extend(len.to_le_bytes());
    out.extend((!len).to_le_bytes());
}

/// Offset of stored block `index`'s header inside [`gzip_stored`]'s output:
/// the 10-byte member header, then 5 header bytes and a full payload per
/// earlier block.
fn stored_block_offset(index: usize) -> usize {
    10 + index * (5 + STORED_BLOCK)
}

/// Wrap `data` in one gzip member made of stored deflate blocks, with a
/// correct CRC-32 and length trailer.
fn gzip_stored(data: &[u8]) -> Vec<u8> {
    // Fixed header: magic, deflate, no flags, no mtime, unknown OS.
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
    let mut blocks = data.chunks(STORED_BLOCK).peekable();
    while let Some(block) = blocks.next() {
        stored_block_header(&mut out, blocks.peek().is_none(), block.len());
        out.extend_from_slice(block);
    }
    out.extend(crc32fast::hash(data).to_le_bytes());
    out.extend(
        u32::try_from(data.len())
            .expect("fixture fits")
            .to_le_bytes(),
    );
    out
}

/// A ustar archive holding one regular file of `len` bytes of `A`.
fn tar_with_one_entry(name: &str, len: usize) -> Vec<u8> {
    fn octal(field: &mut [u8], value: usize) {
        let text = format!("{value:0width$o}\0", width = field.len() - 1);
        field.copy_from_slice(text.as_bytes());
    }

    let mut header = [0u8; 512];
    header[..name.len()].copy_from_slice(name.as_bytes());
    octal(&mut header[100..108], 0o644);
    octal(&mut header[108..116], 0);
    octal(&mut header[116..124], 0);
    octal(&mut header[124..136], len);
    octal(&mut header[136..148], 0);
    header[148..156].fill(b' ');
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    let checksum: usize = header.iter().map(|&b| usize::from(b)).sum();
    octal(&mut header[148..155], checksum);

    let mut out = header.to_vec();
    out.resize(out.len() + len, b'A');
    out.resize(out.len().next_multiple_of(512), 0);
    // Two zero blocks mark the end of the archive.
    out.resize(out.len() + 1024, 0);
    out
}

/// The archive's single file entry: its path and listed size.
fn only_file(archive: &ReadArchive) -> (String, Option<u64>) {
    let entries = archive.list_files().expect("list");
    let file = entries
        .iter()
        .find(|e| e.is_file())
        .expect("archive has a file entry");
    (file.path().to_string(), file.size())
}

/// Read until the stream fails and return that first error. A clean end is
/// a test failure: every fixture here is damaged.
fn read_until_error(stream: &mut impl Read) -> std::io::Error {
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => panic!("a damaged entry must not read to a clean end"),
            Ok(_) => {}
            Err(e) => return e,
        }
    }
}

/// `first` is the entry reader's own failure, and every retry repeats it —
/// kind and message alike — instead of ending the entry.
fn assert_failure_repeats(stream: &mut impl Read, first: &std::io::Error, case: &str) {
    assert_eq!(first.kind(), ErrorKind::Other, "{case}: {first}");
    assert!(
        first.to_string().starts_with("libarchive read error: "),
        "{case}: the first failure is the entry reader's own: {first}"
    );
    for attempt in 1..=3 {
        let again = stream.read(&mut [0u8; 4096]).expect_err(&format!(
            "{case}: retry {attempt} after a failed read must fail again, not end the entry"
        ));
        assert_eq!(again.kind(), first.kind(), "{case}: retry {attempt}");
        assert_eq!(
            again.to_string(),
            first.to_string(),
            "{case}: retry {attempt}"
        );
    }
}

/// The case nothing else catches. A raw gzip stream declares no
/// uncompressed size, so `DeclaredSize` degrades to a ceiling-only cap and
/// a retry's `Ok(0)` from the entry reader would pass straight through as a
/// clean end — as it would under `Cap` and `Unbounded`.
#[test]
fn unknown_size_entry_repeats_a_failed_read_under_every_bound() {
    let temp = common::temp_test_dir();
    let gz = temp.join("payload.gz");
    let mut bytes = gzip_stored(&vec![b'A'; PAYLOAD]);
    // Drop the trailer and the last payload byte, so the final block ends
    // before the length it declares.
    bytes.truncate(bytes.len() - 9);
    std::fs::write(&gz, &bytes).expect("write the cut-short gzip");

    let archive =
        ReadArchive::open(&gz).expect("the cut lies past the header, so the archive opens");
    let (entry, declared) = only_file(&archive);
    assert_eq!(declared, None, "a raw gzip stream declares no size");

    for bound in [
        StreamBound::DeclaredSize,
        StreamBound::Cap(2 * PAYLOAD as u64),
        StreamBound::Unbounded,
    ] {
        let case = format!("{bound:?}");
        let mut stream = archive
            .extract_to_stream(&entry, bound)
            .expect("the stream opens; the damage is in the payload");
        let first = read_until_error(&mut stream);
        assert_failure_repeats(&mut stream, &first, &case);
    }

    common::cleanup(&temp);
}

/// The declared-size twin. A TAR entry declares its size, so the exact bound
/// already refused a retry's `Ok(0)` — but as a truncation, and the entry
/// was not truncated: its decoder failed. The retry has to name that.
///
/// The listing snapshot is taken from the healthy file, which is then
/// damaged in place: same inode, same length (see
/// `common::rewrite_in_place_preserving_identity`), so the read handle's
/// identity binding still admits it and the damage is met by the stream.
#[test]
fn declared_size_retry_reports_the_decoder_failure_not_a_truncation() {
    let temp = common::temp_test_dir();
    let target = temp.join("payload.tar.gz");
    let damaged = temp.join("damaged.tar.gz");

    let healthy = gzip_stored(&tar_with_one_entry("payload.bin", PAYLOAD));
    let mut broken = healthy.clone();
    // Halfway into the payload, give one stored block a length check that
    // does not match its length: the decoder rejects the block.
    let nlen = stored_block_offset(32) + 3;
    broken[nlen..nlen + 2].copy_from_slice(&u16::MAX.to_le_bytes());
    std::fs::write(&target, &healthy).expect("write the healthy tar.gz");
    std::fs::write(&damaged, &broken).expect("write the damaged tar.gz");

    let archive = ReadArchive::open(&target).expect("open the healthy tar.gz");
    let (entry, declared) = only_file(&archive);
    assert_eq!(
        declared,
        Some(PAYLOAD as u64),
        "TAR declares its entry size"
    );

    common::rewrite_in_place_preserving_identity(&target, &damaged);

    let mut stream = archive
        .extract_to_stream(&entry, StreamBound::DeclaredSize)
        .expect("the stream opens; the damage is in the payload");
    let first = read_until_error(&mut stream);
    assert_failure_repeats(&mut stream, &first, "DeclaredSize with a declared size");

    common::cleanup(&temp);
}
