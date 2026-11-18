//! `VolumeChain` behaves as the concatenation of its parts.
//!
//! These are byte-level and use no archive format at all, which is the point:
//! the whole claim behind 7z multi-volume support is that a split set is
//! nothing but a byte split, so the adapter that reassembles it must be
//! correct as a pure `Read + Seek` question, independent of 7z.

use std::io::{Read, Seek, SeekFrom, Write};

use super::*;

/// Write `parts` as files in a fresh directory and chain them.
fn chain_of(parts: &[&[u8]]) -> (tempfile::TempDir, VolumeChain) {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut paths = Vec::new();
    for (i, bytes) in parts.iter().enumerate() {
        let path = dir.path().join(format!("part.{:03}", i + 1));
        let mut f = std::fs::File::create(&path).expect("create part");
        f.write_all(bytes).expect("write part");
        paths.push(path);
    }
    let chain = VolumeChain::open(&paths).expect("open chain");
    (dir, chain)
}

#[test]
fn reads_the_concatenation_across_part_boundaries() {
    let (_dir, mut chain) = chain_of(&[b"hello ", b"volume ", b"chain"]);
    assert_eq!(chain.total_len(), 18);
    assert_eq!(chain.volume_count(), 3);

    let mut out = Vec::new();
    chain.read_to_end(&mut out).expect("read all");
    assert_eq!(
        out, b"hello volume chain",
        "the chain must present exactly what the parts concatenate to"
    );
}

/// A read that lands mid-part must not silently splice the next part in;
/// `Read` is allowed to return short, and the caller's next call continues.
#[test]
fn a_read_stops_at_a_part_boundary_and_resumes() {
    let (_dir, mut chain) = chain_of(&[b"AAAA", b"BBBB"]);
    let mut buf = [0u8; 8];

    let first = chain.read(&mut buf).expect("first read");
    assert_eq!(first, 4, "the first read stops at the end of part 1");
    assert_eq!(&buf[..4], b"AAAA");

    let second = chain.read(&mut buf).expect("second read");
    assert_eq!(second, 4);
    assert_eq!(&buf[..4], b"BBBB");

    assert_eq!(chain.read(&mut buf).expect("at end"), 0);
}

#[test]
fn seeks_address_the_concatenation_not_the_parts() {
    let (_dir, mut chain) = chain_of(&[b"0123", b"4567", b"89"]);

    // A position inside part 2, reached from the start.
    assert_eq!(chain.seek(SeekFrom::Start(5)).expect("seek"), 5);
    let mut two = [0u8; 2];
    chain.read_exact(&mut two).expect("read across");
    assert_eq!(&two, b"56");

    // End-relative, which is what an archive parser does to find a footer.
    assert_eq!(chain.seek(SeekFrom::End(-2)).expect("seek end"), 8);
    let mut rest = Vec::new();
    chain.read_to_end(&mut rest).expect("tail");
    assert_eq!(rest, b"89");

    // Current-relative, backwards, across a boundary.
    assert_eq!(chain.seek(SeekFrom::Start(6)).expect("seek"), 6);
    assert_eq!(chain.seek(SeekFrom::Current(-3)).expect("back"), 3);
    let mut one = [0u8; 1];
    chain.read_exact(&mut one).expect("read");
    assert_eq!(&one, b"3");
}

/// Past the end reads empty rather than erroring — the behaviour `File` has,
/// and the one `PayloadWindow` is written against.
#[test]
fn seeking_past_the_end_reads_empty() {
    let (_dir, mut chain) = chain_of(&[b"abc"]);
    assert_eq!(chain.seek(SeekFrom::Start(99)).expect("seek past"), 99);
    let mut buf = [0u8; 4];
    assert_eq!(chain.read(&mut buf).expect("read past end"), 0);
}

#[test]
fn a_negative_seek_is_refused() {
    let (_dir, mut chain) = chain_of(&[b"abc"]);
    let err = chain.seek(SeekFrom::End(-99)).expect_err("negative seek");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
}

