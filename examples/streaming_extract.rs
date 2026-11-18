//! Example: Chunked extraction with progress reporting
//!
//! Reads one entry through [`Archive::extract_to_stream`] in 64 KB chunks and
//! writes it out, so this process never has to hold the decoded entry in a
//! `Vec<u8>` of its own.
//!
//! # Which formats actually stream (R0001-0076)
//!
//! Only the libarchive-backed formats — TAR and its compressed wrappers
//! (`.tar`, `.tar.gz`, `.tar.bz2`, `.tar.xz`, `.tar.zst`) and ISO — hand back
//! a reader that pulls from the decompressor as you read it, which is the
//! case where peak memory really is one chunk. The native backends (ZIP, 7z,
//! RAR) materialize the whole entry before returning the reader (AD 0035 /
//! DEF-004), so there the loop below is chunked I/O over an already-decoded
//! buffer and peak memory is the entry size. Check the entry size with
//! `Archive::find_entry` first if that matters — this example deliberately
//! demonstrates on a TAR.GZ.
//!
//! The stream is bounded with `StreamBound::DeclaredSize`, which is a
//! two-sided contract: an archive that emits more bytes than its listing
//! promised fails the read with `InvalidData` (DCR-006), and one that ends
//! early fails with `UnexpectedEof` instead of handing back a short payload
//! (R0001-0011). Prefer that for anything untrusted; `StreamBound::Unbounded`
//! opts out of both, and `StreamBound::Cap(n)` is a ceiling-only budget.
//!
//! # Destination handling (R0001-0077)
//!
//! The entry is written under its base name in the current directory. An
//! existing file of that name is never overwritten unless `--force` is given.
//! Bytes land in a sibling `<name>.<random>.part` file that this run creates
//! as a new file and owns until the end: after a clean EOF it is moved into
//! place, and on every other way out — an error return or an unwinding panic
//! — it is removed, so a failed decode cannot truncate an existing file or
//! leave a half-written one behind. The move itself applies the overwrite
//! policy: without `--force` it refuses to replace an existing file and the
//! run fails, and with `--force` it replaces the destination in one step.
//!
//! Progress and status lines on standard output are a convenience. If
//! standard output fails (a closed pipe, say), that is noted once on standard
//! error and the extraction finishes without them.
//!
//! Usage:
//!   cargo run --example streaming_extract -- [--force] [--] <archive_path> <file_to_extract>
//!
//! `--force` may appear anywhere before `--`. Any other option is refused,
//! and every argument after `--` is taken literally, so a member whose name
//! starts with a dash is extracted with `-- backup.tar.gz --notes.txt`.
//!
//! Example:
//!   cargo run --example streaming_extract -- backup.tar.gz large_video.mp4
//!
//! The helpers below carry unit tests: `cargo test --example streaming_extract`.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;
use unified_archive::{Archive, StreamBound, StreamingExtractor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command line arguments
    let mut argv = env::args();
    let program = argv
        .next()
        .unwrap_or_else(|| "streaming_extract".to_string());
    let args = match parse_args(argv) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            eprintln!();
            eprintln!("Usage: {program} [--force] [--] <archive_path> <file_to_extract>");
            eprintln!();
            eprintln!("Example:");
            eprintln!("  {program} backup.tar.gz document.pdf");
            eprintln!();
            eprintln!("  --force  overwrite an existing destination file");
            eprintln!("  --       end of options; later arguments may start with '-'");
            std::process::exit(1);
        }
    };

    // Status lines go through `Console`, so a failing standard output never
    // aborts the extraction.
    let mut console = Console::new(io::stdout());

    console.println(format_args!(
        "Opening archive: {}",
        args.archive_path.display()
    ));

    // Open the archive
    let archive = Archive::open(&args.archive_path)?;

    console.println(format_args!("Archive format: {:?}", archive.format()));
    console.println(format_args!("Extracting file: {}", args.file_to_extract));
    console.println(format_args!(""));

    // Create streaming extractor. R0001-0076: `StreamBound::DeclaredSize`
    // holds the reader to exactly the entry's declared size, reporting
    // over-production as `InvalidData` (AD 0062 A.2 / DCR-006) and an early
    // end-of-stream as `UnexpectedEof` (R0001-0011); the progress / size
    // accessors used below keep working under the bound, and report the
    // listing's declaration rather than a decoder-defined length.
    let mut stream = archive.extract_to_stream(&args.file_to_extract, StreamBound::DeclaredSize)?;

    // Show initial state
    if let Some(total_size) = stream.total_size() {
        console.println(format_args!(
            "File size: {} bytes ({:.2} MB)",
            total_size,
            total_size as f64 / 1_048_576.0
        ));
    } else {
        console.println(format_args!("File size: unknown"));
    }

    // Write to the entry's base name in the current directory. An entry
    // path with no file name component (`..`, a trailing separator) is
    // refused rather than guessed at.
    let final_path: PathBuf = Path::new(&args.file_to_extract)
        .file_name()
        .map(PathBuf::from)
        .ok_or_else(|| format!("Entry path has no file name: {}", args.file_to_extract))?;

    // R0001-0077: never clobber existing data unless the user asked for it.
    // This check only fails fast, before any decoding; `install` below is
    // what applies the policy.
    if final_path.exists() && !args.force {
        return Err(format!(
            "Destination file already exists: {} (pass --force to overwrite)",
            final_path.display()
        )
        .into());
    }

    // R0001-0077: stage next to the destination, so the destination is only
    // touched by the install of a fully decoded payload. `staged` owns the
    // file it created: an early return, or a panic unwinding through here,
    // drops it, and dropping it removes that file.
    let mut staged = create_staging(&env::current_dir()?, final_path.as_os_str())?;

    console.println(format_args!("Writing to: {}", final_path.display()));
    console.println(format_args!("  (staged as {})", staged.path().display()));
    console.println(format_args!(""));

    let bytes_written = match write_entry(&mut stream, staged.as_file_mut(), &mut console) {
        Ok(bytes) => bytes,
        Err(e) => {
            // R0001-0077: the destination was never opened, and returning
            // drops `staged`, which removes the partial staging file so a
            // retry starts clean.
            eprintln!("\nError extracting stream: {}", e);
            return Err(Box::new(e));
        }
    };

    // R0001-0077: install atomically — a concurrent reader sees either the
    // previous file or the complete new one, never a partial write.
    if let Err(e) = install(staged, &final_path, args.force) {
        let hint = if e.kind() == io::ErrorKind::AlreadyExists && !args.force {
            " (pass --force to overwrite)"
        } else {
            ""
        };
        eprintln!(
            "\nFailed to install {}: {}{}",
            final_path.display(),
            e,
            hint
        );
        return Err(Box::new(e));
    }

    // Final progress update
    console.println(format_args!(""));
    console.println(format_args!("✓ Extraction complete!"));
    console.println(format_args!("  Total bytes read: {}", stream.bytes_read()));
    console.println(format_args!("  Bytes written: {}", bytes_written));
    console.println(format_args!("  Output file: {}", final_path.display()));

    Ok(())
}

