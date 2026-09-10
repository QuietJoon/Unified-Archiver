//! Does a multi-volume RAR SFX chain resolve when the outer file is opened
//! in place? — ticgit `3fdead`, DCR-015.
//!
//! DCR-015 claimed that in-place opening makes these resolve, where the
//! staging path broke them structurally: staging copied only volume 1
//! into an empty temp directory, so the SDK's volume-change callback had
//! no sibling to find. A 2026-09-02 amendment downgraded that to
//! "plausible consequence, not shipped guarantee" because nothing tested
//! it. These tests are the answer.
//!
//! # The answer: yes, for the layout real SFX volume sets use
//!
//! `installer.part1.exe` alongside `installer.part2.rar` and
//! `installer.part3.rar` — which is what WinRAR produces for a
//! multi-volume SFX set — opens in place, lists across the set, and
//! extracts a payload that spans all three volumes byte-for-byte
//! identically to the plain `.rar` set.
//!
//! # And the boundary, which is sharper than "it works"
//!
//! UnRAR derives the next volume's name from the name of the file it
//! opened, and it does that arithmetically. Two consequences, both
//! pinned below because both are shapes a caller can plausibly produce:
//!
//! * **The first volume must carry a `.partN.` component.** Given a plain
//!   `installer.exe` the SDK finds no volume number to increment and
//!   falls back to incrementing the *first character of the stem*: it
//!   asks for `jnstaller.rar`. No naming of the siblings rescues that
//!   short of literally creating a file called `jnstaller.rar`, which was
//!   confirmed by doing it — the SDK then asks for `knstaller.rar`.
//! * **Volumes after the first must be `.rar`.** From
//!   `installer.part1.exe` the SDK asks for `installer.part2.rar`, not
//!   `.part2.exe`. A set whose later volumes kept the executable
//!   extension does not resolve.
//!
//! Neither of those is specific to in-place opening — they are the SDK's
//! naming rules — but they decide whether the in-place path has anything
//! to find, so they belong with the capability, not in a footnote.

#![cfg(all(feature = "rar-support", feature = "sfx"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
#[path = "common/mod.rs"]
mod common;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use unified_archive::archive::PayloadAccess;
use unified_archive::{Archive, ExtractionOptions};

/// The three volumes of the shipped set, in order. Volume 1 becomes the
/// SFX payload; 2 and 3 are copied in beside it under whichever names the
/// case under test calls for.
const PARTS: [&str; 3] = [
    "test_multivol.part1.rar",
    "test_multivol.part2.rar",
    "test_multivol.part3.rar",
];

/// The single entry in the set, split across all three volumes.
const ENTRY: &str = "volume_payload.bin";

/// An MZ-shaped stub followed by `payload`, written to `dir/name`.
///
/// Returns the payload offset. The stub is padded so the payload is not
/// at a suspiciously round position, and the name is the caller's — every
/// in-place arm is gated on an executable extension, and the whole point
/// of these tests is which *names* work.
fn build_sfx(dir: &Path, name: &str, payload: &Path) -> (PathBuf, u64) {
    let stub = b"MZ\x90\x00\x03\x00\x00\x00 sfx stub; payload follows\n";
    let padding = vec![0u8; 1024];
    let path = dir.join(name);
    let mut file = fs::File::create(&path).expect("create sfx");
    file.write_all(stub).expect("write stub");
    file.write_all(&padding).expect("write padding");
    file.write_all(&fs::read(payload).expect("read volume 1"))
        .expect("write payload");
    file.flush().expect("flush");
    (path, (stub.len() + padding.len()) as u64)
}

/// Stage an SFX chain: volume 1 wrapped in a stub named `outer`, with
/// volumes 2 and 3 copied in as `sibling2` / `sibling3`.
fn stage_chain(outer: &str, sibling2: &str, sibling3: &str) -> (PathBuf, PathBuf, u64) {
    let dir = common::temp_test_dir();
    let (path, offset) = build_sfx(&dir, outer, &common::fixture(PARTS[0]));
    fs::copy(common::fixture(PARTS[1]), dir.join(sibling2)).expect("stage volume 2");
    fs::copy(common::fixture(PARTS[2]), dir.join(sibling3)).expect("stage volume 3");
    (dir, path, offset)
}

