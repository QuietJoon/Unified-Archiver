//! Common test utilities and helpers
//!
//! Provides shared infrastructure for integration and unit tests. The
//! `default_compression_options` and `default_extraction_options` helpers
//! exist so individual tests do not have to restate the library's own
//! defaults — chain the setters for the fields that differ.

pub mod config;
/// SC-010's measurement criteria. Shared with `benches/extraction_ratio.rs`,
/// which includes the same file via `#[path]` so the ceiling has one
/// definition rather than one per target.
pub mod sc010;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use unified_archive::{ArchiveFormat, CompressionOptions, ExtractionOptions};

/// Create unique temporary directory for testing
///
/// Uses configured temp directory (see .unified-archive.toml for development).
/// Falls back to system temp dir if configured path is not available. The
/// path mixes pid + nanos + a process-wide atomic counter so two tests
/// scheduled within the same nanosecond cannot collide on the directory
/// name (the prior pid+nanos scheme flaked under `cargo test`'s parallel
/// scheduler).
pub fn temp_test_dir() -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let suffix = format!("test_{}_{}_{}", std::process::id(), timestamp, counter);

    // Use test config to get temp directory
    let base = config::temp_dir().join("7zip");
    let path = if base.exists() || fs::create_dir_all(&base).is_ok() {
        base.join(&suffix)
    } else {
        // Fallback to system temp
        std::env::temp_dir().join(format!("unified-archive-{}", suffix))
    };

    fs::create_dir_all(&path).expect("Failed to create temp directory");
    path
}

/// Cleanup temporary directory
///
/// Silently ignores errors (directory may already be removed)
pub fn cleanup(path: &PathBuf) {
    fs::remove_dir_all(path).ok();
}

/// Default `CompressionOptions` for tests — Normal level, no encryption, no
/// splitting, no progress callback.
///
/// Goes through the checked constructor, so a non-creatable format panics
/// here instead of building options whose only possible outcome is an error
/// at the create call. Every caller passes Zip or SevenZip.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn default_compression_options(format: ArchiveFormat) -> CompressionOptions {
    CompressionOptions::try_new(format).expect("test helper is only called with creatable formats")
}

/// Default `ExtractionOptions` for tests — library defaults with the given
/// destination.
///
/// Now a thin delegate to [`ExtractionOptions::new`], which does exactly
/// this. It is kept because 54 call sites across 17 test files name it, and
/// churning all of them belongs to a cleanup commit rather than to the
/// breaking change that made the constructor necessary.
///
/// Override further fields by chaining the setters —
/// `default_extraction_options(dest).overwrite(true)`. The struct-update
/// form this helper used to recommend
/// (`ExtractionOptions { overwrite: true, ..default_extraction_options(dest) }`)
/// no longer compiles: `ExtractionOptions` is `#[non_exhaustive]`, and the
/// `..base` syntax is refused outside the defining crate whatever `base` is.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn default_extraction_options(dest: impl Into<PathBuf>) -> ExtractionOptions {
    ExtractionOptions::new(dest)
}

