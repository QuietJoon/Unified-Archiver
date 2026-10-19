use super::*;
use std::io::Cursor;

/// R0079-0015: the narrow `unsafe impl Send` on the FFI-handle owner
/// must keep compiling — `Archive`'s `Send` is derived from it.
#[test]
fn test_unrar_archive_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<UnrarArchive>();
}

/// R0076-0069: FILETIME conversion must keep the 100-ns sub-second
/// ticks instead of truncating to whole seconds.
#[test]
fn filetime_conversion_preserves_subsecond_ticks() {
    // Unix epoch + 1.5 s expressed as 100-ns FILETIME ticks.
    let ticks = (FILETIME_UNIX_EPOCH_DIFF_SECS + 1) * 10_000_000 + 5_000_000;
    let t = filetime_to_system_time(ticks as u32, (ticks >> 32) as u32)
        .expect("post-epoch timestamp converts");
    assert_eq!(
        t.duration_since(UNIX_EPOCH).unwrap(),
        std::time::Duration::new(1, 500_000_000)
    );
}

/// R0076-0069: the existing contract is unchanged — `None` for the
/// all-zero "missing" encoding and for pre-Unix-epoch values, even
/// when sub-second ticks are present.
#[test]
fn filetime_conversion_none_for_zero_and_pre_epoch() {
    assert!(filetime_to_system_time(0, 0).is_none());
    // One tick past 1601-01-01 is far before the Unix epoch.
    assert!(filetime_to_system_time(1, 0).is_none());
    // Just below the epoch boundary, with a non-zero sub-second part.
    let ticks = FILETIME_UNIX_EPOCH_DIFF_SECS * 10_000_000 - 1;
    assert!(filetime_to_system_time(ticks as u32, (ticks >> 32) as u32).is_none());
}

/// R0001-0019: the bulk drift guard's three refusals are all typed
/// `Format` errors tagged as RAR, so a swapped, grown, or truncated
/// archive fails closed with a diagnosable message instead of
/// extracting attacker-chosen entries.
#[test]
fn listing_drift_errors_are_rar_format_errors() {
    for err in [
        listing_drift_mismatch(3, "docs/a.txt", "docs/evil.txt"),
        listing_drift_extra(7, 5),
        listing_drift_eof(2, 5),
    ] {
        assert!(
            matches!(
                err,
                ArchiveError::Format {
                    format: Some(ArchiveFormat::Rar),
                    ..
                }
            ),
            "expected a RAR format error, got {:?}",
            err
        );
    }
}

/// R0001-0019: each drift refusal names the offending index and the
/// two sides being compared, so the operator can tell a swap from a
/// grow from a truncation.
#[test]
fn listing_drift_messages_identify_the_mismatch() {
    let swapped = listing_drift_mismatch(3, "docs/a.txt", "docs/evil.txt").to_string();
    assert!(swapped.contains("index 3"), "{}", swapped);
    assert!(swapped.contains("docs/a.txt"), "{}", swapped);
    assert!(swapped.contains("docs/evil.txt"), "{}", swapped);

    let grew = listing_drift_extra(7, 5).to_string();
    assert!(grew.contains('7') && grew.contains('5'), "{}", grew);

    let truncated = listing_drift_eof(2, 5).to_string();
    assert!(
        truncated.contains('2') && truncated.contains('5'),
        "{}",
        truncated
    );
}

/// R0076-0069: whole-second timestamps still convert exactly.
#[test]
fn filetime_conversion_whole_seconds() {
    let ticks = (FILETIME_UNIX_EPOCH_DIFF_SECS + 42) * 10_000_000;
    let t = filetime_to_system_time(ticks as u32, (ticks >> 32) as u32)
        .expect("post-epoch timestamp converts");
    assert_eq!(
        t.duration_since(UNIX_EPOCH).unwrap(),
        std::time::Duration::from_secs(42)
    );
}

/// Build a zeroed `RARHeaderDataEx` carrying an ASCII name, so the
/// name decode in `parse_header` has real input. Fields are written
/// by value only — the struct is `#[repr(C, packed)]`.
fn header_with_name(name: &str) -> RARHeaderDataEx {
    let mut header = RARHeaderDataEx::default();
    let mut wide = [0 as RarWchar; 1024];
    for (slot, ch) in wide.iter_mut().zip(name.chars()) {
        *slot = ch as RarWchar;
    }
    header.file_name_w = wide;
    header
}

/// ticgit b75cafb4: `st_mode` is stored unshifted. `33188` is the exact
/// value hand-decoded from `tests/fixtures/test.rar` (vint `a4 83 02`).
#[test]
fn a_unix_mode_is_read_unshifted() {
    assert_eq!(unix_mode_from_file_attr(33188), Some(0o644));
    assert_eq!(unix_mode_from_file_attr(0o100755), Some(0o755));
    // Directory: S_IFDIR instead of S_IFREG, same unshifted layout.
    assert_eq!(unix_mode_from_file_attr(0o40755), Some(0o755));
    assert_eq!(unix_mode_from_file_attr(0o120777), Some(0o777));
}

/// R0002-0024: RAR4 does **not** pack the mode into the upper 16 bits.
///
/// This test asserted the opposite, and asserted it for seven `unp_ver`
/// values, which is how a wrong assumption looks well covered. The shift was
/// the ZIP convention applied to a format that does not use it, and the
/// vendored SDK contradicts it three ways — see `unix_mode_from_file_attr`.
///
/// A RAR4 mode therefore decodes exactly like a RAR5 one, and a value with
/// the mode parked in the high half decodes to `None`: no `S_IFMT` bits are
/// present in the low half, so there is no Unix mode there to report.
#[test]
fn a_high_half_mode_is_not_a_unix_mode() {
    assert_eq!(
        unix_mode_from_file_attr(0o100644),
        Some(0o644),
        "a RAR4 header's mode is read exactly like a RAR5 header's"
    );
    assert_eq!(
        unix_mode_from_file_attr(0o100644 << 16),
        None,
        "nothing in RAR puts the mode in the high half; a word shaped like \
         that carries no Unix mode in the field the SDK reads"
    );
    assert_eq!(unix_mode_from_file_attr(0o40755 << 16), None);
}

/// ticgit b75cafb4's core complaint: `Some(0)` is a positive claim
/// that nobody may read the file, which is strictly worse than
/// admitting the mode is unknown. A field with no `S_IFMT` bits
/// holds no Unix mode, so it reports `None`.
///
/// This also covers RAR5's `HSYS_UNKNOWN` host: `dll.cpp` folds it
/// into the Unix arm (`HSType==HSYS_WINDOWS ? HOST_WIN32 :
/// HOST_UNIX`), so without the guard those entries would receive a
/// fabricated mode.
#[test]
fn no_file_type_bits_reports_none_not_mode_zero() {
    assert_eq!(unix_mode_from_file_attr(0), None);
    // A DOS attribute word (FILE_ATTRIBUTE_ARCHIVE) carries no type bits.
    assert_eq!(unix_mode_from_file_attr(0x20), None);
    // FILE_ATTRIBUTE_OFFLINE (0x1000) does land inside the S_IFMT mask, which
    // is why the caller gates on a Unix host before consulting this at all.
    assert_ne!(0x1000 & 0o170000, 0);
}

/// End-to-end through `parse_header`: the unpack is actually wired in, the
/// Unix and Windows hosts are separated, and R0002-0024's correction holds at
/// this level too.
#[test]
fn parse_header_unpacks_permissions_by_host() {
    // (a) RAR5 Unix host — the `tests/fixtures/test.rar` shape.
    let mut rar5 = header_with_name("test_file.txt");
    rar5.host_os = 3; // HOST_UNIX
    rar5.unp_ver = 50; // VER_PACK5
    rar5.file_attr = 33188; // 0o100644, unshifted
    let entry = parse_header(&rar5).expect("RAR5 Unix header parses");
    assert_eq!(entry.permissions, Some(0o644));
    assert_eq!(
        entry.attributes.as_ref().and_then(|a| a.windows),
        None,
        "a Unix host must not populate the Windows attribute field"
    );

    // (b) RAR4 Unix host — R0002-0024: the SAME unshifted layout. `unp_ver` no
    // longer changes the decode, so a RAR4 header carrying `0o100644` reports
    // `0o644` exactly as the RAR5 one does.
    let mut rar4 = header_with_name("test_file.txt");
    rar4.host_os = 3;
    rar4.unp_ver = 29; // VER_PACK, RAR 2.9/3.x
    rar4.file_attr = 0o100644;
    let entry = parse_header(&rar4).expect("RAR4 Unix header parses");
    assert_eq!(entry.permissions, Some(0o644));

    // (c) A RAR4 header whose mode sits in the high half — the shape the old
    // code expected — carries no readable mode.
    let mut shifted = header_with_name("test_file.txt");
    shifted.host_os = 3;
    shifted.unp_ver = 29;
    shifted.file_attr = 0o100644 << 16;
    let entry = parse_header(&shifted).expect("header parses");
    assert_eq!(entry.permissions, None);

    // (d) Windows host — unchanged: no permissions, attributes kept.
    let mut win = header_with_name("test_file.txt");
    win.host_os = 2; // HOST_WIN32
    win.unp_ver = 50;
    win.file_attr = 0x20; // FILE_ATTRIBUTE_ARCHIVE
    let entry = parse_header(&win).expect("Windows header parses");
    assert_eq!(entry.permissions, None);
    assert_eq!(
        entry.attributes.as_ref().and_then(|a| a.windows),
        Some(0x20)
    );
}

