//! `ReadArchive::consumed_volumes()` — the volume files an archive actually
//! read, as opposed to the files its name suggests (ticgit `f8a4c499`, the
//! AdvancedDeduplicator request it calls U1).
//!
//! # Why the name report is not enough
//!
//! `volume_set_report()` groups sibling files by name pattern and never reads
//! the archive's own structure. Today's backup is `backup.part1..3.rar`; a
//! `backup.part4.rar` and `backup.part5.rar` left over from an older five-volume
//! run make the name report call all five a complete set — while UnRAR stops at
//! the volume whose end header carries no next-volume flag, so the listing
//! describes volumes 1-3 only. A caller that moved or deleted the set as a unit
//! would destroy two files nobody read. A 7z `.001` chain has the same shape: the
//! reader reaches the end header from the start header, so a trailing `.005`
//! contributes nothing. And the opposite error exists too: a healthy single
//! `x.part1.rar` beside a stray `x.part3.rar` reports `Incomplete` by name.
//!
//! # The oracle every test here uses
//!
//! The fixtures' own construction, documented in `tests/fixtures/README.md`:
//! `test_multivol.part1..3.rar` is a three-volume set written with
//! `rar a -m0 -v20k`, so volume 3 is the last one; `test_split.7z.001..004` is a
//! four-volume byte split of `test_split_whole.7z` written with `7zz a -v64k`, so
//! the four parts together are exactly the archive. Strays are other fixture
//! volumes copied in under a name that continues the set, which is precisely
//! what an older run leaves behind. `test_multivol_boundary.part1..2.rar` holds
//! two whole files, the first exactly filling volume 1; the tests below derive
//! from it the shape that makes UnRAR change volume at an end-of-archive header
//! (see [`stage_boundary_set`]).
//!
//! # The two answers before a listing
//!
//! `consumed_volumes()` is empty until a listing has succeeded — "not known
//! yet" — and never empty after one. Every test that looks before listing, or
//! after a failed listing, pins that.

#![cfg(feature = "v2-api")]

#[path = "common/mod.rs"]
mod common;

use std::fs;
use std::path::{Path, PathBuf};

use unified_archive::ArchiveError;
use unified_archive::v2::ReadArchive;

/// Copy `fixture -> staged name` pairs into `dir`; return the staged paths in
/// the order given.
fn stage(dir: &Path, pairs: &[(&str, &str)]) -> Vec<PathBuf> {
    pairs
        .iter()
        .map(|(fixture, staged)| {
            let to = dir.join(staged);
            fs::copy(common::fixture(fixture), &to)
                .unwrap_or_else(|e| panic!("staging {fixture} as {staged}: {e}"));
            to
        })
        .collect()
}

/// `test_multivol.part1..3.rar` staged as `backup.part1..3.rar`.
#[cfg(feature = "rar-support")]
const RAR_SET: [(&str, &str); 3] = [
    ("test_multivol.part1.rar", "backup.part1.rar"),
    ("test_multivol.part2.rar", "backup.part2.rar"),
    ("test_multivol.part3.rar", "backup.part3.rar"),
];

/// `test_split.7z.001..004` staged as `backup.7z.001..004`.
#[cfg(feature = "sevenzip")]
const SEVENZ_SET: [(&str, &str); 4] = [
    ("test_split.7z.001", "backup.7z.001"),
    ("test_split.7z.002", "backup.7z.002"),
    ("test_split.7z.003", "backup.7z.003"),
    ("test_split.7z.004", "backup.7z.004"),
];

/// The `volume` of a [`ArchiveError::MissingVolume`], or a panic naming what
/// came instead.
fn missing_volume_of(err: ArchiveError) -> Option<PathBuf> {
    match err {
        ArchiveError::MissingVolume { volume, .. } => volume,
        other => panic!("expected ArchiveError::MissingVolume, got {other:?}"),
    }
}

/// The entry names and sizes a listing reports, sorted — the comparison the
/// unsplit control archive makes possible.
#[cfg(feature = "sevenzip")]
fn listing_of(archive: &ReadArchive) -> Vec<(String, Option<u64>)> {
    let mut entries: Vec<(String, Option<u64>)> = archive
        .list_files()
        .expect("list")
        .iter()
        .map(|e| (e.path().to_string(), e.size()))
        .collect();
    entries.sort();
    entries
}

// ---------------------------------------------------------------------------
// RAR: the volumes UnRAR reported opening.
// ---------------------------------------------------------------------------