/// Extract the plain `.rar` set and return the payload bytes, so the SFX
/// result is compared against this crate's own ordinary answer rather
/// than against a number written down once.
fn baseline_payload() -> Vec<u8> {
    let dir = common::temp_test_dir();
    for name in PARTS {
        fs::copy(common::fixture(name), dir.join(name)).expect("stage plain set");
    }
    let archive = Archive::open(dir.join(PARTS[0])).expect("open the plain set");
    archive
        .extract_to_memory(ENTRY)
        .expect("extract the plain set")
}

/// The capability DCR-015 claimed, in the layout that produces it.
#[test]
#[serial_test::file_serial(rar)]
fn a_multivolume_sfx_chain_resolves_in_place() {
    let (dir, path, offset) = stage_chain(
        "installer.part1.exe",
        "installer.part2.rar",
        "installer.part3.rar",
    );

    let archive = Archive::open_at_offset(&path, offset).expect("open the SFX at its offset");
    assert_eq!(
        archive.payload_access(),
        PayloadAccess::InPlace,
        "the premise is in-place opening; if this staged, the test is measuring the old path"
    );

    let entries = archive.list_files().expect("list across the volume set");
    assert_eq!(
        entries.iter().map(|e| e.path()).collect::<Vec<_>>(),
        vec![ENTRY],
        "the set holds one entry, split across all three volumes"
    );

    let dest = dir.join("out");
    fs::create_dir_all(&dest).expect("create destination");
    archive
        .extract_all(ExtractionOptions::new(&dest).with_overwrite(true))
        .expect("extraction must cross the volume boundary");

    let extracted = fs::read(dest.join(ENTRY)).expect("the payload was written");
    let baseline = baseline_payload();
    assert_eq!(
        extracted.len(),
        baseline.len(),
        "the SFX chain must yield the whole payload, not just volume 1's share"
    );
    assert_eq!(
        extracted, baseline,
        "byte-for-byte identical to the same set opened as plain .rar"
    );
    assert!(
        extracted.len() > 20 * 1024,
        "the payload must exceed one volume, or crossing the boundary is untested"
    );
}

/// The first volume must carry a `.partN.` component.
///
/// Not a defect to fix here — it is UnRAR's naming arithmetic — but it is
/// the difference between "multi-volume SFX works" and "multi-volume SFX
/// works if it is named the way WinRAR names it", and only the second is
/// true.
#[test]
#[serial_test::file_serial(rar)]
fn a_first_volume_without_a_part_number_does_not_resolve() {
    let (_dir, path, offset) = stage_chain(
        "installer.exe",
        "test_multivol.part2.rar",
        "test_multivol.part3.rar",
    );

    let archive = Archive::open_at_offset(&path, offset).expect("the open itself still succeeds");
    assert_eq!(
        archive.payload_access(),
        PayloadAccess::InPlace,
        "the in-place arm accepts it — the naming failure is downstream of the open"
    );

    let err = archive
        .list_files()
        .expect_err("the SDK asks for `jnstaller.rar`, which is not there");
    let text = err.to_string();
    assert!(
        text.contains("next volume"),
        "the failure must be the missing-volume one, not something else: {text}"
    );
}

/// Volumes after the first must be `.rar`, whatever the first one is.
#[test]
#[serial_test::file_serial(rar)]
fn later_volumes_keeping_the_executable_extension_do_not_resolve() {
    let (_dir, path, offset) = stage_chain(
        "installer.part1.exe",
        "installer.part2.exe",
        "installer.part3.exe",
    );

    let archive = Archive::open_at_offset(&path, offset).expect("open the SFX at its offset");
    let err = archive
        .list_files()
        .expect_err("the SDK asks for `installer.part2.rar`, not `.part2.exe`");
    assert!(
        err.to_string().contains("next volume"),
        "the failure must be the missing-volume one: {err}"
    );
}
