# Test Fixtures

Test archives for validating CRC32 extraction and unified interface.

## Files

### RAR integrity fixtures

`integrity_{stored,compressed,solid}.rar` contain `a.txt` through `d.txt`,
each holding 128 repetitions of `integrity payload for <name>\n`.
The matching `_damaged.rar` files flip exactly one byte in the second file's
payload, preserving every header. Generate them manually with
`TMPDIR=<project scratch directory> python3 scripts/generate-rar-integrity-fixtures.py`;
the generator is never part of the build or test pipeline. It requires both
RARLAB `rar` and `unrar` (`RAR_BIN` and `UNRAR_BIN` override the names), and
`TMPDIR` must be set: it builds all nine files — the six single-volume archives
and the three split parts below — in a staging directory there, and writes
nothing into `tests/fixtures/` until the whole set has passed its checks. The
split input must be exactly `test_multivol_tail.part1..3.rar` and test clean,
every healthy archive must pass `unrar t`, every damaged one must fail it with
exactly the checksum errors listed below, and the staged inventory must be
exactly the nine expected names. The set is then published as one unit: each
file goes in through a temporary name and a rename, and the files it replaces
are kept until the last rename has succeeded and put back if any step fails.
A run killed during publication leaves those kept files as
`.<name>.previous-publish-<pid>` beside the fixtures; renaming them back
restores the old set.

Exit status: `0` published; `1` failed before publication (`tests/fixtures/`
untouched); `2` `rar` or `unrar` not found; `3` publication failed and was
rolled back (`tests/fixtures/` untouched); `4` `tests/fixtures/` needs manual
attention (the message names the files); `5` an unclassified failure (a
traceback is printed; check `git status tests/fixtures`).

`unrar t` 7.23 results, which the generator requires before it publishes: all
healthy variants pass; the stored and compressed damaged variants report only
`b.txt`; the solid damaged variant reports `c.txt` and `d.txt` because the
changed compressed state carries into later members.
The tests require a complete per-file report for non-solid damage and an
`IntegrityScanAborted` result at the backend's first observed solid failure.
Solid coverage exercises the backend directly.

`integrity_split_damaged.part{1,2,3}.rar` copy the committed
`test_multivol_tail` set, with one flipped payload byte in volume 1.
`unrar t` reports only `volume_payload.bin` as damaged and validates
`tail_marker.txt`. The same Python generator derives this variant from the
committed `test_multivol_tail` set, so regenerate that set first when it
changes. Its integrity report must contain one failure and one pass,
even when recovery exposes the split file's continuation headers.

### test_file.txt
- **Content**: `Hello, RAR World!\n`
- **Size**: 18 bytes
- **CRC32**: `0x054607BC` (88,327,100 decimal)

### test.rar (RAR 5.0 format)
- **Format**: RAR 5.0 (`file` reports `RAR archive data, v5`)
- **Contains**: test_file.txt
- **Expected CRC32**: `0x054607BC`
- **Archive Size**: 97 bytes
- **Note (R0074-0077)**: previously labeled "RAR 4.x legacy" but the
  on-disk magic bytes are RAR5. Integration tests assert
  `ArchiveFormat::Rar5` for this fixture
  (see `tests/integration/format_compatibility.rs`). `test_rar5.rar`
  exists alongside it as a second RAR5 fixture used by separate tests.

### test_rar5.rar (RAR 5.0 format)
- **Format**: RAR 5.0 (modern)
- **Contains**: test_file.txt
- **Compression**: RAR5 method
- **Expected CRC32**: `0x054607BC`
- **Archive Size**: 97 bytes

### test.iso (ISO 9660 + Joliet image)
- **Contains**: test_file.txt (same 18-byte payload as the other fixtures)
- **Archive Size**: 921,600 bytes (the minimum `hdiutil makehybrid` emits)
- **Purpose (R0079-0033)**: end-to-end coverage for the advertised
  ISO read/extract support (open / list / extract_to_memory in
  `tests/format_compatibility_test.rs`)

Generation command (macOS):
```bash
mkdir -p /tmp/iso_stage
printf 'Hello, RAR World!\n' > /tmp/iso_stage/test_file.txt
hdiutil makehybrid -iso -joliet -default-volume-name UA_TEST \
    -o tests/fixtures/test.iso /tmp/iso_stage
```

### test_encrypted_data.rar (RAR with data-only encryption)
- **Format**: RAR 5 with data encryption (headers readable without password)
- **Contains**: test_file.txt
- **Password**: `test123`
- **Expected CRC32**: `0x054607BC` (same payload as test.rar)