/// The three-volume set reports all three, open member first, in the order
/// UnRAR opened them — and only after the listing walk that opens them.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn consumed_volumes_lists_the_volumes_unrar_opened() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &RAR_SET);

    let archive = ReadArchive::open(&parts[0]).expect("open volume 1");
    assert!(
        archive.consumed_volumes().is_empty(),
        "before the listing walk the answer is not known, and says so"
    );

    let entries = archive.list_files().expect("list the complete set");
    assert_eq!(entries.len(), 1, "one file split across three volumes");
    assert_eq!(
        archive.consumed_volumes(),
        parts,
        "after listing, every volume UnRAR opened, open member first"
    );

    // Repeat-safe: the answer is memoised with the listing, not re-derived.
    let _ = archive.list_files().expect("list again");
    assert_eq!(archive.consumed_volumes(), parts);

    common::cleanup(&dir);
}

/// A set opened at a middle volume reads forward from it: the open member is
/// the volume the caller named, and the volume before it was never read.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_set_opened_at_a_middle_volume_consumes_from_that_volume_on() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &RAR_SET);

    let archive = ReadArchive::open(&parts[1]).expect("open volume 2");
    archive.list_files().expect("list from volume 2");
    assert_eq!(archive.consumed_volumes(), parts[1..].to_vec());

    common::cleanup(&dir);
}

/// A RAR set missing its middle volume is an error, and the error names the
/// volume UnRAR asked for — by path, not only by a pointer at another call.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_set_missing_its_middle_volume_names_the_volume_unrar_asked_for() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &[RAR_SET[0], RAR_SET[2]]);
    let missing = dir.join("backup.part2.rar");

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 still opens");
    let err = archive
        .list_files()
        .expect_err("a set missing volume 2 must not list");
    let text = err.to_string();
    assert!(
        text.contains(&format!("missing volume `{}`", missing.display())),
        "the text keeps the marker callers matched before the variant: {text}"
    );
    assert_eq!(
        missing_volume_of(err),
        Some(missing),
        "the typed error names the volume UnRAR asked for"
    );
    assert!(
        archive.consumed_volumes().is_empty(),
        "a listing that failed completes nothing"
    );

    common::cleanup(&dir);
}

/// The last volume missing: by name the two that are left are a complete
/// set — no naming scheme records a total — and only UnRAR, reaching the
/// next-volume flag at the end of volume 2, knows a third is needed.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_set_missing_its_last_volume_names_it() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &RAR_SET[..2]);
    let missing = dir.join("backup.part3.rar");

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 opens");
    assert!(
        archive
            .volume_set_report()
            .expect("name report")
            .is_complete(),
        "by name, two contiguous volumes are a complete set"
    );
    let err = archive
        .list_files()
        .expect_err("a set truncated at its tail must not list");
    assert_eq!(missing_volume_of(err), Some(missing));
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// A volume that disappears after the listing is met again by the integrity
/// test, which reads every byte across the set — and is named there too.
#[cfg(all(feature = "rar-support", feature = "integrity"))]
#[test]
#[serial_test::file_serial(rar)]
fn an_integrity_test_names_a_volume_gone_since_the_listing() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &RAR_SET);

    let archive = ReadArchive::open(&parts[0]).expect("open volume 1");
    archive.list_files().expect("list the complete set");
    fs::remove_file(&parts[2]).expect("remove volume 3");
    let err = archive
        .validate_integrity()
        .expect_err("the payload's last part is gone");
    assert_eq!(missing_volume_of(err), Some(parts[2].clone()));

    common::cleanup(&dir);
}

/// `validate()` runs the same memoised parse as `list_files()`, so it
/// completes the consumed list too — in both formats.
#[cfg(all(feature = "rar-support", feature = "sevenzip"))]
#[test]
#[serial_test::file_serial(rar)]
fn validate_completes_the_consumed_list_too() {
    let dir = common::temp_test_dir();

    let rar = stage(&dir, &RAR_SET);
    let archive = ReadArchive::open(&rar[0]).expect("open RAR volume 1");
    archive.validate().expect("validate the RAR set");
    assert_eq!(archive.consumed_volumes(), rar);

    let sevenz = stage(&dir, &SEVENZ_SET);
    let archive = ReadArchive::open(&sevenz[0]).expect("open 7z volume 1");
    archive.validate().expect("validate the 7z set");
    assert_eq!(archive.consumed_volumes(), sevenz);

    common::cleanup(&dir);
}