#[test]
fn rar5_vint_one_byte() {
    // Single-byte vint: high bit clear, payload is the lower 7 bits.
    let mut cursor = Cursor::new(vec![0x05u8]);
    assert_eq!(read_rar5_vint(&mut cursor).unwrap(), 5);
    assert_eq!(cursor.position(), 1);
}

#[test]
fn rar5_vint_zero() {
    let mut cursor = Cursor::new(vec![0x00u8]);
    assert_eq!(read_rar5_vint(&mut cursor).unwrap(), 0);
}

#[test]
fn rar5_vint_two_bytes() {
    // 0x81 = 10000001 → continuation set, payload 0x01.
    // 0x01 = 00000001 → high bit clear, payload 0x01.
    // Decoded: 1 | (1 << 7) = 0x81.
    let mut cursor = Cursor::new(vec![0x81, 0x01]);
    assert_eq!(read_rar5_vint(&mut cursor).unwrap(), 0x81);
    assert_eq!(cursor.position(), 2);
}

#[test]
fn rar5_vint_max_10_bytes() {
    // Ten bytes where only the last clears the high bit: a valid
    // (boundary-case) encoding. The plan calls this out as the
    // upper limit on byte count.
    let mut bytes = vec![0xFFu8; 9];
    bytes.push(0x7F);
    let mut cursor = Cursor::new(bytes);
    let v = read_rar5_vint(&mut cursor).expect("10-byte vint should decode");
    // No specific value assertion — we care that it accepts.
    // The decoded value fills 64 bits so must be >= 1.
    assert!(v != 0);
}

#[test]
fn rar5_vint_reject_more_than_10_bytes() {
    // 10 continuation bytes followed by a terminator → exceeds cap.
    let mut bytes = vec![0xFFu8; 10];
    bytes.push(0x01);
    let mut cursor = Cursor::new(bytes);
    assert!(read_rar5_vint(&mut cursor).is_err());
}

#[test]
fn rar5_vint_reject_eof_mid_continuation() {
    // High bit set on the only byte → continuation expected but
    // stream is exhausted.
    let mut cursor = Cursor::new(vec![0x80u8]);
    assert!(read_rar5_vint(&mut cursor).is_err());
}

/// R0079-0001: the listing must be repeat-safe — a second walk on
/// the same handle used to return zero entries because the UnRAR
/// handle was EOF-positioned after the first.
#[test]
#[serial_test::file_serial(rar)]
fn rar_list_files_repeat_safe() {
    let path = crate::test_utils::fixture("test.rar");
    let archive = UnrarArchive::open(&path).expect("open RAR fixture");

    let first = archive.list_files().expect("first listing");
    let second = archive.list_files().expect("second listing");

    assert!(!first.is_empty(), "first walk must see entries");
    assert!(!second.is_empty(), "second walk must see entries");
    assert_eq!(first.len(), second.len(), "listings must match");
}

/// R0079-0001: even after `self.handle` has been exhausted by a
/// direct header walk (the `is_encrypted()` / `list_files_for_limits`
/// call pattern), `list_files` must still return the full listing.
#[test]
#[serial_test::file_serial(rar)]
fn rar_list_files_full_after_handle_exhausted() {
    let path = crate::test_utils::fixture("test.rar");
    let archive = UnrarArchive::open(&path).expect("open RAR fixture");

    while archive.read_header().expect("walk header").is_some() {
        archive.skip_entry().expect("skip entry");
    }

    let listing = archive.list_files().expect("listing after exhaustion");
    assert!(
        !listing.is_empty(),
        "exhausted primary handle must not produce an empty listing"
    );
}

/// Assemble a RAR4 block with a valid HEAD_CRC. `body` is everything
/// after the 7-byte basic header (for a LONG_BLOCK that includes the
/// 4-byte ADD_SIZE field); `data` is the optional data area that follows
/// the header and is *not* covered by HEAD_CRC. HEAD_CRC is the low 16
/// bits of the standard CRC32 over HEAD_TYPE..end-of-header, matching the
/// vendored UnRAR's `GetCRC15` (R0081-0070).
fn rar4_block(head_type: u8, head_flags: u16, body: &[u8], data: &[u8]) -> Vec<u8> {
    let head_size = 7u16 + body.len() as u16;
    let mut after_crc = Vec::new();
    after_crc.push(head_type);
    after_crc.extend_from_slice(&head_flags.to_le_bytes());
    after_crc.extend_from_slice(&head_size.to_le_bytes());
    after_crc.extend_from_slice(body);
    let head_crc = (crc32fast::hash(&after_crc) & 0xFFFF) as u16;

    let mut block = head_crc.to_le_bytes().to_vec();
    block.extend_from_slice(&after_crc);
    block.extend_from_slice(data);
    block
}

/// Synthetic RAR4 block sequence: signature, main header, one
/// LONG_BLOCK (0x8000) file header with packed data, then a
/// recovery record block (type 0x78) declaring 5/100 blocks.
fn synthetic_rar4_with_recovery() -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature

    // Main archive header (type 0x73), head_size 13.
    buf.extend_from_slice(&rar4_block(0x73, 0, &[0u8; 6], &[]));

    // File header (type 0x74) with LONG_BLOCK set: head_size 32,
    // ADD_SIZE 5 → 21 remaining header bytes + 5 data bytes.
    let mut file_body = Vec::new();
    file_body.extend_from_slice(&5u32.to_le_bytes()); // ADD_SIZE
    file_body.extend_from_slice(&[0u8; 21]); // rest of file header
    buf.extend_from_slice(&rar4_block(0x74, 0x8000, &file_body, &[0xAB; 5]));

    // Recovery record (type 0x78): head_size 15 → 8 data bytes read
    // as total_blocks / recovery_blocks.
    let mut rec_body = Vec::new();
    rec_body.extend_from_slice(&100u32.to_le_bytes()); // total blocks
    rec_body.extend_from_slice(&5u32.to_le_bytes()); // recovery blocks
    buf.extend_from_slice(&rar4_block(0x78, 0, &rec_body, &[]));

    buf
}

/// Assemble a minimal RAR5 block: the 4-byte HEAD_CRC over the
/// HeaderSize vint plus `body`, then those bytes. `body` begins at
/// HeaderType. HEAD_CRC is the standard CRC32 of the HeaderSize-vint bytes
/// plus the body, matching the vendored UnRAR's `GetCRC50` (R0081-0071).
/// Only single-byte HeaderSize vints (body up to 127 bytes) are encoded,
/// which is all these tests require.
fn rar5_block(body: &[u8]) -> Vec<u8> {
    assert!(body.len() < 0x80, "test helper only encodes 1-byte vints");
    let size_vint = [body.len() as u8]; // HeaderSize as a 1-byte vint
    let mut crc_region = Vec::new();
    crc_region.extend_from_slice(&size_vint);
    crc_region.extend_from_slice(body);
    let crc = crc32fast::hash(&crc_region);

    let mut block = crc.to_le_bytes().to_vec();
    block.extend_from_slice(&crc_region);
    block
}

/// R0079-0025: HEAD_FLAGS 0x8000 is LONG_BLOCK, not a terminator —
/// the scan must walk past file headers to the trailing recovery
/// record instead of returning `None` at the first file block.
#[test]
fn rar4_recovery_scan_passes_long_block_file_headers() {
    let mut cursor = Cursor::new(synthetic_rar4_with_recovery());
    let pct =
        parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor).expect("synthetic RAR4 walk");
    assert_eq!(pct, Some(5));
}

/// R0079-0025: the walk still terminates on the 0x7B end-of-archive
/// block (and at EOF) — a recovery block after the end marker is
/// not reached.
#[test]
fn rar4_recovery_scan_stops_at_end_of_archive_block() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature

    // End-of-archive block (type 0x7B), head_size 7.
    buf.extend_from_slice(&rar4_block(0x7B, 0, &[], &[]));

    // Recovery block after the end marker — must not be reached.
    let mut rec_body = Vec::new();
    rec_body.extend_from_slice(&100u32.to_le_bytes());
    rec_body.extend_from_slice(&5u32.to_le_bytes());
    buf.extend_from_slice(&rar4_block(0x78, 0, &rec_body, &[]));

    let mut cursor = Cursor::new(buf);
    let pct =
        parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor).expect("synthetic RAR4 walk");
    assert_eq!(pct, None);
}

/// R0079-0025: EOF without a recovery block resolves to `Ok(None)`.
#[test]
fn rar4_recovery_scan_none_at_eof() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature

    // Main archive header only, head_size 13.
    buf.extend_from_slice(&rar4_block(0x73, 0, &[0u8; 6], &[]));

    let mut cursor = Cursor::new(buf);
    let pct =
        parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor).expect("synthetic RAR4 walk");
    assert_eq!(pct, None);
}

#[test]
fn rar5_vint_known_values() {
    // Pin a handful of known encodings so future refactors can't
    // silently change the decoded value.
    let cases: &[(&[u8], u64)] = &[
        (&[0x00], 0),
        (&[0x05], 5),
        (&[0x7F], 0x7F),
        (&[0x80, 0x01], 0x80),
        (&[0x81, 0x01], 0x81),
        (&[0xFF, 0x7F], 0x3FFF),
        (&[0xFF, 0xFF, 0xFF, 0x01], 0x3F_FFFF),
    ];
    for (bytes, expected) in cases {
        let mut cursor = Cursor::new(bytes.to_vec());
        let v = read_rar5_vint(&mut cursor).expect("stream decode");
        assert_eq!(v, *expected, "encoding {:x?}", bytes);
    }
}