Generation command:
```bash
cd tests/fixtures
rar a -ptest123 test_encrypted_data.rar test_file.txt    # -p (data only), NOT -hp
unrar t -ptest123 test_encrypted_data.rar                # must print "All OK"
unrar l test_encrypted_data.rar                          # must list without password
```

The fixture MUST use data-only encryption (`-p`, not `-hp`). The
`test_detect_encrypted_rar_archive` test opens the archive without a
password and needs to read the headers to detect the encryption flag.
Every regeneration must pass `unrar t -ptest123` and `unrar l` (no
password) before the fixture is committed.

### RAR fixtures produced by `scripts/generate-rar-fixtures.sh`

The fixtures below need the proprietary RARLAB `rar` CLI, which this crate
cannot substitute for: RAR *creation* exists only behind
`cfg(all(target_os = "windows", feature = "external-rar-create"))`. They are
generated by hand and committed. **Never call that script from `build.rs`, a
`#[test]`, a cargo alias, or anything else in the compile/build/test
pipeline** — on macOS each `rar` invocation is stalled by `syspolicyd`, and
the binary is not a build dependency.

```bash
scripts/generate-rar-fixtures.sh            # generate anything missing
scripts/generate-rar-fixtures.sh --force    # regenerate everything
```

Regenerating any of them means updating `FIXTURE_RECOVERY` in
`tests/recovery_percentage_edge_cases.rs` in the same commit; its assertions
exist to force that.

#### test_recovery.rar (RAR 5 with a 5% recovery record)
- **Generation**: `rar a -rr5p -ep test_recovery.rar test_file.txt`
- **Contains**: test_file.txt
- **Archive flags**: `0x0008` — `MHFL_PROTECT` in the vendored UnRAR
  `headers5.hpp` ("Recovery record is present")
- **Recovery percentage**: 5, read from the `FHEXTRA_SUBDATA` (0x07) record of
  the `"RR"` service header

Until 2026-08-26 this file was byte-identical to `test.rar` and
`test_rar5.rar` (all three SHA-256 `a6b56dd5…`, 97 bytes) and carried no
recovery record at all despite the name, so the positive branch of the
recovery-percentage contract had no fixture anywhere in the repository. It has
one now, and it immediately exposed a parser that returned the same
percentage for every archive.

#### test_recovery_300.rar (RAR 5 with a 300% recovery record)

- **Generation**: `rar a -rr300p -ep -idq test_recovery_300.rar test_file.txt`
- **Contains**: test_file.txt (`Hello, RAR World!` plus a newline)
- **Recovery percentage**: 300, encoded as a vint in the `RR` service header
- **Purpose**: exercises the widened `Option<u16>` accessor against real RAR
  output above 255%; synthetic parser tests retain boundary and malformed-value
  coverage. The generator runs by hand, and tests read the committed archive.

#### test_encrypted_data_recovery.rar (data encryption + recovery record)
- **Generation**: `rar a -ptest123 -rr5p -ep test_encrypted_data_recovery.rar test_file.txt`
- **Password**: `test123`
- **Purpose**: `-p` leaves the headers readable, so this is the fixture that
  exercises `parse_recovery_percentage`'s second, password-less open against
  an encrypted archive *and gets an answer out of it*
- **Recovery percentage**: 5

#### test_encrypted_recovery.rar (header encryption + recovery record)
- **Generation**: `rar a -hptest123 -rr5p -ep test_encrypted_recovery.rar test_file.txt`
- **Password**: `test123` (required even to list)
- **Purpose**: pins a known limitation. `unrar lt -ptest123` reports
  "Details: RAR 5, recovery record, encrypted headers", but this crate reports
  `has_recovery_record() == false`, because `UnrarArchive` captures its flags
  from `RAROpenArchiveEx` and calls `RARSetPassword` afterwards, so the
  encrypted main header is never decrypted in time (ticgit 3f8790). The test
  asserts today's answer so a fix breaks it.

#### test_multivol.part1.rar / .part2.rar / .part3.rar (three-volume set)
- **Generation**: `rar a -m0 -v20k -ep test_multivol.rar volume_payload.bin`
- **Payload**: 48 KiB of `unified-archive multi-volume fixture block NNNN `
  (1024 blocks), stored with `-m0` so it is incompressible and `-v20k`
  actually splits it
- **Sizes**: 20480 / 20480 / 8722 bytes
- **Archive flags**: `0x0001` (`MHFL_VOLUME`) on part1, `0x0003`
  (`MHFL_VOLUME | MHFL_VOLNUMBER`) on parts 2 and 3
- **Purpose**: the missing-volume regression (ticgit d3cfce) and the
  volume-set contract in `tests/rar_multivolume_test.rs`