/// One RAR5 block of a volume, located by walking the block headers.
#[cfg(feature = "rar-support")]
struct Rar5Block {
    start: usize,
    end: usize,
    kind: u64,
    flags: u64,
    flags_at: usize,
    header_from: usize,
    header_end: usize,
    data_len: u64,
}

/// RAR5's variable-length integer at `*at`, advancing past it.
#[cfg(feature = "rar-support")]
fn rar5_vint(bytes: &[u8], at: &mut usize) -> u64 {
    let mut value = 0u64;
    let mut shift = 0;
    loop {
        let byte = bytes[*at];
        *at += 1;
        value |= u64::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return value;
        }
        shift += 7;
    }
}

/// The blocks of one RAR5 volume, from the main header to the end-of-archive
/// header inclusive (rar pads a volume to its `-v` size past that point).
///
/// Layout per the RAR 5.0 format: header CRC32 (4), header size (vint),
/// then the header — type (vint), flags (vint), extra-area size (vint, when
/// flag `0x01`), data size (vint, when flag `0x02`), … — then the data.
#[cfg(feature = "rar-support")]
fn rar5_blocks(bytes: &[u8]) -> Vec<Rar5Block> {
    assert_eq!(&bytes[..8], b"Rar!\x1a\x07\x01\x00", "a RAR5 volume");
    let mut blocks = Vec::new();
    let mut at = 8;
    loop {
        let start = at;
        let mut cursor = at + 4;
        let header_from = cursor;
        let header_len = rar5_vint(bytes, &mut cursor);
        let header_start = cursor;
        let kind = rar5_vint(bytes, &mut cursor);
        let flags_at = cursor;
        let flags = rar5_vint(bytes, &mut cursor);
        if flags & 0x01 != 0 {
            rar5_vint(bytes, &mut cursor);
        }
        let data_len = if flags & 0x02 != 0 {
            rar5_vint(bytes, &mut cursor)
        } else {
            0
        };
        let header_end = header_start + header_len as usize;
        let end = header_end + data_len as usize;
        blocks.push(Rar5Block {
            start,
            end,
            kind,
            flags,
            flags_at,
            header_from,
            header_end,
            data_len,
        });
        if kind == 5 {
            return blocks;
        }
        at = end;
    }
}

/// Stage `test_multivol_boundary` reshaped so that UnRAR changes volume at
/// an end-of-archive header — `RARReadHeaderEx`'s `HEAD_ENDARC` branch, the
/// SDK's second volume-change site — instead of while skipping a split
/// entry. Returns the two staged volume paths.
///
/// As rar 7 writes it, volume 1 holds all of `first.bin` and then a
/// zero-length header for `second.bin` flagged split-after; volume 2 holds all
/// of `second.bin` under a header flagged split-before. rar 7 cannot write the
/// boundary without that stub, so it is made here: the stub block is removed
/// from volume 1, which then ends in its end-of-archive header with the
/// next-volume flag still set, and volume 2's header loses split-before (its
/// data was always the whole file) with its CRC refreshed. `unrar t` accepts
/// the result. The oracle is this construction: two whole files, one per
/// volume, and a volume change between them.
#[cfg(feature = "rar-support")]
fn stage_boundary_set(dir: &Path) -> (PathBuf, PathBuf) {
    const SPLIT_BEFORE: u64 = 0x08;
    const SPLIT_AFTER: u64 = 0x10;
    const FILE: u64 = 2;
    const END_OF_ARCHIVE: u64 = 5;

    let mut first = fs::read(common::fixture("test_multivol_boundary.part1.rar")).expect("read");
    let stubs: Vec<(usize, usize)> = rar5_blocks(&first)
        .iter()
        .filter(|b| b.kind == FILE && b.flags & SPLIT_AFTER != 0 && b.data_len == 0)
        .map(|b| (b.start, b.end))
        .collect();
    assert_eq!(
        stubs.len(),
        1,
        "volume 1 must end with one zero-length split-after stub; the fixture changed shape"
    );
    first.drain(stubs[0].0..stubs[0].1);
    let reshaped = rar5_blocks(&first);
    assert!(
        reshaped
            .iter()
            .all(|b| b.kind != FILE || b.flags & (SPLIT_AFTER | SPLIT_BEFORE) == 0),
        "volume 1 now holds whole files only"
    );
    assert_eq!(reshaped.last().map(|b| b.kind), Some(END_OF_ARCHIVE));

    let mut second = fs::read(common::fixture("test_multivol_boundary.part2.rar")).expect("read");
    let header = rar5_blocks(&second)
        .into_iter()
        .find(|b| b.kind == FILE)
        .expect("volume 2 holds a file header");
    assert_ne!(header.flags & SPLIT_BEFORE, 0, "the fixture changed shape");
    assert!(second[header.flags_at] < 0x80, "a one-byte flags vint");
    second[header.flags_at] &= !(SPLIT_BEFORE as u8);
    let crc = crc32fast::hash(&second[header.header_from..header.header_end]);
    second[header.start..header.start + 4].copy_from_slice(&crc.to_le_bytes());

    let part1 = dir.join("edge.part1.rar");
    let part2 = dir.join("edge.part2.rar");
    fs::write(&part1, first).expect("write volume 1");
    fs::write(&part2, second).expect("write volume 2");
    (part1, part2)
}