/// R0080-0052: a clean end of the RAR5 block chain (zero bytes at a
/// block boundary) resolves to `Ok(None)`, not an error.
#[test]
fn rar5_recovery_clean_eof_is_none() {
    let mut cursor = Cursor::new(b"Rar!\x1A\x07\x01\x00".to_vec());
    let pct = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect("clean end of block chain is not an error");
    assert_eq!(pct, None);
}

/// R0080-0052: a CRC field truncated mid-read is corruption, never a
/// silent "no recovery record".
#[test]
fn rar5_recovery_truncated_crc_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    buf.extend_from_slice(&[0u8, 0]); // only 2 of the 4 CRC bytes
    let mut cursor = Cursor::new(buf);
    let err = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("a truncated CRC field must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0080-0055: a header_size that makes the next-block offset overflow
/// u64 is rejected as corruption rather than wrapping to an attacker
/// chosen offset.
#[test]
fn rar5_recovery_next_block_overflow_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    buf.extend_from_slice(&[0u8; 4]); // block CRC32
    buf.extend_from_slice(&[0xFFu8; 9]); // header_size vint continuation bytes
    buf.push(0x01); // vint terminator -> decodes to u64::MAX
    buf.push(0x01); // header_type = 1 (neither service nor end)
    buf.push(0x00); // header_flags = 0 (no extra/data areas)
    let mut cursor = Cursor::new(buf);
    let err = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("an overflowing next-block offset must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0080-0059: a partially-read RAR4 block header is corruption, not a
/// clean EOF that silently ends the scan.
#[test]
fn rar4_recovery_partial_block_header_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature (7 bytes)
    buf.extend_from_slice(&[0u8, 0, 0x73]); // only 3 of the 7 header bytes
    let mut cursor = Cursor::new(buf);
    let err = parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("a partial block header must be corruption, not clean EOF");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0080-0060: a RAR4 head_size below the 7-byte minimum is rejected as
/// corruption before any skip arithmetic.
#[test]
fn rar4_recovery_undersized_header_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature (7 bytes)
    buf.extend_from_slice(&[0u8, 0]); // HEAD_CRC
    buf.push(0x73); // HEAD_TYPE (main header)
    buf.extend_from_slice(&0u16.to_le_bytes()); // HEAD_FLAGS
    buf.extend_from_slice(&3u16.to_le_bytes()); // HEAD_SIZE = 3 (< 7 minimum)
    let mut cursor = Cursor::new(buf);
    let err = parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("head_size below 7 must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0081-0063: a second `unrar_lock()` on the same thread returns a typed
/// error instead of deadlocking on the non-reentrant mutex. A `try_lock`
/// would instead break legitimate cross-thread contention, so the guard
/// uses a thread-local sentinel.
#[test]
fn unrar_lock_rejects_same_thread_reentry() {
    let outer = unrar_lock().expect("first lock acquires");
    assert!(
        matches!(unrar_lock(), Err(ArchiveError::OperationBlocked { .. })),
        "a second same-thread unrar_lock must be rejected, not deadlock"
    );
    drop(outer);
    // The sentinel is cleared on drop, so a fresh acquisition succeeds.
    assert!(
        unrar_lock().is_ok(),
        "lock must re-acquire once the outer guard is dropped"
    );
}

/// R0081-0070: a RAR4 block whose HEAD_CRC does not match the header bytes
/// is rejected as corruption before any field is trusted.
#[test]
fn rar4_recovery_bad_header_crc_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature
    let mut block = rar4_block(0x73, 0, &[0u8; 6], &[]);
    block[0] ^= 0xFF; // corrupt the stored HEAD_CRC
    buf.extend_from_slice(&block);

    let mut cursor = Cursor::new(buf);
    let err = parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("a bad HEAD_CRC must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0081-0072: a LONG_BLOCK whose ADD_SIZE data area runs past the end of
/// the archive is rejected as corruption instead of seeking blindly past
/// EOF and reporting "no recovery record".
#[test]
fn rar4_recovery_add_size_past_eof_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature
    // File header (LONG_BLOCK) declaring a 4 KiB data area not present.
    let mut file_body = Vec::new();
    file_body.extend_from_slice(&4096u32.to_le_bytes()); // ADD_SIZE
    file_body.extend_from_slice(&[0u8; 21]); // rest of file header
    buf.extend_from_slice(&rar4_block(0x74, 0x8000, &file_body, &[]));

    let mut cursor = Cursor::new(buf);
    let err = parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("an ADD_SIZE past EOF must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

/// R0081-0071: a RAR5 block with a valid HEAD_CRC is accepted, so the walk
/// proceeds to interpret the header (here an end-of-archive marker, which
/// resolves to `Ok(None)`).
#[test]
fn rar5_recovery_valid_header_crc_end_of_archive() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    buf.extend_from_slice(&rar5_block(&[0x05, 0x00])); // header_type 5 (EOA), flags 0

    let mut cursor = Cursor::new(buf);
    let pct = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect("a valid header CRC must be accepted");
    assert_eq!(pct, None);
}

/// Encode a RAR5 vint (7 data bits per byte, high bit = "one more byte").
/// The percentage is one of these since RAR 6.10, so the tests below have to
/// speak the same encoding the parser reads.
fn rar5_vint(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}

/// A complete RAR5 archive holding exactly one block: the `"RR"` service
/// header carrying `percent` in the `FHEXTRA_SUBDATA` (0x07) extra-area
/// record, laid out the way the vendored UnRAR writes it.
///
/// Built here rather than taken from a fixture because the fixtures stop at
/// `-rr5p`: percentages above 255 need `rar -rr256p`..`-rr1000p`, and RAR
/// creation is not permitted anywhere in this suite.
fn rar5_archive_with_recovery_percent(percent: u64) -> Vec<u8> {
    // Extra-area record: size vint, then (type 0x07, subdata = percent vint).
    let mut record = rar5_vint(RAR5_FHEXTRA_SUBDATA);
    record.extend_from_slice(&rar5_vint(percent));
    let mut extra = rar5_vint(record.len() as u64);
    extra.extend_from_slice(&record);

    // Service header body from FileFlags onward. FileFlags 0 keeps the
    // optional fixed-width mtime and data CRC32 out of the layout.
    let mut tail = Vec::new();
    tail.extend_from_slice(&rar5_vint(0)); // FileFlags
    tail.extend_from_slice(&rar5_vint(0)); // UnpackedSize
    tail.extend_from_slice(&rar5_vint(0)); // Attributes
    tail.extend_from_slice(&rar5_vint(0)); // CompressionInfo
    tail.extend_from_slice(&rar5_vint(0)); // HostOS
    tail.extend_from_slice(&rar5_vint(2)); // NameSize
    tail.extend_from_slice(b"RR"); // the name that makes this a recovery record
    tail.extend_from_slice(&extra); // the extra area is the header's suffix

    let mut body = Vec::new();
    body.extend_from_slice(&rar5_vint(3)); // HeaderType: service
    body.extend_from_slice(&rar5_vint(0x0001)); // HeaderFlags: extra area present
    body.extend_from_slice(&rar5_vint(extra.len() as u64)); // ExtraAreaSize
    body.extend_from_slice(&tail);

    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    buf.extend_from_slice(&rar5_block(&body));
    buf
}

/// The ordinary case, and the control for the one below: a `-rr5p` archive
/// reads back as 5 through the structural extra-area parse.
#[test]
fn rar5_recovery_reads_the_subdata_percentage() {
    let mut cursor = Cursor::new(rar5_archive_with_recovery_percent(5));
    let pct = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect("a well-formed RR service header is not an error");
    assert_eq!(pct, Some(5));
}

/// ticgit 7ca208: the percentages that did not fit the old `Option<u8>`.
///
/// RAR 6.10 stores this value as a vint and raised the ceiling from 99% to
/// 1000%, so `rar -rr256p` and `rar -rr1000p` are ordinary archives. Against
/// the old signature the `u8::try_from` in the RAR5 walk failed for every one
/// of them and the caller was told `None` — "percentage cannot be
/// determined" — for a number sitting in plain sight in the header. 256 is
/// the first value that behaved that way; 1000 is the format's own maximum.
#[test]
fn rar5_recovery_carries_percentages_above_a_byte() {
    for percent in [256u64, 300, 999, 1000] {
        let mut cursor = Cursor::new(rar5_archive_with_recovery_percent(percent));
        let pct = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
            .unwrap_or_else(|e| panic!("-rr{percent}p is a valid archive, not damage: {e}"));
        assert_eq!(
            pct,
            Some(percent as u16),
            "-rr{percent}p must report {percent}, not a truncation and not the \
             `None` the `u8` return type used to force"
        );
    }
}

/// The `u16` is a widening, not an "anything goes": the subdata vint is a
/// `u64` with no ceiling of its own, so a value an order of magnitude past
/// what RAR can emit is a malformed record rather than a percentage. It stays
/// on the documented `None` branch — the same place `u8` used to put 256.
#[test]
fn rar5_recovery_still_rejects_a_percentage_past_u16() {
    let mut cursor = Cursor::new(rar5_archive_with_recovery_percent(u64::from(u16::MAX) + 1));
    let pct = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect("an out-of-range percentage is not damage either");
    assert_eq!(pct, None);
}

/// The RAR4 walk keeps its own bound. It stores no percentage field — the
/// number is `recovery_blocks / total_blocks * 100`, capped at 100 — so the
/// widened return type buys representation only here. A record claiming more
/// recovery blocks than total blocks still reports 100, not 200.
#[test]
fn rar4_recovery_is_still_capped_at_one_hundred() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x00"); // RAR4 signature

    let mut rec_body = Vec::new();
    rec_body.extend_from_slice(&10u32.to_le_bytes()); // total blocks
    rec_body.extend_from_slice(&20u32.to_le_bytes()); // recovery blocks -> 200%
    buf.extend_from_slice(&rar4_block(0x78, 0, &rec_body, &[]));

    let mut cursor = Cursor::new(buf);
    let pct =
        parse_rar4_recovery(Path::new("synthetic.rar"), &mut cursor).expect("synthetic RAR4 walk");
    assert_eq!(pct, Some(100));
}

/// R0081-0071: a RAR5 block whose HEAD_CRC does not match the header is
/// rejected as corruption before the header is treated as authoritative.
#[test]
fn rar5_recovery_bad_header_crc_is_corruption() {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    let mut block = rar5_block(&[0x05, 0x00]);
    block[0] ^= 0xFF; // corrupt the stored CRC
    buf.extend_from_slice(&block);

    let mut cursor = Cursor::new(buf);
    let err = parse_rar5_recovery(Path::new("synthetic.rar"), &mut cursor)
        .expect_err("a bad header CRC must be corruption");
    assert!(matches!(err, ArchiveError::Corruption { .. }));
}

// ── UCM_CHANGEVOLUME handling (ticgit d3cfce) ──

/// Build a bare context for driving the trampoline directly. `progress` is
/// `None`, which is the only field the volume-change arms read nothing from —
/// they touch `abort` and nothing else.
fn volume_test_context() -> UnrarExtractContext<'static> {
    UnrarExtractContext::new("test", None, 0, None)
}

#[test]
fn review_0076_declared_progress_saturates() {
    let mut context = volume_test_context();
    context.advance_declared(u64::MAX - 1);
    context.advance_declared(2);
    assert_eq!(context.bytes_before, u64::MAX);
}

#[test]
fn review_0076_payload_and_reported_progress_saturate() {
    use std::ops::ControlFlow;
    use std::sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    };

    let reported = Arc::new(AtomicU64::new(0));
    let observed = Arc::clone(&reported);
    let mut callback: Box<dyn ProgressCallback> = Box::new(move |bytes, total| {
        assert_eq!(total, Some(u64::MAX));
        observed.store(bytes, Ordering::SeqCst);
        ControlFlow::Continue(())
    });
    let mut context = UnrarExtractContext::new("test", Some(&mut callback), u64::MAX, None);
    context.bytes_before = u64::MAX - 1;
    context.entry_decoded = u64::MAX - 2;
    // No sink and a null pointer: this is counter arithmetic, not a huge read.
    assert_eq!(context.on_process_data(std::ptr::null(), 3), 1);
    assert_eq!(context.entry_decoded, u64::MAX);
    assert_eq!(reported.load(Ordering::SeqCst), u64::MAX);
}

/// Call the trampoline the way the SDK does, with a context pointer.
fn call_trampoline(ctx: &mut UnrarExtractContext<'_>, msg: c_uint, p2: isize) -> c_int {
    let user_data = ctx as *mut UnrarExtractContext<'_> as isize;
    // SAFETY: `user_data` points at `ctx`, which outlives the call, and the
    // trampoline only touches it on this thread — the same single-threaded
    // discipline AD 0019 gives it in production.
    unsafe { unrar_process_callback(msg, user_data, 0, p2) }
}

/// The defect this pins: answering `UCM_CHANGEVOLUME*`/`RAR_VOL_ASK` with a
/// non-abort code makes the SDK retry the same volume name indefinitely.
///
/// `volume.cpp`'s `DllVolChange` quits only on `DllVolAborted`, or when no
/// callback is registered at all — and its own comment says returning an
/// unchanged name is a legitimate way to say "waiting for a volume that does
/// not exist yet". We register a callback and cannot rewrite the buffer, so
/// `-1` is the only answer that terminates. The spin would hold AD 0019's
/// process-wide lock, stalling every RAR operation in the process.
#[test]
fn unrar_callback_aborts_when_the_next_volume_is_missing() {
    for msg in [UCM_CHANGEVOLUME, UCM_CHANGEVOLUMEW] {
        let mut ctx = volume_test_context();
        let rc = call_trampoline(&mut ctx, msg, RAR_VOL_ASK);
        assert_eq!(rc, -1, "msg {msg} with RAR_VOL_ASK must abort, not retry");
        assert!(
            matches!(ctx.abort, Some(UnrarAbort::MissingVolume)),
            "msg {msg} must record why it aborted, got {:?}",
            ctx.abort
        );
    }
}

/// The other half, and the reason the fix cannot simply return `-1` for every
/// volume-change message: `RAR_VOL_NOTIFY` reports that the next volume *was*
/// opened. `DllVolNotify` treats `-1` there as a refusal and gives up, so an
/// unconditional abort would break every valid multi-volume archive.
#[test]
fn unrar_callback_lets_an_opened_volume_through() {
    for msg in [UCM_CHANGEVOLUME, UCM_CHANGEVOLUMEW] {
        let mut ctx = volume_test_context();
        let rc = call_trampoline(&mut ctx, msg, RAR_VOL_NOTIFY);
        assert!(
            rc >= 0,
            "msg {msg} with RAR_VOL_NOTIFY must not abort a volume that opened, got {rc}"
        );
        assert!(
            ctx.abort.is_none(),
            "a successful volume transition must record no abort, got {:?}",
            ctx.abort
        );
    }
}

/// A missing volume aborts even when there is no context to explain it in.
/// A stalled process-wide lock is worse than an unlabelled error, so the
/// `user_data == 0` path must not fall through to the non-abort default.
#[test]
fn unrar_callback_aborts_a_missing_volume_without_a_context() {
    // SAFETY: `user_data` is 0, so the trampoline never dereferences it.
    let rc = unsafe { unrar_process_callback(UCM_CHANGEVOLUMEW, 0, 0, RAR_VOL_ASK) };
    assert_eq!(rc, -1);
}

/// Messages that genuinely do want UnRAR's default behaviour still get it —
/// the volume arms must not have widened into a blanket abort.
#[test]
fn unrar_callback_keeps_the_default_for_other_messages() {
    for msg in [UCM_NEEDPASSWORD, UCM_NEEDPASSWORDW, UCM_LARGEDICT] {
        let mut ctx = volume_test_context();
        let rc = call_trampoline(&mut ctx, msg, 0);
        assert_eq!(rc, 1, "msg {msg} must keep the non-abort default");
        assert!(ctx.abort.is_none());
    }
}

/// The abort must surface as a typed error a caller can act on, and the
/// action is named: `VolumeSetReport::defects()` answers "which volume" for
/// every other gap in the set. Since ticgit f8a4c499 the type is
/// `MissingVolume` (it was `Corruption`); with no name recorded — only the
/// abort, as here — `volume` is `None` rather than a guess.
#[test]
fn missing_volume_maps_to_the_typed_variant_pointing_at_the_defect_list() {
    let mut ctx = volume_test_context();
    ctx.abort = Some(UnrarAbort::MissingVolume);
    let err = ctx
        .take_abort_error(Path::new("/tmp/set.part1.rar"))
        .expect("a recorded abort must produce an error");
    match err {
        ArchiveError::MissingVolume {
            archive,
            volume,
            reason,
        } => {
            assert_eq!(archive, Path::new("/tmp/set.part1.rar"));
            assert_eq!(volume, None, "no name was recorded");
            assert!(
                reason.contains("not available"),
                "the reason must say the volume is missing: {reason}"
            );
            assert!(
                reason.contains("defects()"),
                "the reason must point the caller at the typed parser: {reason}"
            );
            assert!(
                reason.contains("VolumeSetReport"),
                "the reason must name the type that owns defects(): {reason}"
            );
        }
        other => panic!("expected MissingVolume, got {other:?}"),
    }
    assert!(
        ctx.abort.is_none(),
        "take_abort_error must consume the abort"
    );
}

/// The advice in that error message has to be a call that compiles, not a
/// substring that looks right.
///
/// The message previously said `VolumeSet::defects()`. `defects()` is on
/// `VolumeSetReport`; `VolumeSet` owns `paths`, `to_layout` and `expected_name`.
/// A caller who followed the advice got a compile error, and the assertion above
/// did not notice because the substring `defects()` was present either way. So
/// this test *performs* the recommended sequence. If the type or the method
/// moves again, this stops compiling instead of passing.
#[test]
fn the_recommended_recovery_call_actually_compiles() {
    use crate::format::multipart::parse_volume_set;

    let paths = [
        PathBuf::from("set.part1.rar"),
        PathBuf::from("set.part3.rar"),
    ];
    let report = parse_volume_set(&paths);
    // The exact chain the error message tells the caller to use.
    let defects = report.defects();
    assert!(
        !defects.is_empty(),
        "a set missing volume 2 must report a defect, got {defects:?}"
    );
    assert!(
        !report.is_complete(),
        "a set missing volume 2 must not be complete"
    );
}

/// ticgit 03ddc6: the extract path must *restore* the handle-lifetime
/// callback, never clear it to `None`.
///
/// Clearing was correct when nothing but a single `RARProcessFile` needed a
/// callback. It is not correct now: the walks *between* extractions have to
/// keep answering volume requests, and one
/// `RARSetCallback(handle, None, 0)` anywhere would silently reopen the gap
/// this ticket closed — a later `RAR_SKIP` past a split entry would meet the
/// SDK's own no-callback branch again and fail as a bare `ERAR_EOPEN`.
///
/// This reads the source because no behavioural test can reach the case
/// today: a complete multi-volume set cannot be extracted at all
/// (ticgit 3b4d15), so there is no way to reach a volume request *after* a
/// successful extraction. When 3b4d15 is decided, replace this with that
/// test.
#[test]
fn the_handle_callback_is_restored_and_never_cleared_to_none() {
    const SOURCE: &str = include_str!("../wrapper.rs");

    let clears: Vec<_> = SOURCE
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim()))
        .filter(|(_, line)| !line.starts_with("//"))
        .filter(|(_, line)| line.contains("RARSetCallback") && line.contains("None"))
        .collect();

    assert!(
        clears.is_empty(),
        "RARSetCallback must never be given `None`: the handle-lifetime \
         callback has to stay registered for every walk on the handle. Found \
         {clears:?}. Restore `unrar_handle_callback` with the handle's own \
         context pointer instead."
    );

    // And the restoring call has to actually be there, or the assertion
    // above passes vacuously on a file that stopped installing anything.
    assert!(
        SOURCE.contains("RARSetCallback(handle, Some(unrar_handle_callback), handle_context)"),
        "the extract path must restore the handle-lifetime callback after \
         installing its own"
    );
}

