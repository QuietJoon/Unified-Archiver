//! Example demonstrating archive creation with the unified-archive library
//!
//! This example creates various archive formats and demonstrates:
//! - Creating archives with different formats (ZIP, 7z, TAR, TAR.GZ)
//! - Adding files from data (in-memory)
//! - Adding files from filesystem paths
//! - Setting compression levels
//! - Encrypted-archive creation is NOT supported (see MADR-0027) —
//!   use the demo below to see how the API rejects such requests.
//!
//! The opt-in `--memory-case` mode is driven by
//! `python3 scripts/measure-creation-memory.py`. It never runs in the default demo.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
use std::path::Path;
use unified_archive::{
    Archive, ArchiveError, CompressionLevel, CompressionOptions, Operation, Result, WritableFormat,
};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--memory-case") {
        return memory_case(&args[1..]);
    }
    println!("unified-archive creation examples");
    println!("==================================\n");

    let temp_dir =
        tempfile::tempdir().map_err(|e| ArchiveError::io("create_tempdir", Path::new(""), e))?;
    let base = temp_dir.path();
    println!("Using scratch dir: {}\n", base.display());

    // Example 1: Create a simple ZIP archive
    example_create_zip(base)?;

    // Example 2: Create a TAR.GZ archive
    example_create_tar_gz(base)?;

    // Example 3: Demonstrate that encrypted creation is rejected
    example_encrypted_creation_rejected(base)?;

    // Example 4: Create archive with maximum compression
    example_create_maximum_compression(base)?;

    println!("\nAll examples completed successfully!");
    Ok(())
}

/// One creation operation per process, with no input generation or archive reading.
/// The driver measures this process externally, including native allocations.
fn memory_case(args: &[std::ffi::OsString]) -> Result<()> {
    use std::ops::ControlFlow;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    enum Shape {
        Single,
        Many,
        Empty,
    }

    let invalid = |message: &str| {
        ArchiveError::io(
            "measure_creation_memory",
            Path::new(""),
            std::io::Error::new(std::io::ErrorKind::InvalidInput, message),
        )
    };
    if cfg!(debug_assertions) {
        return Err(invalid("memory measurement requires a release build"));
    }
    if !cfg!(all(feature = "zip-write", feature = "libarchive")) {
        return Err(invalid(
            "memory measurement requires zip-write and libarchive",
        ));
    }
    if args.len() != 4 {
        return Err(invalid("expected FORMAT SHAPE SOURCE OUTPUT"));
    }
    let format = match args[0].to_str() {
        Some("zip") => WritableFormat::ZIP,
        Some("tar") => WritableFormat::TAR,
        _ => return Err(invalid("format must be zip or tar")),
    };
    let shape = match args[1].to_str() {
        Some("single") => Shape::Single,
        Some("many") => Shape::Many,
        Some("empty") => Shape::Empty,
        _ => return Err(invalid("shape must be single, many or empty")),
    };
    let processed = Arc::new(AtomicU64::new(0));
    let calls = Arc::new(AtomicU64::new(0));
    let (progress_bytes, progress_calls) = (Arc::clone(&processed), Arc::clone(&calls));
    let options = CompressionOptions::for_writable(format).with_progress(
        move |bytes: u64, total: Option<u64>| {
            assert!(total.is_none(), "creation progress has no total");
            progress_bytes.store(bytes, Ordering::Relaxed);
            progress_calls.fetch_add(1, Ordering::Relaxed);
            ControlFlow::Continue(())
        },
    );
    let mut archive = Archive::create(Path::new(&args[3]), options)?;
    match shape {
        Shape::Single => archive.add_file_from_path(Path::new(&args[2]))?,
        Shape::Many => archive.add_directory_recursive(Path::new(&args[2]))?,
        Shape::Empty => {}
    }
    archive.finish()?;
    println!(
        "processed_bytes={} callback_count={}",
        processed.load(Ordering::Relaxed),
        calls.load(Ordering::Relaxed)
    );
    Ok(())
}