/// The volume change at an end-of-archive header is heard and recorded like
/// the one at a split entry.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_volume_change_at_an_end_of_archive_header_is_consumed() {
    let dir = common::temp_test_dir();
    let (part1, part2) = stage_boundary_set(&dir);

    let archive = ReadArchive::open(&part1).expect("open volume 1");
    let names: Vec<String> = archive
        .list_files()
        .expect("list both volumes")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(
        names,
        vec!["first.bin".to_string(), "second.bin".to_string()]
    );
    assert_eq!(archive.consumed_volumes(), vec![part1, part2]);

    common::cleanup(&dir);
}

/// …and a volume missing there is named like one missing at a split entry.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_volume_missing_at_an_end_of_archive_header_is_named() {
    let dir = common::temp_test_dir();
    let (part1, part2) = stage_boundary_set(&dir);
    fs::remove_file(&part2).expect("remove volume 2");

    let archive = ReadArchive::open(&part1).expect("open volume 1");
    let err = archive
        .list_files()
        .expect_err("volume 2 is gone, and volume 1 says there is one");
    assert_eq!(missing_volume_of(err), Some(part2));
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// A directory standing at the next volume's name is refused by UnRAR
/// without asking (`volume.cpp`'s Unix pre-check), so no name comes back —
/// and it is still the typed missing-volume signal, with no volume guessed.
#[cfg(all(feature = "rar-support", unix))]
#[test]
#[serial_test::file_serial(rar)]
fn a_directory_at_the_next_rar_volume_name_is_a_missing_volume() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &[RAR_SET[0], RAR_SET[2]]);
    fs::create_dir(dir.join("backup.part2.rar")).expect("a directory where volume 2 belongs");

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 opens");
    match archive.list_files().expect_err("volume 2 is a directory") {
        ArchiveError::MissingVolume { volume, reason, .. } => {
            assert_eq!(volume, None, "UnRAR named nothing, so nothing is guessed");
            assert!(
                reason.contains("backup.part1.rar"),
                "the reason names the volume the missing one follows: {reason}"
            );
        }
        other => panic!("expected ArchiveError::MissingVolume, got {other:?}"),
    }
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// An SFX whose payload had to be staged (its outer name has no executable
/// extension) reads a temporary copy, and UnRAR looks for the next volume
/// beside that copy. The error must not name that temporary file as a
/// missing volume: it is `Unsupported`, about the file the caller opened.
#[cfg(all(feature = "rar-support", feature = "sfx"))]
#[test]
#[serial_test::file_serial(rar)]
#[allow(deprecated)] // `payload_access` has no v2 counterpart
fn a_staged_multivolume_rar_sfx_is_unsupported_not_missing_a_temporary_volume() {
    let dir = common::temp_test_dir();
    let (outer, offset) = common::build_sfx(
        &dir,
        "backup.part1.sfx",
        common::SFX_MZ_STUB,
        common::SFX_MZ_STUB.len() + 1024,
        &fs::read(common::fixture(RAR_SET[0].0)).expect("read volume 1"),
    );
    stage(
        &dir,
        &[
            (RAR_SET[1].0, "backup.part2.rar"),
            (RAR_SET[2].0, "backup.part3.rar"),
        ],
    );

    // The precondition, through the facade that reports it: a non-executable
    // extension is staged rather than read in place.
    assert_eq!(
        unified_archive::Archive::open_at_offset(&outer, offset)
            .expect("open, staged")
            .payload_access(),
        unified_archive::archive::PayloadAccess::Staged,
    );
    let archive = ReadArchive::open_at_offset(&outer, offset).expect("open, staged");
    let err = archive
        .list_files()
        .expect_err("a staged copy cannot follow its volumes");
    let text = err.to_string();
    assert!(
        matches!(err, ArchiveError::Unsupported { .. }),
        "expected Unsupported, got {err:?}"
    );
    assert!(text.contains(&outer.display().to_string()), "{text}");
    assert!(
        !text.contains("unified-archive-sfx-"),
        "the temporary copy is not the caller's business: {text}"
    );
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// On a filesystem that folds case, UnRAR asks for `X.PART2.rar` after an
/// `X.PART1.EXE` (it renames the SFX's extension to `rar` before bumping the
/// number) and opens the file listed as `X.PART2.RAR`. The consumed list
/// spells it as listed, so it compares equal to a directory walk.
#[cfg(all(feature = "rar-support", feature = "sfx"))]
#[test]
#[serial_test::file_serial(rar)]
fn a_rar_volume_opened_under_a_folded_name_is_reported_as_listed() {
    let dir = common::temp_test_dir();
    let (outer, offset) = common::build_sfx(
        &dir,
        "X.PART1.EXE",
        common::SFX_MZ_STUB,
        common::SFX_MZ_STUB.len() + 1024,
        &fs::read(common::fixture(RAR_SET[0].0)).expect("read volume 1"),
    );
    let rest = stage(
        &dir,
        &[(RAR_SET[1].0, "X.PART2.RAR"), (RAR_SET[2].0, "X.PART3.RAR")],
    );
    if !dir.join("X.PART2.rar").exists() {
        // A case-sensitive filesystem: UnRAR's `X.PART2.rar` is a different
        // name there and the set does not open at all — nothing to observe.
        common::cleanup(&dir);
        return;
    }

    let archive = ReadArchive::open_at_offset(&outer, offset).expect("open the SFX in place");
    archive.list_files().expect("list across the set");
    let mut expected = vec![outer.clone()];
    expected.extend(rest);
    assert_eq!(archive.consumed_volumes(), expected);

    common::cleanup(&dir);
}

/// A multi-volume RAR SFX opened in place: the open member is the outer
/// executable the caller named, and the continuations are the `.rar` volumes
/// UnRAR derived from that name — not anything the name report guesses.
#[cfg(all(feature = "rar-support", feature = "sfx"))]
#[test]
#[serial_test::file_serial(rar)]
fn a_multivolume_rar_sfx_consumes_its_outer_file_and_the_volumes_after_it() {
    let dir = common::temp_test_dir();
    let (outer, offset) = common::build_sfx(
        &dir,
        "installer.part1.exe",
        common::SFX_MZ_STUB,
        common::SFX_MZ_STUB.len() + 1024,
        &fs::read(common::fixture(RAR_SET[0].0)).expect("read volume 1"),
    );
    let rest = stage(
        &dir,
        &[
            (RAR_SET[1].0, "installer.part2.rar"),
            (RAR_SET[2].0, "installer.part3.rar"),
        ],
    );

    let archive = ReadArchive::open_at_offset(&outer, offset).expect("open the SFX in place");
    assert_eq!(archive.list_files().expect("list across the set").len(), 1);
    let mut expected = vec![outer.clone()];
    expected.extend(rest);
    assert_eq!(archive.consumed_volumes(), expected);

    common::cleanup(&dir);
}

// ---------------------------------------------------------------------------
// 7z: the shortest prefix of the chain that reaches the declared end.
// ---------------------------------------------------------------------------

/// The four-part set is exactly the archive, so its consumed prefix is all
/// four parts.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_set_reports_its_consumed_prefix() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &SEVENZ_SET);

    let archive = ReadArchive::open(&parts[0]).expect("open volume 1");
    assert!(
        archive.consumed_volumes().is_empty(),
        "before the listing the answer is not known, and says so"
    );
    let whole = ReadArchive::open(common::fixture("test_split_whole.7z")).expect("open whole");
    assert_eq!(
        listing_of(&archive),
        listing_of(&whole),
        "the split set lists exactly like the archive it splits"
    );
    assert_eq!(archive.consumed_volumes(), parts);

    // The oracle, stated: the parts together are byte-for-byte the archive,
    // and the archive ends where its end header does — so no proper prefix
    // could have reached it.
    let total: u64 = parts
        .iter()
        .map(|p| fs::metadata(p).expect("stat").len())
        .sum();
    assert_eq!(
        total,
        fs::metadata(common::fixture("test_split_whole.7z"))
            .expect("stat whole")
            .len()
    );

    common::cleanup(&dir);
}

