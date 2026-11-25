//! `ExtractionLimits::max_entry_count` is an archive-wide limit, and every
//! extraction entry point applies it to the whole archive on every call —
//! on a fresh handle and on a handle that has already listed the archive
//! alike, through the single-entry calls as well as the multi-entry ones.
//!
//! The two handle states answer through different gates. A fresh handle's
//! listing is bounded while it is parsed, so it is refused by the listing
//! step itself (`operation == "list_files"`, "parsed more than N entries").
//! A handle that already holds its listing is refused by the per-operation
//! gate (`operation == "extract"`, "N exceeds limit of M"). Both are
//! `ArchiveError::OperationBlocked` with a "Too many entries" reason, and
//! within one handle state every entry point gives the identical answer.
//!
//! The file also pins the wording of the duplicate-path refusals, which
//! must point the caller at methods it can call on the handle it holds.
#![cfg(all(feature = "v2-api", any(feature = "zip-read", feature = "libarchive")))]

#[path = "common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};

use unified_archive::v2::ReadArchive;
use unified_archive::{ArchiveError, ExtractionLimits, ExtractionOptions, StreamBound};

/// One extraction call against a handle, reduced to its outcome.
type EntryPoint = fn(&ReadArchive, ExtractionOptions) -> Result<(), ArchiveError>;

/// Every public extraction entry point that takes `ExtractionOptions`, each
/// asked for the member `a.txt` (listing id 0) of a two-entry archive.
fn entry_points() -> [(&'static str, EntryPoint); 7] {
    [
        ("extract_file", |a, o| a.extract_file("a.txt", o)),
        ("extract_files", |a, o| {
            a.extract_files(&["a.txt"], o).map(drop)
        }),
        ("extract_by_ids", |a, o| a.extract_by_ids(&[0], o).map(drop)),
        ("extract_some", |a, o| {
            a.extract_some(|e| e.path() == "a.txt", o).map(drop)
        }),
        ("extract_all", |a, o| a.extract_all(o).map(drop)),
        ("extract_to_memory_with_options", |a, o| {
            a.extract_to_memory_with_options("a.txt", &o).map(drop)
        }),
        ("extract_to_stream_with_options", |a, o| {
            a.extract_to_stream_with_options("a.txt", &o, StreamBound::DeclaredSize)
                .map(drop)
        }),
    ]
}

fn count_limited(dest: &Path, max_entries: u64) -> ExtractionOptions {
    ExtractionOptions::new(dest).with_limits(
        ExtractionLimits::builder()
            .max_entry_count(max_entries)
            .build(),
    )
}

/// The `(operation, reason)` of an `OperationBlocked`; any other variant
/// fails the test.
fn blocked(err: ArchiveError) -> (String, String) {
    match err {
        ArchiveError::OperationBlocked { operation, reason } => (operation, reason),
        other => panic!("expected ArchiveError::OperationBlocked, got {other:?}"),
    }
}

/// The refusal a handle that already holds its listing gives for a
/// two-entry archive under a one-entry limit.
fn listed_refusal() -> (String, String) {
    (
        "extract".to_string(),
        "Too many entries: 2 exceeds limit of 1".to_string(),
    )
}

/// The refusal a fresh handle gives for the same archive and limit.
fn fresh_refusal() -> (String, String) {
    (
        "list_files".to_string(),
        "Too many entries: parsed more than 1 entries".to_string(),
    )
}

#[cfg(feature = "zip-read")]
fn two_entry_zip(dir: &Path) -> PathBuf {
    let path = dir.join("two.zip");
    common::build_zip(
        &path,
        &[
            common::ZipMember::File("a.txt", b"alpha"),
            common::ZipMember::File("b.txt", b"bravo"),
        ],
        true,
    );
    path
}

#[cfg(feature = "libarchive")]
fn two_entry_tar(dir: &Path) -> PathBuf {
    let path = dir.join("two.tar");
    common::write_tar(
        &path,
        &[
            common::TarMember::file("a.txt", b"alpha"),
            common::TarMember::file("b.txt", b"bravo"),
        ],
    );
    path
}

/// Run every entry point under a one-entry limit, each on its own handle
/// (listed first when `listed`), and return one line per entry point whose
/// answer is not `expected` or that created its destination. Collecting
/// instead of stopping at the first mismatch reports every entry point in
/// one run.
fn count_refusal_mismatches(
    archive: &Path,
    scratch: &Path,
    listed: bool,
    expected: &(String, String),
) -> Vec<String> {
    let mut mismatches = Vec::new();
    for (name, call) in entry_points() {
        let handle = ReadArchive::open(archive).expect("open");
        if listed {
            assert_eq!(
                handle.list_files().expect("list").len(),
                2,
                "the archive must list two entries before {name} is asserted"
            );
        }
        let dest = scratch.join(format!(
            "{}-{name}",
            if listed { "listed" } else { "fresh" }
        ));
        match call(&handle, count_limited(&dest, 1)) {
            Ok(()) => mismatches.push(format!("{name}: succeeded")),
            Err(ArchiveError::OperationBlocked { operation, reason })
                if (&operation, &reason) == (&expected.0, &expected.1) => {}
            Err(other) => mismatches.push(format!("{name}: {other:?}")),
        }
        if dest.exists() {
            mismatches.push(format!("{name}: created its destination"));
        }
    }
    mismatches
}

/// Every entry point refuses the archive on a handle that already holds its
/// listing, before it creates its destination.
fn assert_listed_handles_refuse(archive: &Path, scratch: &Path) {
    let mismatches = count_refusal_mismatches(archive, scratch, true, &listed_refusal());
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

/// The same, on a handle that has not listed the archive.
fn assert_fresh_handles_refuse(archive: &Path, scratch: &Path) {
    let mismatches = count_refusal_mismatches(archive, scratch, false, &fresh_refusal());
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}

#[cfg(feature = "zip-read")]
#[test]
fn every_entry_point_applies_the_entry_count_limit_after_listing() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_zip(temp.path());
    assert_listed_handles_refuse(&archive, temp.path());
}

#[cfg(feature = "zip-read")]
#[test]
fn every_entry_point_applies_the_entry_count_limit_on_a_fresh_handle() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_zip(temp.path());
    assert_fresh_handles_refuse(&archive, temp.path());
}

