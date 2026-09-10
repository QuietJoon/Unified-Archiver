//! Hostile-input regression cover for the 7z backend (review 0002).
//!
//! Both cases here were live defects at HEAD `acc9027` and are closed by the
//! `sevenz-rust2` 0.19.3 -> 0.22.2 upgrade. They are asserted through
//! `unified_archive::Archive`, not through the dependency, because the defect
//! the review named is that the failures escaped *our* `Result`-returning API:
//! a caller had nothing to match on, and under a `panic = "abort"` profile
//! could not even install `catch_unwind`.
//!
//! * R0002-0008 — an LZMA coder declaring a properties field shorter than five
//!   bytes made 0.19.3 slice `properties[1..5]` out of bounds and panic.
//!   Upstream moved the length guard ahead of the slice in 0.21.3.
//! * ticket f8c4b2c9 — a damaged LZMA2 region made `validate_integrity` hang
//!   indefinitely (measured: exit 124 after 300 s on unmodified HEAD). Fixed by
//!   `lzma-rust2` 0.15.1 -> 0.20.1, which rides along with the upgrade.
//!   Attribution was measured, not assumed: reverting the one-thread clamp and
//!   keeping only the upgrade still completes in 0.06 s.
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use std::io::Write as _;

// ── R0002-0008: crafted short-properties LZMA coder ──────────────────────────
//
// The byte sequence is upstream's own
// `tests/security_tests.rs::lzma_coder_with_short_properties_is_rejected`
// fixture, reused deliberately: it is the exact shape upstream added its guard
// for, so this test tracks the guard rather than a shape we guessed at.
//
// Header CRC32s have to be recomputed for a hand-built archive or the reader
// rejects it before reaching the coder — which would make the test pass for
// the wrong reason.

const SEVEN_Z_SIGNATURE: [u8; 6] = [b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C];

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

fn crc32(bytes: &[u8]) -> u32 {
    crc32fast::hash(bytes)
}

/// Wrap `next_header` in a signature header whose CRCs describe it truthfully.
fn raw_7z_exact(next_header: &[u8]) -> Vec<u8> {
    let mut start = [0u8; 20];
    start[0..8].copy_from_slice(&0u64.to_le_bytes()); // next_header_offset
    start[8..16].copy_from_slice(&(next_header.len() as u64).to_le_bytes());
    start[16..20].copy_from_slice(&crc32(next_header).to_le_bytes());
    let start_crc = crc32(&start);

    let mut out = Vec::new();
    out.extend_from_slice(&SEVEN_Z_SIGNATURE);
    out.extend_from_slice(&[0x00, 0x04]); // format version major.minor
    out.extend_from_slice(&start_crc.to_le_bytes());
    out.extend_from_slice(&start);
    out.extend_from_slice(next_header);
    out
}

/// A plain (uncompressed) table of contents declaring one LZMA coder whose
/// properties field is two bytes long. `get_lzma_dic_size` needs five.
fn short_lzma_properties_archive() -> Vec<u8> {
    let next_header: &[u8] = &[
        K_HEADER,
        K_MAIN_STREAMS_INFO,
        K_PACK_INFO,
        0x00, // pack_pos
        0x01, // num_pack_streams
        K_SIZE,
        0x01, // pack_sizes[0] = 1
        K_END,
        K_UNPACK_INFO,
        K_FOLDER,
        0x01, // num_blocks
        0x00, // external
        0x01, // num_coders
        0x23, // coder flags: id_size = 3, simple, has_attributes
        0x03,
        0x01,
        0x01, // coder id = LZMA
        0x02, // properties_size = 2 — too short
        0x00,
        0x00, // the two property bytes
        K_CODERS_UNPACK_SIZE,
        0x05, // unpack_sizes[0] = 5
        K_END,
        K_SUB_STREAMS_INFO,
        K_END,
        K_END, // streams_info end
        K_FILES_INFO,
        0x01,  // num_files = 1
        K_END, // files_info props end
        K_END, // header end
    ];
    raw_7z_exact(next_header)
}