/// A hole before the declared end is a missing-volume error naming the hole.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_set_missing_its_middle_volume_names_it() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &[SEVENZ_SET[0], SEVENZ_SET[1], SEVENZ_SET[3]]);
    let missing = dir.join("backup.7z.003");

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 opens");
    let err = archive
        .list_files()
        .expect_err("a set with a hole before its end must not list");
    let text = err.to_string();
    assert!(
        text.contains(&format!("missing volume `{}`", missing.display())),
        "the text keeps the marker callers matched before the variant: {text}"
    );
    assert!(
        !text.contains("Invalid 7z"),
        "an absent volume is not a corrupt archive: {text}"
    );
    assert_eq!(missing_volume_of(err), Some(missing));
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// Every named volume present, and still short of the declared end: the set
/// was truncated at its tail. By name it is `Complete` — no naming scheme
/// records a total — so only the start header can say a volume is missing.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_set_whose_declared_end_passes_its_last_volume_names_the_next_one() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &SEVENZ_SET[..3]);
    let missing = dir.join("backup.7z.004");

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 opens");
    assert!(
        archive
            .volume_set_report()
            .expect("name report")
            .is_complete(),
        "by name, three contiguous volumes are a complete set"
    );
    let err = archive
        .list_files()
        .expect_err("a chain shorter than the declared end must not list");
    assert_eq!(
        missing_volume_of(err),
        Some(missing),
        "the error names the volume past the last one present"
    );

    common::cleanup(&dir);
}