/// Replace `target`'s bytes with `replacement`'s **without changing the
/// file's stat identity**, and return the length both files share
/// afterwards.
///
/// # Why this exists (OI-0001-002)
///
/// A read handle is bound to the archive file's identity — on Unix
/// `(dev, ino, len)`, off Unix `len` alone — captured when the handle is
/// opened and re-checked at every by-path re-open. Tests that want to
/// reach a *content*-level defence (the `DeclaredSize` exactness bound,
/// the digest's corruption verdict, a `Cap` budget) must therefore put the
/// replacement bytes in place without moving that identity, or the
/// identity guard refuses the operation first and the property under test
/// is never exercised at all.
///
/// `std::fs::copy` is not that primitive: it opens and truncates the
/// destination, so the inode survives but the **length changes** (probed
/// on the dev host: same inode, 8 bytes → 4 bytes). This helper keeps both
/// halves stable:
///
/// - the file is opened in place (`write` + `truncate`, never `create_new`,
///   never a rename), so the inode is untouched;
/// - the replacement's bytes are zero-padded up to `target`'s *current*
///   length, so the byte count is unchanged. For TAR that padding is not a
///   hack — trailing zero blocks are the end-of-archive marker, so the
///   padded result is still a well-formed archive.
///
/// A replacement that is **longer** than the target is a panic, not a
/// silent truncation: a truncated archive would still let the test run,
/// but it would be testing a differently-damaged file than the one the
/// author described.
///
/// Both invariants are asserted after the write, so a caller reading the
/// test can see the precondition it depends on rather than having to
/// trust this doc comment.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn rewrite_in_place_preserving_identity(target: &Path, replacement: &Path) -> u64 {
    use std::io::Write as _;

    let before = fs::metadata(target).expect("stat the target archive before the in-place rewrite");
    let target_len = before.len();

    let mut bytes = fs::read(replacement).expect("read the replacement archive");
    assert!(
        bytes.len() as u64 <= target_len,
        "replacement {} is {} bytes but target {} is only {target_len}; truncating it would \
         put a *differently* damaged archive on disk than the test claims to construct",
        replacement.display(),
        bytes.len(),
        target.display(),
    );
    bytes.resize(
        usize::try_from(target_len).expect("archive fixtures fit in memory"),
        0u8,
    );

    {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(target)
            .expect("open the target archive for an in-place rewrite");
        file.write_all(&bytes)
            .expect("write the padded replacement bytes");
        file.sync_all().expect("flush the in-place rewrite");
    }

    let after = fs::metadata(target).expect("stat the target archive after the in-place rewrite");
    assert_eq!(
        after.len(),
        target_len,
        "the in-place rewrite must not move {}'s length — that is half of the identity the \
         read handle is bound to",
        target.display()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        assert_eq!(
            (after.dev(), after.ino()),
            (before.dev(), before.ino()),
            "the in-place rewrite must not move {}'s inode — that is the other half",
            target.display()
        );
    }

    target_len
}

/// Get fixture path for test files
///
/// Returns absolute path to tests/fixtures/{name}
pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Copy the named fixtures into a fresh `temp_test_dir()` and return that
/// directory plus the path of the first name, which is where a multi-volume
/// reader must start.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn stage_fixtures(names: &[&str]) -> (PathBuf, PathBuf) {
    let dir = temp_test_dir();
    for name in names {
        fs::copy(fixture(name), dir.join(name)).unwrap_or_else(|e| panic!("staging {name}: {e}"));
    }
    let first = dir.join(names[0]);
    (dir, first)
}

/// Every regular file under `dir`, with its length, for checking what an
/// extraction left behind.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn regular_files_under(dir: &Path) -> Vec<(PathBuf, u64)> {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .map(|entry| entry.expect("read extraction destination"))
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let len = entry.metadata().expect("destination entry metadata").len();
            (entry.into_path(), len)
        })
        .collect()
}

