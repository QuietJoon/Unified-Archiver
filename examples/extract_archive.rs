//! Extract an archive to a destination directory
//!
//! Usage: cargo run --example extract_archive -- <archive_path> [destination]

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::env;
use std::io;
use std::ops::ControlFlow;
use std::path::PathBuf;
use unified_archive::{Archive, ExtractionOptions};

fn main() {
    // R0002-0072: `env::args()` panics on a non-Unicode argument, which is a
    // legal filename on Unix — so this example died before `Archive` saw the
    // path, on exactly the inputs AD 0064 exists to support. `args_os` accepts
    // them and `PathBuf` carries the bytes through; the lossy form is display
    // only.
    let args: Vec<PathBuf> = env::args_os().map(PathBuf::from).collect();
    let program = args
        .first()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "extract_archive".to_string());
    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: {program} <archive_path> [destination]");
        std::process::exit(1);
    }

    let path = &args[1];
    let shown = path.to_string_lossy();
    let destination = if args.len() == 3 {
        args[2].clone()
    } else {
        PathBuf::from(".")
    };

    let archive = Archive::open(path).unwrap_or_else(|e| {
        eprintln!("Failed to open {shown}: {e}");
        std::process::exit(1);
    });

    let entries = archive.list_files().unwrap_or_else(|e| {
        eprintln!("Failed to list files: {}", e);
        std::process::exit(1);
    });

    println!(
        "Extracting {} ({} entries) to {}",
        shown,
        entries.len(),
        destination.display()
    );

    let options =
        ExtractionOptions::new(destination).with_progress(|current: u64, total: Option<u64>| {
            if let Some(t) = total
                && t > 0
            {
                // R0002-0073: a carriage-return progress line with no newline
                // needs an explicit flush. Terminal stdout is line-buffered, so
                // without one the first flush was the newline in "Done." — the
                // whole point of a live indicator is that it appears while the
                // work is happening, and it did not.
                //
                // A flush failure is reported once and the extraction carries
                // on: a broken pipe on the progress display is not a reason to
                // abandon the archive.
                print!("\rProgress: {:.0}%", (current as f64 / t as f64) * 100.0);
                if let Err(e) = io::Write::flush(&mut io::stdout()) {
                    eprintln!("\nwarning: could not flush the progress display: {e}");
                }
            }
            ControlFlow::Continue(())
        });

    let result = archive.extract_all(options).unwrap_or_else(|e| {
        eprintln!("\nExtraction failed: {}", e);
        std::process::exit(1);
    });

    for warning in result.warnings() {
        eprintln!("\nwarning: {warning}");
    }

    println!("\nDone.");
}