#[cfg(feature = "zip-read")]
#[test]
fn extract_file_checks_the_entry_count_before_looking_up_a_missing_member() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_zip(temp.path());
    let handle = ReadArchive::open(&archive).expect("open");
    assert_eq!(handle.list_files().expect("list").len(), 2);

    let dest = temp.path().join("output");
    let error = handle
        .extract_file("missing.txt", count_limited(&dest, 1))
        .expect_err("entry count must be checked before the member lookup");
    assert_eq!(blocked(error), listed_refusal());
    assert!(!dest.exists(), "the destination was created before refusal");
}

/// The streaming-parse backend answers the same way as the ZIP backend.
#[cfg(feature = "libarchive")]
#[test]
fn tar_entry_points_apply_the_entry_count_limit_in_both_handle_states() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_tar(temp.path());
    assert_listed_handles_refuse(&archive, temp.path());
    assert_fresh_handles_refuse(&archive, temp.path());
}

/// The single-file call and the multi-entry call give the same refusal in
/// each handle state, and the two states share the variant and the
/// "Too many entries" reason.
#[cfg(feature = "zip-read")]
#[test]
fn extract_file_refuses_like_extract_files_in_both_handle_states() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_zip(temp.path());
    let dest = temp.path().join("out");

    let fresh = |listed: bool| {
        let handle = ReadArchive::open(&archive).expect("open");
        if listed {
            handle.list_files().expect("list");
        }
        handle
    };

    for listed in [false, true] {
        let single = blocked(
            fresh(listed)
                .extract_file("a.txt", count_limited(&dest, 1))
                .expect_err("extract_file must refuse"),
        );
        let multi = blocked(
            fresh(listed)
                .extract_files(&["a.txt"], count_limited(&dest, 1))
                .map(drop)
                .expect_err("extract_files must refuse"),
        );
        assert_eq!(single, multi, "listed = {listed}");
        assert!(
            single.1.starts_with("Too many entries"),
            "listed = {listed}: {single:?}"
        );
    }
}