/// Whether the backend that reads `fixture` is compiled into this build
/// (AD 0058 format features).
///
/// Multi-format tests loop over a fixture list, and under a partial feature
/// set some of those backends are gone. The wrong fix is to gate the whole
/// test on one format's feature: that is how `test_extract_single_file_multiple_formats`
/// came to be `#[cfg(feature = "rar-support")]` while also opening `test.zip`
/// and `test.7z` — harmless while every build had all backends, and 32 test
/// failures the moment a `rar-support`-only lane existed. It also silently
/// removed the ZIP half from the minimal profile.
///
/// Filter the list instead, so every backend that IS present stays covered.
#[allow(dead_code)]
pub fn backend_available(fixture: &str) -> bool {
    let f = fixture.rsplit('/').next().unwrap_or(fixture);
    if f.ends_with(".7z") {
        return cfg!(feature = "sevenzip");
    }
    if f.ends_with(".rar") {
        return cfg!(feature = "rar-support");
    }
    // TAR family, ISO, and the raw single-stream codecs are all libarchive.
    if f.contains(".tar")
        || f.ends_with(".tgz")
        || f.ends_with(".iso")
        || f.ends_with(".gz")
        || f.ends_with(".bz2")
        || f.ends_with(".xz")
        || f.ends_with(".zst")
        || f.ends_with(".lz4")
        || f.ends_with(".lzma")
    {
        return cfg!(feature = "libarchive");
    }
    // R0002-0054: ZIP is NOT always compiled in. AD-0058's Stage 1 split it
    // out behind `zip-read`, and `Archive::open`'s match now refuses ZIP
    // without it — so this helper's "always" was stale and its callers were
    // handed fixtures the build cannot read. The lie is only visible in a
    // profile that omits `zip-read`, which is exactly where a wrong answer is
    // hardest to notice.
    if f.ends_with(".zip") {
        return cfg!(feature = "zip-read");
    }
    // Anything else is a format this helper does not gate; the caller's own
    // fixture list decides.
    true
}

/// Check whether the given executable is available on PATH. Tests use this
/// to skip gracefully when a fixture-building CLI (tar, zip, 7z…) is
/// missing from the environment.
///
/// R0001-0086: this used to launch `which`, which Windows does not
/// normally provide — so every tool-backed lane reported a graceful skip
/// there even when the tool was installed and usable. Resolve `PATH` in
/// Rust instead (honouring `PATHEXT` on Windows) so discovery behaves the
/// same on every host and needs no child process at all.
#[allow(dead_code)]
pub fn command_exists(cmd: &str) -> bool {
    if cmd.is_empty() {
        return false;
    }

    // A name that already carries a separator (`./tool`, `/usr/bin/tar`)
    // is not a PATH lookup — probe it directly, as the shell would.
    let explicit = Path::new(cmd);
    if explicit.components().count() > 1 {
        return is_executable_file(explicit);
    }

    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };

    let extensions = executable_extensions();
    for dir in std::env::split_paths(&path_var) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        if is_executable_file(&dir.join(cmd)) {
            return true;
        }
        for ext in &extensions {
            if is_executable_file(&dir.join(format!("{cmd}{ext}"))) {
                return true;
            }
        }
    }

    false
}

/// Extensions Windows appends to a bare command name when resolving it
/// through `PATH` (R0001-0086). Values are normalized to carry a leading
/// dot so callers can concatenate them onto the command name.
#[cfg(windows)]
#[allow(dead_code)]
fn executable_extensions() -> Vec<String> {
    std::env::var("PATHEXT")
        .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string())
        .split(';')
        .map(str::trim)
        .filter(|ext| !ext.is_empty())
        .map(|ext| {
            if ext.starts_with('.') {
                ext.to_string()
            } else {
                format!(".{ext}")
            }
        })
        .collect()
}

/// Unix resolves the command name verbatim — nothing to append.
#[cfg(not(windows))]
#[allow(dead_code)]
fn executable_extensions() -> Vec<String> {
    Vec::new()
}

/// A `PATH` candidate counts only when it is a regular file carrying at
/// least one execute bit (R0001-0086).
#[cfg(unix)]
#[allow(dead_code)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

/// Windows has no execute bit — `PATHEXT` already decides what is
/// runnable, so a regular file at a candidate name is enough.
#[cfg(not(unix))]
#[allow(dead_code)]
fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path)
        .map(|meta| meta.is_file())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Library-native fixture builders (OI-0056-010)
//
// These used to shell out to the `tar`, `ln` and `zip` CLIs and return
// `false` when a binary was missing, which let every consuming lane report
// success having asserted nothing. The TAR side is now a ~40-line ustar
// writer and the ZIP side goes through the `zip` dev-dependency, so no lane
// depends on a host binary any more and none of them can skip.
// ---------------------------------------------------------------------------

