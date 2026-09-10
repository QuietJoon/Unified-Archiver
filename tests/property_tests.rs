//! Invariants over archives, split by what they actually need
//! (review 0002, findings R0002-0070 and R0002-0080).
//!
//! **R0002-0070.** This file used `proptest!` for everything, but almost
//! nothing here was generated. Most properties drew a *filename* from the three
//! committed fixtures and a loop count from a range, so proptest ran hundreds
//! of trials over the same three archives, differing only in how many times
//! each assertion was repeated. One property's whole input was
//! `_dummy in 0u8..1` — a strategy with exactly one value. A shrinking search
//! over that cannot discover anything: there is nothing to shrink, and no
//! archive shape outside the three files is ever reached.
//!
//! So the two kinds of test are now separate:
//!
//!   * **Table-driven** (`#[test]`) for the fixed-fixture invariants. Each
//!     asserts once per fixture, which is the entire input space, and states
//!     which fixture failed. Repeating an assertion N times was never the point
//!     — where idempotence is the property, it is asserted directly with a
//!     fixed, explicit count.
//!   * **`proptest!`** for properties with a real input space: archives built
//!     from generated member names and payloads.
//!
//! **R0002-0080.** `#[serial_test::file_serial(rar)]` was on every property
//! function, including ones whose chosen fixture was ZIP and builds without
//! `rar-support` at all. UnRAR's SDK does need process-wide serialisation
//! (AD 0019), but taking that lock around ZIP work serialises tests that have
//! no reason to wait for each other. The RAR cases are now their own
//! functions, and only they take the lock.
#![cfg(feature = "read")]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
#[cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
use proptest::prelude::*;
use std::path::PathBuf;
#[cfg(feature = "rar-support")]
use unified_archive::EntryType;
use unified_archive::{Archive, ArchiveFormat};

/// Helper to get test fixtures directory
fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Where generated archives are written so a failure leaves them behind.
///
/// A `tempfile::TempDir` deletes the evidence at the exact moment it becomes
/// interesting. These land in the repository instead — and
/// `tests/generated/` is git-ignored, so they are inspectable without ever
/// being committed.
/// A name no other case in this process will claim.
///
/// `Archive::create` opens with `create_new`, so two cases that pick the same
/// name collide with `File exists` — which is how the first version of these
/// properties failed, having keyed the name on the member count.
#[cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
fn generated_name(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{prefix}-{}-{}.zip",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

#[cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
fn generated_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/generated");
    std::fs::create_dir_all(&dir).expect("create tests/generated");
    dir
}

/// The non-RAR fixtures this build can read, with their expected formats.
///
/// RAR is deliberately absent: its cases live in their own functions so the
/// UnRAR lock is not taken for archives that do not need it (R0002-0080).
fn lockless_fixtures() -> Vec<(&'static str, ArchiveFormat)> {
    let mut v = Vec::new();
    if cfg!(feature = "zip-read") {
        v.push(("test.zip", ArchiveFormat::Zip));
    }
    if cfg!(feature = "sevenzip") {
        v.push(("test.7z", ArchiveFormat::SevenZip));
    }
    v
}

/// Every fixture the RAR-locked cases cover.
#[cfg(feature = "rar-support")]
fn rar_fixtures() -> Vec<(&'static str, ArchiveFormat)> {
    vec![("test.rar", ArchiveFormat::Rar5)]
}

// ── The invariants, as ordinary assertions over each fixture ─────────────────

/// Opening the same archive repeatedly reports the same format.
///
/// The count is fixed and small on purpose: idempotence either holds or it
/// does not, and a random number of repetitions tested nothing a fixed one
/// does not.
fn assert_format_is_stable(filename: &str, expected: ArchiveFormat) {
    let path = fixtures_dir().join(filename);
    for i in 0..3 {
        let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));
        assert_eq!(
            archive.format(),
            expected,
            "{filename}: format differed on open {i}"
        );
    }
}

/// `entry_count()` is stable and agrees with `list_files().len()`.
fn assert_entry_count_agrees(filename: &str) {
    let path = fixtures_dir().join(filename);
    let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));

    let first = archive
        .entry_count()
        .unwrap_or_else(|e| panic!("{filename}: entry_count: {e}"));
    assert!(
        first > 0,
        "{filename}: a committed fixture must hold entries"
    );
    for i in 0..3 {
        let again = archive
            .entry_count()
            .unwrap_or_else(|e| panic!("{filename}: entry_count: {e}"));
        assert_eq!(again, first, "{filename}: entry_count differed on call {i}");
    }
    let entries = archive
        .list_files()
        .unwrap_or_else(|e| panic!("{filename}: list_files: {e}"));
    assert_eq!(
        entries.len(),
        first,
        "{filename}: list_files().len() disagrees with entry_count()"
    );
}