/// The bound-file fixture pair: a staged working copy the test owns, and a
/// second, *different* existing fixture to swap in over it.
///
/// Both are checked-in fixtures. RAR archives are never created during a
/// build or a test run (they need the proprietary `rar` binary); the
/// standalone `scripts/generate-rar-fixtures.sh` owns that, so a swap test
/// has to be built out of files that already exist.
///
/// `test.rar` and `test_multi.rar` differ in length as well as content, so
/// the swap moves both halves of the identity — which matters, because
/// `(dev, ino)` alone would miss an in-place `std::fs::copy` (it truncates
/// the destination and keeps the inode) while the length would not.
fn stage_bound_rar(tmp: &std::path::Path) -> PathBuf {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let staged = tmp.join("bound.rar");
    std::fs::copy(fixtures.join("test.rar"), &staged).expect("stage the bound RAR fixture");
    staged
}

/// Replace `staged` with a different existing RAR fixture, by rename, so the
/// pathname keeps resolving while the file behind it becomes another file.
fn swap_in_other_rar(tmp: &std::path::Path, staged: &std::path::Path) {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let replacement = tmp.join("replacement.rar");
    // `test_recovery.rar` deliberately, not `test_multi.rar`: it is
    // `rar a -rr5p -ep test_recovery.rar test_file.txt`, so it carries the
    // *same* single member as `test.rar` and differs only by the recovery
    // record. The swap is therefore invisible to every name and cardinality
    // guard — which is what makes these tests exercise the identity binding
    // rather than re-testing the name guard through a fixture that happened
    // to rename entry 0.
    std::fs::copy(fixtures.join("test_recovery.rar"), &replacement)
        .expect("stage the replacement RAR fixture");
    assert_ne!(
        std::fs::metadata(&replacement)
            .expect("replacement stat")
            .len(),
        std::fs::metadata(staged).expect("staged stat").len(),
        "the two fixtures must differ in length, or the swap would not move \
         the identity's length half"
    );
    std::fs::rename(&replacement, staged).expect("swap the archive under the live handle");
}