/// The command line, once parsed.
#[derive(Debug, PartialEq)]
struct Args {
    archive_path: PathBuf,
    file_to_extract: String,
    force: bool,
}

/// Why a command line was refused.
#[derive(Debug, PartialEq)]
enum ArgError {
    /// An option other than `--force` and `--`.
    UnknownOption(String),
    /// Not exactly two positional arguments; carries how many there were.
    WrongCount(usize),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOption(option) => write!(
                f,
                "Unknown option: {option} (put `--` before a name that starts with '-')"
            ),
            Self::WrongCount(count) => write!(
                f,
                "Expected <archive_path> and <file_to_extract>, got {count} argument(s)"
            ),
        }
    }
}

/// Parse the arguments that follow the program name.
///
/// `--force` may appear anywhere before `--`, and `--` ends the options:
/// every later argument is positional, even one that starts with `-`. Any
/// other argument starting with `-` is refused rather than dropped, except a
/// lone `-`, which is conventionally an operand.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Args, ArgError> {
    let mut force = false;
    let mut options_done = false;
    let mut positional = Vec::new();
    for arg in args {
        if options_done {
            positional.push(arg);
        } else if arg == "--" {
            options_done = true;
        } else if arg == "--force" {
            force = true;
        } else if arg.starts_with('-') && arg != "-" {
            return Err(ArgError::UnknownOption(arg));
        } else {
            positional.push(arg);
        }
    }
    let [archive_path, file_to_extract] = <[String; 2]>::try_from(positional)
        .map_err(|positional| ArgError::WrongCount(positional.len()))?;
    Ok(Args {
        archive_path: PathBuf::from(archive_path),
        file_to_extract,
        force,
    })
}