/// The archive must be refused through `Result`, at whatever stage notices.
///
/// The assertion is deliberately "does not panic and does not hang", not "fails
/// with a specific error": upstream is free to reject this during parse or
/// during decode, and its own test tolerates either. Pinning the stage here
/// would make a legitimate upstream change look like a regression.
///
/// Note this drives a *decode* path. On a plain-`kHeader` archive like this one
/// no decoder is built during `open`/`list_files`, so asserting on listing
/// alone would pass even against the unfixed 0.19.3.
#[test]
fn short_lzma_properties_are_refused_not_panicked() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("short_lzma_props.7z");
    std::fs::write(&path, short_lzma_properties_archive()).expect("write fixture");

    // Every stage is allowed to fail; none is allowed to panic.
    let Ok(archive) = unified_archive::Archive::open(&path) else {
        return; // refused at open — acceptable
    };
    let Ok(entries) = archive.list_files() else {
        return; // refused at listing — acceptable
    };
    for entry in entries.iter() {
        // This is the call that reached the out-of-bounds slice in 0.19.3.
        let _ = archive.extract_to_memory(entry.path());
    }
    // `validate_integrity` lives behind the `integrity` feature; the panic this
    // test guards is reached through extraction regardless.
    #[cfg(feature = "integrity")]
    let _ = archive.validate_integrity();
}

// ── ticket f8c4b2c9: damaged LZMA2 region ────────────────────────────────────

/// Two 40 KB LZMA2 entries, then 64 bytes XOR-flipped at offset 32 + 64 — the
/// recipe recorded in ticket f8c4b2c9.
fn corrupt_lzma2_archive(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("corrupt_lzma2.7z");
    {
        let mut writer = sevenz_rust2::ArchiveWriter::create(&path).expect("create 7z");
        writer.set_content_methods(vec![sevenz_rust2::EncoderMethod::LZMA2.into()]);
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("a.txt"),
                Some(&vec![b'A'; 40_000][..]),
            )
            .expect("push a.txt");
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("b.txt"),
                Some(&vec![b'B'; 40_000][..]),
            )
            .expect("push b.txt");
        writer.finish().expect("finish 7z");
    }

    let mut bytes = std::fs::read(&path).expect("read fixture");
    for i in 0..64usize {
        let offset = 32 + 64 + i;
        if offset < bytes.len() {
            bytes[offset] ^= 0xFF;
        }
    }
    let mut file = std::fs::File::create(&path).expect("rewrite fixture");
    file.write_all(&bytes).expect("write corruption");
    path
}

/// `validate_integrity` must TERMINATE on a damaged LZMA2 region.
///
/// There is no timeout assertion here on purpose — a hang cannot be caught from
/// inside the same thread it hangs in, so an in-process deadline would need a
/// watchdog thread and would then be a flaky wall-clock test. What guards the
/// regression is the release gate's own per-lane runtime: before the upgrade
/// this test did not finish at all (exit 124 at 300 s); it now completes in
/// 0.08 s, so a reintroduction shows up as a lane that never returns.
#[test]
fn corrupt_lzma2_integrity_terminates() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = corrupt_lzma2_archive(temp.path());

    let archive = unified_archive::Archive::open(&path).expect("a damaged region still opens");
    let entries = archive
        .list_files()
        .expect("the table of contents is intact");
    assert_eq!(entries.len(), 2, "both members are listed");

    // The point of the test is that this returns at all. The verdict itself is
    // not asserted: which member a given decoder blames for a mid-stream
    // corruption is not a contract this crate makes.
    #[cfg(feature = "integrity")]
    let _ = archive.validate_integrity();
    // Without `integrity`, drive the same decode path through extraction so the
    // test still exercises what it exists to guard.
    #[cfg(not(feature = "integrity"))]
    for entry in entries.iter() {
        let _ = archive.extract_to_memory(entry.path());
    }
}
