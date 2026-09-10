//! Sparse tar entries whose data does not reach the declared size
//! (review 0002, finding R0002-0004).
//!
//! `archive_read_data_block` reports only the runs of an entry that carry
//! data. Nothing at all is reported for a hole — in particular there is **no**
//! zero-length block at the end offset to mark a trailing one. Three places in
//! `libarchive_wrapper/reader.rs` believed there was, and compared the highest
//! block extent against the entry's declared size, which counts holes.
//!
//! Any sparse file ending in a hole therefore failed that comparison and was
//! reported as corrupt: unextractable to disk, unextractable to memory, and
//! condemned by `validate_integrity` — while `bsdtar`, driving the same
//! libarchive, extracted it correctly. The fix compares against the end of the
//! entry's sparse map instead, which is what the decoder actually promises.
//!
//! Nothing in the tree covered this: the suite has no sparse fixture, and none
//! could be produced on demand either, because a sparse file needs a
//! filesystem that supports holes (the project's own scratch volume is HFS+,
//! which does not) and GNU tar only looks for holes in a file the filesystem
//! already reports as sparse. The archives below are therefore assembled byte
//! by byte, which also makes them deterministic and host-independent.
#![cfg(all(feature = "libarchive", feature = "read"))]
#![allow(deprecated)] // `Archive` is deprecated in favour of `v2`; these tests
// cover the facade itself, so they keep calling it deliberately (ticgit `9448d8`).
use unified_archive::{Archive, ExtractionOptions};

// ── Old-GNU sparse tar, built by hand ────────────────────────────────────────
//
// The old-GNU format (typeflag 'S') carries up to four sparse map entries in
// the header block itself, so a fixture with one or two runs needs no
// continuation blocks. Layout, from GNU tar's `struct posix_header` and
// `struct oldgnu_header`:
//
//     124  size       physical bytes actually stored in the archive
//     156  typeflag   'S'
//     257  magic      "ustar  \0"  (old-GNU, note the two spaces)
//     386  sp[4]      four { char offset[12]; char numbytes[12]; } runs
//     482  isextended 0 when the map fits in this header
//     483  realsize   the file's logical size, holes included

const BLOCK: usize = 512;

/// GNU tar numeric field: octal, left-zero-padded, NUL-terminated.
fn octal(value: u64, width: usize) -> Vec<u8> {
    let mut field = format!("{:0>width$o}", value, width = width - 1).into_bytes();
    field.push(0);
    field
}

fn put(header: &mut [u8], at: usize, bytes: &[u8]) {
    header[at..at + bytes.len()].copy_from_slice(bytes);
}

/// A sparse member header. `runs` is `[(offset, length), ...]` of the parts
/// that carry data; `real_size` is the file's full logical length.
fn sparse_header(name: &str, physical_size: u64, real_size: u64, runs: &[(u64, u64)]) -> Vec<u8> {
    assert!(
        runs.len() <= 4,
        "more than four runs needs isextended blocks"
    );
    let mut h = vec![0u8; BLOCK];
    put(&mut h, 0, name.as_bytes());
    put(&mut h, 100, &octal(0o644, 8));
    put(&mut h, 108, &octal(0, 8));
    put(&mut h, 116, &octal(0, 8));
    put(&mut h, 124, &octal(physical_size, 12));
    put(&mut h, 136, &octal(0, 12));
    h[156] = b'S';
    put(&mut h, 257, b"ustar  \0");
    for (i, (offset, length)) in runs.iter().enumerate() {
        put(&mut h, 386 + i * 24, &octal(*offset, 12));
        put(&mut h, 386 + i * 24 + 12, &octal(*length, 12));
    }
    h[482] = 0;
    put(&mut h, 483, &octal(real_size, 12));

    // Checksum is computed with the checksum field itself read as spaces.
    let sum: u64 = h
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if (148..156).contains(&i) {
                32
            } else {
                *b as u64
            }
        })
        .sum();
    put(&mut h, 148, format!("{:06o}\0 ", sum).as_bytes());
    h
}