/// Create the staging file for a destination called `final_name` in `dir`.
///
/// The file is created new, under a fresh name of the form
/// `<final_name>.<random>.part`, and the returned handle owns it: dropping
/// the handle — on an error return or while a panic unwinds — removes that
/// file and nothing else. [`install`] hands it over to the destination.
fn create_staging(dir: &Path, final_name: &OsStr) -> io::Result<NamedTempFile> {
    let mut prefix = final_name.to_os_string();
    prefix.push(".");
    let mut builder = tempfile::Builder::new();
    builder.prefix(&prefix).suffix(".part");
    // `tempfile` creates owner-only files unless told otherwise. Ask for the
    // mode a plain `File::create` uses (0o666 less the umask), so the
    // installed file gets the permissions of any other file this user writes.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    builder.tempfile_in(dir)
}

/// Move the finished staging file to `final_path`.
///
/// Without `force` the move refuses to replace an existing file and fails
/// with `AlreadyExists`; with `force` it replaces the destination in one
/// step. A failed install removes the staging file and leaves the
/// destination as it was.
fn install(staged: NamedTempFile, final_path: &Path, force: bool) -> io::Result<()> {
    let installed = if force {
        staged.persist(final_path)
    } else {
        staged.persist_noclobber(final_path)
    };
    match installed {
        Ok(_file) => Ok(()),
        // The error hands the staging handle back; dropping it here removes
        // the staging file.
        Err(e) => Err(e.error),
    }
}

/// Stream the entry into the staging file in chunks and flush it to disk.
///
/// Returns the number of bytes written. Every failure — including a cap
/// overrun from a lying header — propagates as an error instead of being
/// mistaken for EOF, so the caller can discard the staging file and leave
/// the destination untouched (R0001-0077).
fn write_entry(
    stream: &mut StreamingExtractor,
    staged_file: &mut File,
    console: &mut Console<impl Write>,
) -> io::Result<u64> {
    let chunk_size = 64 * 1024; // 64 KB chunks for good balance
    let mut buffer = vec![0u8; chunk_size];
    let mut written: u64 = 0;
    let mut last_progress = 0.0;

    loop {
        // Read errors (corruption, I/O, or a `StreamBound::DeclaredSize`
        // over- or under-production) surface here as `Err`, never as a
        // short read.
        match stream.read(&mut buffer)? {
            0 => break, // EOF
            n => {
                // Write chunk to the staging file
                staged_file.write_all(&buffer[..n])?;
                written += n as u64;

                // Display progress (update every 5%)
                if let Some(progress) = stream.progress() {
                    let progress_pct = (progress * 100.0).round();
                    if progress_pct >= last_progress + 5.0 || progress >= 1.0 {
                        print_progress(console, stream.bytes_read(), stream.total_size(), progress);
                        last_progress = progress_pct;
                    }
                }
            }
        }
    }

    // Flush the payload before the caller installs it; otherwise a crash can
    // install a file whose contents never reached the disk.
    staged_file.sync_all()?;
    Ok(written)
}

/// Print progress bar to terminal
fn print_progress(
    console: &mut Console<impl Write>,
    bytes_read: u64,
    total_size: Option<u64>,
    progress: f64,
) {
    let progress_pct = (progress * 100.0).round() as i32;

    if let Some(total) = total_size {
        let mb_read = bytes_read as f64 / 1_048_576.0;
        let mb_total = total as f64 / 1_048_576.0;
        console.print(format_args!(
            "\rProgress: [{:3}%] {:.2} MB / {:.2} MB",
            progress_pct, mb_read, mb_total
        ));
    } else {
        let mb_read = bytes_read as f64 / 1_048_576.0;
        console.print(format_args!("\rProgress: {:.2} MB read", mb_read));
    }
}