/// One member of a hand-assembled ustar archive.
///
/// `typeflag` follows POSIX.1-1988: `b'0'` regular file, `b'1'` hard link,
/// `b'2'` symbolic link, `b'5'` directory. `link` is the `linkname` field
/// and is only meaningful for the two link types.
#[allow(dead_code)]
pub struct TarMember<'a> {
    /// Raw `name` field bytes. Not `&str`: tar stores the member name as
    /// 100 raw bytes with no encoding attached, so a fixture has to be
    /// able to carry a name that is not valid UTF-8 (AD 0064).
    pub name: &'a [u8],
    pub typeflag: u8,
    pub link: &'a str,
    pub data: &'a [u8],
    pub mode: u32,
}

#[allow(dead_code)]
impl<'a> TarMember<'a> {
    pub fn file(name: &'a str, data: &'a [u8]) -> Self {
        Self::file_raw(name.as_bytes(), data)
    }

    /// A regular file whose stored name is arbitrary bytes.
    ///
    /// The only way to build an entry whose archived name is not valid
    /// UTF-8 without a host `tar` that would refuse to make one.
    pub fn file_raw(name: &'a [u8], data: &'a [u8]) -> Self {
        Self {
            name,
            typeflag: b'0',
            link: "",
            data,
            mode: 0o644,
        }
    }

    pub fn dir(name: &'a str) -> Self {
        Self {
            name: name.as_bytes(),
            typeflag: b'5',
            link: "",
            data: &[],
            mode: 0o755,
        }
    }

    pub fn symlink(name: &'a str, target: &'a str) -> Self {
        Self {
            name: name.as_bytes(),
            typeflag: b'2',
            link: target,
            data: &[],
            mode: 0o777,
        }
    }

    pub fn hardlink(name: &'a str, target: &'a str) -> Self {
        Self {
            name: name.as_bytes(),
            typeflag: b'1',
            link: target,
            data: &[],
            mode: 0o644,
        }
    }
}