/// OI-0001-002: a handle is bound to the archive *file*, not just to the
/// entry names in its cached listing.
///
/// Every operation after the AD 0065 listing snapshot re-opens the archive by
/// pathname. If the file behind that pathname is replaced in between, the
/// listing — and every safety-gate verdict computed from it — describes bytes
/// that are no longer there, while the per-entry *name* comparisons downstream
/// happily agree with a replacement that kept the names. `fresh_handle` now
/// refuses instead.
///
/// Non-vacuity: delete the `fresh.identity != Some(expected)` comparison in
/// `UnrarArchive::fresh_handle` and `expect_err` below fails outright —
/// `test_integrity` walks the swapped-in archive and returns `Ok`. Nothing
/// else on that path can object: the replacement carries the same single
/// member name as the bound fixture, so the name and cardinality guards see
/// an archive they agree with.
#[test]
#[serial_test::file_serial(rar)]
fn a_swapped_archive_is_refused_at_the_next_by_path_reopen() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let staged = stage_bound_rar(tmp.path());

    let archive = UnrarArchive::open(&staged).expect("open the staged RAR fixture");
    let listing = archive.list_files().expect("list the staged fixture");
    assert!(
        !listing.is_empty(),
        "the fixture must carry at least one entry, or the swap proves nothing"
    );

    // Control: with nothing swapped, the binding is silent. Without this the
    // test could pass on a guard that refuses every reopen.
    archive
        .test_integrity()
        .expect("an untouched archive must still pass validate_integrity");

    swap_in_other_rar(tmp.path(), &staged);

    let err = archive.test_integrity().expect_err(
        "validate_integrity must refuse a re-open of a pathname whose file was \
         replaced after the listing snapshot",
    );
    match &err {
        ArchiveError::OperationBlocked { operation, reason } => {
            assert_eq!(
                operation.as_str(),
                crate::error::ops::VALIDATE_INTEGRITY,
                "the refusal must name the caller's operation, got {operation}"
            );
            assert!(
                reason.contains("identity changed"),
                "identity drift has one phrasing, and this is not it: {reason}"
            );
        }
        other => panic!("expected OperationBlocked, got {other:?}"),
    }

    // The two drift vocabularies stay disjoint: identity drift is
    // `OperationBlocked` / "identity changed", name and cardinality drift is
    // `Format` / "listing drift".
    assert!(
        !err.to_string().contains("listing drift"),
        "identity drift must not borrow the name-drift vocabulary: {err}"
    );
}

/// The drift is reported as drift even when the replacement cannot be opened
/// at all — which is the case the pre-open half of the bracket exists for.
///
/// UnRAR was the one backend that opened first and compared afterwards, and
/// the ordering hid the answer whenever the native open failed on the
/// replacement. A header-encrypted RAR answers `ERAR_MISSING_PASSWORD`,
/// `map_unrar_error` turns that into `ArchiveError::Password`, and `?` carried
/// it out before the identity comparison was ever reached — so a caller whose
/// unencrypted archive had been swapped was told it now needs a password.
/// That is a wrong answer twice over: it names the wrong problem, and it
/// invites the caller to supply a passphrase to a file chosen by whoever did
/// the swapping.
///
/// Non-vacuity: delete the pre-open `FileIdentity::revalidate` at the top of
/// `UnrarArchive::fresh_handle` and this test fails on the `OperationBlocked`
/// arm, because the error becomes `ArchiveError::Password` from the native
/// open — the post-open comparison never runs, since `?` has already left.
#[test]
#[serial_test::file_serial(rar)]
fn a_replacement_that_cannot_be_opened_is_still_reported_as_drift() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let staged = stage_bound_rar(tmp.path());

    let archive = UnrarArchive::open(&staged).expect("open the staged RAR fixture");
    archive.list_files().expect("list the staged fixture");

    // `test_encrypted.rar` has ENCRYPTED HEADERS, so opening it without a
    // password cannot get as far as a listing. The bound handle has no
    // password, which is the whole point: the replacement is unopenable on
    // this path.
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let replacement = tmp.path().join("header_encrypted.rar");
    std::fs::copy(fixtures.join("test_encrypted.rar"), &replacement)
        .expect("stage the header-encrypted replacement");
    std::fs::rename(&replacement, &staged).expect("swap the archive under the live handle");

    let err = archive
        .test_integrity()
        .expect_err("a swapped-in unopenable archive must still be refused");

    match &err {
        ArchiveError::OperationBlocked { operation, reason } => {
            assert_eq!(
                operation.as_str(),
                crate::error::ops::VALIDATE_INTEGRITY,
                "the refusal must name the caller's operation, got {operation}"
            );
            assert!(
                reason.contains("identity changed"),
                "the file changed; that is what the caller needs told: {reason}"
            );
        }
        ArchiveError::Password { .. } => panic!(
            "the replacement's encryption is being reported instead of the swap — \
             the pre-open revalidate in fresh_handle is missing or ineffective"
        ),
        other => panic!("expected the identity refusal, got {other:?}"),
    }
}