fn tar(dir: &std::path::Path, name: &str, header: Vec<u8>, data: &[u8]) -> std::path::PathBuf {
    let mut out = header;
    out.extend_from_slice(data);
    if !data.len().is_multiple_of(BLOCK) {
        out.resize(out.len() + (BLOCK - data.len() % BLOCK), 0);
    }
    out.extend_from_slice(&[0u8; BLOCK * 2]); // end-of-archive marker
    let path = dir.join(name);
    std::fs::write(&path, out).expect("write tar");
    path
}

const DATA: u64 = 4096;
const HOLE: u64 = 1024 * 1024;

/// Data at the front, then a hole running to the end of the file. This is the
/// shape the finding is about: the last block ends at 4096 while the file is
/// 1052672 bytes long.
fn trailing_hole(dir: &std::path::Path) -> std::path::PathBuf {
    tar(
        dir,
        "trailing_hole.tar",
        sparse_header("f.bin", DATA, DATA + HOLE, &[(0, DATA)]),
        &vec![b'D'; DATA as usize],
    )
}

/// A hole at the front and data at the end. The control: the last block lands
/// exactly on the declared size, so this shape was always accepted and must
/// keep being accepted.
fn leading_hole(dir: &std::path::Path) -> std::path::PathBuf {
    tar(
        dir,
        "leading_hole.tar",
        sparse_header("f.bin", DATA, HOLE + DATA, &[(HOLE, DATA)]),
        &vec![b'E'; DATA as usize],
    )
}

/// A hole in the middle *and* one at the end — the interior gap was already
/// handled, the trailing one was not.
fn both_holes(dir: &std::path::Path) -> std::path::PathBuf {
    let mut data = vec![b'F'; DATA as usize];
    data.extend(std::iter::repeat_n(b'G', DATA as usize));
    tar(
        dir,
        "both_holes.tar",
        sparse_header(
            "f.bin",
            DATA * 2,
            DATA + HOLE + DATA + HOLE,
            &[(0, DATA), (DATA + HOLE, DATA)],
        ),
        &data,
    )
}

/// Two data runs with a real hole between them — so libarchive genuinely
/// records a sparse map — but a header that stores only the first run's bytes.
/// libarchive reaches a clean EOF having delivered less than the map promised.
///
/// The hole is what makes this the right guard. An entry whose single run
/// covers `[0, real_size)` has no holes at all, so libarchive reports an empty
/// sparse map for it and the comparison falls back to the declared size —
/// which would leave the sparse-map path untested.
fn short_map(dir: &std::path::Path) -> std::path::PathBuf {
    tar(
        dir,
        "short_map.tar",
        sparse_header(
            "f.bin",
            DATA,
            DATA + HOLE + DATA,
            &[(0, DATA), (DATA + HOLE, DATA)],
        ),
        &vec![b'M'; DATA as usize],
    )
}

/// The bytes a well-formed fixture should decode to: its data runs in place,
/// zeros everywhere else.
fn expected(real_size: u64, runs: &[(u64, u8, u64)]) -> Vec<u8> {
    let mut want = vec![0u8; real_size as usize];
    for (offset, byte, length) in runs {
        want[*offset as usize..(*offset + *length) as usize].fill(*byte);
    }
    want
}

fn extract_all_to_vec(archive: &Archive, dir: &std::path::Path, tag: &str) -> Vec<u8> {
    let dest = dir.join(format!("out-{tag}"));
    archive
        .extract_all(ExtractionOptions::new(&dest))
        .unwrap_or_else(|e| panic!("extract_all({tag}) failed: {e}"));
    std::fs::read(dest.join("f.bin")).expect("read extracted file")
}