/// The limit is a ceiling, not an off-by-one: an archive holding exactly
/// `max_entry_count` entries still extracts through every single-entry
/// call after it has been listed.
#[cfg(feature = "zip-read")]
#[test]
fn an_archive_at_the_entry_count_limit_extracts_after_listing() {
    use std::io::Read as _;

    let temp = tempfile::tempdir().expect("tempdir");
    let archive = two_entry_zip(temp.path());
    let dest = temp.path().join("out");

    let handle = ReadArchive::open(&archive).expect("open");
    handle.list_files().expect("list");

    handle
        .extract_file("a.txt", count_limited(&dest, 2))
        .expect("two entries under a two-entry limit must extract");
    assert_eq!(std::fs::read(dest.join("a.txt")).expect("read"), b"alpha");

    let bytes = handle
        .extract_to_memory_with_options("a.txt", &count_limited(&dest, 2))
        .expect("extract_to_memory_with_options");
    assert_eq!(bytes, b"alpha");

    let mut streamed = Vec::new();
    handle
        .extract_to_stream_with_options(
            "a.txt",
            &count_limited(&dest, 2),
            StreamBound::DeclaredSize,
        )
        .expect("extract_to_stream_with_options")
        .read_to_end(&mut streamed)
        .expect("read stream");
    assert_eq!(streamed, b"alpha");
}

/// `extract_to_memory` takes no options and applies the default limits, so
/// its count gate is the default `max_entry_count`; an archive one entry
/// over it is refused after listing too.
#[cfg(feature = "zip-read")]
#[test]
fn extract_to_memory_applies_the_default_entry_count_limit_after_listing() {
    let over = unified_archive::security::DEFAULT_MAX_ENTRY_COUNT + 1;
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = temp.path().join("many.zip");
    let names: Vec<String> = (0..over).map(|i| format!("f{i}")).collect();
    let members: Vec<common::ZipMember<'_>> = names
        .iter()
        .map(|n| common::ZipMember::File(n.as_str(), b""))
        .collect();
    common::build_zip(&archive, &members, true);

    let handle = ReadArchive::open(&archive).expect("open");
    assert_eq!(handle.list_files().expect("list").len(), over);

    let err = handle
        .extract_to_memory("f0")
        .expect_err("an archive over the default entry count must be refused");
    assert_eq!(
        blocked(err),
        (
            "extract".to_string(),
            format!(
                "Too many entries: {over} exceeds limit of {}",
                unified_archive::security::DEFAULT_MAX_ENTRY_COUNT
            ),
        )
    );
}

/// A tar may carry two members under one name. The single-file and the
/// path-list calls refuse it and name a method that every handle offering
/// them also offers.
#[cfg(feature = "libarchive")]
#[test]
fn duplicate_path_refusals_name_a_method_on_the_callers_handle() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = temp.path().join("dup.tar");
    common::write_tar(
        &archive,
        &[
            common::TarMember::file("dup.txt", b"one"),
            common::TarMember::file("dup.txt", b"two"),
        ],
    );
    let dest = temp.path().join("out");
    let handle = ReadArchive::open(&archive).expect("open");

    let single = blocked(
        handle
            .extract_file("dup.txt", ExtractionOptions::new(&dest))
            .expect_err("extract_file must refuse an ambiguous path"),
    );
    assert_eq!(
        single,
        (
            "extract_file".to_string(),
            "Archive contains multiple entries with path 'dup.txt'; extract_file cannot \
             disambiguate. Use extract_by_ids() with the desired entry ID from list_files() \
             instead."
                .to_string(),
        )
    );

    let multi = blocked(
        handle
            .extract_files(&["dup.txt"], ExtractionOptions::new(&dest))
            .map(drop)
            .expect_err("extract_files must refuse an ambiguous path"),
    );
    assert_eq!(
        multi,
        (
            "extract_files".to_string(),
            "Archive contains 2 entries with path 'dup.txt'; extract_files cannot \
             disambiguate. Use extract_by_ids() with the desired entry IDs from list_files() \
             instead."
                .to_string(),
        )
    );

    // The method the messages name works on this handle.
    handle
        .extract_by_ids(&[1], ExtractionOptions::new(&dest))
        .expect("extract_by_ids resolves the ambiguity");
    assert_eq!(std::fs::read(dest.join("dup.txt")).expect("read"), b"two");
}
