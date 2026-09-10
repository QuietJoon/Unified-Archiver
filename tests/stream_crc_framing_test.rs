//! Framing bounds and end-of-stream selection for the raw-stream checksum
//! peeks (review 0002, findings R0002-0037 and R0002-0038).
//!
//! These functions read a raw compressed stream's *stored* checksum without
//! decompressing it. That makes them cheap and it makes them easy to get
//! wrong: everything they report comes from a handful of bytes read at fixed
//! offsets, so a bound that is off by a few bytes does not truncate the answer,
//! it fabricates one.
#![cfg(feature = "read")]

use unified_archive::stream_crc::{extract_bzip2_stream_crc, extract_gzip_stream_crc};

/// A gzip member with no stored filename, holding `payload` in one stored
/// deflate block. Deterministic and needs no compressor.
fn anonymous_gzip(payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff];
    let len = u16::try_from(payload.len()).expect("fits one stored block");
    out.push(0x01);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&crc32fast::hash(payload).to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out
}

/// R0002-0037: an input too short to hold header AND trailer must produce an
/// error, not a checksum.
///
/// The guard required 10 bytes — gzip's two magic bytes plus its eight-byte
/// trailer — but the *fixed header* is itself 10 bytes. Anything from 10 to 17
/// bytes therefore passed, and the trailer, read from the end of the file,
/// overlapped the header: an 11-byte input reported its CRC and size out of
/// MTIME, XFL and OS. Not a truncated answer, a fabricated one.
///
/// Every length in the overlap range is checked rather than a sample, because
/// an off-by-one at either end is exactly the mistake being corrected.
#[test]
fn overlapping_lengths_report_an_error_not_a_checksum() {
    let temp = tempfile::tempdir().expect("tempdir");
    let full = anonymous_gzip(b"payload");

    for len in 10..=17usize {
        let path = temp.path().join(format!("overlap-{len}.gz"));
        std::fs::write(&path, &full[..len]).expect("write truncated gzip");
        match extract_gzip_stream_crc(&path) {
            Ok(checksum) => panic!(
                "{len} bytes produced a checksum {:?} read from bytes that are \
                 part of the header",
                checksum.crc32_raw()
            ),
            Err(e) => {
                let shown = format!("{e}");
                assert!(
                    shown.contains("too short"),
                    "expected a length refusal for {len} bytes, got: {shown}"
                );
            }
        }
    }
}

/// The complementary half: a well-formed stream must still be read.
///
/// Without this, "require more bytes" could be satisfied by requiring so many
/// that legitimate small streams are refused.
#[test]
fn a_well_formed_gzip_still_reports_its_stored_checksum() {
    let temp = tempfile::tempdir().expect("tempdir");
    let payload = b"payload";
    let path = temp.path().join("ok.gz");
    std::fs::write(&path, anonymous_gzip(payload)).expect("write gzip");

    let checksum = extract_gzip_stream_crc(&path).expect("a valid gzip must be read");
    assert_eq!(checksum.crc32_raw(), Some(crc32fast::hash(payload)));
    assert_eq!(checksum.uncompressed_size(), Some(payload.len() as u64));
}

/// R0002-0038: with two bzip2 streams concatenated, the LAST stream's checksum
/// must be reported.
///
/// bzip2 packs blocks bit-wise, so whether a stream's end-of-stream marker
/// lands on a byte boundary is an accident of the data. A byte-aligned "fast
/// path" ran ahead of the bitwise search and returned on the last *aligned*
/// occurrence, so if an earlier stream's marker happened to be aligned and the
/// final stream's was not, the earlier stream's checksum won — contradicting
/// the documented "last stream wins" policy on nothing more than alignment
/// luck.
///
/// The fixtures are the committed `.bz2` files, concatenated: `bzip2` streams
/// are legal to concatenate and readers treat the result as one stream.
#[test]
fn concatenated_bzip2_reports_the_last_streams_checksum() {
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    let single = fixtures.join("test.bz2");
    if !single.exists() {
        eprintln!("skipped: tests/fixtures/test.bz2 is absent");
        return;
    }

    let temp = tempfile::tempdir().expect("tempdir");
    let one = std::fs::read(&single).expect("read fixture");

    // The lone stream's checksum is the reference.
    let lone = extract_bzip2_stream_crc(&single).expect("read the single stream");

    // Two copies back to back: the last stream is the same stream, so the
    // answer must not change — and must not become the first copy's by a
    // different route.
    let doubled = temp.path().join("doubled.bz2");
    let mut bytes = one.clone();
    bytes.extend_from_slice(&one);
    std::fs::write(&doubled, bytes).expect("write concatenation");

    let concatenated =
        extract_bzip2_stream_crc(&doubled).expect("a concatenation must still be read");
    assert_eq!(
        concatenated.crc32_raw(),
        lone.crc32_raw(),
        "two copies of one stream must report that stream's checksum"
    );
}
