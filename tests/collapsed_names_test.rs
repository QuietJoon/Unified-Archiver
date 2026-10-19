//! Header-only listing coverage diagnostic (ticgit 2a88cd7f).
#![cfg(feature = "v2-api")]

use unified_archive::v2::ReadArchive;

#[cfg(feature = "zip-read")]
mod zip_cases {
    use super::*;
    use std::io::Write;
    use std::path::Path;
    use unified_archive::ArchiveError;

    #[cfg(feature = "zip-crypto")]
    const PASSWORD: &str = "fixture-password";

    fn write_zip(path: &Path, names: &[&str], encrypted: bool) {
        let mut writer = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        #[cfg(feature = "zip-crypto")]
        let options = if encrypted {
            options.with_aes_encryption(zip::AesMode::Aes256, PASSWORD)
        } else {
            options
        };
        #[cfg(not(feature = "zip-crypto"))]
        assert!(!encrypted);
        for (i, name) in names.iter().enumerate() {
            writer.start_file(*name, options).unwrap();
            writer.write_all(format!("payload-{i}").as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    fn rename(bytes: &mut [u8], from: &[u8], to: &[u8]) {
        assert_eq!(from.len(), to.len());
        let mut patched = 0;
        for i in 0..=bytes.len() - from.len() {
            if &bytes[i..i + from.len()] == from {
                bytes[i..i + from.len()].copy_from_slice(to);
                patched += 1;
            }
        }
        assert_eq!(patched, 2, "one local and one central header");
    }

    fn assert_sorted_collapsed_names_without_a_password(encrypted: bool) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("duplicates.zip");
        write_zip(
            &path,
            &["z.txt", "y.txt", "a.txt", "b.txt", "u.txt"],
            encrypted,
        );
        let mut bytes = std::fs::read(&path).unwrap();
        rename(&mut bytes, b"y.txt", b"z.txt");
        rename(&mut bytes, b"b.txt", b"a.txt");
        std::fs::write(&path, bytes).unwrap();

        // No password is supplied, even for the real AES-encrypted fixture.
        let archive = ReadArchive::open(&path).unwrap();
        assert_eq!(archive.collapsed_names().unwrap(), ["a.txt", "z.txt"]);
        assert_eq!(archive.list_files().unwrap().len(), 3);
        assert_eq!(archive.collapsed_names().unwrap(), ["a.txt", "z.txt"]);
        assert!(matches!(
            archive.extract_to_memory("a.txt"),
            Err(ArchiveError::OperationBlocked { .. })
        ));
        if encrypted {
            assert!(matches!(
                archive.extract_to_memory("u.txt"),
                Err(ArchiveError::Password { .. })
            ));
        } else {
            assert_eq!(archive.extract_to_memory("u.txt").unwrap(), b"payload-4");
        }
    }

    #[test]
    fn differing_duplicate_payloads_report_sorted_names_without_a_password() {
        assert_sorted_collapsed_names_without_a_password(false);
    }

    #[cfg(feature = "zip-crypto")]
    #[test]
    fn encrypted_duplicate_payloads_report_sorted_names_without_a_password() {
        assert_sorted_collapsed_names_without_a_password(true);
    }

    #[test]
    fn distinct_names_report_none_even_when_payload_crc_is_bad() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("damaged.zip");
        write_zip(&path, &["a.txt", "b.txt"], false);
        let mut bytes = std::fs::read(&path).unwrap();
        let payload = bytes.windows(9).position(|w| w == b"payload-0").unwrap();
        bytes[payload] ^= 0xff;
        std::fs::write(&path, bytes).unwrap();

        let archive = ReadArchive::open(&path).unwrap();
        assert!(archive.collapsed_names().unwrap().is_empty());
        assert_eq!(archive.list_files().unwrap().len(), 2);
        assert!(archive.extract_to_memory("a.txt").is_err());
    }

    #[test]
    fn unattributable_collapse_refuses_both_diagnostic_and_listing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("unattributed.zip");
        write_zip(&path, &["a.txt", "dup0.txt", "dup1.txt", "z.txt"], false);
        let mut bytes = std::fs::read(&path).unwrap();
        rename(&mut bytes, b"dup1.txt", b"dup0.txt");
        let eocd = bytes.windows(4).rposition(|w| w == b"PK\x05\x06").unwrap();
        bytes[eocd + 8..eocd + 10].copy_from_slice(&3u16.to_le_bytes());
        bytes[eocd + 10..eocd + 12].copy_from_slice(&3u16.to_le_bytes());
        std::fs::write(&path, bytes).unwrap();

        let archive = ReadArchive::open(&path).unwrap();
        assert!(matches!(
            archive.collapsed_names(),
            Err(ArchiveError::OperationBlocked { operation, .. }) if operation == "collapsed_names"
        ));
        assert!(matches!(
            archive.list_files(),
            Err(ArchiveError::OperationBlocked { operation, .. }) if operation == "list_files"
        ));
    }

    #[test]
    fn normalization_collisions_preserve_records_and_are_not_collapses() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("normalized.zip");
        write_zip(&path, &["sub/a.txt", "sub\\a.txt"], false);
        let archive = ReadArchive::open(&path).unwrap();
        assert!(archive.collapsed_names().unwrap().is_empty());
        let entries = archive.list_files().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path(), entries[1].path());
    }
}

#[test]
fn other_backends_report_no_collapsed_names() {
    let fixtures: &[&str] = &[
        #[cfg(feature = "libarchive")]
        "test.tar.gz",
        #[cfg(feature = "sevenzip")]
        "test.7z",
        #[cfg(feature = "rar-support")]
        "test.rar",
    ];
    for fixture in fixtures {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        let archive = ReadArchive::open(path).unwrap();
        assert!(archive.collapsed_names().unwrap().is_empty(), "{fixture}");
    }
}