`unrar t` on part1 passes for the complete set. This crate folds the
per-volume headers into one logical entry and extracts it through every public
route, which is why `ArchiveFormat::Rar`'s `multipart_read` is `Support::Full`
(ticgit 3b4d15). The contract is pinned in `tests/rar_multivolume_test.rs`.

#### test_multivol_tail.part1.rar / .part2.rar / .part3.rar (split entry, then a second entry)

- **Generation**: `rar a -m0 -v20k -ep test_multivol_tail.rar volume_payload.bin tail_marker.txt`
- **Payload**: the same 48 KiB `volume_payload.bin` as above, split across all
  three volumes, followed by `tail_marker.txt` (33 bytes) in the last volume
- **Purpose**: the set above holds **one** logical entry, so every walk reaches
  its target before a continuation header can be miscounted. This one has
  something *after* the split entry, which is what makes index drift
  observable: a walk that skips the split entry meets the next volume's header
  — still carrying `RHDF_SPLITBEFORE` — and, if it counts it, runs one index
  ahead of the coalesced listing. Pinned by
  `split_entry_followed_by_another_extracts_by_id_and_name` (ticgit 3b4d15
  remainder).
- **Note**: argument order is storage order, so `volume_payload.bin` must be
  listed before `tail_marker.txt` when regenerating, or the shape is lost.

#### test_multivol_boundary.part1.rar / .part2.rar (two whole files, one per volume)

- **Generation**: `scripts/generate-rar-fixtures.sh`
  (`rar a -m0 -ma5 -v3044b -ep test_multivol_boundary.rar first.bin second.bin`)
- **Payload**: `first.bin` and `second.bin`, each 100 lines of
  `boundary fixture first  NNNN` / `boundary fixture second NNNN` (2900 bytes),
  with whole-second mtimes so rar writes no high-precision time record
- **Sizes**: 3044 / 2970 bytes. The volume size is tuned to the names and
  sizes: `first.bin`'s 2900 bytes plus volume 1's headers fill volume 1
  exactly. Change either and the shape has to be re-tuned.
- **Shape as written**: volume 1 holds all of `first.bin`, then a zero-length
  header for `second.bin` flagged split-after, then the end-of-archive header
  with the next-volume flag; volume 2 holds all of `second.bin` under a header
  flagged split-before. rar 7 writes that stub even when a file ends exactly
  at a volume boundary, and it no longer writes RAR4.
- **Purpose**: the SDK changes volume at two sites, and every other set here
  reaches only the first — skipping an entry whose data continues
  (`RARProcessFile` with `RAR_SKIP` on a split-after header). The second,
  `RARReadHeaderEx` meeting an end-of-archive header with the next-volume
  flag, needs a volume that ends between two files. `tests/consumed_volumes_test.rs`
  (`stage_boundary_set`) builds that from these bytes at test time — the stub
  block deleted from volume 1, split-before cleared on volume 2's header and
  its CRC refreshed — and pins that a volume change there is recorded by
  `consumed_volumes()` and that a volume missing there is named (ticgit
  `f8a4c499`).

#### test_multivol_gap.part1.rar / .part2.rar / .part3.rar (a whole entry, then a split entry, then a second entry)

- **Generation**: `scripts/generate-rar-fixtures.sh`
  (`rar a -m0 -ma5 -v20k -ep -idq test_multivol_gap.rar test_file.txt volume_payload.bin tail_marker.txt`)
- **Payload**: `test_file.txt` (18 bytes) wholly in volume 1, then the same
  48 KiB `volume_payload.bin` as above split across all three volumes, then
  `tail_marker.txt` (33 bytes) in the last volume
- **Sizes**: 20480 / 20480 / 8871 bytes
- **Purpose**: a member-fingerprint scan (`v2-api`) meets a missing volume
  between members only when it decodes one member and then walks across a
  volume to the next selected one. The sets above cannot show that:
  `test_multivol` and `test_multivol_tail` start with their split entry, so
  nothing is decoded before the first volume change, and in
  `test_multivol_boundary` the entry after the first file is the last one, so
  a scan that reaches it decodes it rather than walking past it.
  `tests/unrar_callback_context_test.rs` removes volume 2, and in a second
  case volume 3, once entry 0 has been decoded, and pins that the scan's error
  is `MissingVolume` naming the removed volume (ticgit `e14287ce`).
- **Note**: argument order is storage order, so `test_file.txt` must be listed
  first and `tail_marker.txt` last when regenerating, or the shape is lost.

`unrar t` on part1 passes for the complete set; the script runs it in staging
before it publishes the parts.

#### test_split.7z.001 / .002 / .003 / .004 + test_split_whole.7z (7z volume set)