/// Status output that is not part of the extraction.
///
/// The first write that fails — standard output closed or gone — is noted
/// once on standard error and turns further output off, so the extraction
/// carries on instead of aborting or panicking.
struct Console<W: Write> {
    out: Option<W>,
}

impl<W: Write> Console<W> {
    fn new(out: W) -> Self {
        Self { out: Some(out) }
    }

    /// Write `args` and a newline.
    fn println(&mut self, args: fmt::Arguments<'_>) {
        self.print(format_args!("{args}\n"));
    }

    /// Write `args` and flush, so a `\r` progress line shows at once.
    fn print(&mut self, args: fmt::Arguments<'_>) {
        let Some(out) = self.out.as_mut() else {
            return;
        };
        if let Err(e) = out.write_fmt(args).and_then(|()| out.flush()) {
            self.out = None;
            // Standard error is the one channel left to say why the output
            // stopped; if that write fails too, there is nobody left to tell.
            let _ = writeln!(
                io::stderr(),
                "\nStandard output failed ({e}); continuing without progress output"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::panic::{self, AssertUnwindSafe};

    fn parse(list: &[&str]) -> Result<Args, ArgError> {
        parse_args(list.iter().map(|arg| arg.to_string()))
    }

    fn parsed(archive: &str, member: &str, force: bool) -> Result<Args, ArgError> {
        Ok(Args {
            archive_path: PathBuf::from(archive),
            file_to_extract: member.to_string(),
            force,
        })
    }

    #[test]
    fn unknown_options_are_refused_by_name() {
        assert_eq!(
            parse(&["a.tar.gz", "notes.txt", "--froce"]),
            Err(ArgError::UnknownOption("--froce".to_string()))
        );
        assert_eq!(
            parse(&["-f", "a.tar.gz", "notes.txt"]),
            Err(ArgError::UnknownOption("-f".to_string()))
        );
    }

    #[test]
    fn double_dash_ends_options() {
        assert_eq!(
            parse(&["--", "a.tar.gz", "--notes.txt"]),
            parsed("a.tar.gz", "--notes.txt", false)
        );
        assert_eq!(
            parse(&["a.tar.gz", "--", "--force"]),
            parsed("a.tar.gz", "--force", false)
        );
        assert_eq!(
            parse(&["--force", "--", "a.tar.gz", "--"]),
            parsed("a.tar.gz", "--", true)
        );
        assert_eq!(parse(&["a.tar.gz", "-"]), parsed("a.tar.gz", "-", false));
    }

    #[test]
    fn force_is_accepted_anywhere_before_double_dash() {
        for list in [
            ["--force", "a.tar.gz", "notes.txt"],
            ["a.tar.gz", "--force", "notes.txt"],
            ["a.tar.gz", "notes.txt", "--force"],
        ] {
            assert_eq!(
                parse(&list),
                parsed("a.tar.gz", "notes.txt", true),
                "{list:?}"
            );
        }
        assert_eq!(
            parse(&["a.tar.gz", "notes.txt"]),
            parsed("a.tar.gz", "notes.txt", false)
        );
    }

    #[test]
    fn exactly_two_positionals_are_required() {
        assert_eq!(parse(&[]), Err(ArgError::WrongCount(0)));
        assert_eq!(parse(&["a.tar.gz"]), Err(ArgError::WrongCount(1)));
        assert_eq!(
            parse(&["a.tar.gz", "notes.txt", "extra"]),
            Err(ArgError::WrongCount(3))
        );
        assert_eq!(parse(&["--force", "--"]), Err(ArgError::WrongCount(0)));
    }

    /// Every file in `dir` with its contents, sorted by name.
    fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                (name, fs::read(entry.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }

    /// A directory that already holds `.part` files this run did not create.
    fn dir_with_existing_part_files() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let by_pid = format!("entry.bin.{}.part", std::process::id());
        fs::write(dir.path().join(by_pid), b"existing file").unwrap();
        fs::write(dir.path().join("entry.bin.aaaaaa.part"), b"another one").unwrap();
        dir
    }

    fn staged_with(dir: &Path, payload: &[u8]) -> NamedTempFile {
        let mut staged = create_staging(dir, OsStr::new("entry.bin")).unwrap();
        staged.as_file_mut().write_all(payload).unwrap();
        staged
    }

    #[test]
    fn staging_file_is_new_and_removed_on_drop() {
        let dir = dir_with_existing_part_files();
        let before = snapshot(dir.path());

        let staged = staged_with(dir.path(), b"partial payload");
        let path = staged.path().to_path_buf();
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(
            name.starts_with("entry.bin.") && name.ends_with(".part"),
            "{name}"
        );
        assert!(before.iter().all(|(existing, _)| existing != name));

        drop(staged);
        assert!(!path.exists());
        assert_eq!(snapshot(dir.path()), before);
    }

    #[test]
    fn staging_file_is_removed_when_a_panic_unwinds() {
        let dir = dir_with_existing_part_files();
        let before = snapshot(dir.path());

        let mut path = None;
        let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
            let staged = staged_with(dir.path(), b"partial payload");
            path = Some(staged.path().to_path_buf());
            panic!("simulated failure while copying");
        }));

        assert!(outcome.is_err());
        assert!(!path.unwrap().exists());
        assert_eq!(snapshot(dir.path()), before);
    }

