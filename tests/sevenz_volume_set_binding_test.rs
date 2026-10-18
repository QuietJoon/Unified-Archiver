//! A 7z volume set must stay the set the listing was taken from
//! (review 0002, finding R0002-0007).
//!
//! A split 7z is one archive spread across `.001`, `.002`, … and every
//! operation rediscovers the parts by scanning the directory and reopens them
//! by name. The handle bound only `self.path` — the first part — so replacing
//! a *later* part between listing and extraction served cached metadata from
//! the first part while decoding bytes from a different archive, with the
//! first part's identity check still passing.
//!
//! `VolumeChain` is not the gap: it opens every part up front and keeps the
//! descriptors, so within a single operation the bytes read are the bytes that
//! were measured. What it cannot do is speak for the *next* operation, which
//! starts the scan over. Binding the ordered set across operations is what
//! closes that, and it is the same reasoning DCR-014 applies to UnRAR — except
//! there the SDK owns the continuation handles, while here this crate owns
//! all of them.
#![cfg(all(feature = "sevenzip", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ExtractionOptions};

/// Copy the committed split set into `dir` and return the first part.
///
/// Copied rather than used in place because these tests mutate a part, and
/// the fixtures are shared with the rest of the suite.
fn split_set(dir: &std::path::Path) -> std::path::PathBuf {
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    for part in 1..=4 {
        let name = format!("test_split.7z.{part:03}");
        std::fs::copy(fixtures.join(&name), dir.join(&name))
            .unwrap_or_else(|e| panic!("copy {name}: {e}"));
    }
    dir.join("test_split.7z.001")
}

/// The baseline: the untouched set lists and extracts.
///
/// Without this, every assertion below could be passing because split 7z
/// support is broken outright rather than because the binding works.
#[test]
fn an_untouched_volume_set_extracts() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let archive = Archive::open(&first).expect("open");
    let listed = archive.list_files().expect("list");
    assert!(!listed.is_empty(), "the split fixture must list entries");

    let dest = temp.path().join("out");
    archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect("an untouched volume set must extract");
}

/// R0002-0007: replacing a continuation volume after the listing is refused.
///
/// The first part is deliberately left alone — that is the whole point. Its
/// identity still matches, so the pre-existing check passes and the operation
/// used to proceed.
#[test]
fn replacing_a_continuation_volume_after_listing_is_refused() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let archive = Archive::open(&first).expect("open");
    archive.list_files().expect("list binds the volume set");

    // Swap the second part for something else, leaving `.001` untouched.
    let second = temp.path().join("test_split.7z.002");
    std::fs::write(&second, b"a completely different file").expect("replace part 2");

    let dest = temp.path().join("out");
    let err = archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect_err("a replaced continuation volume must be refused");

    let shown = format!("{err}");
    assert!(
        shown.contains("volume set") && shown.contains("changed"),
        "expected a volume-set drift refusal naming the change, got: {shown}"
    );
    assert!(
        shown.contains("test_split.7z.002"),
        "the refusal should name the part that moved, got: {shown}"
    );
}

/// Membership changes count too: a part of the chain that disappears after the
/// listing means the cached metadata describes an archive that is no longer
/// on disk, and the refusal names the part.
#[test]
fn removing_a_chained_volume_after_listing_is_refused() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let archive = Archive::open(&first).expect("open");
    archive.list_files().expect("list binds the volume set");

    std::fs::remove_file(temp.path().join("test_split.7z.004")).expect("remove part 4");

    let dest = temp.path().join("out");
    let err = archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect_err("a chain missing a bound part must be refused");
    let shown = format!("{err}");
    assert!(
        shown.contains("volume set") && shown.contains("changed"),
        "expected a volume-set drift refusal, got: {shown}"
    );
    assert!(
        shown.contains("test_split.7z.004"),
        "the refusal should name the part that went, got: {shown}"
    );
}

/// What the binding is *not* (ticgit f8a4c499): files that appear after the
/// listing but outside the bound chain change nothing on this handle.
///
/// The chain is the volumes the archive consumes, cut at its start header's
/// declared end, and a bound handle reopens exactly that chain. A `.005` past
/// the end holds none of the listed bytes; a `.0002` beside `.002` does not
/// change what `.002` holds. Both used to be refused, when the chain was every
/// named volume and a new name really did change what was read.
#[test]
fn files_appearing_outside_the_bound_chain_change_nothing() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    let archive = Archive::open(&first).expect("open");
    let listed = archive
        .list_files()
        .expect("list binds the volume set")
        .len();

    std::fs::write(temp.path().join("test_split.7z.005"), b"an extra part").expect("add part 5");
    std::fs::copy(
        temp.path().join("test_split.7z.002"),
        temp.path().join("test_split.7z.0002"),
    )
    .expect("add a second spelling of volume 2");

    let dest = temp.path().join("out");
    archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect("the bound chain is unchanged, so the bound handle reads it");
    let extracted = std::fs::read_dir(&dest).expect("read destination").count();
    assert_eq!(extracted, listed, "every listed entry was extracted");
}

/// A *fresh* handle derives its own chain, and a volume number claimed by two
/// files inside it is ambiguous — which file holds the bytes after volume 1
/// cannot be told from the names — so the listing is refused, naming it.
#[test]
fn a_fresh_handle_refuses_a_chain_volume_claimed_twice() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());
    std::fs::copy(
        temp.path().join("test_split.7z.002"),
        temp.path().join("test_split.7z.0002"),
    )
    .expect("add a second spelling of volume 2");

    let archive = Archive::open(&first).expect("open");
    let err = archive
        .list_files()
        .expect_err("an ambiguous chain must not list");
    let shown = format!("{err}");
    assert!(
        shown.contains("volume set") && shown.contains("volume 2 is claimed by more than one file"),
        "expected the ambiguity to be named, got: {shown}"
    );
    // The chain cannot be completed, so it is the typed missing-volume
    // signal — with no single path to name, since two files claim the number.
    assert!(
        matches!(
            err,
            unified_archive::ArchiveError::MissingVolume { volume: None, .. }
        ),
        "expected MissingVolume with no volume, got {err:?}"
    );
}

/// The complementary half: a *fresh* handle over the current files must work.
///
/// The binding is per-handle and means "these are the volumes I listed", not
/// "these volumes may never change". Without this, the fix could be satisfied
/// by refusing any split archive whose directory was touched at all, which
/// would make the format unusable in any live directory.
#[test]
fn a_fresh_handle_binds_the_current_volume_set() {
    let temp = tempfile::tempdir().expect("tempdir");
    let first = split_set(temp.path());

    {
        let archive = Archive::open(&first).expect("open");
        archive.list_files().expect("list");
        let dest = temp.path().join("out-first");
        archive
            .extract_all(ExtractionOptions::new(&dest))
            .expect("extract");
    }

    // Nothing changed on disk; a new handle must bind and work exactly as the
    // first one did.
    let archive = Archive::open(&first).expect("reopen");
    let dest = temp.path().join("out-second");
    archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect("a fresh handle over unchanged volumes must extract");
}
