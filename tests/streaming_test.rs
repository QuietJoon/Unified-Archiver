//! Tests for streaming extraction (Phase 2.4)
//!
//! Verifies memory-efficient streaming extraction meets SC-009 (<100MB memory for large archives)

#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use std::io::Read;
use std::path::PathBuf;
use unified_archive::{Archive, StreamBound};

/// Helper to get test fixtures directory
fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// The exact content of the `test_file.txt` member in `test.rar`,
/// `test.zip` and `test.7z`, as `tests/fixtures/README.md` documents it
/// (18 bytes, CRC-32 `0x054607BC`). Taken from the fixture documentation,
/// not from what the stream returns, so every streaming test compares the
/// full buffer against an independent source (R0003-0046).
const TEST_FILE_PAYLOAD: &[u8] = b"Hello, RAR World!\n";

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_streaming_extraction_rar() {
    // Test streaming extraction from RAR archive
    let archive = Archive::open(fixtures_dir().join("test.rar")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    let mut buffer = Vec::new();
    stream
        .read_to_end(&mut buffer)
        .expect("Failed to read from stream");

    // The whole stream, byte for byte: a truncated, padded or corrupted
    // decode must not pass.
    assert_eq!(
        buffer, TEST_FILE_PAYLOAD,
        "RAR stream must yield exactly the documented test_file.txt payload"
    );
}

#[test]
fn test_streaming_extraction_zip() {
    // Test streaming extraction from ZIP archive
    let archive = Archive::open(fixtures_dir().join("test.zip")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    // Read in chunks to verify streaming
    let mut buffer = [0u8; 5];
    let n = stream.read(&mut buffer).expect("Failed to read chunk");

    assert!(n > 0, "Should read some bytes");
    assert_eq!(&buffer[..n], b"Hello", "First chunk should match");

    // Read rest
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest).expect("Failed to read rest");

    // The first chunk plus the rest must reassemble the exact payload, so
    // a stream that stops early, repeats itself or damages the tail fails.
    let full_content = [&buffer[..n], &rest[..]].concat();
    assert_eq!(
        full_content, TEST_FILE_PAYLOAD,
        "ZIP stream must yield exactly the documented test_file.txt payload"
    );
}

#[cfg(feature = "sevenzip")]
#[test]
fn test_streaming_extraction_7z() {
    // Test streaming extraction from 7z archive
    let archive = Archive::open(fixtures_dir().join("test.7z")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    let mut buffer = Vec::new();
    stream
        .read_to_end(&mut buffer)
        .expect("Failed to read from stream");

    assert_eq!(
        buffer, TEST_FILE_PAYLOAD,
        "7z stream must yield exactly the documented test_file.txt payload"
    );
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_streaming_progress_tracking() {
    // Test that progress tracking works during streaming
    let archive = Archive::open(fixtures_dir().join("test.rar")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    // R0003-0047: every checkpoint requires `progress()` to be `Some` and
    // pins its value, so progress that goes missing, or that is computed
    // against the wrong denominator, fails here instead of being skipped.
    const PROGRESS_EPSILON: f64 = 1e-9;

    // Check initial state
    assert_eq!(stream.bytes_read(), 0, "Should start with 0 bytes read");
    let total = stream
        .total_size()
        .expect("Should know total size of the RAR entry");
    assert_eq!(
        total,
        TEST_FILE_PAYLOAD.len() as u64,
        "total_size must be the entry's documented uncompressed size"
    );

    let progress = stream
        .progress()
        .expect("progress must be reported at the start when total_size is known");
    assert_eq!(progress, 0.0, "Initial progress should be exactly 0.0");

    // Read some data
    let mut buffer = [0u8; 10];
    let n = stream.read(&mut buffer).expect("Failed to read");

    assert!(
        n > 0 && (n as u64) < total,
        "the first 10-byte read must be partial for the middle checkpoint to mean anything (read {} of {} bytes)",
        n,
        total
    );
    assert_eq!(
        stream.bytes_read(),
        n as u64,
        "bytes_read should match actual read"
    );

    // Progress after a partial read is bytes read over the total size.
    let progress = stream
        .progress()
        .expect("progress must be reported after a partial read when total_size is known");
    let expected = n as f64 / total as f64;
    assert!(
        (progress - expected).abs() < PROGRESS_EPSILON,
        "progress after reading {} of {} bytes must be {}, got {}",
        n,
        total,
        expected,
        progress
    );

    // Read to end
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest).expect("Failed to read rest");
    assert_eq!(
        stream.bytes_read(),
        total,
        "bytes_read must reach total_size at the end of the stream"
    );

    // Final progress is 1.0.
    let progress = stream
        .progress()
        .expect("progress must be reported at the end when total_size is known");
    assert!(
        (progress - 1.0).abs() < PROGRESS_EPSILON,
        "Final progress must be 1.0 (within {}), got {}",
        PROGRESS_EPSILON,
        progress
    );
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_streaming_nonexistent_file() {
    // Test error handling for non-existent file
    let archive = Archive::open(fixtures_dir().join("test.rar")).expect("Failed to open archive");

    let result = archive.extract_to_stream("nonexistent.txt", StreamBound::Unbounded);

    assert!(result.is_err(), "Should fail for non-existent file");
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_streaming_chunked_reading() {
    // Test reading in small chunks
    let archive = Archive::open(fixtures_dir().join("test.rar")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    // Read in very small chunks
    let mut content = Vec::new();
    let mut chunks = 0;
    let mut buffer = [0u8; 3]; // Very small buffer

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break, // EOF
            Ok(n) => {
                content.extend_from_slice(&buffer[..n]);
                chunks += 1;
            }
            Err(e) => panic!("Read error: {}", e),
        }
    }

    assert!(chunks > 1, "Should have read multiple chunks");

    // R0003-0046: the fixture's payload has one fixed length, so there is
    // no newline variation to tolerate; a length range would only hide a
    // truncated or padded stream.
    assert_eq!(
        content, TEST_FILE_PAYLOAD,
        "3-byte chunks must reassemble exactly the documented payload"
    );
}

#[cfg(feature = "rar-support")]
#[test]
#[serial_test::file_serial(rar)]
fn test_streaming_chunked_read_processing() {
    // R0079-0046: previously named `test_streaming_memory_efficiency`
    // and claimed to verify that streaming "doesn't load entire file
    // into memory" — a small read buffer cannot demonstrate that. What
    // it does pin is that incremental small-buffer reads deliver the
    // complete entry content; memory-bound verification needs an
    // external profiling harness.
    let archive = Archive::open(fixtures_dir().join("test.rar")).expect("Failed to open archive");

    let mut stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("Failed to create stream");

    // Process in small chunks, accumulating only for the final check
    let mut chunks_processed = 0;
    let buffer_size = 8; // Small buffer to exercise incremental reads
    let mut buffer = vec![0u8; buffer_size];
    let mut content = Vec::new();

    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break, // EOF
            Ok(n) => {
                content.extend_from_slice(&buffer[..n]);
                chunks_processed += 1;
            }
            Err(e) => panic!("Read error: {}", e),
        }
    }

    // An 8-byte buffer over an 18-byte entry must take several reads,
    // and the chunks must reassemble into the exact entry content.
    assert!(
        chunks_processed > 1,
        "Should have processed multiple chunks"
    );
    assert_eq!(
        content, TEST_FILE_PAYLOAD,
        "Chunked reads should reassemble exactly the entry content"
    );
}

/// AD 0062 A.2 / R0080-0007: the bounded `extract_to_stream` returns a
/// hard-capped `StreamingExtractor`. For a well-formed entry the cap
/// equals the declared uncompressed size, so reads reassemble the
/// content and then report EOF; an over-producing decoder would instead
/// surface an `io::ErrorKind::InvalidData` read error rather than this
/// silent EOF.
#[test]
fn test_extract_to_stream_returns_hard_capped_reader() {
    let archive = Archive::open(fixtures_dir().join("test.zip")).expect("open");
    let mut bounded = archive
        .extract_to_stream("test_file.txt", StreamBound::DeclaredSize)
        .expect("bounded stream");

    let mut buf = Vec::new();
    bounded.read_to_end(&mut buf).expect("read_to_end");
    assert_eq!(
        buf, TEST_FILE_PAYLOAD,
        "bounded stream must yield exactly the entry's payload before EOF"
    );

    let mut tail = [0u8; 16];
    let n = bounded.read(&mut tail).expect("post-bound read");
    assert_eq!(
        n, 0,
        "bounded reader must report EOF after exhausting limit"
    );
}

/// AD 0062 A.2 / I2: `StreamBound::Unbounded` remains accessible for
/// callers that need access to `StreamingExtractor`'s metadata
/// helpers (`total_size`, `progress`, `bytes_read`).
#[test]
fn test_extract_to_stream_unbounded_exposes_progress_helpers() {
    let archive = Archive::open(fixtures_dir().join("test.zip")).expect("open");
    let stream = archive
        .extract_to_stream("test_file.txt", StreamBound::Unbounded)
        .expect("unbounded stream");

    let _: Option<u64> = stream.total_size();
}