/// Every hole-bearing shape extracts to disk, to memory, and through the
/// selective path, with the file's real contents.
#[test]
fn sparse_entries_extract_to_their_full_declared_size() {
    let temp = tempfile::tempdir().expect("tempdir");
    let cases: [(&str, std::path::PathBuf, Vec<u8>); 3] = [
        (
            "trailing",
            trailing_hole(temp.path()),
            expected(DATA + HOLE, &[(0, b'D', DATA)]),
        ),
        (
            "leading",
            leading_hole(temp.path()),
            expected(HOLE + DATA, &[(HOLE, b'E', DATA)]),
        ),
        (
            "both",
            both_holes(temp.path()),
            expected(
                DATA + HOLE + DATA + HOLE,
                &[(0, b'F', DATA), (DATA + HOLE, b'G', DATA)],
            ),
        ),
    ];

    for (tag, path, want) in cases {
        let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open({tag}): {e}"));

        let listed = archive.list_files().expect("list")[0].size();
        assert_eq!(
            listed,
            Some(want.len() as u64),
            "{tag}: listing must report the logical size, holes included"
        );

        let on_disk = extract_all_to_vec(&archive, temp.path(), tag);
        assert_eq!(
            on_disk.len(),
            want.len(),
            "{tag}: extracted file is {} bytes, expected {} — a trailing hole is \
             reported by no block at all, so comparing the last block's extent \
             against the declared size condemns the entry",
            on_disk.len(),
            want.len()
        );
        assert_eq!(on_disk, want, "{tag}: extracted bytes differ");

        let in_memory = archive
            .extract_to_memory("f.bin")
            .unwrap_or_else(|e| panic!("{tag}: extract_to_memory failed: {e}"));
        assert_eq!(in_memory, want, "{tag}: extract_to_memory bytes differ");

        let sel = temp.path().join(format!("sel-{tag}"));
        archive
            .extract_files(&["f.bin"], ExtractionOptions::new(&sel))
            .unwrap_or_else(|e| panic!("{tag}: extract_files failed: {e}"));
        assert_eq!(
            std::fs::read(sel.join("f.bin")).expect("read selected"),
            want,
            "{tag}: extract_files bytes differ"
        );
    }
}

/// The integrity walk carries its own copy of the same comparison, so it
/// condemned exactly the same entries.
#[cfg(feature = "integrity")]
#[test]
fn integrity_accepts_a_sparse_entry_that_ends_in_a_hole() {
    let temp = tempfile::tempdir().expect("tempdir");
    for (tag, path) in [
        ("trailing", trailing_hole(temp.path())),
        ("both", both_holes(temp.path())),
    ] {
        let archive = Archive::open(&path).unwrap_or_else(|e| panic!("open({tag}): {e}"));
        let report = archive.validate_integrity().expect("validate_integrity");
        assert!(
            report.failed().is_empty(),
            "{tag}: healthy sparse entry reported as damaged: {:?}",
            report.failed()
        );
        assert_eq!(report.validated(), 1, "{tag}: the entry should validate");
    }
}

/// The other half, and the reason the fix reads the sparse map rather than
/// dropping the check for sparse entries: a decoder that stops short of what
/// the map promised must still be caught.
///
/// Without this, "accept a short decode on a sparse entry" would satisfy every
/// test above while silently retiring the declared-size contract (R0080-0014 /
/// R0001-0017) for every sparse archive. Note `bsdtar` accepts this input and
/// zero-pads it; refusing it is the stricter reading, and the one this crate
/// already committed to.
#[test]
fn a_sparse_run_the_decoder_cannot_fill_is_still_corruption() {
    let temp = tempfile::tempdir().expect("tempdir");
    let archive = Archive::open(short_map(temp.path())).expect("open short_map");

    let promised = DATA + HOLE + DATA; // end of the map's last run
    let dest = temp.path().join("out-short");
    let err = archive
        .extract_all(ExtractionOptions::new(&dest))
        .expect_err("a run the archive cannot fill must not extract silently");
    assert!(
        format!("{err}").contains(&promised.to_string())
            && format!("{err}").contains(&DATA.to_string()),
        "the error should name both the promised extent ({promised}) and the \
         decoded one ({DATA}), got: {err}"
    );

    archive
        .extract_to_memory("f.bin")
        .expect_err("extract_to_memory must refuse it too");

    #[cfg(feature = "integrity")]
    {
        let report = archive.validate_integrity().expect("validate_integrity");
        assert_eq!(
            report.failed(),
            vec!["f.bin".to_string()],
            "the integrity walk must flag it as well"
        );
    }
}