/// The op label is threaded from the caller, not hard-coded — the same swap
/// reported through the single-entry path names that path — and identity
/// drift is reported as identity drift, not as name drift.
///
/// Non-vacuity, precisely: delete the `fresh.identity != Some(expected)`
/// comparison in `UnrarArchive::fresh_handle` and the `expect_err` below
/// panics, because *nothing* refuses this swap. The replacement keeps
/// `test_file.txt` at index 0 with the same CRC and differs only in the
/// recovery record, so every surviving name and cardinality guard agrees with
/// it. That is the ticket in one assertion: the guards were only ever
/// comparing names, and a replacement that keeps the names walks straight
/// through them.
#[test]
#[serial_test::file_serial(rar)]
fn the_identity_refusal_names_the_operation_that_asked() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let staged = stage_bound_rar(tmp.path());

    let archive = UnrarArchive::open(&staged).expect("open the staged RAR fixture");
    let listing = archive.list_files().expect("list the staged fixture");
    let entry = listing[0].path.clone();

    swap_in_other_rar(tmp.path(), &staged);

    // The cached listing still answers, so the single-entry gate resolves the
    // name exactly as before; only the file binding can catch this.
    let err = archive
        .extract_to_memory(&entry)
        .expect_err("extract_to_memory must refuse a swapped archive");
    match &err {
        ArchiveError::OperationBlocked { operation, reason } => {
            assert_eq!(
                operation.as_str(),
                crate::error::ops::EXTRACT_TO_MEMORY,
                "the refusal must name extract_to_memory, got {operation}"
            );
            assert!(
                reason.contains("identity changed"),
                "identity drift has one phrasing, and this is not it: {reason}"
            );
        }
        other => panic!(
            "expected OperationBlocked identity drift, got {other:?} — a \
             `Format`/\"listing drift\" error here means the file binding is \
             gone and only the name guard is left"
        ),
    }
    assert!(
        !err.to_string().contains("listing drift"),
        "identity drift must not borrow the name-drift vocabulary: {err}"
    );
}

// ── in-place SFX payloads (ticket 5858e1 / DEF-001) ──
//
// UnRAR resolves an SFX by itself: `Archive::IsArchive` in the vendored
// `src/ffi/native/unrar/archive.cpp` reads 7 bytes at position 0 and, finding
// no RAR marker, scans a `MAXSFXSIZE`-sized buffer for the first one. So every
// operation that goes through the SDK handle already reads a payload in place.
// `parse_recovery_percentage` is the one read in this type that does *not* go
// through that handle — it opens `self.path` and walks raw block bytes — and it
// is therefore the one place an in-place handle could silently answer with a
// parse of the stub. These tests are about that place.

/// Stand-in for an SFX stub. All zeros, so it contains no `0x52` and neither
/// unrar's own signature scan nor the crate's can find anything in it — a stub
/// with a stray marker is a different scenario, and it belongs to the gate in
/// `crate::Archive`, not here.
fn sfx_stub(len: usize) -> Vec<u8> {
    vec![0u8; len]
}

/// The RAR4 recovery walk, driven through a `PayloadWindow`, reads the payload
/// rather than the bytes in front of it. This is the wrap inside
/// `parse_recovery_percentage` in one assertion, with no FFI handle involved.
#[test]
fn the_rar4_recovery_walk_reads_a_payload_at_a_non_zero_offset() {
    const STUB: usize = 4096;
    let payload = synthetic_rar4_with_recovery();
    let mut file = sfx_stub(STUB);
    file.extend_from_slice(&payload);

    let mut window = PayloadWindow::new(Cursor::new(file), STUB as u64, payload.len() as u64);
    let pct = parse_rar4_recovery(Path::new("synthetic.exe"), &mut window)
        .expect("the walk must run on the payload, not on the stub");
    assert_eq!(pct, Some(5));
}

/// Non-vacuity for the wrap: the same bytes read from byte 0 — which is what
/// the recovery walk did before it was wrapped — never reach the record. The
/// claim is deliberately not "it errors": what matters is that the stub can
/// never be mistaken for the archive's real answer, whichever way the walk
/// happens to fall over.
#[test]
fn the_same_payload_read_from_byte_zero_never_reports_the_record() {
    const STUB: usize = 4096;
    let payload = synthetic_rar4_with_recovery();
    let mut file = sfx_stub(STUB);
    file.extend_from_slice(&payload);

    let mut cursor = Cursor::new(file);
    let answer = parse_rar4_recovery(Path::new("synthetic.exe"), &mut cursor);
    assert!(
        !matches!(answer, Ok(Some(5))),
        "reading an SFX from byte 0 must not produce the payload's recovery \
         percentage — if it does, this test is no longer distinguishing the \
         wrapped walk from the unwrapped one: {answer:?}"
    );
}

/// The archive-length probe both walkers open with — `seek(End(0))`, added by
/// R0080-0055 (RAR5) and R0081-0072 (RAR4) to bound block offsets before
/// seeking to them — has to resolve against the *payload*, not the file.
///
/// An SFX can carry bytes after the payload as readily as before it (a signed
/// installer's certificate table, an appended data blob). A walk that measured
/// to the file's end would let a block declare an extent that runs off the
/// archive and into those bytes, and would then read them as archive
/// structure instead of reporting the overrun. The window is what makes the
/// existing bound mean what it says.
#[test]
fn the_archive_length_probe_stops_at_the_end_of_the_payload() {
    const STUB: u64 = 64;

    // A RAR5 block declaring a 64-byte header body, with only 8 bytes of it
    // actually present in the payload. The length bound is checked before the
    // header CRC is verified, so the CRC field here is deliberately not
    // computed: this block is rejected for its extent, not its checksum.
    let mut payload = Vec::new();
    payload.extend_from_slice(b"Rar!\x1A\x07\x01\x00"); // RAR5 signature
    payload.extend_from_slice(&[0u8; 4]); // HEAD_CRC
    payload.push(0x40); // HeaderSize vint = 64
    payload.extend_from_slice(&[0u8; 8]); // 8 of the 64 declared bytes
    let payload_len = payload.len() as u64;

    let mut file = sfx_stub(STUB as usize);
    file.extend_from_slice(&payload);
    // Trailing bytes the declared header would run into if the walk measured
    // to the end of the *file*. Long enough to swallow the whole declaration.
    file.extend_from_slice(&[0u8; 256]);
    let file_len = file.len() as u64;

    let mut window = PayloadWindow::new(Cursor::new(file.clone()), STUB, payload_len);
    let err = parse_rar5_recovery(Path::new("synthetic.exe"), &mut window)
        .expect_err("a header running past the payload must be reported as such");
    match &err {
        ArchiveError::Corruption { details, .. } => assert!(
            details.contains("past end of archive"),
            "the overrun must be named as an overrun, got {details}"
        ),
        other => panic!("expected Corruption for the overrunning header, got {other:?}"),
    }

    // Control, and the whole point of the test: widen the window to the end of
    // the file and the very same block stops being an overrun, because the
    // bound it is checked against moved. The refusal above is therefore about
    // the window's end, not about the block being self-evidently malformed.
    let mut whole = PayloadWindow::new(Cursor::new(file), STUB, file_len - STUB);
    let widened = parse_rar5_recovery(Path::new("synthetic.exe"), &mut whole);
    let widened_is_overrun = matches!(
        &widened,
        Err(ArchiveError::Corruption { details, .. }) if details.contains("past end of archive")
    );
    assert!(
        !widened_is_overrun,
        "with the window widened to the file's end the block fits, so this \
         must fail some other way or not at all; if it still reports an \
         overrun the first assertion proves nothing about `End`-relative \
         seeks: {widened:?}"
    );
}

/// A synthetic SFX built from an existing fixture: stub bytes, then
/// `test_recovery.rar` verbatim. No RAR archive is created here — creation
/// belongs to the standalone `scripts/generate-rar-fixtures.sh` and the `rar`
/// binary is never invoked by the test suite.
fn stage_rar_sfx(tmp: &std::path::Path, stub_len: usize) -> PathBuf {
    let payload = std::fs::read(crate::test_utils::fixture("test_recovery.rar"))
        .expect("read the recovery-record fixture");
    let mut bytes = sfx_stub(stub_len);
    bytes.extend_from_slice(&payload);
    // An executable extension, because that is the shape `crate::Archive`'s
    // in-place gate admits and the shape a real caller arrives with.
    let sfx = tmp.join("installer.exe");
    std::fs::write(&sfx, &bytes).expect("write the synthetic SFX");
    sfx
}

/// End to end, through the FFI: an in-place handle answers recovery metadata
/// from the payload.
///
/// The two halves have to agree and are asserted separately. `flags` comes
/// from the main header the SDK read at its own `SFXSize`, so
/// `has_recovery_record()` answering true is proof that unrar relocated itself
/// with no help from the crate — the claim that made this ticket need no new
/// FFI. `recovery_percentage()` then has to relocate the *same way* on the
/// other path, the raw-byte walk that never touches the SDK handle, and it
/// answers 5 — the fixture's `-rr5p` — rather than a reading of the stub.
#[test]
#[serial_test::file_serial(rar)]
fn an_in_place_sfx_handle_parses_recovery_metadata_from_the_payload() {
    const STUB: u64 = 4096;
    let tmp = tempfile::tempdir().expect("temp dir");
    let sfx = stage_rar_sfx(tmp.path(), STUB as usize);

    let archive = UnrarArchive::open_at_offset(&sfx, STUB, None).expect(
        "unrar resolves the SFX payload itself; a failure here means the \
         vendored MAXSFXSIZE scan is not doing what UNRAR_MAX_SFX_SCAN says \
         it does",
    );
    assert!(
        archive
            .has_recovery_record()
            .expect("read the recovery flag"),
        "the main header the SDK parsed must be the payload's, not the stub's"
    );
    assert_eq!(
        archive
            .recovery_percentage()
            .expect("parse the recovery percentage"),
        Some(5),
        "the raw-byte walk must start at the payload; a `None` or an error \
         here is the unwrapped walk reading stub bytes as RAR blocks"
    );
    assert!(
        !archive
            .list_files()
            .expect("list the in-place payload")
            .is_empty(),
        "an in-place handle lists the payload's entries like any other"
    );
}