/// Write a ustar archive containing `members`, in order, to `path`.
///
/// Deliberately byte-level rather than CLI-driven: it works on every host,
/// it can emit shapes no portable CLI invocation reaches (a duplicated
/// member name, a link record with no filesystem link behind it), and the
/// resulting fixture is identical everywhere, so a lane that depends on it
/// can neither skip nor drift between hosts.
#[allow(dead_code)]
pub fn write_tar(path: &Path, members: &[TarMember<'_>]) {
    fs::write(path, tar_bytes(members)).expect("write tar fixture");
}

/// The bytes `write_tar` would write, for callers that wrap them, e.g. in gzip.
#[allow(dead_code)]
pub fn tar_bytes(members: &[TarMember<'_>]) -> Vec<u8> {
    fn octal(buf: &mut [u8], value: u64) {
        // POSIX wants `width - 1` octal digits followed by NUL.
        let digits = buf.len() - 1;
        let text = format!("{value:0digits$o}");
        assert!(
            text.len() == digits,
            "value {value} does not fit in {digits} octal digits"
        );
        buf[..digits].copy_from_slice(text.as_bytes());
        buf[digits] = 0;
    }

    let mut out: Vec<u8> = Vec::new();
    for m in members {
        assert!(
            m.name.len() < 100,
            "fixture name too long: {}",
            String::from_utf8_lossy(m.name)
        );
        assert!(m.link.len() < 100, "fixture link too long: {}", m.link);

        let mut header = [0u8; 512];
        header[..m.name.len()].copy_from_slice(m.name);
        octal(&mut header[100..108], m.mode as u64);
        octal(&mut header[108..116], 0); // uid
        octal(&mut header[116..124], 0); // gid
        octal(&mut header[124..136], m.data.len() as u64);
        octal(&mut header[136..148], 0); // mtime — fixed, so fixtures are reproducible
        header[148..156].fill(b' '); // checksum placeholder
        header[156] = m.typeflag;
        header[157..157 + m.link.len()].copy_from_slice(m.link.as_bytes());
        header[257..262].copy_from_slice(b"ustar");
        header[262] = 0;
        header[263..265].copy_from_slice(b"00");

        let sum: u64 = header.iter().map(|b| u64::from(*b)).sum();
        // The checksum field is 6 octal digits, NUL, space.
        let text = format!("{sum:06o}");
        header[148..154].copy_from_slice(text.as_bytes());
        header[154] = 0;
        header[155] = b' ';

        out.extend_from_slice(&header);
        out.extend_from_slice(m.data);
        let rem = m.data.len() % 512;
        if rem != 0 {
            out.extend(std::iter::repeat_n(0u8, 512 - rem));
        }
    }
    // Two zero blocks close the archive.
    out.extend(std::iter::repeat_n(0u8, 1024));
    out
}

/// TAR carrying `regular.txt` plus a `link.txt -> regular.txt` symlink
/// record. Infallible: no host binary is involved.
#[allow(dead_code)]
pub fn build_tar_with_symlink(archive_path: &Path) {
    write_tar(
        archive_path,
        &[
            TarMember::file("regular.txt", b"hello from a regular file\n"),
            TarMember::symlink("link.txt", "regular.txt"),
        ],
    );
}

/// TAR carrying `regular.txt` plus a `hardlink.txt` hard-link record
/// pointing at it. Infallible: no host binary is involved.
#[allow(dead_code)]
pub fn build_tar_with_hardlink(archive_path: &Path) {
    write_tar(
        archive_path,
        &[
            TarMember::file("regular.txt", b"hello from a regular file\n"),
            TarMember::hardlink("hardlink.txt", "regular.txt"),
        ],
    );
}

/// One member of a ZIP fixture built through the `zip` dev-dependency.
#[allow(dead_code)]
pub enum ZipMember<'a> {
    /// A regular file entry.
    File(&'a str, &'a [u8]),
    /// A trailing-slash directory entry carrying the MS-DOS directory
    /// attribute — the shape the `zip` crate reports as `is_dir()`.
    Dir(&'a str),
    /// An S_IFLNK-flagged entry whose payload is the link target.
    Symlink(&'a str, &'a str),
}

/// Build a ZIP at `path` from `members`.
///
/// `stored` selects STORE over DEFLATE, which is how the CLI's `-0` used to
/// be expressed. Replaces the `zip`/`zip --symlinks` CLI calls the fixture
/// lanes used to skip on (OI-0056-010).
#[allow(dead_code)]
/// `[stub][padding][payload]` written to `dir/name`, returning the path and
/// the payload's byte offset.
///
/// An SFX file is a stub program followed by archive bytes, and three test
/// binaries were each carrying their own copy of this — byte-identical
/// shebang and all. Each copy encodes what a stub the SFX detector
/// recognises looks like, which is the thing under test in `src/sfx/`: when
/// that signature set changes, a copy nobody updated stops exercising the
/// SFX path and quietly starts exercising the non-SFX one, still passing.
///
/// `stub` is the caller's, because which stub matters — a shebang is a
/// `ScriptInterpreter` stub and `MZ` is a PE one, and some tests need the
/// payload pushed past the 1 MiB detection scan window, which is what
/// `stub_len` is for. `stub_len` is padded up to with zeroes and must be at
/// least `stub.len()`.
pub fn build_sfx(
    dir: &Path,
    name: &str,
    stub: &[u8],
    stub_len: usize,
    payload: &[u8],
) -> (PathBuf, u64) {
    use std::io::Write as _;
    assert!(
        stub_len >= stub.len(),
        "stub_len {stub_len} cannot fit a {}-byte stub",
        stub.len()
    );
    let path = dir.join(name);
    let mut file = std::fs::File::create(&path).expect("create sfx fixture");
    file.write_all(stub).expect("write stub");
    file.write_all(&vec![0u8; stub_len - stub.len()])
        .expect("write padding");
    file.write_all(payload).expect("write payload");
    file.flush().expect("flush sfx fixture");
    (path, stub_len as u64)
}

/// The shebang stub the SFX detector recognises as `ScriptInterpreter`.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub const SFX_SHELL_STUB: &[u8] = b"#!/bin/sh\necho 'sfx stub'\n# payload follows\n";

/// A minimal PE-shaped stub, for the cases that need an `.exe` outer name.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub const SFX_MZ_STUB: &[u8] = b"MZ\x90\x00\x03\x00\x00\x00 sfx stub; payload follows\n";

pub fn build_zip(path: &Path, members: &[ZipMember<'_>], stored: bool) {
    use std::io::Write as _;

    // Built in memory and written once: an unbuffered file would cost a few
    // write and seek syscalls per member, which adds up for large fixtures
    // such as extraction_limits_test's 100,001-member ZIP.
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(if stored {
        zip::CompressionMethod::Stored
    } else {
        zip::CompressionMethod::Deflated
    });

    for m in members {
        match m {
            ZipMember::File(name, data) => {
                writer.start_file(*name, options).expect("start zip entry");
                writer.write_all(data).expect("write zip entry");
            }
            ZipMember::Dir(name) => {
                writer.add_directory(*name, options).expect("zip directory");
            }
            ZipMember::Symlink(name, target) => {
                writer
                    .add_symlink(*name, *target, options)
                    .expect("zip symlink");
            }
        }
    }
    let bytes = writer.finish().expect("finish zip fixture").into_inner();
    fs::write(path, bytes).expect("write zip fixture");
}

/// ZIP carrying `regular.txt` plus a `link.txt -> regular.txt` symlink
/// entry, built in-process.
///
/// The old CLI-backed builder warned that "writing a real ZIP symlink from
/// pure Rust is fragile because many zip writers mask file-type bits out of
/// `unix_permissions`". `ZipWriter::add_symlink` does set S_IFLNK, and
/// `build_zip_with_symlink_checked` proves it against this crate's own
/// reader rather than trusting it, so the fragility is now asserted instead
/// of routed around.
#[allow(dead_code)]
pub fn build_zip_with_symlink(archive_path: &Path) {
    build_zip(
        archive_path,
        &[
            ZipMember::File("regular.txt", b"hello from a regular file\n"),
            ZipMember::Symlink("link.txt", "regular.txt"),
        ],
        true,
    );
}

/// ZIP carrying `regular.txt` plus a `subdir/` directory entry.
#[allow(dead_code)]
pub fn build_zip_with_dir(archive_path: &Path) {
    build_zip(
        archive_path,
        &[
            ZipMember::File("regular.txt", b"hello\n"),
            ZipMember::Dir("subdir/"),
        ],
        true,
    );
}

/// Build a single-entry ZIP carrying a 0x5455 ExtendedTimestamp extra
/// field with the supplied modification, access, and creation times.
/// Shared between OI-0065-002 round-trip tests on both the integration
/// suite and the standalone modification-options binary.
///
/// The 0x5455 wire format encodes each timestamp as a signed 32-bit
/// Unix-seconds value, so callers must stay below 2038-01-19T03:14:07Z.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn build_zip_with_extended_timestamp(
    path: &Path,
    mtime: SystemTime,
    atime: SystemTime,
    btime: SystemTime,
) {
    use std::fs::File;
    use std::io::Write as _;
    use zip::CompressionMethod;
    use zip::write::{FullFileOptions, ZipWriter};

    let secs = |t: SystemTime| -> i32 { t.duration_since(UNIX_EPOCH).unwrap().as_secs() as i32 };

    let mut payload = Vec::with_capacity(13);
    // Flags byte: bit0=mtime, bit1=atime, bit2=ctime — set all three.
    payload.push(0b0000_0111);
    payload.extend_from_slice(&secs(mtime).to_le_bytes());
    payload.extend_from_slice(&secs(atime).to_le_bytes());
    payload.extend_from_slice(&secs(btime).to_le_bytes());

    let file = File::create(path).unwrap();
    let mut writer = ZipWriter::new(file);
    let mut opts = FullFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default());
    opts.add_extra_data(0x5455, payload.into_boxed_slice(), false)
        .unwrap();
    writer.start_file("ts.txt", opts).unwrap();
    writer.write_all(b"hello world").unwrap();
    writer.finish().unwrap();
}

/// Overwrite ZIP member name `from` with `to` in an archive's bytes, in place.
/// A ZIP stores each name twice (local file header and central-directory
/// record), so exactly two matches are asserted; `from` and `to` must be the
/// same length so no offset moves.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn rename_zip_member(bytes: &mut [u8], from: &[u8], to: &[u8]) {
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

/// RAR5 variable-length integer (7 bits per byte, high bit = continuation).
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn rar5_vint(mut value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while value >= 128 {
        out.push((value as u8 & 127) | 128);
        value >>= 7;
    }
    out.push(value as u8);
    out
}

/// One RAR5 header block: HEAD_CRC (CRC32 over the HeaderSize vint plus
/// `body`), then the HeaderSize vint and `body`.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn rar5_block(body: &[u8]) -> Vec<u8> {
    let mut data = rar5_vint(body.len() as u64);
    data.extend_from_slice(body);
    let mut out = crc32fast::hash(&data).to_le_bytes().to_vec();
    out.extend(data);
    out
}

