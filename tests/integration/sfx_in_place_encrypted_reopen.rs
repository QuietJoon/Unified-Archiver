//! A password-bearing extraction of an in-place SFX handle reopens at the
//! offset instead of staging — ticgit `32ae28`, DEF-001.
//!
//! `Archive::open_at_offset` opens ZIP, RAR and 7z SFX payloads in place.
//! When the caller then supplies a password through `ExtractionOptions`,
//! the extraction paths reopen the archive so the backend gets the
//! passphrase — and that reopen used the handle's *outer* pathname
//! through `Archive::open_encrypted`, which resolves an embedded payload
//! only through its SFX fallback. The fallback stages. So for the one
//! combination "in-place handle + password", the temp-space saving the
//! in-place open had just made was handed straight back.
//!
//! # Why the ceiling cannot be the proof here
//!
//! The other in-place tests prove themselves with
//! `max_sfx_payload_size`: a payload above the caller's ceiling opens
//! anyway, which is impossible on a path that copies. That does not work
//! for this one, and the reason is worth stating so nobody re-adds it as
//! a stronger assertion than it is. `Archive::open_encrypted` takes no
//! `ExtractionLimits`, so its staging fallback uses the AD 0040 *default*
//! cap and never consults the caller's. A tiny ceiling therefore fails to
//! bind on the staged path too, and both paths pass.
//!
//! What does separate them is **reach**. SFX detection scans the first
//! `MAX_SCAN_SIZE` (1 MiB) of the file for a payload signature, while
//! `open_at_offset` is told exactly where the payload is. Put the payload
//! past a megabyte of stub and the staged reopen cannot find it at all:
//! before this fix the extraction failed, with the SFX-fallback error,
//! on a handle that had opened and listed perfectly well.

// In-place SFX opening plus password handling: `sfx` gates the offset
// open, `zip-crypto` the encrypted read (AD 0058 format features).
#![cfg(all(feature = "sfx", feature = "zip-read", feature = "zip-crypto"))]

use std::io::Write;
use std::path::{Path, PathBuf};

use unified_archive::archive::PayloadAccess;
use unified_archive::{Archive, ExtractionOptions};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// `MAX_SCAN_SIZE` in `src/sfx/limits.rs`. Not imported — it is
/// `pub(crate)` — so it is restated with the assertion that makes the
/// duplication safe: the test only needs the stub to be *at least* this
/// big, and it checks that it is.
const SFX_DETECTION_SCAN_WINDOW: usize = 1_048_576;

/// A shebang stub of `stub_len` bytes followed by `payload`.
///
/// The `.sh` name matters: every in-place arm is gated on an executable
/// extension.
fn build_sfx_with_stub_len(
    dir: &Path,
    name: &str,
    stub_len: usize,
    payload: &[u8],
) -> (PathBuf, u64) {
    let head = b"#!/bin/sh\necho 'sfx stub'\n# payload follows\n";
    assert!(stub_len > head.len(), "stub must fit its own shebang");
    let path = dir.join(name);
    let mut file = std::fs::File::create(&path).unwrap();
    file.write_all(head).unwrap();
    file.write_all(&vec![0u8; stub_len - head.len()]).unwrap();
    file.write_all(payload).unwrap();
    file.flush().unwrap();
    (path, stub_len as u64)
}

/// The load-bearing test.
///
/// A password-bearing `extract_all` on an in-place handle whose payload
/// sits beyond SFX detection's scan window. The reopen must use the
/// offset the handle already knows; the staged reopen cannot, because it
/// re-detects from scratch and the signature is out of its reach.
#[test]
fn password_extraction_of_an_in_place_handle_reopens_at_the_offset() {
    let dir = tempfile::tempdir().unwrap();
    let zip_bytes = std::fs::read(fixture("test_encrypted.zip")).expect("read test_encrypted.zip");

    let stub_len = SFX_DETECTION_SCAN_WINDOW + 4096;
    let (path, offset) = build_sfx_with_stub_len(dir.path(), "installer.sh", stub_len, &zip_bytes);
    assert!(
        offset as usize >= SFX_DETECTION_SCAN_WINDOW,
        "the payload must sit past the detection scan window, or this test \
         proves nothing: the staged reopen would find it"
    );

    let archive = Archive::open_at_offset(&path, offset).expect("in-place open at a known offset");
    assert_eq!(
        archive.payload_access(),
        PayloadAccess::InPlace,
        "the ZIP arm must serve this in place, or the premise is gone"
    );

    let dest = dir.path().join("out");
    let result = archive
        .extract_all(
            ExtractionOptions::new(&dest)
                .with_password("test123")
                .with_overwrite(true),
        )
        .expect(
            "a password-bearing extraction of an in-place handle must reopen at the offset; \
             before ticgit 32ae28 this reopened the outer path and failed in SFX detection",
        );
    assert!(!result.has_warnings(), "no warnings expected");

    let extracted: Vec<_> = std::fs::read_dir(&dest)
        .expect("destination exists")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .collect();
    assert!(
        !extracted.is_empty(),
        "the encrypted payload must actually have been written"
    );
}

/// The same combination with the payload *inside* the scan window still
/// works, which is the case that worked before too.
///
/// Here as a control: it is the input the old path handled, so a
/// regression that broke it would otherwise show up only as a silent
/// narrowing of what the fix covers.
#[test]
fn password_extraction_still_works_when_detection_could_have_found_it() {
    let dir = tempfile::tempdir().unwrap();
    let zip_bytes = std::fs::read(fixture("test_encrypted.zip")).expect("read test_encrypted.zip");
    let (path, offset) = build_sfx_with_stub_len(dir.path(), "installer.sh", 4096, &zip_bytes);

    let archive = Archive::open_at_offset(&path, offset).expect("in-place open");
    assert_eq!(archive.payload_access(), PayloadAccess::InPlace);

    let dest = dir.path().join("out");
    archive
        .extract_all(
            ExtractionOptions::new(&dest)
                .with_password("test123")
                .with_overwrite(true),
        )
        .expect("the short-stub case must keep working");
}

/// A wrong password must still be refused on the in-place reopen.
///
/// The fix routes around `Archive::open_encrypted`, so the check that the
/// passphrase still reaches the backend is not implied by the tests
/// above — both of those would pass equally well if the password were
/// being dropped and the fixture happened to be readable without one.
#[test]
fn a_wrong_password_is_still_refused_on_the_in_place_path() {
    let dir = tempfile::tempdir().unwrap();
    let zip_bytes = std::fs::read(fixture("test_encrypted.zip")).expect("read test_encrypted.zip");
    let (path, offset) = build_sfx_with_stub_len(dir.path(), "installer.sh", 4096, &zip_bytes);

    let archive = Archive::open_at_offset(&path, offset).expect("in-place open");
    let dest = dir.path().join("out");
    let err = archive
        .extract_all(
            ExtractionOptions::new(&dest)
                .with_password("not-the-password")
                .with_overwrite(true),
        )
        .expect_err("a wrong password must not extract");
    let text = err.to_string();
    assert!(
        text.to_lowercase().contains("password") || text.to_lowercase().contains("encrypt"),
        "the refusal must name the password, got: {text}"
    );
}