    #[test]
    fn install_without_force_keeps_an_existing_destination() {
        let dir = tempfile::tempdir().unwrap();
        let staged = staged_with(dir.path(), b"new payload");
        let staged_path = staged.path().to_path_buf();
        let destination = dir.path().join("entry.bin");
        fs::write(&destination, b"existing file").unwrap();

        let error = install(staged, &destination, false).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&destination).unwrap(), b"existing file");
        assert!(!staged_path.exists());
    }

    #[test]
    fn install_with_force_replaces_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        let staged = staged_with(dir.path(), b"new payload");
        let staged_path = staged.path().to_path_buf();
        let destination = dir.path().join("entry.bin");
        fs::write(&destination, b"existing file").unwrap();

        install(staged, &destination, true).unwrap();

        assert_eq!(fs::read(&destination).unwrap(), b"new payload");
        assert!(!staged_path.exists());
    }

    #[test]
    fn install_creates_an_absent_destination() {
        for force in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let staged = staged_with(dir.path(), b"new payload");
            let staged_path = staged.path().to_path_buf();
            let destination = dir.path().join("entry.bin");

            install(staged, &destination, force).unwrap();

            assert_eq!(fs::read(&destination).unwrap(), b"new payload", "{force}");
            assert!(!staged_path.exists(), "{force}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn installed_file_has_the_default_create_mode() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let reference = dir.path().join("reference");
        File::create(&reference).unwrap();
        let destination = dir.path().join("entry.bin");

        install(staged_with(dir.path(), b"new payload"), &destination, false).unwrap();

        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&destination), mode(&reference));
    }

    /// A writer that fails every call the way a closed pipe does.
    struct ClosedPipe {
        writes: usize,
    }

    impl Write for ClosedPipe {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn console_stops_writing_after_the_first_failure() {
        let mut pipe = ClosedPipe { writes: 0 };
        let mut console = Console::new(&mut pipe);

        console.println(format_args!("Opening archive: {}", "a.tar.gz"));
        print_progress(&mut console, 512, Some(1024), 0.5);
        console.println(format_args!("✓ Extraction complete!"));

        assert!(console.out.is_none());
        assert_eq!(pipe.writes, 1);
    }

    #[test]
    fn console_writes_lines_and_progress() {
        let mut console = Console::new(Vec::new());

        console.println(format_args!("Writing to: {}", "entry.bin"));
        print_progress(&mut console, 524_288, Some(1_048_576), 0.5);

        let written = console.out.unwrap();
        assert_eq!(
            String::from_utf8(written).unwrap(),
            "Writing to: entry.bin\n\rProgress: [ 50%] 0.50 MB / 1.00 MB"
        );
    }
}
