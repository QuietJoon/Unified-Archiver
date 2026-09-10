//! Naming of libarchive's raw single-entry pseudo-member (review 0002,
//! findings R0002-0033 and R0002-0034).
//!
//! For a standalone `.gz`/`.bz2`/`.xz` payload libarchive bids its *raw*
//! format and reports one synthetic member called `data`. This crate remaps
//! that to the archive's file stem so `payload.gz` lists as `payload`. The
//! remap was reached on two wrong inputs: the wrong *test* (an extension,
//! rather than the format libarchive actually bid) and the wrong *path* (the
//! staging tempfile, rather than the file the caller named).
// These tests build their own archives and open one at an offset, so they need
// the write and SFX surfaces as well as the libarchive backend. Without the
// gate they fail to COMPILE in a read-only profile, which is a build break
// rather than a test result.
#![cfg(all(feature = "libarchive", feature = "create", feature = "sfx"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ArchiveFormat, CompressionOptions};

/// A gzip member carrying NO stored filename, holding `payload` uncompressed.
///
/// The committed `test.gz` fixture stores its original filename in the gzip
/// header, so libarchive reports that name and the synthetic `data` member —
/// the only thing the remap touches — never appears. An anonymous member is
/// the case under test, and `Archive::create` cannot write a bare gzip stream,
/// so the bytes are assembled here.
///
/// A single stored (BTYPE=00) deflate block keeps it deterministic and needs
/// no compressor: header, one final stored block, CRC32 and length.
fn anonymous_gzip(payload: &[u8]) -> Vec<u8> {
    let mut out = vec![
        0x1f, 0x8b, // magic
        0x08, // CM = deflate
        0x00, // FLG = 0 — no FNAME, which is the point
        0x00, 0x00, 0x00, 0x00, // MTIME
        0x00, // XFL
        0xff, // OS = unknown
    ];
    let len = u16::try_from(payload.len()).expect("test payload fits one stored block");
    out.push(0x01); // BFINAL = 1, BTYPE = 00 (stored)
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&crc32fast::hash(payload).to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out
}

/// The baseline the remap exists for: a genuine raw payload is named from its
/// stem, not left as `data`.
#[test]
fn a_genuine_raw_payload_is_named_from_its_stem() {
    let temp = tempfile::tempdir().expect("tempdir");
    // The committed raw-gzip fixture, copied under the name being tested:
    // `Archive::create` cannot write a bare gzip stream, and the name is the
    // whole subject here.
    let path = temp.path().join("payload.gz");
    std::fs::write(&path, anonymous_gzip(b"raw bytes")).expect("write the gzip");

    let listed: Vec<String> = Archive::open(&path)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(
        listed,
        vec!["payload"],
        "a raw payload's synthetic 'data' member must take the file stem"
    );
}

/// R0002-0033: a real TAR whose filename merely ends in `.gz` must keep its
/// own member names.
///
/// The remap tested the pathname extension alone, so a TAR or ZIP stored under
/// a `.gz` name passed it, and any member literally called `data` was renamed
/// to the file's stem. Renaming a valid archive on disk changed its listed
/// internal namespace — and detection everywhere else in this crate is
/// magic-based, so the suffix test was inconsistent with it too.
///
/// The member is named `data` deliberately: that is the only name the remap
/// touches, so anything else would pass whether or not the fix is present.
#[test]
fn a_tar_misnamed_with_a_gz_suffix_keeps_its_data_member() {
    let temp = tempfile::tempdir().expect("tempdir");
    let real = temp.path().join("real.tar");
    {
        let mut archive = Archive::create(
            &real,
            CompressionOptions::try_new(ArchiveFormat::Tar).expect("TAR is creatable"),
        )
        .expect("create");
        archive
            .add_file_from_data("data", b"a member genuinely called data")
            .expect("add");
        archive
            .add_file_from_data("other.txt", b"sibling")
            .expect("add");
        archive.finish().expect("finish");
    }

    // Same bytes, misleading name. libarchive bids TAR from the magic; only
    // the extension says otherwise.
    let misnamed = temp.path().join("sample.gz");
    std::fs::copy(&real, &misnamed).expect("copy under a misleading name");

    let listed: Vec<String> = Archive::open(&misnamed)
        .expect("open")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert!(
        listed.iter().any(|p| p == "data"),
        "the TAR's own 'data' member was renamed by the file's extension; \
         got {listed:?}"
    );
    assert!(
        !listed.iter().any(|p| p == "sample"),
        "no member should have been named after the file stem: {listed:?}"
    );

    // And it is still addressable under its real name.
    assert_eq!(
        Archive::open(&misnamed)
            .expect("open")
            .extract_to_memory("data")
            .expect("the member must be reachable by the name it lists under"),
        b"a member genuinely called data"
    );
}

/// R0002-0034: a staged payload must be named from the file the caller opened,
/// not from the tempfile it was copied into.
///
/// An SFX or offset-opened payload is staged to a randomly-suffixed tempfile
/// and the backend reads that. The facade restored its own `path` afterwards,
/// but the remap had already run against the backing path, so a raw payload
/// with no stored filename inherited the random staging stem — the same input
/// listed under a different name on every open.
///
/// Two opens of the same file are compared, because the defect is precisely
/// that the answer was not stable.
#[test]
fn a_staged_raw_payload_is_named_stably() {
    let temp = tempfile::tempdir().expect("tempdir");

    // A raw gzip payload preceded by a stub, opened at the payload offset.
    let stub = vec![0u8; 4096];
    let combined = temp.path().join("bundle.gz");
    let mut bytes = stub.clone();
    bytes.extend_from_slice(&anonymous_gzip(b"staged bytes"));
    std::fs::write(&combined, bytes).expect("write bundle");

    let first: Vec<String> = Archive::open_at_offset(&combined, stub.len() as u64)
        .expect("open at offset")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    let second: Vec<String> = Archive::open_at_offset(&combined, stub.len() as u64)
        .expect("open at offset again")
        .list_files()
        .expect("list")
        .iter()
        .map(|e| e.path().to_string())
        .collect();

    assert_eq!(
        first, second,
        "the same payload listed under different names on two opens — the \
         staging tempfile's random stem was naming the entry"
    );
    assert_eq!(
        first,
        vec!["bundle"],
        "a staged raw payload must be named from the file the caller opened"
    );
}