/// A minimal RAR5 archive: signature, main header, `members` as given,
/// end-of-archive header. Per https://www.rarlab.com/technote.htm.
#[allow(dead_code)] // Not every test binary that includes common/mod.rs uses this.
pub fn rar5_archive(members: &[Vec<u8>]) -> Vec<u8> {
    let mut archive = b"Rar!\x1a\x07\x01\x00".to_vec();
    archive.extend(rar5_block(&[1, 0, 0])); // main header, no flags
    for member in members {
        archive.extend_from_slice(member);
    }
    archive.extend(rar5_block(&[5, 0, 0])); // final end-of-archive header
    archive
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temp_dir_unique() {
        let dir1 = temp_test_dir();
        let dir2 = temp_test_dir();

        assert_ne!(dir1, dir2, "Each temp dir should be unique");
        assert!(dir1.exists(), "Temp dir should be created");
        assert!(dir2.exists(), "Temp dir should be created");

        cleanup(&dir1);
        cleanup(&dir2);
    }

    #[test]
    fn test_fixture_path() {
        let path = fixture("test.rar");
        assert!(path.to_string_lossy().contains("tests/fixtures/test.rar"));
    }

    /// R0001-0086: the PATH walk must reject names that are not on PATH
    /// on every host, without depending on a `which`/`where` binary.
    #[test]
    fn test_command_exists_rejects_unknown_and_empty_names() {
        assert!(!command_exists(""), "empty name is never a command");
        assert!(
            !command_exists("unified-archive-definitely-not-installed-xyzzy"),
            "a name that is not on PATH must not resolve"
        );
    }

    /// R0001-0086: a name carrying a separator is probed directly, and only
    /// a regular file with an execute bit counts. The probes use system
    /// paths with fixed modes on every supported Unix host, so the oracle
    /// does not depend on the scratch filesystem honouring `chmod`.
    #[cfg(unix)]
    #[test]
    fn test_command_exists_honours_explicit_paths() {
        assert!(
            command_exists("/bin/sh"),
            "/bin/sh (0755) must resolve through the explicit-path probe"
        );
        assert!(
            !command_exists("/etc/hosts"),
            "/etc/hosts (0644) is a regular file with no execute bit"
        );
        assert!(
            !command_exists("/etc"),
            "a directory must never resolve as a command"
        );
        assert!(
            !command_exists("/nonexistent/path/to/tool"),
            "a missing explicit path must not resolve"
        );
    }
}