/// A chain whose parts claim `lens` bytes each, backed by one empty file.
///
/// Seeking reads only `total_len` and `pos`, never a part's descriptor, so
/// a chain with synthetic part lengths answers every seek exactly as a real
/// one of that size would. It is how the tests below reach totals near
/// `u64::MAX`, which no volume set on disk here can have. Such a chain is
/// for seeking only: a read would find the backing file shorter than its
/// claimed length.
fn chain_with_synthetic_lengths(lens: &[u64]) -> (tempfile::TempDir, VolumeChain) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("part.001");
    std::fs::File::create(&path).expect("create backing file");
    let mut parts = Vec::with_capacity(lens.len());
    let mut start = 0u64;
    for &len in lens {
        let file = std::fs::File::open(&path).expect("open backing file");
        let meta = file.metadata().expect("fstat backing file");
        parts.push(Part {
            file,
            start,
            len,
            identity: crate::fs_identity::FileIdentity::from_metadata(&meta),
        });
        start = start.checked_add(len).expect("synthetic total fits in u64");
    }
    let chain = VolumeChain {
        parts,
        total_len: start,
        pos: 0,
        synced: None,
    };
    (dir, chain)
}

/// R0003-0061: the constructors admit any total up to `u64::MAX`, so an
/// end-relative seek must address that whole range. A total of 2^63 bytes
/// or more is still a non-negative position, and `End(n)` lands at
/// `total + n` exactly as it does on a small chain.
#[test]
fn an_end_seek_addresses_a_total_of_two_to_the_63() {
    let half = 1u64 << 62;
    let total = 1u64 << 63;
    let (_dir, mut chain) = chain_with_synthetic_lengths(&[half, half]);
    assert_eq!(chain.total_len(), total);

    assert_eq!(chain.seek(SeekFrom::End(0)).expect("End(0)"), total);
    assert_eq!(chain.seek(SeekFrom::End(-1)).expect("End(-1)"), total - 1);
    // The most negative offset from a 2^63 total is exactly the start.
    assert_eq!(chain.seek(SeekFrom::End(i64::MIN)).expect("End(MIN)"), 0);
    // Past the end is allowed and reads as EOF, as on any chain.
    assert_eq!(chain.seek(SeekFrom::End(1)).expect("End(1)"), total + 1);
}

/// R0003-0061: at the very top of the range, `End(0)` is `u64::MAX`, and a
/// target past it is refused as not fitting in `u64` — not as a negative
/// position — without moving the cursor.
#[test]
fn an_end_seek_past_u64_max_is_refused_as_too_large() {
    let (_dir, mut chain) = chain_with_synthetic_lengths(&[u64::MAX - 1, 1]);
    assert_eq!(chain.total_len(), u64::MAX);

    assert_eq!(chain.seek(SeekFrom::End(0)).expect("End(0)"), u64::MAX);

    let err = chain
        .seek(SeekFrom::End(1))
        .expect_err("one byte past u64::MAX");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(
        err.to_string().contains("does not fit in u64"),
        "the refusal must name the overflow, not a negative position: {err}"
    );
    assert_eq!(
        chain.stream_position().expect("pos"),
        u64::MAX,
        "a refused seek leaves the cursor where it was"
    );
}

/// A chain of one is the ordinary unsplit archive, and must be
/// indistinguishable from reading the file directly. The 7z backend builds
/// every reader through this type, so if the single case were special the
/// split support would have changed unsplit behaviour.
#[test]
fn a_chain_of_one_behaves_like_the_file() {
    let (_dir, mut chain) = chain_of(&[b"single volume"]);
    assert_eq!(chain.volume_count(), 1);
    assert_eq!(chain.total_len(), 13);
    let mut out = String::new();
    chain.read_to_string(&mut out).expect("read");
    assert_eq!(out, "single volume");
}

/// An empty volume occupies no byte range, so it must be transparent rather
/// than a stopping point. `7zz -v` will not produce one, but a truncated or
/// hand-assembled set can.
#[test]
fn a_zero_length_volume_is_skipped() {
    let (_dir, mut chain) = chain_of(&[b"aa", b"", b"bb"]);
    assert_eq!(chain.total_len(), 4);
    let mut out = Vec::new();
    chain.read_to_end(&mut out).expect("read");
    assert_eq!(out, b"aabb");
}

#[test]
fn an_empty_path_list_is_refused() {
    let err = VolumeChain::open(&[]).expect_err("no volumes");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
}

/// The chain reports where it is without moving, which parsers rely on.
#[test]
fn stream_position_tracks_reads() {
    let (_dir, mut chain) = chain_of(&[b"1234", b"5678"]);
    let mut buf = [0u8; 6];
    chain
        .read_exact(&mut buf)
        .expect("read 6 across the boundary");
    assert_eq!(chain.stream_position().expect("pos"), 6);
}