/// Non-vacuity for the previous test at the FFI altitude: the *same file*
/// opened without the offset. The SDK handle still works — unrar relocated,
/// as it always has — so `has_recovery_record()` is still true; only the walk
/// that has no offset to work from goes wrong. Remove the `PayloadWindow` wrap
/// in `parse_recovery_percentage` and the in-place test above degenerates into
/// exactly this.
#[test]
#[serial_test::file_serial(rar)]
fn the_same_sfx_opened_without_the_offset_cannot_parse_the_record() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let sfx = stage_rar_sfx(tmp.path(), 4096);

    let archive = UnrarArchive::open(&sfx).expect("unrar opens an SFX by pathname");
    assert!(
        archive
            .has_recovery_record()
            .expect("read the recovery flag"),
        "the SDK finds the payload regardless of how the crate opened it"
    );

    let answer = archive.recovery_percentage();
    assert!(
        !matches!(answer, Ok(Some(5))),
        "a handle carrying no payload offset walks the stub, so it cannot \
         report the payload's percentage: {answer:?}"
    );
}

/// An offset of 0 is an ordinary open. The field is the only thing
/// `open_at_offset` moves, and at 0 the payload window spans the whole file,
/// so every position it translates is its own.
#[test]
#[serial_test::file_serial(rar)]
fn an_offset_of_zero_is_an_ordinary_open() {
    let path = crate::test_utils::fixture("test_recovery.rar");

    let plain = UnrarArchive::open(&path).expect("open the fixture");
    let at_zero =
        UnrarArchive::open_at_offset(&path, 0, None).expect("open the fixture at offset 0");

    assert_eq!(at_zero.payload_offset, 0);
    assert_eq!(
        plain.recovery_percentage().expect("plain percentage"),
        at_zero.recovery_percentage().expect("offset-0 percentage"),
    );
    assert_eq!(
        plain.list_files().expect("plain listing").len(),
        at_zero.list_files().expect("offset-0 listing").len(),
    );
}

/// A re-open keeps the offset. Nothing native depends on it today — the SDK
/// re-derives the payload start from the outer pathname on every open — but a
/// fresh handle that reset it to 0 would silently arm the next raw-byte reader
/// added to this type with the bug this ticket just removed.
#[test]
#[serial_test::file_serial(rar)]
fn a_fresh_handle_inherits_the_payload_offset() {
    const STUB: u64 = 4096;
    let tmp = tempfile::tempdir().expect("temp dir");
    let sfx = stage_rar_sfx(tmp.path(), STUB as usize);

    let archive = UnrarArchive::open_at_offset(&sfx, STUB, None).expect("open the synthetic SFX");
    let fresh = archive
        .fresh_handle(crate::error::ops::VALIDATE_INTEGRITY)
        .expect("re-open the same file");
    assert_eq!(fresh.payload_offset, STUB);
    assert_eq!(
        fresh
            .recovery_percentage()
            .expect("the re-opened handle parses the payload too"),
        Some(5)
    );
}

/// The reach constant is a claim about vendored C++, so check it against the
/// vendored C++ rather than against itself: a `MAXSFXSIZE` bump in a future
/// unrar drop has to fail here instead of quietly widening what the gate in
/// `crate::Archive` will admit.
#[test]
fn the_sfx_scan_bound_tracks_the_vendored_maxsfxsize() {
    let header = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ffi/native/unrar/rardefs.hpp"),
    )
    .expect("the vendored rardefs.hpp is compiled by build.rs, so it must be readable");
    let line = header
        .lines()
        .find(|line| line.contains("define") && line.contains("MAXSFXSIZE"))
        .expect("MAXSFXSIZE must still be defined in the vendored header");
    let literal = line
        .split_whitespace()
        .next_back()
        .expect("the define must carry a value");
    let max_sfx_size = u64::from_str_radix(literal.trim_start_matches("0x"), 16)
        .unwrap_or_else(|_| panic!("could not read MAXSFXSIZE out of {line:?}"));

    // `IsArchive` reads `MAXSFXSIZE - 16` bytes and scans them for the first
    // marker, so this is the whole of unrar's reach.
    assert!(
        UNRAR_MAX_SFX_SCAN <= max_sfx_size - 16,
        "UNRAR_MAX_SFX_SCAN ({UNRAR_MAX_SFX_SCAN:#x}) must stay inside the \
         reach of the vendored scan ({max_sfx_size:#x} - 16); the vendored \
         sources changed and the gate in crate::Archive now admits offsets \
         unrar cannot find"
    );
}

// ── Consumed-volume record (ticgit f8a4c499) ──
//
// The handle callback records each volume UnRAR reports opening. These drive
// it the way `volume.cpp` does: `DllVolNotify` sends `UCM_CHANGEVOLUMEW` with
// the wide name and then `UCM_CHANGEVOLUME` with the narrow one, for every
// volume; `DllVolChange` sends `RAR_VOL_ASK` with the name it could not open.

/// A NUL-terminated `wchar_t` buffer holding `name`.
fn wide_name(name: &str) -> Vec<RarWchar> {
    #[cfg(windows)]
    let mut units: Vec<RarWchar> = name.encode_utf16().collect();
    #[cfg(not(windows))]
    let mut units: Vec<RarWchar> = name.chars().map(|c| c as RarWchar).collect();
    units.push(0);
    units
}

/// A NUL-terminated `char` buffer holding `name`.
fn narrow_name(name: &[u8]) -> Vec<u8> {
    let mut bytes = name.to_vec();
    bytes.push(0);
    bytes
}

/// Call the handle trampoline with `ctx` and a name buffer.
fn call_handle_callback(ctx: &UnrarHandleContext, msg: c_uint, p1: isize, p2: isize) -> c_int {
    let user_data = ctx as *const UnrarHandleContext as isize;
    // SAFETY: `user_data` is `ctx`, alive for the call; `p1` is zero or a
    // NUL-terminated buffer of the width `msg` implies, alive for the call.
    unsafe { unrar_handle_callback(msg, user_data, p1, p2) }
}

/// Both halves of one `DllVolNotify` pair.
fn notify_pair(ctx: &UnrarHandleContext, wide: &[RarWchar], narrow: &[u8]) {
    let rc = call_handle_callback(
        ctx,
        UCM_CHANGEVOLUMEW,
        wide.as_ptr() as isize,
        RAR_VOL_NOTIFY,
    );
    assert_eq!(rc, 1, "a notification must never abort the walk");
    let rc = call_handle_callback(
        ctx,
        UCM_CHANGEVOLUME,
        narrow.as_ptr() as isize,
        RAR_VOL_NOTIFY,
    );
    assert_eq!(rc, 1, "a notification must never abort the walk");
}

/// Each opened volume is recorded once, in open order, from its wide name.
///
/// The narrow names here deliberately differ from the wide ones: a record
/// that took the narrow twin as a second volume, or preferred it, fails.
#[test]
fn the_handle_callback_records_each_opened_volume_once_from_its_wide_name() {
    let ctx = UnrarHandleContext::new(None).expect("context");
    notify_pair(
        &ctx,
        &wide_name("/set/x.part2.rar"),
        &narrow_name(b"/narrow/x.part2.rar"),
    );
    notify_pair(
        &ctx,
        &wide_name("/set/x.part3.rar"),
        &narrow_name(b"/narrow/x.part3.rar"),
    );

    let opened = ctx
        .take_opened_volumes(Path::new("/set/x.part1.rar"))
        .expect("every name decoded");
    assert_eq!(
        opened,
        vec![
            PathBuf::from("/set/x.part2.rar"),
            PathBuf::from("/set/x.part3.rar"),
        ]
    );
    assert!(
        ctx.take_opened_volumes(Path::new("/set/x.part1.rar"))
            .expect("empty log")
            .is_empty(),
        "taking the record leaves the log empty"
    );
}

/// With no wide name — a zero pointer here — the narrow name is the record.
#[test]
fn the_narrow_name_is_recorded_when_no_wide_name_came() {
    let ctx = UnrarHandleContext::new(None).expect("context");
    let narrow = narrow_name(b"/set/x.part2.rar");
    call_handle_callback(&ctx, UCM_CHANGEVOLUMEW, 0, RAR_VOL_NOTIFY);
    call_handle_callback(
        &ctx,
        UCM_CHANGEVOLUME,
        narrow.as_ptr() as isize,
        RAR_VOL_NOTIFY,
    );
    assert_eq!(
        ctx.take_opened_volumes(Path::new("/set/x.part1.rar"))
            .expect("the narrow name decoded"),
        vec![PathBuf::from("/set/x.part2.rar")]
    );
}

/// Off Windows, a wide name carrying UnRAR's mapped-string mark has had
/// undecodable bytes parked in the private-use area; the narrow twin restores
/// them, so it is the record. The narrow bytes here are not UTF-8, which is
/// exactly the case the mark exists for.
#[cfg(unix)]
#[test]
fn a_wide_name_with_unrars_mapped_mark_yields_to_the_narrow_bytes() {
    use std::os::unix::ffi::OsStrExt;

    let ctx = UnrarHandleContext::new(None).expect("context");
    let mut wide: Vec<RarWchar> = "/set/x".chars().map(|c| c as RarWchar).collect();
    wide.extend([0xFFFE, 0xE0FF]);
    wide.extend(".part2.rar".chars().map(|c| c as RarWchar));
    wide.push(0);
    let narrow = narrow_name(b"/set/x\xFF.part2.rar");
    notify_pair(&ctx, &wide, &narrow);

    assert_eq!(
        ctx.take_opened_volumes(Path::new("/set/x.part1.rar"))
            .expect("the narrow name decoded"),
        vec![PathBuf::from(std::ffi::OsStr::from_bytes(
            b"/set/x\xFF.part2.rar"
        ))]
    );
}