/// Stage `test_split_whole.7z` cut at `cut` bytes as `name.7z.001` and
/// `name.7z.002` — a two-volume byte split with a boundary of the test's
/// choosing.
#[cfg(feature = "sevenzip")]
fn stage_cut_7z(dir: &Path, name: &str, cut: usize) -> (PathBuf, PathBuf) {
    let whole = fs::read(common::fixture("test_split_whole.7z")).expect("read whole");
    let first = dir.join(format!("{name}.7z.001"));
    let second = dir.join(format!("{name}.7z.002"));
    fs::write(&first, &whole[..cut]).expect("write .001");
    fs::write(&second, &whole[cut..]).expect("write .002");
    (first, second)
}

/// A `.001` shorter than the 32-byte start header: the header is read across
/// the volume boundary, and the chain still stops at the declared end — the
/// stray `.003` after it is not consumed.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_001_shorter_than_its_start_header_still_reports_its_consumed_prefix() {
    let dir = common::temp_test_dir();
    let (first, second) = stage_cut_7z(&dir, "short", 20);
    let stray = stage(&dir, &[("test_split.7z.003", "short.7z.003")]).remove(0);

    let archive = ReadArchive::open(&first).expect("open .001");
    let whole = ReadArchive::open(common::fixture("test_split_whole.7z")).expect("open whole");
    assert_eq!(listing_of(&archive), listing_of(&whole));
    assert_eq!(archive.consumed_volumes(), vec![first, second]);
    assert!(!archive.consumed_volumes().contains(&stray));

    common::cleanup(&dir);
}

/// The start header itself continues into a volume that is not there: the
/// archive certainly needs it, whatever the names say past it.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_start_header_that_runs_into_a_missing_volume_names_it() {
    let dir = common::temp_test_dir();
    let (first, second) = stage_cut_7z(&dir, "cut", 20);
    fs::remove_file(&second).expect("drop .002");
    stage(&dir, &[("test_split.7z.003", "cut.7z.003")]);

    let archive = ReadArchive::open(&first).expect("open .001");
    let err = archive
        .list_files()
        .expect_err("the start header cannot even be read");
    assert_eq!(missing_volume_of(err), Some(second));
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// Zero the start header of a staged `.001` as an unfinished writer leaves
/// it: CRC and fields all zero, signature and version kept.
#[cfg(feature = "sevenzip")]
fn zero_start_header(path: &Path) {
    let mut bytes = fs::read(path).expect("read .001");
    bytes[8..32].fill(0);
    fs::write(path, bytes).expect("write .001");
}