- **Generation**: `scripts/generate-7z-fixtures.sh`
  (`7zz a -mx0 -v64k test_split.7z split_payload.bin tail_marker.txt`, plus the
  same content written unsplit as `test_split_whole.7z`)
- **Payload**: 200,000 random bytes (`split_payload.bin`) followed by
  `tail_marker.txt`. Random and `-mx0` (store) so the payload is
  incompressible and `-v64k` actually splits it; a compressible payload would
  collapse into one volume.
- **Purpose**: 7z multi-volume reading (OI-0080-004), pinned by
  `tests/sevenz_multivolume_test.rs`.
- **The property these encode**: a 7z volume set is a **plain byte split of one
  archive**. `cat test_split.7z.0* > rejoined.7z` produces a valid archive, and
  only `.001` carries the 7z magic — every later part is raw payload with no
  header of its own. That is why this crate reads a set by concatenating the
  members rather than by parsing per-volume metadata, and it is the opposite of
  RAR, where each volume is a self-describing archive.
- **Why the `_whole` sibling exists**: it is the differential control. The
  split set and the unsplit archive hold identical content, so a reassembly bug
  shows up as a difference between them rather than having to be recognised in
  isolation.

### test_multi.rar (single RAR archive with several entries)
- **Format**: RAR 5, 8616 bytes
- **Note**: despite the name this is **not** a volume set — it is one archive
  holding multiple entries. The volume set is `test_multivol.part*.rar` above.

### test_encrypted.rar (RAR with encrypted headers)
- **Format**: RAR 5, 270 bytes, header encryption
- **Note**: no recovery record. Contrast with
  `test_encrypted_recovery.rar` above, which adds one.

### test.txt.zst / test.txt.lz4 / test.txt.lzma (standalone codec streams)
- **Content**: `unified-archive codec fixture\n` repeated 4 times (120 bytes)
- **Sizes**: 50 / 60 / 56 bytes
- **Purpose (OI-0078-001)**: end-to-end open / list / extract coverage for
  the read-only ZST, LZ4, and LZMA formats
  (see `tests/integration/readonly_codec_formats.rs`). Per MADR-0019 the
  single raw stream is exposed as one pseudo-entry named after the archive
  stem (`test.txt`).

### test.tar.zst / test.tar.lz4 / test.tar.lzma (compressed tar archives)
- **Contains**: `codec_member.txt` with the same 120-byte payload as above
- **Sizes**: 148 / 198 / 151 bytes (ustar tar, 2048 bytes uncompressed)
- **Purpose (OI-0078-001)**: list / extract_all coverage for the TarZst,
  TarLz4, and TarLzma formats.

Generation commands (macOS, Homebrew `zstd` 1.5.7, `lz4` 1.10.0, `xz` 5.8.3;
staged under a scratch dir, only the compressed outputs are committed):
```bash
mkdir -p stage/tarstage && cd stage
for i in 1 2 3 4; do printf 'unified-archive codec fixture\n'; done > test.txt
cp test.txt tarstage/codec_member.txt
tar --format ustar -cf test.tar -C tarstage codec_member.txt
zstd -q -o test.txt.zst test.txt
lz4 -q test.txt test.txt.lz4
xz --format=lzma -q -k test.txt        # emits test.txt.lzma
zstd -q -o test.tar.zst test.tar
lz4 -q test.tar test.tar.lz4
xz --format=lzma -q -k test.tar        # emits test.tar.lzma
cp test.txt.{zst,lz4,lzma} test.tar.{zst,lz4,lzma} <repo>/tests/fixtures/
```

## Usage in Tests

```rust
use unified_archive::ffi::wrapper::UnrarArchive;

#[test]
fn test_rar4_crc32() {
    let archive = UnrarArchive::open("tests/fixtures/test.rar").unwrap();
    let entries = archive.list_files().unwrap();

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, "test_file.txt");
    assert_eq!(entries[0].crc32, Some(0x054607BC));
    assert_eq!(entries[0].size, Some(18));
}

#[test]
fn test_rar5_crc32() {
    let archive = UnrarArchive::open("tests/fixtures/test_rar5.rar").unwrap();
    let entries = archive.list_files().unwrap();

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, "test_file.txt");
    assert_eq!(entries[0].crc32, Some(0x054607BC)); // Same CRC32!
    assert_eq!(entries[0].size, Some(18));
}
```

## Verification

To verify CRC32 manually:
```bash
rar lt tests/fixtures/test.rar | grep CRC32
rar lt tests/fixtures/test_rar5.rar | grep CRC32
```

Both should show: `CRC32: 054607BC`