/// Entry paths are unique within an archive.
fn assert_paths_unique(filename: &str) {
    let path = fixtures_dir().join(filename);
    let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));
    let entries = archive
        .list_files()
        .unwrap_or_else(|e| panic!("{filename}: list_files: {e}"));

    let mut paths: Vec<&str> = entries.iter().map(|e| e.path()).collect();
    let before = paths.len();
    paths.sort_unstable();
    paths.dedup();
    assert_eq!(paths.len(), before, "{filename}: duplicate entry paths");
}

/// Extraction to memory yields exactly the entry's declared size, and
/// streaming yields the same bytes.
fn assert_extraction_agrees(filename: &str) {
    let path = fixtures_dir().join(filename);
    let member = "test_file.txt";

    let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));
    let entry = archive
        .find_entry(member)
        .unwrap_or_else(|e| panic!("{filename}: find_entry: {e}"))
        .unwrap_or_else(|| panic!("{filename}: {member} is missing"));
    let declared = entry.size();

    let memory = Archive::open(&path)
        .unwrap_or_else(|e| panic!("open {filename}: {e}"))
        .extract_to_memory(member)
        .unwrap_or_else(|e| panic!("{filename}: extract_to_memory: {e}"));
    if let Some(size) = declared {
        assert_eq!(
            memory.len() as u64,
            size,
            "{filename}: extracted size disagrees with the declared size"
        );
    }

    #[cfg(feature = "read")]
    {
        use std::io::Read as _;
        let mut stream = Archive::open(&path)
            .unwrap_or_else(|e| panic!("open {filename}: {e}"))
            .extract_to_stream(member, unified_archive::StreamBound::Unbounded)
            .unwrap_or_else(|e| panic!("{filename}: extract_to_stream: {e}"));
        let mut streamed = Vec::new();
        stream
            .read_to_end(&mut streamed)
            .unwrap_or_else(|e| panic!("{filename}: read_to_end: {e}"));
        assert_eq!(
            streamed, memory,
            "{filename}: streaming and memory extraction disagree"
        );
    }
}

/// `find_entry` agrees with filtering `list_files`.
fn assert_find_entry_agrees(filename: &str) {
    let path = fixtures_dir().join(filename);
    let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));
    let wanted = "test_file.txt";

    let via_find = archive
        .find_entry(wanted)
        .unwrap_or_else(|e| panic!("{filename}: find_entry: {e}"));
    let entries = archive
        .list_files()
        .unwrap_or_else(|e| panic!("{filename}: list_files: {e}"));
    let via_filter = entries.iter().find(|e| e.path() == wanted);

    match (via_find, via_filter) {
        (Some(a), Some(b)) => assert_eq!(a.path(), b.path(), "{filename}: different entries found"),
        (None, None) => {}
        (found, filtered) => panic!(
            "{filename}: find_entry and filtering disagree on whether {wanted} exists \
             (find_entry: {}, filter: {})",
            found.is_some(),
            filtered.is_some()
        ),
    }
}

/// Repeated validation reports the same numbers.
#[cfg(feature = "integrity")]
fn assert_validation_is_stable(filename: &str) {
    let path = fixtures_dir().join(filename);
    let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open {filename}: {e}"));

    let first = archive
        .validate_integrity()
        .unwrap_or_else(|e| panic!("{filename}: validate_integrity: {e}"));
    for i in 0..3 {
        let again = archive
            .validate_integrity()
            .unwrap_or_else(|e| panic!("{filename}: validate_integrity: {e}"));
        assert_eq!(
            (
                again.total_entries(),
                again.validated(),
                again.failed().len()
            ),
            (
                first.total_entries(),
                first.validated(),
                first.failed().len()
            ),
            "{filename}: validation report differed on run {i}"
        );
    }
}

// ── Lock-free cases: ZIP and 7z ─────────────────────────────────────────────

#[test]
fn formats_are_stable_across_opens() {
    for (filename, expected) in lockless_fixtures() {
        assert_format_is_stable(filename, expected);
    }
}

#[test]
fn entry_counts_agree_with_listings() {
    for (filename, _) in lockless_fixtures() {
        assert_entry_count_agrees(filename);
    }
}