/// A start header that declares no end gives the chain nothing to cut at.
/// With the names complete, joining them would let a stray past the real end
/// in — sevenz-rust2 searches the tail of whatever it is given for an end
/// header — so the set is refused as `Format`, naming the header, and nothing
/// is reported as consumed.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_set_with_an_unfinished_start_header_is_refused_not_joined() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &SEVENZ_SET);
    stage(&dir, &[("test_split.7z.002", "backup.7z.005")]);
    zero_start_header(&parts[0]);

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 still opens");
    assert!(
        archive
            .volume_set_report()
            .expect("name report")
            .is_complete(),
        "by name, five contiguous volumes are a complete set"
    );
    let err = archive
        .list_files()
        .expect_err("no declared end, so no chain");
    let text = err.to_string();
    assert!(
        matches!(err, ArchiveError::Format { .. }),
        "nothing is known to be missing, so it is the header that is wrong: {err:?}"
    );
    assert!(
        text.contains(&format!("start header of `{}`", parts[0].display())),
        "{text}"
    );
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// The same header beside names with a hole: the hole cannot be ruled out,
/// so it is the missing-volume signal, naming the hole.
#[cfg(feature = "sevenzip")]
#[test]
fn a_7z_set_with_an_unfinished_start_header_and_a_hole_names_the_hole() {
    let dir = common::temp_test_dir();
    let parts = stage(&dir, &[SEVENZ_SET[0], SEVENZ_SET[1], SEVENZ_SET[3]]);
    zero_start_header(&parts[0]);

    let archive = ReadArchive::open(&parts[0]).expect("volume 1 still opens");
    let err = archive
        .list_files()
        .expect_err("a hole and no declared end");
    assert_eq!(missing_volume_of(err), Some(dir.join("backup.7z.003")));
    assert!(archive.consumed_volumes().is_empty());

    common::cleanup(&dir);
}

/// The stray is never even opened: an unreadable one does not disturb the
/// listing. Before the chain was cut at the declared end, every named volume
/// was opened up front, so this failed with a permission error.
#[cfg(all(feature = "sevenzip", unix))]
#[test]
fn a_stray_trailing_7z_volume_is_never_opened() {
    use std::os::unix::fs::PermissionsExt;

    let dir = common::temp_test_dir();
    let parts = stage(&dir, &SEVENZ_SET);
    let stray = stage(&dir, &[("test_split.7z.002", "backup.7z.005")]).remove(0);
    fs::set_permissions(&stray, fs::Permissions::from_mode(0o000)).expect("chmod 000");

    if fs::File::open(&stray).is_ok() {
        // Running with privileges that ignore the mode: nothing to observe.
        fs::set_permissions(&stray, fs::Permissions::from_mode(0o644)).expect("restore mode");
        common::cleanup(&dir);
        return;
    }

    let archive = ReadArchive::open(&parts[0]).expect("open volume 1");
    let listed = archive.list_files().map(|e| e.len());
    fs::set_permissions(&stray, fs::Permissions::from_mode(0o644)).expect("restore mode");
    assert!(
        listed.is_ok(),
        "a volume past the declared end must not be opened: {listed:?}"
    );
    assert_eq!(archive.consumed_volumes(), parts);

    common::cleanup(&dir);
}

// ---------------------------------------------------------------------------
// Both formats.
// ---------------------------------------------------------------------------

