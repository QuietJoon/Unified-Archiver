//! Inspect an archive's contents and metadata
//!
//! Usage: cargo run --example inspect_archive -- <archive_path>

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::env;
use std::path::PathBuf;
use unified_archive::Archive;

fn main() {
    // R0002-0072: `env::args()` PANICS on an argument that is not valid
    // Unicode, which is a perfectly legal filename on Unix — so this example
    // died before `Archive` ever saw the path, on exactly the inputs AD 0064
    // exists to support. `args_os` accepts them, `PathBuf` carries the bytes
    // through unchanged, and the lossy rendering is used only for display.
    let args: Vec<PathBuf> = env::args_os().map(PathBuf::from).collect();
    let program = args
        .first()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "inspect_archive".to_string());
    if args.len() != 2 {
        eprintln!("Usage: {program} <archive_path>");
        std::process::exit(1);
    }

    let path = &args[1];
    let shown = path.to_string_lossy();
    let archive = Archive::open(path).unwrap_or_else(|e| {
        eprintln!("Failed to open {shown}: {e}");
        std::process::exit(1);
    });

    println!("Archive: {shown}");
    println!("Format:  {:?}", archive.format());

    let entries = archive.list_files().unwrap_or_else(|e| {
        eprintln!("Failed to list files: {}", e);
        std::process::exit(1);
    });

    println!("Entries: {}\n", entries.len());
    println!(
        "{:<50} {:>12} {:>12} {:>10}",
        "Path", "Size", "Compressed", "CRC32"
    );
    println!("{}", "-".repeat(88));

    for entry in entries {
        let size = entry
            .size()
            .map(|s| format!("{}", s))
            .unwrap_or_else(|| "-".to_string());
        let compressed = entry
            .compressed_size()
            .map(|s| format!("{}", s))
            .unwrap_or_else(|| "-".to_string());
        let crc = entry
            .crc32()
            .map(|c| format!("{:08X}", c))
            .unwrap_or_else(|| "-".to_string());

        println!(
            "{:<50} {:>12} {:>12} {:>10}",
            entry.path(),
            size,
            compressed,
            crc
        );
    }
}