/// A notification whose name decodes in neither form makes the record
/// refuse, rather than come back one volume short.
#[test]
fn an_unreadable_volume_name_refuses_the_record_instead_of_shortening_it() {
    let ctx = UnrarHandleContext::new(None).expect("context");
    call_handle_callback(&ctx, UCM_CHANGEVOLUMEW, 0, RAR_VOL_NOTIFY);
    call_handle_callback(&ctx, UCM_CHANGEVOLUME, 0, RAR_VOL_NOTIFY);
    let err = ctx
        .take_opened_volumes(Path::new("/set/x.part1.rar"))
        .expect_err("a volume with no readable name must not vanish from the list");
    assert!(err.to_string().contains("could not be read"), "{err}");
}

/// A name with no terminator inside the bound is not read past it.
#[test]
fn a_volume_name_without_a_terminator_is_not_read_past_the_bound() {
    let unterminated: Vec<RarWchar> = vec![b'a' as RarWchar; VOLUME_NAME_MAX_UNITS + 8];
    // SAFETY: the buffer holds more units than the scan's bound, so every
    // read the bound admits is inside it.
    let read = unsafe { read_terminated(unterminated.as_ptr()) };
    assert!(read.is_none());
}

/// `RAR_VOL_ASK` still aborts, and the error is the typed missing-volume
/// signal naming the volume asked for.
#[test]
fn a_missing_volume_error_names_the_volume_unrar_asked_for() {
    let ctx = UnrarHandleContext::new(None).expect("context");
    let asked = wide_name("/set/x.part2.rar");
    let rc = call_handle_callback(
        &ctx,
        UCM_CHANGEVOLUMEW,
        asked.as_ptr() as isize,
        RAR_VOL_ASK,
    );
    assert_eq!(rc, -1, "a missing volume must abort, never retry");

    let err = ctx
        .take_abort_error(Path::new("/set/x.part1.rar"))
        .expect("the abort produces an error");
    match &err {
        ArchiveError::MissingVolume {
            archive,
            volume,
            reason,
        } => {
            assert_eq!(archive, Path::new("/set/x.part1.rar"));
            assert_eq!(volume.as_deref(), Some(Path::new("/set/x.part2.rar")));
            assert!(
                reason.contains("VolumeSetReport"),
                "the reason still points at the typed parser: {reason}"
            );
        }
        other => panic!("expected MissingVolume, got {other:?}"),
    }
    assert!(
        err.to_string()
            .contains("missing volume `/set/x.part2.rar`"),
        "{err}"
    );
}

/// A request whose name cannot be read still aborts and is still the typed
/// signal — with no volume, rather than a guessed one.
#[test]
fn a_missing_volume_with_an_unreadable_name_names_no_volume() {
    let ctx = UnrarHandleContext::new(None).expect("context");
    let rc = call_handle_callback(&ctx, UCM_CHANGEVOLUMEW, 0, RAR_VOL_ASK);
    assert_eq!(rc, -1, "a missing volume must abort, never retry");
    match ctx.take_abort_error(Path::new("/set/x.part1.rar")) {
        Some(ArchiveError::MissingVolume { volume, reason, .. }) => {
            assert_eq!(volume, None);
            assert!(reason.contains("could not be read"), "{reason}");
        }
        other => panic!("expected MissingVolume, got {other:?}"),
    }
}

/// Off Windows, a `RAR_VOL_ASK` for a name the locale could not convert
/// arrives with UnRAR's mapped-string mark and the undecodable bytes parked
/// at `0xE000 + byte`. The callback aborts on this wide request, so no narrow
/// twin follows: the bytes must be restored from the wide form, exactly as
/// `WideToCharMap` restores them, or the error names a file that does not
/// exist.
#[cfg(unix)]
#[test]
fn an_asked_for_name_with_unrars_mapped_mark_is_restored_byte_for_byte() {
    use std::os::unix::ffi::OsStrExt;

    let ctx = UnrarHandleContext::new(None).expect("context");
    let mut wide: Vec<RarWchar> = "/set/x".chars().map(|c| c as RarWchar).collect();
    wide.extend([0xFFFE, 0xE0FF, 0xE080]);
    wide.extend(".part2.rar".chars().map(|c| c as RarWchar));
    wide.push(0);
    let rc = call_handle_callback(&ctx, UCM_CHANGEVOLUMEW, wide.as_ptr() as isize, RAR_VOL_ASK);
    assert_eq!(rc, -1);

    match ctx.take_abort_error(Path::new("/set/x.part1.rar")) {
        Some(ArchiveError::MissingVolume { volume, .. }) => assert_eq!(
            volume.as_deref(),
            Some(Path::new(std::ffi::OsStr::from_bytes(
                b"/set/x\xFF\x80.part2.rar"
            )))
        ),
        other => panic!("expected MissingVolume, got {other:?}"),
    }
}

/// The restoration is UnRAR's, not a general private-use decoder: only
/// parked high bytes come back as bytes, a name without the mark is not
/// touched, and a unit that is not a scalar refuses the whole name.
#[cfg(unix)]
#[test]
fn unmapping_follows_wide_to_char_map_and_nothing_more() {
    let units = |s: &str| s.chars().map(|c| c as RarWchar).collect::<Vec<_>>();

    let mut marked = units("a");
    marked.extend([0xFFFE, 0xE0C3]);
    marked.extend(units("\u{e9}b"));
    assert_eq!(
        unmapped_wide_name(&marked),
        Some(b"a\xC3\xC3\xA9b".to_vec()),
        "a parked byte becomes itself, a converted character its UTF-8"
    );

    assert_eq!(unmapped_wide_name(&units("plain")), None, "no mark");

    let mut low = units("a");
    low.extend([0xFFFE, 0xE02F]);
    assert_eq!(
        unmapped_wide_name(&low),
        Some("a\u{e02f}".as_bytes().to_vec()),
        "a low code was never parked, so it is a real character"
    );

    let mut broken = units("a");
    broken.extend([0xFFFE, 0xD800]);
    assert_eq!(
        unmapped_wide_name(&broken),
        None,
        "a surrogate is no scalar"
    );
}

/// A walk that ends at a volume with no abort recorded — the SDK refused
/// the next volume without asking — is still the typed signal: on a volume
/// archive, `ERAR_EOPEN` from a header read or a skip has no other source.
#[test]
#[serial_test::file_serial(rar)]
fn an_eopen_on_a_volume_walk_with_no_abort_is_a_missing_volume() {
    let archive = UnrarArchive::open(crate::test_utils::fixture("test_multivol.part1.rar"))
        .expect("open part1");
    match archive.walk_error(ERAR_EOPEN) {
        ArchiveError::MissingVolume {
            archive: path,
            volume,
            reason,
        } => {
            assert!(path.ends_with("test_multivol.part1.rar"), "{path:?}");
            assert_eq!(volume, None, "UnRAR named nothing, so nothing is guessed");
            assert!(
                reason.contains("test_multivol.part1.rar"),
                "the reason names the volume the missing one follows: {reason}"
            );
        }
        other => panic!("expected MissingVolume, got {other:?}"),
    }

    // Not a volume: the same code keeps its ordinary meaning.
    let single = UnrarArchive::open(crate::test_utils::fixture("test.rar")).expect("open test.rar");
    assert!(
        matches!(single.walk_error(ERAR_EOPEN), ArchiveError::Io { .. }),
        "ERAR_EOPEN on a single archive is an open failure"
    );
}

/// A continuation volume UnRAR names under a case-folded spelling takes the
/// spelling its directory lists; an exact name, a name nothing matches, and
/// an empty list are left alone.
#[test]
fn continuation_volumes_take_the_spelling_their_directory_lists() {
    let tmp = tempfile::tempdir().expect("temp dir");
    let dir = tmp.path();
    for name in ["X.PART1.EXE", "X.PART2.RAR", "x.part3.rar"] {
        std::fs::write(dir.join(name), b"v").expect("write");
    }
    let open_member = dir.join("X.PART1.EXE");
    assert_eq!(
        spelled_as_listed(
            &open_member,
            vec![
                dir.join("X.PART2.rar"),
                dir.join("x.part3.rar"),
                dir.join("X.PART4.rar"),
            ],
        ),
        vec![
            dir.join("X.PART2.RAR"),
            dir.join("x.part3.rar"),
            dir.join("X.PART4.rar"),
        ]
    );
    assert!(spelled_as_listed(&open_member, Vec::new()).is_empty());
}

/// The extract trampoline names the missing volume the same way.
#[test]
fn the_extract_callback_names_the_missing_volume_too() {
    let mut ctx = volume_test_context();
    let asked = wide_name("/set/x.part2.rar");
    let user_data = &mut ctx as *mut UnrarExtractContext<'_> as isize;
    // SAFETY: `user_data` points at `ctx` and `asked` is a NUL-terminated
    // wide buffer, both alive for the call.
    let rc = unsafe {
        unrar_process_callback(
            UCM_CHANGEVOLUMEW,
            user_data,
            asked.as_ptr() as isize,
            RAR_VOL_ASK,
        )
    };
    assert_eq!(rc, -1);
    let err = ctx
        .take_abort_error(Path::new("/set/x.part1.rar"))
        .expect("the abort produces an error");
    assert!(
        err.to_string()
            .contains("missing volume `/set/x.part2.rar`"),
        "{err}"
    );
}
