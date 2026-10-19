//! Selected special entries must be reported when bulk extraction skips them.
#![cfg(all(feature = "v2-api", any(feature = "zip-read", feature = "sevenzip")))]

use std::path::Path;
use unified_archive::{
    ArchiveWarning, EntryType, ExtractionOptions,
    error::{EntrySkipReason, UnsupportedEntryKind},
    v2::ReadArchive,
};

const SPECIAL: [(&str, u32, UnsupportedEntryKind); 5] = [
    ("nodes/pipe", 0o010644, UnsupportedEntryKind::Fifo),
    (
        "nodes/character",
        0o020644,
        UnsupportedEntryKind::CharacterDevice,
    ),
    ("nodes/block", 0o060644, UnsupportedEntryKind::BlockDevice),
    ("nodes/socket", 0o140644, UnsupportedEntryKind::Socket),
    ("nodes/unknown", 0o030644, UnsupportedEntryKind::Other),
];

#[cfg(feature = "zip-read")]
fn build_zip(path: &Path) {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .unix_permissions(0o644);
    for (name, _, _) in SPECIAL {
        writer.start_file(name.replace('/', "\\"), options).unwrap();
        writer.write_all(b"special payload").unwrap();
    }
    writer.start_file("plain.txt", options).unwrap();
    writer.write_all(b"ordinary payload").unwrap();
    writer.finish().unwrap();

    // ZipWriter masks type bits in unix_permissions. Set the raw Unix mode in
    // each central-directory external attribute word, which has no checksum.
    let mut bytes = std::fs::read(path).unwrap();
    let headers: Vec<_> = bytes
        .windows(4)
        .enumerate()
        .filter_map(|(i, signature)| (signature == b"PK\x01\x02").then_some(i))
        .collect();
    assert_eq!(headers.len(), SPECIAL.len() + 1);
    for (header, (_, mode, _)) in headers.into_iter().zip(SPECIAL) {
        bytes[header + 5] = 3; // Unix host in version-made-by
        bytes[header + 38..header + 42].copy_from_slice(&(mode << 16).to_le_bytes());
    }
    std::fs::write(path, bytes).unwrap();
}

#[cfg(feature = "sevenzip")]
fn build_sevenz(path: &Path) {
    let mut writer = sevenz_rust2::ArchiveWriter::create(path).unwrap();
    for (name, mode, _) in SPECIAL {
        let mut entry = sevenz_rust2::ArchiveEntry::new_file(&name.replace('/', "\\"));
        entry.has_windows_attributes = true;
        entry.windows_attributes = (mode << 16) | 0x8000;
        writer
            .push_archive_entry(entry, Some(&b"special payload"[..]))
            .unwrap();
    }
    // No attributes must continue to mean an ordinary file, not a special node.
    writer
        .push_archive_entry(
            sevenz_rust2::ArchiveEntry::new_file("plain.txt"),
            Some(&b"ordinary payload"[..]),
        )
        .unwrap();
    writer.finish().unwrap();
}

fn exercise(path: &Path, base: &Path, expect_absent_mode: bool) {
    let archive = ReadArchive::open(path).unwrap();
    let entries = archive.list_files().unwrap();
    assert_eq!(entries.len(), SPECIAL.len() + 1);
    for (name, _, _) in SPECIAL {
        let entry = entries.iter().find(|entry| entry.path() == name).unwrap();
        assert_eq!(entry.entry_type(), EntryType::Other, "{name}");
    }
    let plain = entries
        .iter()
        .find(|entry| entry.path() == "plain.txt")
        .unwrap();
    assert!(plain.is_file());
    if expect_absent_mode {
        assert_eq!(plain.permissions(), None);
    }
    let selected = entries
        .iter()
        .find(|entry| entry.path() == "nodes/pipe")
        .unwrap();
    for route in ["all", "some", "files", "ids", "filtered", "ordinary-only"] {
        let dest = base.join(route);
        let options = ExtractionOptions::new(&dest);
        let result = match route {
            "all" => archive.extract_all(options),
            "some" => archive.extract_some(|entry| entry.path() == "nodes/pipe", options),
            "files" => archive.extract_files(&["nodes/pipe"], options),
            "ids" => archive.extract_by_ids(&[selected.id()], options),
            "filtered" => archive.extract_filtered(|entry| entry.path() == "nodes/pipe", options),
            "ordinary-only" => archive.extract_some(|entry| entry.is_file(), options),
            _ => unreachable!(),
        }
        .unwrap();
        let expected: Vec<_> = match route {
            "all" => SPECIAL
                .iter()
                .map(|(name, _, kind)| (*name, *kind))
                .collect(),
            "ordinary-only" => vec![],
            _ => vec![("nodes/pipe", UnsupportedEntryKind::Fifo)],
        };
        assert_eq!(
            result.warnings().len(),
            expected.len(),
            "{route}: {:?}",
            result.warnings()
        );
        for (name, expected_kind) in expected {
            assert!(
                result.warnings().iter().any(|warning| matches!(warning,
                    ArchiveWarning::SkippedUnsupportedEntry { path, kind, reason, .. }
                        if path == name && *kind == expected_kind
                            && *reason == EntrySkipReason::UnsupportedKindOnExtract
                )),
                "{route}: missing {name}/{expected_kind:?}: {:?}",
                result.warnings()
            );
        }
        assert!(
            !dest.join("nodes").exists(),
            "{route}: skipped entries must not create parent directories"
        );
        if route == "all" || route == "ordinary-only" {
            assert_eq!(
                std::fs::read(dest.join("plain.txt")).unwrap(),
                b"ordinary payload"
            );
        } else {
            assert!(!dest.join("plain.txt").exists());
        }
    }
}

#[cfg(feature = "zip-read")]
#[test]
fn zip_special_modes_warn_for_bulk_and_selected_extraction() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("special.zip");
    build_zip(&path);
    exercise(&path, temp.path(), false);
}

#[cfg(feature = "sevenzip")]
#[test]
fn sevenz_special_modes_warn_for_bulk_and_selected_extraction() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("special.7z");
    build_sevenz(&path);
    exercise(&path, temp.path(), true);
}
