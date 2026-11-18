//! The raw ZIP central-directory index must respect the listing budget
//! (review 0002, finding R0002-0010).
//!
//! Two different counts are involved, and the budget was only ever compared
//! against one of them.
//!
//! `zip.len()` is the `zip` crate's *addressable* entry count. Records sharing
//! a name collapse: an archive whose central directory holds 500 records all
//! named `dup.txt` reports **one** entry. `list_files_budgeted` compared that
//! number against the caller's budget, so such an archive sailed through any
//! budget at all.
//!
//! The duplicate scan that runs next (OI-0001-003, which exists so an
//! ambiguous archive is refused rather than silently half-extracted) walks the
//! central directory itself, and it retained every raw name and expanded them
//! into records with no ceiling of its own. So a small requested budget still
//! bought a large second metadata index — which is precisely what OI-0080-003
//! set out to bound.
//!
//! The archives here are assembled byte by byte: the `zip` crate's writer
//! cannot emit a central directory with colliding names, and that collision is
//! the entire point.
//!
//! The same builder also backs a check of the ambiguity refusal's own text,
//! which names each ambiguous entry by a short preview.
#![cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ExtractionOptions, security::ExtractionLimits};

const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const CD_SIGNATURE: u32 = 0x0201_4b50;
const EOCD_SIGNATURE: u32 = 0x0605_4b50;

/// A ZIP whose central directory holds `count` records that all carry `name`.
///
/// Every entry is stored and empty, so the file stays tiny however many
/// records it declares — which is the shape of the problem: cheap to author,
/// expensive to index.
fn colliding_name_zip(dir: &std::path::Path, count: usize, name: &[u8]) -> std::path::PathBuf {
    zip_with_record_names(dir, &format!("collide-{count}.zip"), &vec![name; count])
}

/// A ZIP with one stored, empty record per element of `names`, in order.
fn zip_with_record_names(
    dir: &std::path::Path,
    file_name: &str,
    names: &[&[u8]],
) -> std::path::PathBuf {
    let count = names.len();
    let mut local = Vec::new();
    let mut offsets = Vec::new();
    for name in names {
        offsets.push(local.len() as u32);
        local.extend_from_slice(&LOCAL_SIGNATURE.to_le_bytes());
        local.extend_from_slice(&[20, 0]); // version needed
        local.extend_from_slice(&[0, 0]); // flags
        local.extend_from_slice(&[0, 0]); // method: store
        local.extend_from_slice(&[0, 0, 0, 0]); // mtime + mdate
        local.extend_from_slice(&0u32.to_le_bytes()); // crc32 of nothing
        local.extend_from_slice(&0u32.to_le_bytes()); // compressed size
        local.extend_from_slice(&0u32.to_le_bytes()); // uncompressed size
        local.extend_from_slice(&(name.len() as u16).to_le_bytes());
        local.extend_from_slice(&[0, 0]); // extra length
        local.extend_from_slice(name);
    }

    let cd_offset = local.len() as u32;
    let mut cd = Vec::new();
    for (offset, name) in offsets.iter().zip(names) {
        cd.extend_from_slice(&CD_SIGNATURE.to_le_bytes());
        cd.extend_from_slice(&[20, 0]); // version made by
        cd.extend_from_slice(&[20, 0]); // version needed
        cd.extend_from_slice(&[0, 0]); // flags
        cd.extend_from_slice(&[0, 0]); // method
        cd.extend_from_slice(&[0, 0, 0, 0]); // mtime + mdate
        cd.extend_from_slice(&0u32.to_le_bytes()); // crc32
        cd.extend_from_slice(&0u32.to_le_bytes()); // compressed size
        cd.extend_from_slice(&0u32.to_le_bytes()); // uncompressed size
        cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&[0, 0]); // extra length
        cd.extend_from_slice(&[0, 0]); // comment length
        cd.extend_from_slice(&[0, 0]); // disk number start
        cd.extend_from_slice(&[0, 0]); // internal attributes
        cd.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        cd.extend_from_slice(&offset.to_le_bytes());
        cd.extend_from_slice(name);
    }

    let cd_size = cd.len() as u32;
    let mut out = local;
    out.extend_from_slice(&cd);
    out.extend_from_slice(&EOCD_SIGNATURE.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]); // this disk / cd start disk
    out.extend_from_slice(&(count as u16).to_le_bytes()); // records on this disk
    out.extend_from_slice(&(count as u16).to_le_bytes()); // records total
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&[0, 0]); // archive comment length

    let path = dir.join(file_name);
    std::fs::write(&path, out).expect("write zip");
    path
}

fn limited_to(dest: &std::path::Path, entries: u64) -> ExtractionOptions {
    ExtractionOptions::new(dest)
        .with_limits(ExtractionLimits::builder().max_entry_count(entries).build())
}

/// The premise: many raw records, one addressable entry.
///
/// If the `zip` crate ever stopped collapsing colliding names, the budget
/// would be compared against the real record count and the rest of this file
/// would be testing nothing.
#[test]
fn many_colliding_records_report_as_one_entry() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = colliding_name_zip(temp.path(), 500, b"dup.txt");

    let archive = Archive::open(&path).expect("open");
    let listed = archive.list_files().expect("list");
    assert_eq!(
        listed.len(),
        1,
        "500 records sharing a name must collapse to one addressable entry, \
         otherwise the listing budget would already have seen all 500"
    );
}