#[test]
fn entry_paths_are_unique() {
    for (filename, _) in lockless_fixtures() {
        assert_paths_unique(filename);
    }
}

#[test]
fn extraction_routes_agree() {
    for (filename, _) in lockless_fixtures() {
        assert_extraction_agrees(filename);
    }
}

#[test]
fn find_entry_agrees_with_filtering() {
    for (filename, _) in lockless_fixtures() {
        assert_find_entry_agrees(filename);
    }
}

#[cfg(feature = "integrity")]
#[test]
fn validation_reports_are_stable() {
    for (filename, _) in lockless_fixtures() {
        assert_validation_is_stable(filename);
    }
}

// ── RAR cases: the only ones that take the UnRAR lock (R0002-0080) ──────────

/// Every invariant above, for RAR, under the process-wide UnRAR lock.
///
/// One function rather than six: the lock is the expensive part, so taking it
/// once for the whole set is strictly better than six acquisitions — and it
/// keeps the AD 0019 serialisation requirement in exactly one place.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn rar_invariants_hold() {
    for (filename, expected) in rar_fixtures() {
        assert_format_is_stable(filename, expected);
        assert_entry_count_agrees(filename);
        assert_paths_unique(filename);
        assert_extraction_agrees(filename);
        assert_find_entry_agrees(filename);
        #[cfg(feature = "integrity")]
        assert_validation_is_stable(filename);
    }
}

/// RAR file entries carry a CRC32.
///
/// This was the `_dummy in 0u8..1` property — a proptest strategy with one
/// value, so proptest's search had nothing to search. It is an assertion.
#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn rar_file_entries_carry_crc32() {
    let path = fixtures_dir().join("test.rar");
    let archive = Archive::open(&path).expect("open test.rar");
    let entries = archive.list_files().expect("list test.rar");

    let files: Vec<_> = entries
        .iter()
        .filter(|e| e.entry_type() == EntryType::File)
        .collect();
    assert!(!files.is_empty(), "test.rar must hold file entries");
    for entry in files {
        assert!(
            entry.crc32().is_some(),
            "file entry '{}' in test.rar should carry a CRC32",
            entry.path()
        );
    }
}

// ── Properties with a real input space (R0002-0070) ─────────────────────────

/// Archive-internal member names: the shapes a ZIP may legitimately hold.
///
/// The generator encodes the crate's *portable path policy*
/// (`security::portable_segment_reason`) rather than rediscovering it one
/// failure at a time. A segment may contain dots and spaces — `.hidden` and
/// `archive.tar.gz` are ordinary names — but must not be `.` or `..`, must not
/// end with `.` or a space, must not contain `:`, and must not be a Windows
/// reserved device name. Generating those tests the crate's *refusal*, which
/// belongs to the security tests that own it, not to a round-trip property.
///
/// Worth recording how this arrived: the first version filtered nothing, and
/// the property found `"."` on its first run; the second filtered all-dot
/// segments and it then found `"A."`. That is the input space the old
/// fixed-fixture version did not have — it drew only *which of three committed
/// archives to reopen*, so it could not produce a member name at all, let
/// alone a pathological one. Reading the validator was faster than guessing,
/// and is what the strategy now mirrors.
#[cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
fn member_name_strategy() -> impl Strategy<Value = String> {
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    proptest::collection::vec(
        "[a-zA-Z0-9 ._-]{1,12}".prop_filter(
            "segment must satisfy the portable path policy",
            |seg: &String| {
                !seg.chars().all(|c| c == '.')
                    && !seg.ends_with('.')
                    && !seg.ends_with(' ')
                    && !RESERVED
                        .iter()
                        .any(|r| seg.eq_ignore_ascii_case(r))
                    // A reserved name with an extension is also reserved on
                    // Windows (`CON.txt`), and the validator applies that rule.
                    && !RESERVED.iter().any(|r| {
                        seg.split('.')
                            .next()
                            .is_some_and(|stem| stem.eq_ignore_ascii_case(r))
                    })
            },
        ),
        1..4,
    )
    .prop_map(|parts| parts.join("/"))
}