/// R0002-0061: `part_at` must agree with a from-scratch scan for every
/// position, including across zero-length parts and after seeks.
///
/// The lookup used to scan from index zero on every call while its comment
/// claimed it started from the current part, so a sequential read of the last
/// volume re-examined every earlier one per read. Replacing it with a
/// cached-part check plus a binary search is only safe if it answers
/// identically everywhere — including the cases a binary search is easy to get
/// wrong: empty parts, which share a `start` with their successor and must
/// never be selected, and the boundary positions between parts.
#[test]
fn part_at_matches_a_linear_scan_at_every_position() {
    // Empty parts at the front, in the middle, and at the back.
    let (_dir, mut chain) = chain_of(&[b"", b"abc", b"", b"de", b"", b"fghi", b""]);
    let total = chain.total_len();
    assert_eq!(total, 9);

    let reference = |pos: u64, parts: &[Part]| -> Option<usize> {
        if pos >= 9 {
            return None;
        }
        parts
            .iter()
            .position(|p| p.len > 0 && pos >= p.start && pos < p.start + p.len)
    };

    // Fresh chain, no cached part yet.
    for pos in 0..=total + 2 {
        let expected = reference(pos, &chain.parts);
        assert_eq!(
            chain.part_at(pos),
            expected,
            "cold lookup disagrees at position {pos}"
        );
    }

    // Now with a cached part, which is the fast path the fix added: drive the
    // chain forward one byte at a time and re-check every position after each
    // step, so the cache is consulted in every possible state.
    for step in 0..total {
        chain.seek(SeekFrom::Start(step)).expect("seek");
        let mut byte = [0u8; 1];
        chain.read_exact(&mut byte).expect("read one byte");
        for pos in 0..=total + 2 {
            let expected = reference(pos, &chain.parts);
            assert_eq!(
                chain.part_at(pos),
                expected,
                "warm lookup disagrees at position {pos} after reading byte {step}"
            );
        }
    }
}

/// The concatenation still reads correctly through the new lookup, forwards
/// and after backward seeks.
///
/// `part_at` agreeing with a scan is necessary but not sufficient: the cached
/// index also has to be invalidated when a seek moves out of the current part.
#[test]
fn reads_and_backward_seeks_survive_the_cached_lookup() {
    let (_dir, mut chain) = chain_of(&[b"", b"abc", b"", b"de", b"", b"fghi", b""]);

    let mut all = Vec::new();
    chain.read_to_end(&mut all).expect("read all");
    assert_eq!(all, b"abcdefghi");

    // Backward seek into an earlier part, then forward again.
    chain.seek(SeekFrom::Start(1)).expect("seek back");
    let mut two = [0u8; 2];
    chain
        .read_exact(&mut two)
        .expect("read after backward seek");
    assert_eq!(&two, b"bc");

    chain.seek(SeekFrom::Start(7)).expect("seek forward");
    let mut tail = Vec::new();
    chain.read_to_end(&mut tail).expect("read tail");
    assert_eq!(tail, b"hi");
}

/// `push` grows a chain one part at a time and reads exactly like `open` of
/// the same parts — the incremental shape the 7z backend uses to stop at its
/// declared end without opening anything past it (ticgit f8a4c499).
#[test]
fn a_pushed_chain_reads_like_an_opened_one() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut paths = Vec::new();
    for (i, bytes) in [&b"abc"[..], b"", b"defgh"].iter().enumerate() {
        let path = dir.path().join(format!("part.{:03}", i + 1));
        std::fs::write(&path, bytes).expect("write part");
        paths.push(path);
    }

    let mut chain = VolumeChain::open(&paths[..1]).expect("open part 1");
    assert_eq!(chain.total_len(), 3);
    // Read to the end of what is there, then grow the chain under the cursor.
    let mut head = Vec::new();
    chain.read_to_end(&mut head).expect("read part 1");
    assert_eq!(head, b"abc");
    for path in &paths[1..] {
        chain.push(path).expect("push");
    }
    assert_eq!(chain.total_len(), 8);
    assert_eq!(chain.volume_count(), 3);

    let mut rest = Vec::new();
    chain
        .read_to_end(&mut rest)
        .expect("read on from the old end");
    assert_eq!(rest, b"defgh", "the position carries across the push");

    chain.rewind().expect("rewind");
    let mut all = Vec::new();
    chain.read_to_end(&mut all).expect("read all");
    assert_eq!(all, b"abcdefgh");
}

/// A part that cannot be opened fails the push and leaves the chain as it was.
#[test]
fn a_failed_push_leaves_the_chain_unchanged() {
    let (dir, mut chain) = chain_of(&[b"abc"]);
    let err = chain
        .push(&dir.path().join("absent.002"))
        .expect_err("an absent part cannot be pushed");
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(chain.total_len(), 3);
    assert_eq!(chain.volume_count(), 1);
}
