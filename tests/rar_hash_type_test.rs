//! RAR file-hash provenance (review 0002, finding R0002-0003).
//!
//! The UnRAR SDK keeps a RAR5 entry's checksum and its BLAKE2 digest in one
//! union — `hash.hpp`: `union { uint CRC32; byte Digest[SHA256_DIGEST_SIZE]; }`
//! — and the vendored producer assigns `D->FileCRC = hd->FileHash.CRC32`
//! *before* it switches on `hd->FileHash.Type`. So for a BLAKE2 entry that
//! field aliases the first four bytes of the digest, and for `HASH_NONE` it is
//! whatever `HashValue::Init` left there (`hash.cpp` zeroes it only for
//! RAR14/CRC32).
//!
//! Publishing it regardless produced a number that looks like a checksum, is
//! not one, and cannot be told apart downstream. `crc32 == None` is already the
//! crate's "no checksum available" signal — `inspection.rs` routes those
//! entries through `entry_crc32_for_digest`, which computes a real digest from
//! the decoded bytes — so a fictitious value silently defeated that path.
//!
//! Measured on `test_blake2.rar`: before the fix the single entry reported
//! `crc32 = Some(776225897)` (0x2E44D5A9, the leading digest bytes); it now
//! reports `None`.
#![cfg(feature = "rar-support")]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, EntryType};

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// A BLAKE2-hashed RAR5 entry must report no CRC32 at all.
///
/// This is the test the whole finding turns on, and nothing else in the tree
/// covers it: every other committed `.rar` uses the default CRC32 hash, so the
/// bug was invisible to the entire suite. The fixture comes from
/// `scripts/generate-rar-fixtures.sh` (`rar a -htb`), never from the build —
/// RAR creation is not a build dependency.
#[test]
fn blake2_rar_entries_report_no_crc32() {
    let archive = Archive::open(fixture("test_blake2.rar")).expect("open BLAKE2 RAR");
    let entries = archive.list_files().expect("list BLAKE2 RAR");

    let files: Vec<_> = entries
        .iter()
        .filter(|e| e.entry_type() == EntryType::File)
        .collect();
    assert!(!files.is_empty(), "fixture must carry at least one file");

    for entry in files {
        assert_eq!(
            entry.crc32(),
            None,
            "entry '{}' is BLAKE2-hashed, so its CRC32 field aliases digest \
             bytes; publishing it would hand the caller a fictitious checksum",
            entry.path()
        );
    }
}

/// The complementary half: a genuine CRC32 entry still publishes its checksum.
///
/// Without this, the fix above could be "satisfied" by dropping every RAR
/// CRC32, which would be a worse bug than the one being fixed — it would push
/// every RAR entry onto the recompute path and lose real checksum coverage.
#[test]
fn crc32_rar_entries_still_report_their_checksum() {
    let archive = Archive::open(fixture("test.rar")).expect("open CRC32 RAR");
    let entries = archive.list_files().expect("list CRC32 RAR");

    let files: Vec<_> = entries
        .iter()
        .filter(|e| e.entry_type() == EntryType::File)
        .collect();
    assert!(!files.is_empty(), "fixture must carry at least one file");

    for entry in files {
        assert!(
            entry.crc32().is_some(),
            "entry '{}' is CRC32-hashed and must keep publishing its checksum \
             — the discriminator is the hash type, never the value (AD-0012 \
             keeps a genuine zero CRC valid)",
            entry.path()
        );
    }
}