/// The leftover-volumes case, in both formats: the name report counts the
/// strays, the consumed list does not.
#[cfg(all(feature = "rar-support", feature = "sevenzip"))]
#[test]
#[serial_test::file_serial(rar)]
fn a_stray_trailing_volume_is_not_consumed() {
    use unified_archive::format::multipart::VolumeSetReport;

    let dir = common::temp_test_dir();

    // RAR: today's three volumes plus parts 4 and 5 of an older run.
    let rar = stage(&dir, &RAR_SET);
    let rar_strays = stage(
        &dir,
        &[
            ("test_multivol_tail.part2.rar", "backup.part4.rar"),
            ("test_multivol_tail.part3.rar", "backup.part5.rar"),
        ],
    );
    let archive = ReadArchive::open(&rar[0]).expect("open RAR volume 1");
    let report = archive.volume_set_report().expect("RAR name report");
    let VolumeSetReport::Complete { set, .. } = &report else {
        panic!("by name the five files are a complete set: {report:?}");
    };
    assert_eq!(set.paths().len(), 5, "the name report includes the strays");
    assert_eq!(archive.list_files().expect("list RAR").len(), 1);
    let consumed = archive.consumed_volumes();
    assert_eq!(consumed, rar, "UnRAR stopped at volume 3");
    for stray in &rar_strays {
        assert!(
            !consumed.contains(stray),
            "{} was never read",
            stray.display()
        );
    }

    // 7z: the four-part chain plus a fifth part of an older run.
    let sevenz = stage(&dir, &SEVENZ_SET);
    let sevenz_stray = stage(&dir, &[("test_split.7z.002", "backup.7z.005")]).remove(0);
    let archive = ReadArchive::open(&sevenz[0]).expect("open 7z volume 1");
    let report = archive.volume_set_report().expect("7z name report");
    let VolumeSetReport::Complete { set, .. } = &report else {
        panic!("by name the five files are a complete set: {report:?}");
    };
    assert_eq!(set.paths().len(), 5, "the name report includes the stray");
    let whole = ReadArchive::open(common::fixture("test_split_whole.7z")).expect("open whole");
    assert_eq!(listing_of(&archive), listing_of(&whole));
    let consumed = archive.consumed_volumes();
    assert_eq!(consumed, sevenz, "the declared end lies inside volume 4");
    assert!(!consumed.contains(&sevenz_stray));

    common::cleanup(&dir);
}

/// A complete single-volume archive beside a stray consumes only itself, in
/// both formats — and lists, although the name report calls it incomplete.
#[cfg(all(feature = "rar-support", feature = "sevenzip"))]
#[test]
#[serial_test::file_serial(rar)]
fn a_single_volume_beside_a_stray_consumes_only_itself() {
    let dir = common::temp_test_dir();

    // RAR: a complete one-volume archive under a volume name, and a stray
    // third volume of some other set beside it.
    let rar = stage(
        &dir,
        &[
            ("test.rar", "x.part1.rar"),
            ("test_multivol.part3.rar", "x.part3.rar"),
        ],
    );
    let archive = ReadArchive::open(&rar[0]).expect("open x.part1.rar");
    assert!(
        !archive
            .volume_set_report()
            .expect("RAR name report")
            .is_complete(),
        "by name, part1 beside part3 is missing part2"
    );
    let names: Vec<String> = archive
        .list_files()
        .expect("a complete one-volume archive lists")
        .iter()
        .map(|e| e.path().to_string())
        .collect();
    assert_eq!(names, vec!["test_file.txt".to_string()]);
    assert_eq!(archive.consumed_volumes(), vec![rar[0].clone()]);

    // 7z: the whole archive as a lone `.001`, and a stray `.003`.
    let sevenz = stage(
        &dir,
        &[
            ("test_split_whole.7z", "solo.7z.001"),
            ("test_split.7z.003", "solo.7z.003"),
        ],
    );
    let archive = ReadArchive::open(&sevenz[0]).expect("open solo.7z.001");
    assert!(
        !archive
            .volume_set_report()
            .expect("7z name report")
            .is_complete(),
        "by name, .001 beside .003 is missing .002"
    );
    let whole = ReadArchive::open(common::fixture("test_split_whole.7z")).expect("open whole");
    assert_eq!(
        listing_of(&archive),
        listing_of(&whole),
        "the declared end lies inside .001, so the gap at .002 is irrelevant"
    );
    assert_eq!(archive.consumed_volumes(), vec![sevenz[0].clone()]);

    common::cleanup(&dir);
}

/// A single-file archive, any format, consumes just that file once listed —
/// and, like a set, reports nothing before.
#[test]
#[serial_test::file_serial(rar)]
fn a_single_file_archive_consumes_only_itself() {
    let mut fixtures = vec!["test.zip"];
    if cfg!(feature = "sevenzip") {
        fixtures.push("test.7z");
    }
    if cfg!(feature = "libarchive") {
        fixtures.push("test.tar.gz");
    }
    if cfg!(feature = "rar-support") {
        fixtures.push("test.rar");
    }
    for name in fixtures {
        let path = common::fixture(name);
        let archive = ReadArchive::open(&path).unwrap_or_else(|e| panic!("open {name}: {e}"));
        assert!(archive.consumed_volumes().is_empty(), "{name}");
        archive
            .list_files()
            .unwrap_or_else(|e| panic!("list {name}: {e}"));
        assert_eq!(archive.consumed_volumes(), vec![path.clone()], "{name}");
    }
}