/// R0002-0010: the raw scan must refuse an over-budget record count.
///
/// A fresh handle matters. The raw index is cached per `Archive` and the
/// budget applies to the first materialization, so a prior unbudgeted
/// `list_files` on the same handle would have already built it — which is what
/// makes this assertion about the budget rather than about the cache.
#[test]
fn an_over_budget_raw_record_count_is_refused() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = colliding_name_zip(temp.path(), 500, b"dup.txt");

    let archive = Archive::open(&path).expect("open");
    let dest = temp.path().join("out");
    let err = archive
        .extract_all(limited_to(&dest, 10))
        .expect_err("500 raw records under a 10-entry budget must be refused");

    let shown = format!("{err}");
    assert!(
        shown.contains("parsed more than 10"),
        "expected the parse-time budget refusal, got: {shown}"
    );
}

/// The complementary half: a duplicate-bearing archive that fits the budget
/// must still be refused for *ambiguity*, with its own diagnostic.
///
/// This is what stops the fix from being satisfied by refusing every archive
/// with duplicates, or by turning the ambiguity refusal into a budget error
/// and losing the explanation that tells a caller what is actually wrong with
/// their archive.
#[test]
fn a_within_budget_duplicate_archive_still_gets_the_ambiguity_refusal() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = colliding_name_zip(temp.path(), 3, b"dup.txt");

    let archive = Archive::open(&path).expect("open");
    let dest = temp.path().join("out");
    let err = archive
        .extract_all(limited_to(&dest, 10))
        .expect_err("an ambiguous central directory must be refused");

    let shown = format!("{err}");
    assert!(
        shown.contains("ambiguous ZIP central directory"),
        "expected the ambiguity refusal, got: {shown}"
    );
    assert!(
        !shown.contains("parsed more than"),
        "3 records are within a 10-entry budget; the budget must not fire: {shown}"
    );
}

/// The ambiguity refusal names each ambiguous entry by a short preview, so its
/// text stays small whatever length the names have.
///
/// Nine names of the longest length a record can store, each carried twice:
/// eight are shown cut, with their full length, and the ninth is counted. The
/// integrity walk is the operation refused here because it reads no
/// destination: extraction checks the destination for each entry path first.
#[test]
#[cfg(feature = "integrity")]
fn the_ambiguity_refusal_shows_a_short_preview_of_each_name() {
    const NAME_LEN: usize = u16::MAX as usize;
    let names: Vec<Vec<u8>> = (b'a'..=b'i').map(|c| vec![c; NAME_LEN]).collect();
    let records: Vec<&[u8]> = names
        .iter()
        .flat_map(|name| [name.as_slice(), name.as_slice()])
        .collect();
    let temp = tempfile::tempdir().expect("tempdir");
    let path = zip_with_record_names(temp.path(), "long-names.zip", &records);

    let archive = Archive::open(&path).expect("open");
    let err = archive
        .validate_integrity()
        .expect_err("an ambiguous central directory must be refused");
    let reason = match err {
        unified_archive::ArchiveError::OperationBlocked { reason, .. } => reason,
        other => panic!("expected the ambiguity refusal, got: {other:?}"),
    };

    assert!(
        reason.len() < 2048,
        "{} bytes: the refusal must stay small",
        reason.len()
    );
    assert!(
        reason.contains("18 raw record(s) resolve to 9 addressable entry/entries"),
        "the record counts are kept: {reason}"
    );
    assert!(
        reason.contains(" (and 1 more)"),
        "the names past the cap are counted: {reason}"
    );
    for letter in b'a'..=b'h' {
        let preview = format!(
            "{}\u{2026} ({NAME_LEN} chars)",
            char::from(letter).to_string().repeat(64)
        );
        assert!(
            reason.contains(&preview),
            "name '{}' is shown cut, with its length: {reason}",
            char::from(letter)
        );
    }
    assert!(
        !reason.contains("iiii"),
        "only the first eight names are shown: {reason}"
    );
}

/// An ordinary archive with distinct names must be unaffected by the new
/// ceiling — it is a cap on a pathological shape, not a new limit on
/// legitimate archives.
#[test]
fn distinct_names_within_budget_are_unaffected() {
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("ordinary.zip");

    {
        let mut archive = Archive::create(
            &path,
            unified_archive::CompressionOptions::try_new(unified_archive::ArchiveFormat::Zip)
                .expect("ZIP is creatable"),
        )
        .expect("create");
        for i in 0..5 {
            archive
                .add_file_from_data(&format!("file{i}.txt"), b"x")
                .expect("add");
        }
        archive.finish().expect("finish");
    }

    let archive = Archive::open(&path).expect("open");
    let dest = temp.path().join("out");
    archive
        .extract_all(limited_to(&dest, 10))
        .expect("5 distinct entries under a 10-entry budget must extract");
    for i in 0..5 {
        assert!(
            dest.join(format!("file{i}.txt")).exists(),
            "file{i}.txt missing"
        );
    }
}