/// Create a simple ZIP archive with files from data
fn example_create_zip(base: &Path) -> Result<()> {
    println!("1. Creating simple ZIP archive...");

    // `CompressionOptions` is `#[non_exhaustive]`, so a struct literal is not
    // available outside the crate. `for_writable` gives the same defaults
    // (Normal level, no password, no split, no progress) and rules out a
    // read-only format at construction.
    let options = CompressionOptions::for_writable(WritableFormat::ZIP);

    let path = base.join("example.zip");
    let mut archive = Archive::create(&path, options)?;

    // Add files from in-memory data
    archive.add_file_from_data("readme.txt", b"Hello from unified-archive!\n")?;
    archive.add_file_from_data("config.json", br#"{"version": "1.0"}"#)?;
    archive.add_file_from_data(
        "data.txt",
        b"This is some sample data\nthat spans multiple lines\n",
    )?;

    // Finalize the archive
    archive.finish()?;

    println!("   ✓ Created {} with 3 files\n", path.display());
    Ok(())
}

/// Create a TAR.GZ archive (compressed tarball)
fn example_create_tar_gz(base: &Path) -> Result<()> {
    println!("2. Creating TAR.GZ archive...");

    let mut options = CompressionOptions::for_writable(WritableFormat::TAR_GZIP);
    // The fields stay `pub` under `#[non_exhaustive]`; only the literal is gone.
    options = options.with_level(CompressionLevel::Fast);

    let path = base.join("example.tar.gz");
    let mut archive = Archive::create(&path, options)?;

    archive.add_file_from_data(
        "document.md",
        b"# Documentation\n\nThis is a markdown document.\n",
    )?;
    archive.add_file_from_data("script.sh", b"#!/bin/bash\necho 'Hello, World!'\n")?;

    archive.finish()?;

    println!("   ✓ Created {} with 2 files\n", path.display());
    Ok(())
}

/// Demonstrate that encrypted-archive creation is rejected (MADR-0027).
///
/// `Archive::create` with a password set returns `ArchiveError::OperationBlocked`
/// for every supported format. Encrypted reads are still fully supported via
/// `Archive::open_encrypted`.
///
/// Only that rejection, attributed to `create`, counts as the demonstrated
/// outcome. A successful creation or any other error is returned, so the
/// program exits with a nonzero status instead of reporting success
/// (R0003-0066).
// The password setter is deprecated precisely because every value it
// produces is rejected — which is the point this example demonstrates, so
// it is the one place in the tree that should still call it.
#[allow(deprecated)]
fn example_encrypted_creation_rejected(base: &Path) -> Result<()> {
    println!("3. Encrypted-archive creation is rejected (MADR-0027)...");

    let options = CompressionOptions::for_writable(WritableFormat::ZIP).password("secret123");

    let path = base.join("encrypted.zip");
    match Archive::create(&path, options) {
        Err(ArchiveError::OperationBlocked { operation, reason })
            if operation == Operation::Create.to_string() =>
        {
            println!(
                "   ✓ Creation correctly rejected [{}]: {}\n",
                operation, reason
            );
            Ok(())
        }
        // The handle is dropped on return, and the scratch directory that
        // holds the file is removed when `main` returns.
        Ok(_) => {
            println!("   ✗ Unexpected: creation succeeded (should have been blocked)\n");
            Err(ArchiveError::io(
                "encrypted_creation_demo",
                path,
                std::io::Error::other(
                    "Archive::create accepted a password; MADR-0027 requires OperationBlocked",
                ),
            ))
        }
        Err(err) => {
            println!("   ✗ Unexpected: creation failed, but not with the expected rejection\n");
            Err(err)
        }
    }
}

/// Create archive with maximum compression
fn example_create_maximum_compression(base: &Path) -> Result<()> {
    println!("4. Creating archive with maximum compression...");

    let mut options = CompressionOptions::for_writable(WritableFormat::SEVEN_ZIP);
    options = options.with_level(CompressionLevel::Ultra);

    let path = base.join("compressed.7z");
    let mut archive = Archive::create(&path, options)?;

    // Add some repetitive data that compresses well
    let repetitive_data = "This is repetitive data. ".repeat(100);
    archive.add_file_from_data("repetitive.txt", repetitive_data.as_bytes())?;

    archive.add_file_from_data(
        "info.txt",
        b"This archive was created with maximum compression\n",
    )?;

    archive.finish()?;

    println!("   ✓ Created {} with ultra compression\n", path.display());
    Ok(())
}