#[cfg(all(feature = "zip-read", feature = "zip-write", feature = "create"))]
proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// A generated ZIP round-trips every member, by name and by bytes.
    ///
    /// This is what the file was missing: the archive itself varies. Names,
    /// depths, payload lengths and member counts are all drawn, so a shrinking
    /// search has somewhere to go — and the earlier version, which only drew
    /// which of three committed files to reopen, could not have found a
    /// name-handling or empty-payload defect at all.
    #[test]
    fn a_generated_zip_round_trips(
        members in proptest::collection::vec(
            (member_name_strategy(), proptest::collection::vec(any::<u8>(), 0..64)),
            1..6,
        ),
    ) {
        // The generated set has to be a COHERENT namespace, because an
        // incoherent one tests a different property.
        //
        // Two members at one path is the duplicate-handling property, and one
        // member's name being another's parent directory is the
        // file-versus-directory conflict property — both are owned by their own
        // tests, and both are correctly REFUSED by the write namespace gate.
        // Generating them here produced failures about the gate doing its job:
        // this property found `["-/-", "-"]`, where `-` is both the parent
        // directory of the first member and a file in its own right.
        //
        // Filtering here rather than in the strategy keeps the strategy about
        // what a *name* may look like and this about what a *set* may contain.
        let mut seen = std::collections::HashSet::new();
        let mut members: Vec<_> = members
            .into_iter()
            .filter(|(name, _)| seen.insert(name.clone()))
            .collect();
        // Drop any member that is an ancestor path of another. Shortest first,
        // so an ancestor is always considered before its descendants.
        members.sort_by_key(|(name, _)| name.len());
        let mut kept: Vec<(String, Vec<u8>)> = Vec::new();
        for (name, data) in members {
            let is_ancestor_of_kept = kept
                .iter()
                .any(|(other, _)| other.starts_with(&format!("{name}/")));
            let has_kept_ancestor = kept
                .iter()
                .any(|(other, _)| name.starts_with(&format!("{other}/")));
            if !is_ancestor_of_kept && !has_kept_ancestor {
                kept.push((name, data));
            }
        }
        let members = kept;
        prop_assume!(!members.is_empty());

        let path = generated_dir().join(generated_name("roundtrip"));

        {
            let mut archive = Archive::create(
                &path,
                unified_archive::CompressionOptions::try_new(ArchiveFormat::Zip)
                    .map_err(|e| TestCaseError::fail(format!("options: {e}")))?,
            )
            .map_err(|e| TestCaseError::fail(format!("create: {e}")))?;
            for (name, data) in &members {
                archive
                    .add_file_from_data(name, data)
                    .map_err(|e| TestCaseError::fail(format!("add {name}: {e}")))?;
            }
            archive
                .finish()
                .map_err(|e| TestCaseError::fail(format!("finish: {e}")))?;
        }

        let archive = Archive::open(&path)
            .map_err(|e| TestCaseError::fail(format!("reopen: {e}")))?;
        let listed = archive
            .list_files()
            .map_err(|e| TestCaseError::fail(format!("list: {e}")))?;

        prop_assert_eq!(
            listed.len(),
            members.len(),
            "every generated member must be listed"
        );
        for (name, data) in &members {
            let got = archive
                .extract_to_memory(name)
                .map_err(|e| TestCaseError::fail(format!("extract {name}: {e}")))?;
            prop_assert_eq!(&got, data, "payload differs for {}", name);
        }

        // Only remove it on success: a failing case leaves the archive in
        // tests/generated/ to be looked at.
        let _ = std::fs::remove_file(&path);
    }

    /// A member's declared size always equals the bytes it yields.
    #[test]
    fn a_generated_members_declared_size_matches_its_payload(
        payload in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let path = generated_dir().join(generated_name("declared"));
        {
            let mut archive = Archive::create(
                &path,
                unified_archive::CompressionOptions::try_new(ArchiveFormat::Zip)
                    .map_err(|e| TestCaseError::fail(format!("options: {e}")))?,
            )
            .map_err(|e| TestCaseError::fail(format!("create: {e}")))?;
            archive
                .add_file_from_data("member.bin", &payload)
                .map_err(|e| TestCaseError::fail(format!("add: {e}")))?;
            archive
                .finish()
                .map_err(|e| TestCaseError::fail(format!("finish: {e}")))?;
        }

        let archive = Archive::open(&path)
            .map_err(|e| TestCaseError::fail(format!("reopen: {e}")))?;
        let entry = archive
            .find_entry("member.bin")
            .map_err(|e| TestCaseError::fail(format!("find_entry: {e}")))?
            .ok_or_else(|| TestCaseError::fail("member.bin missing"))?;
        prop_assert_eq!(entry.size(), Some(payload.len() as u64));

        let got = archive
            .extract_to_memory("member.bin")
            .map_err(|e| TestCaseError::fail(format!("extract: {e}")))?;
        prop_assert_eq!(got.len(), payload.len());

        let _ = std::fs::remove_file(&path);
    }
}
