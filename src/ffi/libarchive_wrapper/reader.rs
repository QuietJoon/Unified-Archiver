//! Read-side libarchive operations: listing, extraction, integrity, and streaming.

use super::*;

// The R0001-0053 `_nsec` timestamp getters and the R0001-0052
// `ARCHIVE_FORMAT_ZIP_BASE` constant used to be declared in this file;
// both now live in `crate::ffi::libarchive` with every other libarchive
// binding and reach this module through `use super::*`. See that
// module's declaration-site rule before adding an accessor; declaring
// one locally is a test failure, not a style nit.

/// Combine a libarchive whole-second timestamp with its `_nsec`
/// companion into a `SystemTime`.
///
/// R0001-0053: the value getters only expose whole seconds, so every
/// populated timestamp silently truncated its subsecond part. The
/// crate-wide pre-epoch policy still applies — negative seconds yield
/// `None` through the shared conversion (R0076-0043) — and a
/// nanosecond field outside `[0, 1e9)` (a corrupt header can carry
/// anything) degrades to the whole second instead of rejecting an
/// otherwise valid timestamp.
fn libarchive_time(seconds: i64, nanos: std::os::raw::c_long) -> Option<std::time::SystemTime> {
    let base = crate::ffi::common::unix_seconds_to_system_time(seconds)?;
    match u32::try_from(nanos) {
        Ok(n) if n < 1_000_000_000 => base
            .checked_add(std::time::Duration::from_nanos(u64::from(n)))
            .or(Some(base)),
        _ => Some(base),
    }
}

/// Read an entry's declared payload size, distinguishing "declared
/// zero" from "never declared".
///
/// R0001-0014: `archive_entry_size()` returns 0 both for a genuinely
/// empty entry and for one whose format never declared a size, so a
/// bare `size >= 0` test reports every unknown-size entry as exactly
/// zero bytes — listings claim `Some(0)` and the extraction paths hand
/// `copy_data` a zero-byte ceiling. `archive_entry_size_is_set` is the
/// only probe that separates the two (the distinction R0081-0052 and
/// R0081-0062 already made locally in the memory and streaming paths);
/// every size read in this module routes through here so listing, bulk
/// extraction, single extraction, memory, streaming, and integrity all
/// agree on what "unknown" means.
///
/// # Safety
/// `entry` must be a live libarchive entry pointer (or NULL).
unsafe fn entry_declared_size(entry: *mut LibarchiveEntry) -> Option<u64> {
    if entry.is_null() {
        return None;
    }
    if unsafe { archive_entry_size_is_set(entry) } == 0 {
        return None;
    }
    u64::try_from(unsafe { archive_entry_size(entry) }).ok()
}

/// Reserve `additional` bytes fallibly, or refuse with the same typed error the
/// known-size path uses (R0002-0036).
///
/// The known-size read already calls `try_reserve` once up front. The
/// unknown-size read grew with bare `resize` / `extend_from_slice`, which abort
/// the process on allocation failure. Its byte caps do not make that
/// unreachable: a cap is a policy statement about how much this crate is
/// willing to hold, not evidence that the allocator can hand over the next
/// chunk — and the unknown-size fallback cap is the largest one there is, so
/// this is the path most likely to ask for memory the system does not have.
/// A within-limit extraction taking down the process is not a failure mode a
/// library gets to have.
fn reserve_or_refuse(buffer: &mut Vec<u8>, additional: usize) -> Result<()> {
    buffer.try_reserve(additional).map_err(|_| {
        ArchiveError::operation_blocked(
            crate::error::ops::EXTRACT_TO_MEMORY,
            format!("Failed to allocate {additional} more bytes"),
        )
    })
}

/// How many bytes of *data* the decoder is supposed to deliver for this
/// entry — the end of its last sparse run, or `None` when the entry is not
/// sparse (R0002-0004).
///
/// A sparse entry's declared size counts its holes, but
/// `archive_read_data_block` only ever reports the runs that carry data.
/// Nothing is emitted for a hole — in particular there is NO zero-length
/// block at the end offset to mark a trailing one; this module previously
/// assumed there was, and treated the shortfall as a truncated payload.
/// Measured against libarchive 3.7.4 on an old-GNU sparse tar whose single
/// data run is `[0, 4096)` inside a 1052672-byte file: the last block ends
/// at 4096 and EOF follows, so every such entry was refused as corrupt
/// while `bsdtar` extracted it correctly.
///
/// This is what the declared-size contract (R0080-0014) should have been
/// comparing against all along. Keeping the comparison — rather than
/// dropping it for sparse entries — preserves the guard for the case it was
/// written for: a decoder that stops early still fails, because it stops
/// short of the last run's end.
///
/// The map is read through libarchive's documented "reset, then repeatedly
/// ask for the next entry" protocol; `_next` reports `ARCHIVE_OK` while a
/// run remains. Runs are taken at face value and combined with `max`
/// rather than assumed ordered, and an overflowing or negative run yields
/// `None` so the caller falls back to the declared size.
///
/// # Safety
/// `entry` must be a live libarchive entry pointer (or NULL).
unsafe fn entry_sparse_data_end(entry: *mut LibarchiveEntry) -> Option<u64> {
    if entry.is_null() {
        return None;
    }
    if unsafe { archive_entry_sparse_count(entry) } <= 0 {
        return None;
    }

    unsafe { archive_entry_sparse_reset(entry) };
    let mut end: u64 = 0;
    let mut offset: c_longlong = 0;
    let mut length: c_longlong = 0;
    while unsafe { archive_entry_sparse_next(entry, &mut offset, &mut length) } == ARCHIVE_OK {
        let (Ok(offset), Ok(length)) = (u64::try_from(offset), u64::try_from(length)) else {
            return None;
        };
        end = end.max(offset.checked_add(length)?);
    }
    Some(end)
}

/// RAII owner for a libarchive *disk-writer* handle
/// (`archive_write_disk_new`): frees via `archive_write_free` on drop.
/// Declare it after the [`ReadHandleGuard`] so reverse drop order frees
/// the writer before the reader, matching the manual free order the
/// error ladders used to maintain.
struct WriteDiskGuard(*mut Archive);

impl WriteDiskGuard {
    /// Tear the disk writer down and *report* a failure (R0002-0031).
    ///
    /// `Drop` frees the handle and throws the return code away, which is the
    /// right behaviour while unwinding — there is already an error on its way
    /// out and a second one cannot be returned — but it was also what every
    /// success path did. libarchive's disk writer defers work to teardown
    /// (directory fixups: the modes and times of extracted directories are
    /// applied only once their contents are complete), so a failure there is
    /// reported at close and nowhere else. Discarding it meant an extraction
    /// that did not finish applying what it promised still returned `Ok(())`.
    ///
    /// `archive_write_close` is called before `archive_write_free` because
    /// `free` performs the close itself and then invalidates the handle,
    /// leaving nothing to read `archive_error_string` from. Closing first
    /// keeps the diagnostic.
    ///
    /// `ARCHIVE_WARN` is deliberately tolerated: the disk writer warns for
    /// things an unprivileged extractor cannot do and is not expected to —
    /// setting an owner, say — and turning those into extraction failures
    /// would refuse archives that extract correctly today. Only the
    /// fatal-class results fail.
    ///
    /// **This does not promise to catch every upstream metadata failure.**
    /// Some are reported per entry and some not at all; checking close closes
    /// the gap where libarchive *does* tell us and we were not listening.
    fn close(self) -> Result<()> {
        let handle = self.0;
        // Disarm `Drop` — ownership is consumed here.
        std::mem::forget(self);

        let status = unsafe { archive_write_close(handle) };
        let failure = (status < ARCHIVE_WARN).then(|| unsafe { get_archive_error(handle) });
        unsafe { archive_write_free(handle) };

        match failure {
            Some(message) => Err(ArchiveError::format(
                None,
                format!("disk writer teardown failed: {message}"),
            )),
            None => Ok(()),
        }
    }
}

impl Drop for WriteDiskGuard {
    fn drop(&mut self) {
        // Best-effort: see `close` for why the success paths must not rely on
        // this. Drop runs while unwinding, where a second error has nowhere
        // to go.
        unsafe { archive_write_free(self.0) };
    }
}

/// True when `archive_path` looks like a raw single-file compressed
/// archive (`.gz`, `.bz2`, `.xz`, `.zst`, `.lz4`, `.lzma`, `.lzop`).
/// Used to gate the `data` → file-stem remap below so it only fires on
/// the formats libarchive actually exposes as raw single-entry archives
/// (R0070-0023). Any TAR/ZIP/ISO entry literally named `"data"` is left
/// alone.
fn is_raw_compressed_archive(archive_path: &Path) -> bool {
    archive_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "gz" | "tgz"
                    | "bz2"
                    | "tbz2"
                    | "tb2"
                    | "xz"
                    | "txz"
                    | "zst"
                    | "lz4"
                    | "lzma"
                    | "lzo"
                    | "lzop"
            )
        })
        .unwrap_or(false)
        && !is_compound_tar_extension(archive_path)
}

/// True when the archive looks like `.tar.gz` / `.tar.bz2` / `.tar.xz`,
/// in which case libarchive surfaces the actual TAR entries by name and
/// the `data` pseudo-entry never appears.
///
/// Includes the short tar aliases (`.tgz`, `.tbz2`, `.tb2`, `.txz`) so
/// the `data` → file-stem remap in `raw_format_name` does not rename a
/// legitimate tar entry literally named `data` into the archive's stem
/// (R0072-0001). Delegates to the canonical suffix list in
/// [`path_extension_claims_compressed_tar`] so the two probes cannot
/// drift.
fn is_compound_tar_extension(archive_path: &Path) -> bool {
    path_extension_claims_compressed_tar(&archive_path.to_string_lossy())
}

/// Classify a libarchive error string into a typed `ArchiveError`.
///
/// libarchive does not expose a dedicated encryption errno — failures
/// for header-encrypted ZIP/7z and password-required entries surface as
/// `ARCHIVE_FAILED` with an English message describing the cause. To
/// keep the substring-matching contained at the FFI boundary
/// (R0069-0057), all libarchive error strings flow through this helper
/// before they leave the wrapper. Encryption-shaped messages become
/// `ArchiveError::Password { .. }` so callers (notably
/// `Archive::modify`'s encrypted-archive probe) can pattern-match on a
/// typed variant instead of inspecting message text themselves.
fn classify_libarchive_error(message: impl Into<String>) -> ArchiveError {
    let message = message.into();
    if is_libarchive_encryption_message(&message) {
        return ArchiveError::password(message);
    }
    ArchiveError::format(None, message)
}

/// [`classify_libarchive_error`] plus the operational split (ticgit cf1474).
///
/// A storage or OS failure — the disk refused the read, the file vanished —
/// is not archive damage, and a caller has to be able to tell them apart:
/// one means "retry or check the medium", the other means "this archive is
/// broken". libarchive gives no status code for the difference, only its
/// message text, so [`is_libarchive_operational_failure`] does the split
/// and the result becomes an [`ArchiveError::Io`] instead of a `Format`.
///
/// This is a *wrapper* over `classify_libarchive_error`, not a second
/// classifier: the encryption and format cases still resolve there, so the
/// header-status policy (OI-0080-006) and the integrity walk agree on one
/// taxonomy, as ticgit cf1474 requires. Callers with no archive path to
/// name — `checked_data_skip`, for one — use the inner function and keep
/// the `Password` / `Format` split only.
///
/// The `Io` this produces wraps the libarchive text in
/// [`std::io::Error::other`] because the real `errno` is not exposed at
/// this boundary; the message is the evidence, and it is preserved
/// verbatim.
fn classify_libarchive_error_at(path: &Path, message: impl Into<String>) -> ArchiveError {
    let message = message.into();
    if is_libarchive_operational_failure(&message) {
        return ArchiveError::io(
            "libarchive-read",
            path.to_path_buf(),
            std::io::Error::other(message),
        );
    }
    classify_libarchive_error(message)
}

/// Outcome of one `archive_read_next_header` under the uniform
/// header-status policy (OI-0080-006 / ticgit 12d431).
enum HeaderStatus {
    /// A header was read cleanly.
    Ok,
    /// The archive ended.
    Eof,
    /// A header was read and libarchive recovered from something it wanted
    /// to report. The payload is libarchive's own text.
    Warned(String),
}

/// Read the next header and apply the crate-wide `ARCHIVE_WARN` policy.
///
/// The eight `archive_read_next_header` call sites in this file used to
/// disagree: three refused `ARCHIVE_WARN` and five accepted it, so an
/// archive `validate_integrity()` called clean could be rejected by
/// `list_files()` — same bytes, opposite answers, depending only on which
/// method the caller happened to use. All eight now accept it. libarchive
/// returns `ARCHIVE_WARN` when it *recovered* and the header is usable;
/// refusing a recovered read makes this crate stricter than the library it
/// wraps, and stricter in a way no caller asked for.
///
/// Accepting the status is only half the fix. The text libarchive attaches
/// was discarded at every accepting site, so a caller was told the archive
/// was fine with no way to learn what the library had objected to. It now
/// comes back in [`HeaderStatus::Warned`] and reaches callers as an
/// [`ArchiveWarning::BackendAdvisory`].
///
/// # Safety
/// `archive` must be a live libarchive read handle, and `entry_ptr` a
/// valid out-parameter for it.
unsafe fn next_header_status(
    archive: *mut Archive,
    archive_path: &Path,
    entry_ptr: &mut *mut LibarchiveEntry,
) -> Result<HeaderStatus> {
    let result = unsafe { archive_read_next_header(archive, entry_ptr) };
    if result == ARCHIVE_EOF {
        Ok(HeaderStatus::Eof)
    } else if result == ARCHIVE_OK {
        Ok(HeaderStatus::Ok)
    } else if result == ARCHIVE_WARN {
        Ok(HeaderStatus::Warned(unsafe { get_archive_error(archive) }))
    } else {
        Err(classify_libarchive_error_at(archive_path, unsafe {
            get_archive_error(archive)
        }))
    }
}

/// Wrap libarchive's own recovered-condition text as a caller-visible
/// warning. The text is never parsed — see
/// [`ArchiveWarning::BackendAdvisory`].
fn libarchive_advisory(operation: &str, message: String) -> ArchiveWarning {
    ArchiveWarning::BackendAdvisory {
        backend: "libarchive",
        operation: operation.to_string(),
        message,
    }
}

/// Advance past the current entry's data, classifying a failed skip as
/// a structured error instead of silently leaving the libarchive read
/// cursor in an undefined position (R0076-0029..0034 / AD 0059).
///
/// A failed `archive_read_data_skip` is dangerous precisely because it
/// is silent: the next `archive_read_next_header` can report a
/// misleading error or — worse — succeed on a torn payload stream, so
/// `list_files` / extract / integrity walks would report success on a
/// structurally broken archive. `ARCHIVE_OK` and `ARCHIVE_WARN` are
/// treated as success (matching the long-standing checked skip in
/// `list_files`); anything else is pulled through
/// [`classify_libarchive_error`].
///
/// The helper deliberately does **not** free any handles — the caller
/// holds the only references to its `ext` disk writer / `archive` read
/// handle and must free them on the returned `Err` before returning,
/// matching the surrounding cleanup style.
///
/// # Safety
/// `archive` must be a live libarchive read handle positioned on an
/// entry header (i.e. immediately after a successful
/// `archive_read_next_header`).
unsafe fn checked_data_skip(archive: *mut Archive) -> Result<()> {
    let skip_result = unsafe { archive_read_data_skip(archive) };
    if skip_result != ARCHIVE_OK && skip_result != ARCHIVE_WARN {
        let error_msg = unsafe { get_archive_error(archive) };
        return Err(classify_libarchive_error(error_msg));
    }
    Ok(())
}

/// Detect libarchive's actual encryption error vocabulary instead of
/// matching any mention of an encryption-shaped noun.
///
/// R0075-0027: the previous classifier accepted any message
/// containing `encrypt` / `password` / `passphrase` and reclassified
/// it as `ArchiveError::Password`. That misfires on corrupt archives
/// whose error text incidentally mentions one of those words —
/// e.g. a TAR with a member named `password.txt` could surface
/// `Failed to read 'password.txt'` and get reclassified as a
/// password error.
///
/// This implementation pattern-matches against the canonical phrases
/// libarchive itself emits across the formats we care about. The set
/// is conservative — additions belong here when a real libarchive
/// version is observed emitting a phrase we don't yet cover. A
/// missed encryption error degrades to `Format`, which keeps the
/// previous "we don't recognize this" behavior; a false-positive
/// classification masks a real corruption error and is the higher-
/// cost mistake.
fn is_libarchive_encryption_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    // Phrases that always indicate encryption / passphrase context.
    const ENCRYPTION_PHRASES: &[&str] = &[
        // libarchive-zip / zip2 / pkzip
        "encrypted file is unsupported",
        "encrypted file is required",
        "encryption is unsupported",
        "encryption error",
        "winzip aes encryption",
        "win-zip-style aes",
        "zip aes encryption",
        "decryption error",
        // Generic decoder paths
        "passphrase required",
        "passphrase is required",
        "passphrase incorrect",
        "incorrect passphrase",
        "bad passphrase",
        "wrong passphrase",
        // RAR / 7z paths surfaced through libarchive
        "password required",
        "password is required",
        "wrong password",
        "bad password",
        "incorrect password",
        "password mismatch",
    ];
    ENCRYPTION_PHRASES.iter().any(|p| lower.contains(p))
}

/// True if the path's filename extension claims a compressed-tar
/// container (AD 0062 A.6). Used by `LibarchiveArchive::open` to
/// gate the post-open tar-payload confirmation pass — only files
/// whose name leads us to *expect* a tar stream get the extra
/// header read; bare `.gz` / `.bz2` / `.xz` paths skip the check.
fn path_extension_claims_compressed_tar(archive_path: &str) -> bool {
    let lower = archive_path.to_ascii_lowercase();
    lower.ends_with(".tar.gz")
        || lower.ends_with(".tar.bz2")
        || lower.ends_with(".tar.xz")
        || lower.ends_with(".tar.zst")
        || lower.ends_with(".tar.lz4")
        || lower.ends_with(".tar.lzma")
        || lower.ends_with(".tgz")
        || lower.ends_with(".tbz2")
        || lower.ends_with(".tb2")
        || lower.ends_with(".txz")
}

/// Hint string for the diagnostic raised by AD 0062 A.6 when a
/// compressed-tar extension wraps a non-tar payload. Names the
/// bare compressed format the caller should open instead.
fn bare_compressed_hint(archive_path: &str) -> &'static str {
    let lower = archive_path.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        "Gzip"
    } else if lower.ends_with(".tar.bz2") || lower.ends_with(".tbz2") || lower.ends_with(".tb2") {
        "Bzip2"
    } else if lower.ends_with(".tar.xz") || lower.ends_with(".txz") {
        "Xz"
    } else {
        "the underlying compressed format"
    }
}

/// Build a unique sibling tempfile path for a destination path.
///
/// R0075-0019: libarchive disk extraction stages every regular file
/// to a sibling tempfile in the destination's parent directory and
/// renames into place after `archive_write_finish_entry` succeeds.
/// This helper produces a non-clashing tempfile path using
/// `tempfile::Builder` so we don't have to roll our own collision-
/// resistant suffix scheme.
///
/// Returns the staging tempfile's path. The tempfile itself is created
/// and then **deleted** before we return, so libarchive can create the
/// file at that path itself. That delete-then-recreate is where the
/// residual race lives (R0076-0045, OI-0076-003 item 5).
///
/// **Ruled accepted and documented on 2026-09-05** — option (c). The
/// owner declined to design against this attacker: winning the race can
/// disrupt an extraction, but there is no economic gain in doing so, and
/// the exposure is bounded by the destination directory itself (see
/// below). What follows is therefore a description of a known residual,
/// not a TODO.
///
/// # Two corrections to what this comment used to claim
///
/// It used to say winning the race "requires an external process with
/// write access to the destination directory **guessing that exact
/// filename**". That overstates the defence. The placeholder is created
/// and is *visible in the directory* before it is deleted, and anyone who
/// can write to a directory can also list it — so the name is
/// **observed, not guessed**. `tempfile`'s random suffix defeats
/// *pre-planting* a name; it does not defeat a watcher.
///
/// It also described only one window. There are two, and the second is
/// wider:
///
/// 1. **delete → libarchive's open.** An attacker who wins it can place a
///    symlink at the path, and the decoded entry is written through it,
///    outside the destination directory.
/// 2. **libarchive's close → our rename.** An attacker who wins it
///    replaces the finished staging file with their own, and this code
///    then renames *their* content into place under the name the user
///    asked for. Nothing documented this window before.
///
/// # Why the exposure is narrow
///
/// The staging file lives in the caller's **own destination directory**,
/// not in a shared temp dir, so the exposure is exactly that directory's.
/// What matters is *directory* write permission, not file permission: on
/// a normal `~/Downloads` no other user can create a name there and the
/// race is unwinnable. It becomes real only when the destination is
/// writable by another security principal — a world-writable directory, a
/// shared network mount, or a privileged service extracting into a
/// directory it does not exclusively own.
///
/// Closing it would need an owned descriptor (`O_CREAT|O_EXCL` plus our
/// own copy loop, moving permission/mtime/xattr restoration into this
/// crate) or platform-specific `openat`/`O_NOFOLLOW`, which libarchive's
/// API cannot express. Both were weighed; neither was chosen.
fn build_staging_path(final_path: &Path) -> Result<std::path::PathBuf> {
    let parent = final_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let stem = final_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("entry");
    let prefix = format!("{stem}.ua-stage.");
    let temp = tempfile::Builder::new()
        .prefix(&prefix)
        .tempfile_in(parent)
        .map_err(|e| ArchiveError::io("create_tempfile", parent.to_path_buf(), e))?;
    let temp_path = temp.into_temp_path();
    let path = temp_path.to_path_buf();
    // Detach from the `TempPath`'s drop-unlink — we manage the
    // placeholder explicitly below. `keep()` failing means the file
    // was already removed, which is the end state we want anyway, so
    // it is benign and intentionally ignored.
    let _ = temp_path.keep();
    // Remove the empty placeholder so libarchive's O_CREAT|O_EXCL-style
    // open recreates the file at this exact path. A `NotFound` here is
    // fine (the placeholder is already gone); any other failure means
    // the placeholder lingers and libarchive's create-by-name would
    // surface a confusing error later, so surface it now (R0076-0044).
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(ArchiveError::io(
                "remove_staging_placeholder",
                path.clone(),
                e,
            ));
        }
    }
    Ok(path)
}

/// Install a staged extraction file at its final destination.
///
/// `overwrite = true` replaces atomically via `rename_with_overwrite`.
/// `overwrite = false` (R0079-0016) installs through the atomic
/// noclobber primitive so a destination that came into existence after
/// the racy pre-check — e.g. a file created by a concurrent process
/// during a long entry decode — is rejected with the same structured
/// already-exists error the pre-check (and the ZIP/7z/UnRAR
/// `persist_noclobber` paths) emit, instead of being silently replaced.
///
/// On `Err` the staging file is left in place; the caller's cleanup
/// path removes it.
fn install_staged_file(
    stage: &Path,
    final_path: &Path,
    overwrite: bool,
    op: &'static str,
    entry_archive_path: &str,
) -> Result<()> {
    if overwrite {
        return crate::ffi::common::rename_with_overwrite(stage, final_path);
    }
    crate::ffi::common::rename_noclobber(stage, final_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            ArchiveError::operation_blocked(
                op,
                format!(
                    "Destination file already exists: '{}' (archive entry: '{}')",
                    final_path.display(),
                    entry_archive_path
                ),
            )
        } else {
            let combined = std::io::Error::new(
                e.kind(),
                format!(
                    "rename {} -> {}: {}",
                    stage.display(),
                    final_path.display(),
                    e
                ),
            );
            ArchiveError::io("rename", stage, combined)
        }
    })
}

/// Resolve the raw-format pseudo-name `"data"` to the archive's file
/// stem so standalone `.gz/.bz2/.xz` entries surface a meaningful path.
///
/// Restricted to raw single-file compressed archives via
/// [`is_raw_compressed_archive`] so a TAR/ZIP/ISO entry literally named
/// `data` is not rewritten (R0070-0023).
///
/// **R0002-0033: the extension is not sufficient on its own.**
/// `raw_format_bid` says whether libarchive actually bid its raw format for
/// this file, captured at open. Without it, a real TAR or ZIP stored as
/// `sample.gz` passed the extension test and had its literal `data` member
/// renamed to `sample` — renaming a valid archive on disk changed its listed
/// internal namespace. Both conditions are required: the format proves the
/// member is libarchive's synthetic pseudo-entry, and the extension is what
/// makes a stem the right name for it.
///
/// `archive_path` is the *logical* source name where one was supplied — see
/// `LibarchiveArchive::logical_source_name` (R0002-0034) — because a staged
/// payload's physical path is a random tempfile and would name the entry
/// differently on every open.
///
/// **The returned string stays lossy by design (R0076-0041 / AD 0064
/// Option A, OI-0076-001 Required Action 3).** The name this synthesises
/// becomes `ArchiveEntry::path`, which is a `String` and which AD 0064
/// defines as the *display* rendering; the byte-exact form belongs in
/// `ArchiveEntry::raw_path`. Five of this function's callers are
/// OI-0076-002 drift guards that compare against the cached listing's
/// `String` paths, so a byte-typed return would only move the same lossy
/// conversion to their comparison sites. What AD 0064 does require is
/// that the raw bytes stay *reachable*: see
/// [`raw_pseudo_entry_raw_name`], which the listing walk pairs with this
/// call so `raw_path` does not go on claiming `path` is byte-exact.
fn raw_format_name<'a>(
    name: &'a str,
    archive_path: &Path,
    raw_format_bid: bool,
) -> std::borrow::Cow<'a, str> {
    if name == "data" && raw_format_bid && is_raw_compressed_archive(archive_path) {
        archive_path
            .file_stem()
            .map(|s| std::borrow::Cow::Owned(s.to_string_lossy().into_owned()))
            .unwrap_or(std::borrow::Cow::Borrowed(name))
    } else {
        std::borrow::Cow::Borrowed(name)
    }
}

/// Byte-exact form of the pseudo-entry name [`raw_format_name`]
/// synthesises, for `ArchiveEntry::raw_path` (R0076-0041 / AD 0064
/// Option A).
///
/// Returns `None` when the archive's file stem is already valid UTF-8 —
/// `raw_path`'s contract reserves `None` for "`path` is byte-for-byte
/// exact", which it then is — and `None` when there is no stem at all,
/// which is the same case in which [`raw_format_name`] declines to
/// remap.
///
/// Without this, a standalone `caf\xFF.gz` lists as `caf\u{FFFD}` with
/// `raw_path == None`, asserting a byte-exactness it does not have:
/// libarchive reported the pure-ASCII `"data"`, so `parse_entry` had
/// nothing to preserve, and the lossy bytes were introduced afterwards.
/// The "match on `raw_path`, act on `id`" route that the AD 0064
/// amendment of 2026-09-03 makes the supported way to reach a non-UTF-8
/// name is otherwise unavailable for exactly these archives.
///
/// `OsStr::as_encoded_bytes` is used rather than a `cfg` split: on Unix
/// it is the raw filesystem bytes, on Windows the WTF-8 encoding of the
/// UTF-16 name, and on both it round-trips through
/// `OsStr::from_encoded_bytes_unchecked`. That is what makes it the
/// *raw* name rather than a second lossy rendering.
fn raw_pseudo_entry_raw_name(archive_path: &Path) -> Option<Vec<u8>> {
    let stem = archive_path.file_stem()?;
    if stem.to_str().is_some() {
        return None;
    }
    Some(stem.as_encoded_bytes().to_vec())
}

/// EOF hit before the walk reached the gate-validated listing index
/// (OI-0076-002): the AD 0065 cached listing went stale — the archive
/// was rewritten on disk after listing.
fn listing_drift_eof(target_id: usize) -> ArchiveError {
    ArchiveError::format(
        None,
        format!(
            "listing drift: entry index {} not reached before end of archive",
            target_id
        ),
    )
}

/// Walked entry name does not match the gate-validated listing name at
/// the target index (OI-0076-002 drift guard) — never touch a
/// mismatched entry's payload.
fn listing_drift_mismatch(index: usize, expected: &str, found: &str) -> ArchiveError {
    ArchiveError::format(
        None,
        format!(
            "single-entry listing drift at index {}: expected '{}', found '{}'",
            index, expected, found
        ),
    )
}

/// The fresh bulk walk produced more live entries than the
/// gate-validated listing holds (R0080-0016 cardinality guard) — the
/// archive grew on disk after listing. Shares the "listing drift"
/// vocabulary of [`listing_drift_eof`] / [`listing_drift_mismatch`].
fn listing_drift_extra(index: usize, listing_len: usize) -> ArchiveError {
    ArchiveError::format(
        None,
        format!(
            "listing drift: archive entry index {} exceeds the validated listing length {}",
            index, listing_len
        ),
    )
}

/// Read an entry's pathname as an owned `String`, returning empty on NULL.
///
/// SAFETY: caller must hold a valid entry pointer whose lifetime spans the
/// call. The returned `String` copies the bytes, so the underlying C buffer
/// may be invalidated by the next libarchive call.
unsafe fn entry_pathname_string(entry: *mut LibarchiveEntry) -> String {
    let ptr = unsafe { archive_entry_pathname(entry) };
    if ptr.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned()
    }
}

fn extract_flags(
    overwrite: bool,
    preserve_permissions: bool,
    preserve_times: bool,
) -> std::os::raw::c_int {
    let mut flags = ARCHIVE_EXTRACT_SECURE_SYMLINKS | ARCHIVE_EXTRACT_SECURE_NODOTDOT;
    if preserve_times {
        flags |= ARCHIVE_EXTRACT_TIME;
    }
    if preserve_permissions {
        flags |= ARCHIVE_EXTRACT_PERM;
    }
    if !overwrite {
        flags |= ARCHIVE_EXTRACT_NO_OVERWRITE;
    }
    flags
}

/// Copy data from read archive to write archive.
///
/// `entry_path` is interpolated into checksum error messages so the
/// caller can attribute corruption to the specific file rather than a
/// generic `"archive"` label (R0070-0045).
///
/// `max_bytes` is the per-entry decoded-payload ceiling (R0073-0004).
/// `None` means "no enforcement" (used by callers that have not been
/// migrated yet); `Some(n)` aborts the copy with `OperationBlocked`
/// before `archive_write_data_block` would push the running total past
/// `n`. The disk file written through `aw` is left in whatever state
/// libarchive's last successful block produced — the caller's
/// `archive_write_disk_*` handle is freed on the same error path. The
/// shared safety gate (`check_single_entry_safe_with_archive`) lets
/// entries without size metadata through with the contract that the
/// backend stream enforces limits as bytes arrive; this argument is
/// the libarchive disk path's half of that contract for both
/// declared-size (cap = declared) and unknown-size (cap =
/// `ExtractionLimits::max_file_size`) entries.
///
/// `op` labels the caller's operation in the per-entry-limit error so
/// `extract_all` / `extract_file` failures carry their own op instead
/// of a hard-coded generic label (R0076-0047).
///
/// `expected_data_end` (R0080-0014, corrected by R0002-0004): the logical
/// offset the last data block is expected to reach. For an ordinary entry
/// that is its declared size, as reported by [`entry_declared_size`]. For a
/// sparse entry it is the end of the last run in its sparse map
/// ([`entry_sparse_data_end`]) — NOT the declared size, which counts holes
/// that no block is ever reported for. When `Some(n)`, a clean EOF whose
/// logical extent is not `n` is reported as corruption, so a truncated
/// payload cannot install silently. `None` skips the equality check
/// (unknown-size streams).
///
/// `cancel` (R0080-0015): an optional callback invoked with the running
/// decoded-byte total after each committed block, rate-limited to the
/// extract loop's ~60 Hz cadence. A `ControlFlow::Break(())` return
/// aborts the copy with the typed `ArchiveError::Cancelled`, so
/// cancellation latency is bounded by block size, not entry size.
unsafe fn copy_data(
    ar: *mut Archive,
    aw: *mut Archive,
    entry_path: &str,
    max_bytes: Option<u64>,
    op: &'static str,
    expected_data_end: Option<u64>,
    mut cancel: Option<&mut dyn FnMut(u64) -> std::ops::ControlFlow<()>>,
) -> Result<u64> {
    let mut buff: *const c_void = std::ptr::null();
    let mut size: usize = 0;
    let mut offset: c_longlong = 0;
    let mut total: u64 = 0;
    // R0080-0014: highest logical extent (offset + size) any block
    // reached. For a sequential entry this equals `total`; for a sparse
    // entry libarchive reports data at its logical offset and reports
    // nothing at all for a hole, so this lands on the end of the last
    // data run — which is exactly what `expected_data_end` carries
    // (R0002-0004 corrected an earlier belief that a trailing hole
    // arrived as a zero-length block at the end offset).
    let mut logical_end: u64 = 0;
    // R0080-0015: throttle the cancellation poll to the same ~60 Hz
    // cadence as the between-header check so a Break aborts inside a
    // large entry without calling back on every decoded block.
    let mut rate_limiter = RateLimiter::new();

    loop {
        let r = unsafe { archive_read_data_block(ar, &mut buff, &mut size, &mut offset) };

        if r == ARCHIVE_EOF {
            break;
        }

        if r != ARCHIVE_OK {
            let error_msg = unsafe { get_archive_error(ar) };
            if is_libarchive_checksum_failure(&error_msg) {
                return Err(ArchiveError::corruption(
                    entry_path.to_string(),
                    format!("Checksum verification failed: {}", error_msg),
                ));
            }
            return Err(ArchiveError::format(None, error_msg));
        }

        // R0081-0059: a negative block offset is corrupt metadata.
        // Reject it before both the accounting below and the disk
        // writer — the old code coerced it to 0 for accounting yet still
        // handed the raw negative to `archive_write_data_block`.
        let block_offset = match u64::try_from(offset) {
            Ok(o) => o,
            Err(_) => {
                return Err(ArchiveError::corruption(
                    entry_path.to_string(),
                    format!(
                        "backend reported a negative block offset ({}) for '{}'",
                        offset, entry_path
                    ),
                ));
            }
        };

        // R0001-0015: a positive-sized block with a null buffer violates
        // libarchive's contract and would cross the unsafe boundary into
        // `archive_write_data_block` unchecked. The memory path already
        // refuses exactly this shape (R0081-0056); mirror it here.
        if size > 0 && buff.is_null() {
            return Err(ArchiveError::corruption(
                entry_path.to_string(),
                "backend reported a non-empty block with a null buffer".to_string(),
            ));
        }

        // R0001-0016: the supported sparse ordering is monotonic and
        // non-overlapping — every block starts at or after the extent
        // already committed. A block whose offset precedes `logical_end`
        // would silently overwrite bytes this copy already wrote while
        // still reporting success; the memory path rejects the same
        // shape (R0081-0055).
        if block_offset < logical_end {
            return Err(ArchiveError::corruption(
                entry_path.to_string(),
                format!(
                    "backend reported a backward/overlapping block (offset {} precedes {} bytes already written)",
                    block_offset, logical_end
                ),
            ));
        }

        // R0081-0058: the file's logical size is its highest extent
        // (offset + size), not the count of physical bytes decoded. A
        // sparse block writes `size` bytes at `block_offset`, so a tiny
        // block at a huge offset materialises a huge file on disk.
        // Enforce the cap against that logical extent — before writing —
        // so a sparse hole cannot slip past max_file_size /
        // max_total_size the way a physical-only count let it.
        //
        // R0001-0054: an extent that overflows `u64` is corrupt metadata,
        // not a `u64::MAX` extent — `saturating_add` hid the overflow and
        // the raw offset/size still reached the writer.
        let block_end = match block_offset.checked_add(size as u64) {
            Some(end) => end,
            None => {
                return Err(ArchiveError::corruption(
                    entry_path.to_string(),
                    format!(
                        "backend reported a block extent that overflows (offset {} + size {})",
                        block_offset, size
                    ),
                ));
            }
        };
        if let Some(cap) = max_bytes
            && block_end > cap
        {
            return Err(ArchiveError::operation_blocked(
                op,
                format!(
                    "Decoded payload for '{}' exceeds the configured per-entry limit of {} bytes",
                    entry_path, cap
                ),
            ));
        }

        let r = unsafe { archive_write_data_block(aw, buff, size, offset) };

        // R0079-0003: the write-data family returns ARCHIVE_OK (0)
        // through libarchive 3.x and the written byte count from 4.0,
        // so any non-negative value is success — same check as the
        // `archive_write_data` call site in `write_entry_inner`.
        if r < 0 {
            let error_msg = unsafe { get_archive_error(aw) };
            return Err(ArchiveError::format(None, error_msg));
        }

        // R0081-0058: charge the running total by the logical extent
        // (`max(total, logical_end)`) so `max_total_size`, which the
        // caller accumulates from this return value, reflects the bytes
        // the extracted file actually occupies rather than just the
        // physical block bytes.
        logical_end = logical_end.max(block_end);
        total = total.max(logical_end);

        // R0080-0015: poll the (rate-limited) cancellation hook after
        // each committed block so a `Break` vote aborts the copy with
        // the typed Cancelled error instead of running to the entry end.
        if let Some(cb) = cancel.as_mut()
            && rate_limiter.should_call()
            && let std::ops::ControlFlow::Break(()) = cb(total)
        {
            return Err(ArchiveError::Cancelled { operation: op });
        }
    }

    // R0080-0014: a decoder that reached a clean EOF before the last data
    // run it promised produced a truncated file. Surface a corruption error
    // naming the entry, the expected extent, and the decoded count.
    //
    // The file on disk still ends up its full declared length: libarchive's
    // write-disk handle sizes the file from `archive_entry_size` when the
    // header is written, so a trailing hole materialises without any block
    // being written for it.
    if let Some(expected) = expected_data_end
        && logical_end != expected
    {
        return Err(ArchiveError::corruption(
            entry_path.to_string(),
            format!(
                "Declared size {} bytes but decoded {} bytes",
                expected, logical_end
            ),
        ));
    }

    Ok(total)
}

/// True when the read handle's selected format maps its `ctime` field
/// to a *creation* timestamp instead of POSIX's inode metadata-change
/// time (R0001-0052). Only ZIP qualifies: libarchive lands the PKWARE
/// 0x5455 "creation" value in `archive_entry_ctime`, which is what
/// OI-0065-002's metadata round-trip reads back.
///
/// # Safety
/// `archive` must be a live libarchive read handle that has already bid
/// a format (i.e. positioned after a successful
/// `archive_read_next_header`).
unsafe fn format_ctime_is_creation(archive: *mut Archive) -> bool {
    let format = unsafe { archive_format(archive) };
    format & ARCHIVE_FORMAT_BASE_MASK == ARCHIVE_FORMAT_ZIP_BASE
}

/// Parse libarchive entry into ArchiveEntry
///
/// `ctime_is_creation` (R0001-0052) must be true only when the handle
/// the entry came from selected a format whose `ctime` field carries a
/// *creation* timestamp — in practice ZIP, whose PKWARE 0x5455 extra is
/// where libarchive lands it. Callers derive it from
/// [`format_ctime_is_creation`] against their own read handle; the
/// caller passes it in rather than the parser reaching for a global
/// because `parse_entry` is a free function shared by every walk.
unsafe fn parse_entry(
    entry: *mut LibarchiveEntry,
    ctime_is_creation: bool,
) -> Option<ArchiveEntry> {
    if entry.is_null() {
        return None;
    }

    let pathname_ptr = unsafe { archive_entry_pathname(entry) };
    if pathname_ptr.is_null() {
        return None;
    }

    // R0070-0025: when the entry name bytes round-trip cleanly through
    // UTF-8 we store only the `path` field (byte-for-byte equivalent).
    // When they don't (legacy non-UTF-8 archives), we keep the raw
    // bytes in `raw_path` and let `path` carry the lossy display form
    // so existing display/listing call sites still work.
    let pathname_bytes = unsafe { CStr::from_ptr(pathname_ptr) }.to_bytes();
    let (path, raw_path) = match std::str::from_utf8(pathname_bytes) {
        Ok(s) => (s.to_string(), None),
        Err(_) => (
            String::from_utf8_lossy(pathname_bytes).into_owned(),
            Some(pathname_bytes.to_vec()),
        ),
    };

    // R0001-0014: `_is_set`-aware read — an entry whose format never
    // declared a size stays `None` instead of masquerading as `Some(0)`.
    let size = unsafe { entry_declared_size(entry) };
    let mtime = unsafe { archive_entry_mtime(entry) };
    let mode = unsafe { archive_entry_mode(entry) };
    let filetype = unsafe { archive_entry_filetype(entry) };

    // Check for hard links first (archive_entry_hardlink returns non-NULL for hard links)
    let hardlink_ptr = unsafe { archive_entry_hardlink(entry) };
    let entry_type = if !hardlink_ptr.is_null() {
        EntryType::HardLink
    } else {
        match filetype & AE_IFMT {
            AE_IFREG => EntryType::File,
            AE_IFDIR => EntryType::Directory,
            AE_IFLNK => EntryType::Symlink,
            _ => EntryType::Other,
        }
    };

    // R0070-0059 / R0070-0060: surface link targets through
    // `ArchiveEntry.link_target` so callers (and `check_symlinks`) can
    // present the same data extraction warnings already carry.
    let link_target = match entry_type {
        EntryType::Symlink => {
            let symlink_ptr = unsafe { archive_entry_symlink(entry) };
            if symlink_ptr.is_null() {
                None
            } else {
                Some(
                    unsafe { CStr::from_ptr(symlink_ptr) }
                        .to_string_lossy()
                        .into_owned(),
                )
            }
        }
        EntryType::HardLink => {
            if hardlink_ptr.is_null() {
                None
            } else {
                Some(
                    unsafe { CStr::from_ptr(hardlink_ptr) }
                        .to_string_lossy()
                        .into_owned(),
                )
            }
        }
        _ => None,
    };

    // R0076-0043: use the `_is_set` probe rather than `mtime > 0` so a
    // legitimate UNIX_EPOCH timestamp survives. The shared conversion
    // returns `None` for (never-observed) negative values, matching the
    // crate-wide pre-epoch policy.
    // R0001-0053: fold in the `_nsec` companion so subsecond precision
    // survives the read side too.
    let modified = if unsafe { archive_entry_mtime_is_set(entry) } != 0 {
        libarchive_time(mtime, unsafe { archive_entry_mtime_nsec(entry) })
    } else {
        None
    };

    // R0075-0024: `archive_entry_mode` packs file-type bits in the
    // upper octet (S_IFMT) alongside permission bits. `ArchiveEntry`
    // documents `permissions` as Unix permission bits only (file type
    // is already represented by `entry_type`), so mask with 0o7777.
    let permissions = if mode > 0 {
        Some((mode as u32) & 0o7777)
    } else {
        None
    };

    // Phase 1: Enhanced metadata

    // Creation time. ZIP's PKWARE 0x5455 extra carries a "creation"
    // timestamp that libarchive surfaces via `archive_entry_ctime`
    // (where the bytes literally land), while POSIX-style
    // `archive_entry_birthtime` is populated from filesystems that
    // expose a true birth time (HFS/NTFS/ext4 inodes large enough).
    // Prefer birthtime when present, fall back to ctime — the fallback
    // is what lets OI-0065-002's round-trip read back what 0x5455 wrote.
    // R0076-0043: same `_is_set` treatment for created/accessed.
    // R0001-0052: the ctime fallback is gated on `ctime_is_creation`.
    // POSIX ctime is the inode *metadata-change* time, not a creation
    // time, so taking it unconditionally mislabelled every tar/cpio/ISO
    // entry's metadata-change stamp as `created`. Only the ZIP mapping
    // above genuinely carries a creation timestamp in that field;
    // everything else leaves `created` unset.
    let birthtime_set = unsafe { archive_entry_birthtime_is_set(entry) } != 0;
    let ctime_set = unsafe { archive_entry_ctime_is_set(entry) } != 0;
    let created = if birthtime_set {
        libarchive_time(unsafe { archive_entry_birthtime(entry) }, unsafe {
            archive_entry_birthtime_nsec(entry)
        })
    } else if ctime_set && ctime_is_creation {
        libarchive_time(unsafe { archive_entry_ctime(entry) }, unsafe {
            archive_entry_ctime_nsec(entry)
        })
    } else {
        None
    };

    // Access time (atime)
    let atime = unsafe { archive_entry_atime(entry) };
    let accessed = if unsafe { archive_entry_atime_is_set(entry) } != 0 {
        libarchive_time(atime, unsafe { archive_entry_atime_nsec(entry) })
    } else {
        None
    };

    // Encryption status
    let is_encrypted = unsafe { archive_entry_is_encrypted(entry) } != 0;

    // R0073-0010: CRC32 is not directly exposed through libarchive's generic
    // metadata API. Public listing stays metadata-only per MADR-0001; integrity
    // and manifest-digest paths walk content on demand
    // (`Archive::validate_integrity`, `calculate_manifest_digest`).

    let mut arch_entry = ArchiveEntry::file(path, 0).build_unchecked();
    arch_entry.entry_type = entry_type;
    arch_entry.size = size;
    arch_entry.compressed_size = None; // libarchive doesn't expose this easily
    arch_entry.modified = modified;
    arch_entry.permissions = permissions;
    arch_entry.crc32 = None;

    // Phase 1: Enhanced metadata
    arch_entry.created = created;
    arch_entry.accessed = accessed;
    arch_entry.is_encrypted = is_encrypted;
    arch_entry.comment = None; // Not available in libarchive generic API
    arch_entry.attributes = None; // No platform-specific attributes available
    arch_entry.link_target = link_target;
    arch_entry.raw_path = raw_path;

    Some(arch_entry)
}

impl LibarchiveArchive {
    /// Record one of libarchive's own recovered-condition messages
    /// (OI-0080-006 / ticgit 12d431).
    ///
    /// Takes `&self` because every read walk does; the sink is a `RefCell`
    /// and this type is `!Sync`, so the borrow cannot overlap.
    fn record_backend_warning(&self, warning: ArchiveWarning) {
        self.backend_warnings.borrow_mut().push(warning);
    }

    /// Take the advisories libarchive produced while reading this
    /// archive's headers, emptying the buffer.
    ///
    /// `ARCHIVE_WARN` means libarchive hit something it *recovered* from —
    /// a header field it had to repair, a format quirk it worked around.
    /// Every read walk in this backend accepts that status rather than
    /// failing, because refusing a read the library completed makes this
    /// crate stricter than libarchive itself; but "accepted" must not mean
    /// "silent", so the text is kept here.
    ///
    /// `extract_all_with_options` appends these to the warnings it already
    /// returns, so callers of that method never need this. Every other read
    /// path — listing, single-entry extraction, integrity, the payload
    /// visitor — returns through a signature with no warning channel,
    /// several of them shared `ArchiveBackend` trait methods that the ZIP,
    /// 7z and UnRAR backends also implement and that never produce this
    /// condition. Call this after such an operation to see what libarchive
    /// said.
    ///
    /// Returns an empty vector when there was nothing to report, which is
    /// the overwhelmingly common case.
    pub fn take_backend_warnings(&self) -> Vec<ArchiveWarning> {
        std::mem::take(&mut *self.backend_warnings.borrow_mut())
    }
    /// Open a libarchive read handle with all formats/filters enabled
    ///
    /// Encapsulates: archive_read_new, null check, support_format_all,
    /// support_filter_all, open_filename, error check with archive_read_free on failure.
    ///
    /// # Why this backend still cannot start at a byte offset
    ///
    /// Ticket `1ddc37ec` made SFX payloads readable in place — with no
    /// tempfile copy — but only for ZIP, because the `zip` crate
    /// resolves prepended data on its own. libarchive is the
    /// higher-value target (it covers the whole TAR family plus ISO),
    /// and it cannot be reached the same way: the only entry point
    /// bound here is `archive_read_open_filename`, whose position 0 is
    /// the file's position 0. A pre-`lseek`ed descriptor does not help
    /// either — libarchive's own fd reader seeks with absolute
    /// `SEEK_SET` offsets, so a seek to logical 0 would land on the
    /// stub, which breaks every seek-dependent format (ZIP, ISO)
    /// outright and leaves the streaming ones depending on undefined
    /// rewind behaviour.
    ///
    /// The supported route is a client-callback reader: `open`/`read`/
    /// `skip`/`seek`/`close` callbacks over a `File` that add the
    /// payload offset to every absolute position, installed with
    /// `archive_read_set_callback_data`,
    /// `archive_read_set_{open,read,skip,seek,close}_callback`, and
    /// opened with `archive_read_open1` instead of
    /// `archive_read_open_filename`. None of those symbols are bound
    /// yet, and the declaration-site rule in `src/ffi/libarchive.rs`
    /// (mechanically enforced by `declaration_site_tests`, which fails
    /// any other file under `src/` that opens a foreign-function block)
    /// requires them to be declared there — so that file, not this one,
    /// is where the work starts. Until then every libarchive-backed
    /// SFX payload is staged to a tempfile under the AD 0040 ceiling.
    pub(super) unsafe fn open_read_handle(c_path: &std::ffi::CStr) -> Result<*mut Archive> {
        let archive = unsafe { archive_read_new() };
        if archive.is_null() {
            return Err(ArchiveError::format(
                None,
                "Failed to create libarchive instance",
            ));
        }

        // Format/filter setup — check every return code so a setup
        // failure surfaces immediately instead of as an opaque parse
        // error from the first read (R0069-0034).
        let setup_calls: &[(unsafe extern "C" fn(*mut Archive) -> c_int, &str)] = &[
            (
                archive_read_support_format_all,
                "archive_read_support_format_all",
            ),
            // "raw" pseudo-format as lowest-priority fallback: standalone
            // compressed files (.gz, .bz2, .xz) that aren't tar archives
            // are exposed as a single-entry archive.
            (
                archive_read_support_format_raw,
                "archive_read_support_format_raw",
            ),
            (
                archive_read_support_filter_all,
                "archive_read_support_filter_all",
            ),
        ];
        for (func, name) in setup_calls {
            let rc = unsafe { func(archive) };
            if rc != ARCHIVE_OK {
                let detail = unsafe { get_archive_error(archive) };
                unsafe { archive_read_free(archive) };
                return Err(classify_libarchive_error(format!("{}: {}", name, detail)));
            }
        }

        let result = unsafe { archive_read_open_filename(archive, c_path.as_ptr(), 10240) };
        if result != ARCHIVE_OK {
            let error_msg = unsafe { get_archive_error(archive) };
            unsafe { archive_read_free(archive) };
            return Err(classify_libarchive_error(error_msg));
        }

        Ok(archive)
    }

    /// [`Self::open_read_handle`], bracketed by the read handle's
    /// file-identity binding (OI-0001-002).
    ///
    /// Every read operation on this backend re-opens the archive by
    /// pathname, because libarchive's read handle is iterator-shaped and
    /// cannot be rewound. The AD 0065 listing snapshot — and every
    /// safety-gate decision taken against it — therefore describes the
    /// bytes that were on disk at [`LibarchiveArchive::open`], not
    /// necessarily the bytes the next open will read. This is the one
    /// place that difference is checked.
    ///
    /// Shape: the R0081-0064 bracket the UnRAR backend already uses —
    /// re-`stat` before the native open, open, re-`stat` again. The
    /// second check is what closes the window between the first `stat`
    /// and the open. libarchive holds no Rust-side descriptor here
    /// (`archive_read_open_filename` takes a pathname), so an `fstat` of
    /// the descriptor that will actually be read is not available to
    /// this backend and a residual stat-to-open sliver is accepted —
    /// exactly what DCR-007's 2026-07-22 amendment records for the
    /// path-only backends, and one of the reasons the name and
    /// cardinality guards all stay.
    ///
    /// `identity == None` — the open-time capture failed — skips the
    /// check and behaves as a bare [`Self::open_read_handle`]: capture
    /// is best-effort, the native open is the authority on whether the
    /// file is usable. A re-`stat` that *fails* once a binding exists
    /// does not skip; it fails closed, because a file that vanished is
    /// as disqualifying as one that was swapped.
    ///
    /// The refusal is [`ArchiveError::OperationBlocked`] carrying
    /// "identity changed", which shares no vocabulary with the `Format`
    /// / "listing drift" errors the name and cardinality guards raise.
    /// Both layers survive, because neither subsumes the other: identity
    /// cannot see a same-inode same-length in-place rewrite, and the
    /// name guards cannot see a whole-file swap that kept every name.
    ///
    /// # Safety
    ///
    /// Same contract as [`Self::open_read_handle`]: the returned handle
    /// is owned by the caller, which must free it — every call site
    /// wraps it in a [`ReadHandleGuard`] on the following line.
    unsafe fn bound_read_handle(
        path: &Path,
        identity: Option<FileIdentity>,
        c_path: &std::ffi::CStr,
        op: &'static str,
    ) -> Result<*mut Archive> {
        let Some(expected) = identity else {
            return unsafe { Self::open_read_handle(c_path) };
        };
        FileIdentity::revalidate(expected, path, op)?;
        let archive = unsafe { Self::open_read_handle(c_path) }?;
        if let Err(err) = FileIdentity::revalidate(expected, path, op) {
            // The handle is already bound to whatever the open saw, so
            // free it before surfacing the swap rather than leaking a
            // handle onto a file we are about to refuse.
            unsafe { archive_read_free(archive) };
            return Err(err);
        }
        Ok(archive)
    }

    /// Open an archive with libarchive.
    ///
    /// **Validation timing (AD 0052):** the crate-wide contract is
    /// first-operation validation, and libarchive is its one documented
    /// eager exception. `open_read_handle` opens the source and this
    /// constructor then probes the first entry header, which is what
    /// actually drives libarchive's format bidding (R0001-0012:
    /// `archive_read_open_filename` alone bids no format, so the
    /// documented eager validation used to happen only for
    /// compressed-tar filenames). The handle is freed afterwards. A
    /// corrupt or unsupported *container* therefore fails here rather
    /// than at first use. Each subsequent operation reopens the file
    /// because libarchive's read handle is iterator-shaped and cannot be
    /// rewound.
    ///
    /// The exception is only about the *first* header. Damage in a later
    /// header still surfaces from the first full walk, so
    /// [`crate::Archive::validate`] — which forces that walk and leaves
    /// it memoised in `cached_listing` (AD 0065) — remains meaningful
    /// here and is strictly stronger than this open-time probe. It is
    /// still not `validate_integrity`: no payload byte is decoded.
    ///
    /// Future work (Group D D4 / R0068-0035) will memoise the validated
    /// handle so the parse cost is paid once instead of twice; this
    /// constructor's public contract stays "validates the first header
    /// eagerly" through that change.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let path_display = path_buf.display().to_string();
        // Seeds `backend_warnings`: the eager probe below is a header read
        // like any other, so anything libarchive reports there reaches the
        // caller instead of being dropped on the floor.
        let mut open_advisories: Vec<ArchiveWarning> = Vec::new();
        // Whether the eager probe reached the end of the archive without a
        // header. The A.6 compressed-tar assertion below needs it: an empty
        // container cannot have bid a format, so it is judged differently.
        let probe_hit_eof;
        // R0002-0033: whether libarchive bid its raw format for this file.
        let raw_format_bid;

        // Verify file exists by attempting to open
        let c_path = path_to_cstring_checked(&path_buf)?;

        // OI-0001-002: bind this handle to the archive *file*, in the
        // R0081-0064 bracket shape — capture immediately before the
        // native open, re-check immediately after it returns, so a swap
        // between the two is caught rather than recorded as the
        // binding. Capturing here rather than at listing population is
        // deliberately stronger: the AD 0052 eager first-header probe
        // below and the AD 0065 listing are then provably bound to the
        // same bytes.
        //
        // Best-effort by design: a `stat` failure leaves `identity` at
        // `None` and the handle simply carries no binding, because the
        // native open — not our `stat` — is the authority on whether
        // this file is usable.
        let identity = FileIdentity::capture(&path_buf);

        unsafe {
            let archive = Self::open_read_handle(&c_path)?;
            // The validation handle closes on every exit — each
            // subsequent operation reopens the archive itself.
            let _archive_guard = ReadHandleGuard(archive);

            // Closing half of the bracket. `"open"` is the op label the
            // sibling open-time guard in `crate::archive` already uses
            // for this same condition at the facade altitude.
            if let Some(expected) = identity {
                FileIdentity::revalidate(expected, &path_buf, "open")?;
            }

            // R0001-0012: probe the first header for *every* format, not
            // just the compressed-tar names checked below. Opening the
            // filename only wires up the read callbacks — libarchive bids
            // a format and parses structure on the first
            // `archive_read_next_header`, so without this probe the AD
            // 0052 eager-validation contract documented above held for
            // compressed-tar filenames alone.
            let mut entry_ptr: *mut LibarchiveEntry = std::ptr::null_mut();
            // R0075-0021: a read error from the eager probe fails the open
            // here, so the eager-validate contract documented above is not
            // violated. The code this replaced fell through to the
            // "everything is fine" path and let downstream operations
            // stumble over the broken stream.
            //
            // ARCHIVE_EOF: an archive with zero entries is a legal shape,
            // so it stays a success (subject to the A.6 format assertion
            // below).
            let probe_status = next_header_status(archive, &path_buf, &mut entry_ptr)?;
            // R0002-0033: record whether libarchive actually bid its raw
            // format, while the probed handle is still open. This is the
            // question the pseudo-entry remap should have been asking instead
            // of reading the pathname's extension.
            raw_format_bid =
                archive_format(archive) & ARCHIVE_FORMAT_BASE_MASK == ARCHIVE_FORMAT_RAW_BASE;
            if let HeaderStatus::Warned(message) = probe_status {
                open_advisories.push(libarchive_advisory("open", message));
                // A warned probe still read a header, so it is not EOF.
                probe_hit_eof = false;
            } else {
                probe_hit_eof = matches!(probe_status, HeaderStatus::Eof);
            }

            // AD 0062 A.6: when the filename extension claims a
            // compressed-tar (`.tar.gz` / `.tar.bz2` / `.tar.xz` and
            // their `.tgz` / `.tbz2` / `.tb2` / `.txz` aliases) but
            // the post-decompression payload is *not* a tar stream
            // (libarchive surfaces ARCHIVE_FORMAT_RAW for plain
            // gzip / bzip2 / xz inputs that lack the tar wrapper),
            // surface a precise `ArchiveError::Format` instead of
            // the opaque libarchive parse error a downstream
            // `list_files` would later raise. Layered on the shared
            // probe above rather than repeating the header read.
            if path_extension_claims_compressed_tar(&path_display) {
                let actual = archive_format(archive) & ARCHIVE_FORMAT_BASE_MASK;
                // R0001-0013: the EOF path used to fall through as
                // "legal empty tar" without asserting the format, so an
                // empty raw compressed stream passed the A.6 gate. Check
                // it there too — but tolerate a zero format code, which
                // is what libarchive reports when no format was bid at
                // all and is indistinguishable from a genuinely empty
                // container. A real empty `.tar.gz` (a gzip of 1024 NUL
                // bytes) does bid TAR, so it still opens.
                let format_mismatch = if probe_hit_eof {
                    actual != 0 && actual != ARCHIVE_FORMAT_TAR_BASE
                } else {
                    actual != ARCHIVE_FORMAT_TAR_BASE
                };
                if format_mismatch {
                    return Err(ArchiveError::format(
                        None,
                        format!(
                            "File '{}' has a compressed-tar extension but its post-decompression \
                             payload is not a tar stream (libarchive reported format code 0x{:x}). \
                             Open it as the bare compressed format ({}) instead, or rename the file \
                             if the tar wrapper is genuinely missing.",
                            path_display,
                            actual,
                            bare_compressed_hint(&path_display),
                        ),
                    ));
                }
            }
        }

        Ok(Self {
            path: path_buf,
            write_handle: None,
            write_output: None,
            progress: None,
            bytes_written: 0,
            entries_written: 0,
            stream_buffer: Vec::new(),
            write_poisoned: false,
            finish_failure: None,
            cached_listing: OnceCell::new(),
            identity,
            raw_format_bid,
            logical_source_name: None,
            backend_warnings: std::cell::RefCell::new(open_advisories),
        })
    }

    /// The path raw pseudo-entry naming should read (R0002-0034).
    ///
    /// The logical source name where the caller supplied one, otherwise the
    /// file actually being read. Only naming consults this: `self.path` stays
    /// the path that is opened, re-opened and identity-checked, because those
    /// must refer to the real file.
    fn naming_path(&self) -> &Path {
        self.logical_source_name.as_deref().unwrap_or(&self.path)
    }

    /// Declare the logical source name for raw pseudo-entry naming
    /// (R0002-0034).
    ///
    /// Set by the facade after it stages an SFX or offset-opened payload to a
    /// tempfile: the backend reads the tempfile, but a raw `.gz`/`.bz2`
    /// payload carrying no stored filename would otherwise be named from that
    /// file's random stem and list differently on every open.
    pub fn set_logical_source_name(&mut self, name: impl Into<PathBuf>) {
        self.logical_source_name = Some(name.into());
    }

    /// List all files in the archive (metadata only).
    ///
    /// Returns entry metadata without decompressing any payload. CRC32
    /// verification for libarchive-backed formats lives on
    /// [`Self::test_integrity`] and the `calculate_manifest_digest` pipeline
    /// in `src/inspection.rs`, which materialize CRCs only when callers
    /// explicitly ask. Per MADR-0001, listing never walks payload data.
    ///
    /// **Caching (AD 0065).** The first call reopens the archive, walks
    /// the entry headers, and stores the resulting `Vec<ArchiveEntry>`
    /// in `cached_listing`. Subsequent calls clone from the cached
    /// snapshot — every read backend agrees that the listing is frozen
    /// at first observation. Callers who need fresh-from-disk metadata
    /// drop and reopen the archive.
    pub fn list_files_metadata_only(&self) -> Result<std::sync::Arc<Vec<ArchiveEntry>>> {
        self.list_files_metadata_only_budgeted(None)
    }

    /// Budgeted listing (OI-0080-003). `budget = Some(n)` aborts the header
    /// walk once more than `n` entries are seen. libarchive walks headers
    /// one-by-one via `archive_read_next_header`, so this is a true streaming
    /// early abort — it stops reading further headers rather than only
    /// bounding our `Vec`. The budget applies only to the first
    /// materialization; a cache hit ignores it, and an aborted parse does not
    /// populate `cached_listing`.
    pub fn list_files_metadata_only_budgeted(
        &self,
        budget: Option<usize>,
    ) -> Result<std::sync::Arc<Vec<ArchiveEntry>>> {
        self.cached_listing
            .get_or_try_init(|| {
                self.list_files_metadata_only_uncached(budget)
                    .map(std::sync::Arc::new)
            })
            .map(std::sync::Arc::clone)
    }

    /// The volume files the memoised listing read (ticgit f8a4c499): `None`
    /// until a listing has succeeded, then an empty list — libarchive reads
    /// one file, and the facade turns empty into the path the caller opened.
    #[cfg_attr(not(feature = "v2-api"), allow(dead_code))]
    pub(crate) fn consumed_volumes(&self) -> Option<Vec<std::path::PathBuf>> {
        self.cached_listing.get().map(|_| Vec::new())
    }

    fn list_files_metadata_only_uncached(
        &self,
        budget: Option<usize>,
    ) -> Result<Vec<ArchiveEntry>> {
        let c_path = path_to_cstring_checked(&self.path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open. This one binds the AD
            // 0065 snapshot itself — the constructor's eager first-header
            // probe and this listing walk now provably read the same file.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::LIST_FILES,
            )?;
            // Free-on-every-exit guard (R0070-0017).
            let _archive_guard = ReadHandleGuard(archive);

            let mut entries = Vec::new();
            let mut entry_ptr: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut index = 0;

            loop {
                // R0069-0057: route through the FFI-side classifier so
                // header-encrypted libarchive errors surface as
                // `ArchiveError::Password { .. }` instead of a generic
                // `Format` carrying an English-encrypted-file string.
                //
                // OI-0080-006: this walk used to *reject* `ARCHIVE_WARN`
                // while the integrity walk accepted it, so the same archive
                // could pass `validate_integrity()` and fail `list_files()`.
                match next_header_status(archive, &self.path, &mut entry_ptr)? {
                    HeaderStatus::Eof => break,
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(
                            crate::error::ops::LIST_FILES,
                            message,
                        ));
                    }
                }

                // R0001-0052: the format is only bid once a header has
                // been read, so ask the handle here rather than before
                // the walk.
                let ctime_is_creation = format_ctime_is_creation(archive);
                if let Some(mut entry) = parse_entry(entry_ptr, ctime_is_creation) {
                    // OI-0080-003: true streaming early abort — once we already
                    // hold `budget` entries and another header has parsed, stop
                    // before reading/skipping the rest so libarchive never
                    // processes past the budget-th record.
                    if let Some(budget) = budget
                        && entries.len() >= budget
                    {
                        return Err(crate::security::too_many_entries_parsed(budget));
                    }

                    // Raw format (standalone .gz/.bz2/.xz) returns "data" as the
                    // entry name. Replace with the archive filename sans compression
                    // extension for a meaningful path.
                    let resolved =
                        raw_format_name(&entry.path, self.naming_path(), self.raw_format_bid);
                    if let std::borrow::Cow::Owned(s) = resolved {
                        entry.path = s;
                        // R0076-0041 / AD 0064: `path` is now the *lossy*
                        // rendering of the archive's file stem, but
                        // `parse_entry` saw only the ASCII `"data"`
                        // pseudo-name and so left `raw_path` as `None` —
                        // which asserts `path` is byte-exact. Record the
                        // stem's own bytes so the "match on `raw_path`, act
                        // on `id`" route works for a non-UTF-8-named `.gz`
                        // / `.xz` too. No-op (helper returns `None`) when
                        // the stem is valid UTF-8, which is the norm.
                        if let Some(raw) = raw_pseudo_entry_raw_name(&self.path) {
                            entry.raw_path = Some(raw);
                        }
                    }

                    // Metadata-only — skip payload unconditionally.
                    // R0075-0020: surface skip failures the same way
                    // as header-read failures. A torn payload stream
                    // discovered while skipping would otherwise let
                    // `list_files` succeed on a structurally broken
                    // archive.
                    checked_data_skip(archive)?;

                    entry.id = index;
                    entries.push(entry);
                    index += 1;
                } else {
                    checked_data_skip(archive)?;
                }
            }

            Ok(entries)
        }
    }

    /// Extract all files to destination
    pub fn extract_all(
        &self,
        dest_path: &Path,
        progress: Option<&mut Box<dyn ProgressCallback>>,
    ) -> Result<Vec<ArchiveWarning>> {
        self.extract_all_with_options(dest_path, progress, true, true, true, None, None, None)
    }

    /// Extract all files with options. When `selection` is `Some`, only entries
    /// whose positional index (matching `list_files()` order) is in the set are
    /// materialized; non-selected entries advance via `archive_read_data_skip`
    /// so the archive is traversed once per AD 0029.
    ///
    /// `max_file_size = Some(n)` (R0073-0004) is the absolute per-entry
    /// ceiling enforced inside the libarchive copy loop. The shared
    /// safety gate lets unknown-size entries through with the contract
    /// that the backend stream enforces limits as bytes arrive; this
    /// parameter is how the libarchive disk path honours that contract
    /// when [`entry_declared_size`] reports an undeclared size.
    ///
    /// Symlinks, hard links, and (R0001-0001) special filesystem nodes
    /// — FIFOs, sockets, character and block devices — are skipped
    /// rather than materialized; only regular files and directories are
    /// written to the destination. Every skip is reported in the
    /// returned warnings: links through
    /// [`ArchiveWarning::SkippedSymlink`] /
    /// [`ArchiveWarning::SkippedHardLink`], special nodes through
    /// [`ArchiveWarning::SkippedUnsupportedEntry`] carrying the precise
    /// [`crate::error::UnsupportedEntryKind`] (DCR-010).
    ///
    /// `max_total_size = Some(n)` (R0075-0010) caps the cumulative
    /// decoded byte count across every entry written to disk. The
    /// preflight gate sums declared sizes only, so unknown-size
    /// entries (TAR family, ISO, raw gz/bz2/xz) bypass the upfront
    /// cumulative check. This runtime counter closes that gap by
    /// aborting the extract loop once the actual decoded total
    /// exceeds the supplied cap.
    #[allow(clippy::too_many_arguments)] // R0075-0010 added max_total_size on top of the existing 8-arg API; collapsing into an options struct would just add ceremony
    pub fn extract_all_with_options(
        &self,
        dest_path: &Path,
        mut progress: Option<&mut Box<dyn ProgressCallback>>,
        overwrite: bool,
        preserve_permissions: bool,
        preserve_times: bool,
        selection: Option<&std::collections::HashSet<usize>>,
        max_file_size: Option<u64>,
        max_total_size: Option<u64>,
    ) -> Result<Vec<ArchiveWarning>> {
        let mut warnings: Vec<ArchiveWarning> = Vec::new();

        // R0080-0009 / R0080-0016: pin the AD 0065 cached listing — the
        // exact snapshot the safety gate validated — and thread it into
        // the bulk walk below. The walk re-opens `self.path` fresh, so
        // without this the preflight (path / conflict / budget checks)
        // and the extraction could inspect different archive contents
        // after an on-disk swap. Every consumed positional index's
        // pathname is cross-checked against this listing (extending the
        // OI-0076-002 single-entry drift guard) and the visited count is
        // reconciled with the listing length at EOF.
        let listing = self.list_files_metadata_only()?;

        // Calculate total size for progress tracking (selected entries
        // only when filtering). The denominator sums only declared
        // (`Some`) sizes, so the progress numerator below only counts
        // decoded bytes for entries that carried a declared size — the
        // two must stay consistent (R0080-0065).
        //
        // R0001-0055: restrict it further to `EntryType::File`. The walk
        // below skips symlinks, hard links, and (R0001-0001) special
        // nodes, so their declared sizes never produce matching decoded
        // bytes and a fully successful extraction finished short of the
        // denominator. `parse_entry` classifies exactly the entries this
        // loop materializes as `File` (hard links become `HardLink`),
        // which keeps the two sides on the same basis. Directory entries
        // declare zero bytes, so dropping them changes no total.
        let total_bytes: u64 = if progress.is_some() {
            listing
                .iter()
                .enumerate()
                .filter(|(idx, _)| match selection {
                    Some(sel) => sel.contains(idx),
                    None => true,
                })
                .filter(|(_, e)| e.entry_type == EntryType::File)
                .filter_map(|(_, e)| e.size)
                .fold(0u64, u64::saturating_add)
        } else {
            0
        };

        let c_path = path_to_cstring_checked(&self.path)?;

        // Canonicalize the destination once — every entry's sanitize
        // pass compares against the same stable base.
        let canonical_dest = crate::security::canonicalize_dest_base(dest_path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open. The bulk walk is
            // cross-checked against the listing the safety gate validated,
            // so it is only sound against the file that listing came from.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::EXTRACT_ALL,
            )?;
            // Free-on-every-exit guards (R0070-0017): reverse drop order
            // frees the disk writer before the read handle, matching the
            // manual free order the error ladders used to maintain.
            let _archive_guard = ReadHandleGuard(archive);

            // Create disk writer
            let ext = archive_write_disk_new();
            if ext.is_null() {
                return Err(ArchiveError::format(None, "Failed to create disk writer"));
            }
            let ext_guard = WriteDiskGuard(ext);

            let flags = extract_flags(overwrite, preserve_permissions, preserve_times);

            // R0076-0027: surface disk-writer option-setup failures instead of
            // silently extracting with weaker behavior than the caller asked for.
            let option_result = archive_write_disk_set_options(ext, flags);
            if option_result != ARCHIVE_OK {
                return Err(ArchiveError::format(None, get_archive_error(ext)));
            }

            // Extract all entries
            let mut entry_ptr: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut bytes_processed = 0u64;
            // R0080-0065: progress numerator, advanced only for entries
            // whose declared size fed `total_bytes`, so it can never
            // outrun the denominator. Distinct from `bytes_processed`,
            // which counts every decoded byte for the `max_total_size`
            // budget (including unknown-size entries absent from the
            // denominator).
            let mut progress_bytes = 0u64;
            let mut rate_limiter = RateLimiter::new();
            let mut entry_idx: usize = 0;

            loop {
                // Check cancellation before processing next entry
                if progress.is_some() && rate_limiter.should_call() {
                    crate::ffi::common::check_extraction_cancelled(
                        &mut progress,
                        progress_bytes.min(total_bytes),
                        total_bytes,
                        crate::error::ops::EXTRACT_ALL,
                    )?;
                }

                // OI-0080-006: accepts `ARCHIVE_WARN` like every other read
                // walk, and keeps the text rather than discarding it.
                match next_header_status(archive, &self.path, &mut entry_ptr)? {
                    HeaderStatus::Eof => break,
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        warnings.push(libarchive_advisory(crate::error::ops::EXTRACT_ALL, message));
                    }
                }

                // R0079-0022: skip — without consuming a positional
                // index — exactly the entries the listing walk skips
                // (`parse_entry` returns `None` for a NULL entry
                // pointer or NULL pathname), so the positional indices
                // below stay bijective with `list_files()` ids. This
                // also stops a NULL-pathname entry from falling
                // through to `archive_write_header` unsanitized. Later
                // per-entry code relies on this guard for non-null
                // `entry_ptr` / pathname.
                if entry_ptr.is_null() || archive_entry_pathname(entry_ptr).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }

                // Selection filter: skip entries whose positional index is
                // not in the set. Applied before link checks so non-selected
                // links are silently advanced (no warning) — FR-022 warnings
                // are only for entries that were actually targeted.
                let current_idx = entry_idx;
                entry_idx += 1;

                // R0080-0009 / R0080-0016 drift guard: every consumed
                // positional index must still name the entry the cached
                // listing (and therefore the safety gate) validated. Runs
                // before the selection and link filters so a swapped or
                // grown archive is refused even for indices this call
                // would otherwise skip. Scoped so the borrowed name drops
                // before any `archive_entry_set_pathname` below. Mirrors
                // the OI-0076-002 single-entry guard.
                {
                    let expected = match listing.get(current_idx) {
                        Some(e) => e.path.as_str(),
                        // More live entries than the validated listing —
                        // the archive grew on disk after listing.
                        None => {
                            return Err(listing_drift_extra(current_idx, listing.len()));
                        }
                    };
                    let raw_name =
                        CStr::from_ptr(archive_entry_pathname(entry_ptr)).to_string_lossy();
                    let walked_name =
                        raw_format_name(&raw_name, self.naming_path(), self.raw_format_bid);
                    if walked_name.as_ref() != expected {
                        return Err(listing_drift_mismatch(current_idx, expected, &walked_name));
                    }
                }

                if let Some(sel) = selection
                    && !sel.contains(&current_idx)
                {
                    checked_data_skip(archive)?;
                    continue;
                }

                // Skip symlinks and hard links for security (FR-022)
                // Symlinks and hard links can be used for path traversal attacks
                let entry_filetype = archive_entry_filetype(entry_ptr) & AE_IFMT;
                if entry_filetype == AE_IFLNK {
                    let path = entry_pathname_string(entry_ptr);
                    let symlink_ptr = archive_entry_symlink(entry_ptr);
                    let target = if symlink_ptr.is_null() {
                        None
                    } else {
                        Some(CStr::from_ptr(symlink_ptr).to_string_lossy().into_owned())
                    };
                    warnings.push(ArchiveWarning::SkippedSymlink { path, target });
                    checked_data_skip(archive)?;
                    continue;
                }
                // Hard links are detected by archive_entry_hardlink() returning non-NULL
                let hardlink_ptr = archive_entry_hardlink(entry_ptr);
                if !hardlink_ptr.is_null() {
                    let path = entry_pathname_string(entry_ptr);
                    warnings.push(ArchiveWarning::SkippedHardLink { path });
                    checked_data_skip(archive)?;
                    continue;
                }

                // R0001-0001: only regular files and directories may be
                // materialized. Everything else — FIFOs, sockets,
                // character and block devices — reached
                // `archive_write_header` / `archive_write_disk` before
                // this guard, so a crafted archive could ask the
                // extraction backend to create special filesystem nodes
                // inside the destination. Skip them here, before any
                // destination or staging setup, rather than aborting the
                // whole extraction, so one hostile entry cannot deny
                // extraction of the rest — the same treatment the ZIP
                // backend gives `EntryType::Other` (R0081-0077).
                if entry_filetype != AE_IFREG && entry_filetype != AE_IFDIR {
                    // DCR-010: the skip is reported, not silent. A
                    // caller auditing what never reached disk gets the
                    // precise kind (FIFO / socket / character or block
                    // device) instead of an unexplained absence, and
                    // never gets a *link* warning for a device node.
                    // Links are already handled above, so only
                    // special / unclassifiable kinds arrive here; a
                    // filetype with no format bits at all carries no
                    // kind information, so it is reported as `Other`
                    // rather than dropped.
                    let path = entry_pathname_string(entry_ptr);
                    let kind = crate::error::UnsupportedEntryKind::from_unix_mode(u32::from(
                        entry_filetype,
                    ))
                    .unwrap_or(crate::error::UnsupportedEntryKind::Other);
                    warnings.push(ArchiveWarning::skipped_unsupported_entry(path, kind));
                    checked_data_skip(archive)?;
                    continue;
                }

                // Resolve the final destination for this entry and,
                // for regular file entries, prepare an atomic staging
                // sibling (R0075-0019). Directory entries are
                // materialised in place because (a) libarchive needs
                // to see the directory at its real path so subsequent
                // entries within it land correctly, and (b) directory
                // creation has no partial-payload concern. Symlink /
                // hardlink entries were already skipped above.
                //
                // Staging strategy for files:
                //   1. Pre-check destination existence in `!overwrite`
                //      mode and fail loudly before any libarchive
                //      header allocation.
                //   2. Build a unique sibling tempfile path
                //      (e.g. `dest.bin.ua-stage.XXXXXX`).
                //   3. Hand the tempfile path to libarchive via
                //      `archive_entry_set_pathname` so write_header /
                //      copy_data / finish_entry land bytes and
                //      metadata at the staging path, not the final
                //      one.
                //   4. After `archive_write_finish_entry` succeeds,
                //      atomically rename staging → final via
                //      `rename_with_overwrite`.
                //   5. On any failure, remove the staging file so the
                //      destination tree never sees a half-written
                //      file.
                let stage_atomically = entry_filetype == AE_IFREG;
                // Pathname is non-null per the R0079-0022 guard above.
                let raw_name = CStr::from_ptr(archive_entry_pathname(entry_ptr)).to_string_lossy();
                let pathname = raw_format_name(&raw_name, self.naming_path(), self.raw_format_bid);
                let entry_archive_path = pathname.as_ref().to_string();
                let resolved = crate::security::sanitize_entry_path_with_base(
                    pathname.as_ref(),
                    dest_path,
                    &canonical_dest,
                )?;

                let mut staged_path: Option<std::path::PathBuf> = None;
                // Keeps the pathname bytes alive for libarchive's
                // duration on this entry (dropped at iteration end).
                let _entry_path_cstring: CString;
                if stage_atomically {
                    // R0075-0019: refuse pre-existing files in
                    // `!overwrite` mode before staging — this
                    // keeps the contract identical to the
                    // ZIP/7z extract paths and prevents a
                    // doomed-to-rename-fail copy from running
                    // to completion before being rolled back.
                    if !overwrite && resolved.exists() {
                        return Err(ArchiveError::operation_blocked(
                            crate::error::ops::EXTRACT_ALL,
                            format!(
                                "Destination file already exists: '{}' (archive entry: '{}')",
                                resolved.display(),
                                entry_archive_path
                            ),
                        ));
                    }

                    // Ensure parent directory exists so the
                    // staging file's `open()` does not fail
                    // when an entry lives below directories
                    // that libarchive would normally create.
                    if let Some(parent) = resolved.parent() {
                        // R0076-0005: create *and* re-verify containment.
                        crate::security::create_parent_dirs_verified(
                            parent,
                            &canonical_dest,
                            &entry_archive_path,
                        )?;
                    }

                    let stage = build_staging_path(&resolved)?;
                    // AD 0064 / R0076-0039: this CString *is* the
                    // filesystem destination libarchive writes to, so it
                    // must carry the destination's raw bytes.
                    // `to_string_lossy` substituted U+FFFD for every
                    // non-UTF-8 byte in `dest_path`, so libarchive built a
                    // second, replacement-char directory tree and the
                    // raw-byte rename below then failed with ENOENT.
                    // Windows still takes the lossy fallback inside
                    // `path_to_cstring` (OI-0065-001).
                    let stage_cstr = path_to_cstring_checked(&stage)?;
                    archive_entry_set_pathname(entry_ptr, stage_cstr.as_ptr());
                    staged_path = Some(stage);
                    _entry_path_cstring = stage_cstr;
                } else {
                    let final_cstr = path_to_cstring_checked(&resolved)?;
                    archive_entry_set_pathname(entry_ptr, final_cstr.as_ptr());
                    _entry_path_cstring = final_cstr;
                }

                // Helper: remove a partial staging file. Used on every
                // error path below to keep the destination tree clean.
                let cleanup_staging = |staged: &Option<std::path::PathBuf>| {
                    if let Some(p) = staged {
                        let _ = std::fs::remove_file(p);
                    }
                };

                // Write header
                let r = archive_write_header(ext, entry_ptr);
                if r != ARCHIVE_OK {
                    let error_msg = get_archive_error(ext);
                    cleanup_staging(&staged_path);
                    return Err(ArchiveError::format(None, error_msg));
                }

                // R0073-0004: pick the per-entry ceiling — declared
                // size when libarchive surfaces one, otherwise the
                // caller's `max_file_size` fallback. A healthy archive
                // never trips this; unknown-size or misdeclared entries
                // are stopped before `archive_write_data_block` writes
                // past the ceiling.
                // R0001-0014: `entry_declared_size` uses the `_is_set`
                // probe, so a format that never declared a size is
                // `None` (caller fallback) instead of a zero-byte
                // ceiling that every payload byte would overrun.
                let declared = entry_declared_size(entry_ptr);
                let entry_byte_cap = declared.or(max_file_size);

                // R0080-0013: fold the remaining archive-wide budget into
                // the per-entry ceiling so an unknown-size or misdeclared
                // entry cannot consume up to the full per-file ceiling
                // when only a few bytes of the cumulative `max_total_size`
                // budget remain. copy_data then fails before writing the
                // first byte past the tighter of the two limits; the
                // post-entry accounting below still catches the exact-fit
                // boundary.
                let effective_cap = match (
                    entry_byte_cap,
                    max_total_size.map(|cap| cap.saturating_sub(bytes_processed)),
                ) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };

                // R0080-0014: hand copy_data the extent the last data block
                // should reach, so a clean short decode (a decoder that ends
                // before its authoritative size installs a truncated file) is
                // rejected. R0002-0004: for a sparse entry that extent is the
                // end of its sparse map, not its declared size — the declared
                // size counts holes, and libarchive reports no block at all
                // for a hole.
                let expected_data_end = entry_sparse_data_end(entry_ptr).or(declared);

                // R0080-0015: thread a rate-limited cancellation hook into
                // copy_data's block loop so a Break vote aborts inside a
                // large entry instead of waiting for the next header.
                // Known-size entries advance the progress numerator by the
                // in-entry byte count; unknown-size entries (absent from
                // the declared-size denominator, R0080-0065) report only
                // the stable prior total, so the numerator stays monotonic
                // and never exceeds `total_bytes`.
                let known_size = declared.is_some();
                let progress_before = progress_bytes;
                let mut cancel_hook = |bytes_in_entry: u64| -> std::ops::ControlFlow<()> {
                    match progress.as_mut() {
                        Some(cb) => {
                            let numerator = if known_size {
                                progress_before
                                    .saturating_add(bytes_in_entry)
                                    .min(total_bytes)
                            } else {
                                progress_before.min(total_bytes)
                            };
                            cb.on_progress(numerator, Some(total_bytes))
                        }
                        None => std::ops::ControlFlow::Continue(()),
                    }
                };

                // Copy data — the guards free both handles on any
                // failure (R0070-0017); only the staging file needs
                // explicit cleanup.
                let actual_bytes = match copy_data(
                    archive,
                    ext,
                    &entry_archive_path,
                    effective_cap,
                    crate::error::ops::EXTRACT_ALL,
                    expected_data_end,
                    Some(&mut cancel_hook),
                ) {
                    Ok(n) => n,
                    Err(e) => {
                        cleanup_staging(&staged_path);
                        return Err(e);
                    }
                };

                // R0075-0010: track actual decoded bytes (not the
                // declared size, which can be 0 for unknown-size
                // streams). This cumulative counter feeds the optional
                // `max_total_size` budget below.
                bytes_processed = bytes_processed.saturating_add(actual_bytes);
                if let Some(total_cap) = max_total_size
                    && bytes_processed > total_cap
                {
                    cleanup_staging(&staged_path);
                    return Err(ArchiveError::operation_blocked(
                        crate::error::ops::EXTRACT_ALL,
                        format!(
                            "Cumulative decoded payload exceeded the configured archive total of {} bytes after entry '{}'",
                            total_cap, entry_archive_path
                        ),
                    ));
                }

                // R0080-0065: advance the progress numerator only for
                // entries whose declared size fed the denominator, so the
                // numerator and denominator stay consistent.
                if known_size {
                    progress_bytes = progress_bytes.saturating_add(actual_bytes);
                }

                // Finish entry
                let finish_result = archive_write_finish_entry(ext);
                if finish_result != ARCHIVE_OK {
                    let error_msg = get_archive_error(ext);
                    cleanup_staging(&staged_path);
                    return Err(ArchiveError::format(None, error_msg));
                }

                // R0075-0019: rename staging → final after all
                // libarchive bookkeeping has succeeded. The install
                // matches ZIP/7z semantics: `overwrite = true`
                // replaces atomically, `overwrite = false` commits
                // through the atomic noclobber primitive so the
                // pre-check race window cannot clobber a file that
                // appeared mid-extract (R0079-0016).
                if let Some(stage) = staged_path.as_ref()
                    && let Err(e) = install_staged_file(
                        stage.as_path(),
                        resolved.as_path(),
                        overwrite,
                        crate::error::ops::EXTRACT_ALL,
                        &entry_archive_path,
                    )
                {
                    cleanup_staging(&staged_path);
                    return Err(e);
                }
            }

            // R0080-0016 cardinality guard: the fresh walk must have
            // consumed exactly as many positional indices as the
            // validated listing holds. Fewer live entries means the
            // archive was truncated or rewritten after listing — refuse
            // rather than report a short extraction as success. (The
            // "more entries" case is caught eagerly inside the loop.)
            if entry_idx != listing.len() {
                return Err(listing_drift_eof(entry_idx));
            }

            // Final progress update. R0080-0066 clamped the real
            // processed total to the denominator so the last callback
            // could never move backward from an over-total numerator;
            // R0001-0055 completes the pair by reporting the full
            // denominator on the success path. Now that the denominator
            // holds only the extractable regular-file payloads this walk
            // actually decodes, reaching this point means every one of
            // them was decoded, so 100% is the honest terminal state —
            // previously a skipped link or special entry left the
            // callback stuck below completion forever. Honor
            // cancellation here too so a Break at the end surfaces
            // consistently with the pre-entry callback path (R0070-0034).
            crate::ffi::common::check_extraction_cancelled(
                &mut progress,
                total_bytes,
                total_bytes,
                crate::error::ops::EXTRACT_ALL,
            )?;

            // R0002-0031: tear the disk writer down and check it. This is
            // where libarchive applies its deferred directory fixups — the
            // modes and times of extracted directories, held back until their
            // contents are complete — so a failure there is reported here and
            // nowhere else. Discarding it let an extraction that did not
            // finish applying what it promised return `Ok`.
            ext_guard.close()?;

            // Anything the earlier walks recorded on this handle — the
            // eager probe at `open`, a prior `list_files` — rides out on
            // the channel this method already has, so the common path
            // needs no new API to see it.
            warnings.append(&mut self.take_backend_warnings());
            Ok(warnings)
        }
    }

    /// Extract a single file
    pub fn extract_file(&self, file_path: &str, dest_path: &Path) -> Result<()> {
        self.extract_file_with_options(file_path, dest_path, true, true, true, None)
    }

    /// `max_file_size = Some(n)` (R0073-0004) is the absolute per-entry
    /// ceiling enforced inside the libarchive copy loop — see
    /// [`Self::extract_all_with_options`] for the contract.
    pub fn extract_file_with_options(
        &self,
        file_path: &str,
        dest_path: &Path,
        overwrite: bool,
        preserve_permissions: bool,
        preserve_times: bool,
        max_file_size: Option<u64>,
    ) -> Result<()> {
        // OI-0076-002: resolve through the shared single-entry gate
        // first — existence, uniqueness, and link/directory policy live
        // in validate_single_entry (the former in-method AE_IFLNK /
        // hardlink rejections are deleted; directory/special entries
        // now error at the gate, closing R0076-0036's missing dir/Other
        // rejection).
        let entries = self.list_files_metadata_only()?;
        let target = crate::security::validate_single_entry(
            &entries,
            file_path,
            crate::error::ops::EXTRACT_FILE,
        )?;
        let target_id = target.id();
        let validated_path = target.path().to_string();

        let c_path = path_to_cstring_checked(&self.path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open. The walk seeks by the
            // stable listing id the gate resolved, so it trusts the listing
            // for the target index.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::EXTRACT_FILE,
            )?;
            // Free-on-every-exit guard (R0070-0018).
            let _archive_guard = ReadHandleGuard(archive);

            let mut entry_ptr: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut entry_idx: usize = 0;

            loop {
                // OI-0080-006: accepts `ARCHIVE_WARN` like every other read
                // walk, and keeps the text rather than discarding it.
                match next_header_status(archive, &self.path, &mut entry_ptr)? {
                    HeaderStatus::Eof => return Err(listing_drift_eof(target_id)),
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(
                            crate::error::ops::EXTRACT_FILE,
                            message,
                        ));
                    }
                }

                // R0079-0022: skip — without consuming a positional
                // index — exactly the headers the listing walk skips
                // (`parse_entry` returns `None` for a NULL entry pointer
                // or NULL pathname), so `entry_idx` stays bijective with
                // `list_files_metadata_only` ids.
                if entry_ptr.is_null() || archive_entry_pathname(entry_ptr).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }

                let current_idx = entry_idx;
                entry_idx += 1;
                if current_idx != target_id {
                    checked_data_skip(archive)?;
                    continue;
                }

                // OI-0076-002 drift guard. Scoped so the borrowed name
                // drops before `archive_entry_set_pathname` repoints the
                // entry's pathname buffer below.
                {
                    let raw_name =
                        CStr::from_ptr(archive_entry_pathname(entry_ptr)).to_string_lossy();
                    let walked_name =
                        raw_format_name(&raw_name, self.naming_path(), self.raw_format_bid);
                    if walked_name.as_ref() != validated_path {
                        return Err(listing_drift_mismatch(
                            current_idx,
                            &validated_path,
                            &walked_name,
                        ));
                    }
                }

                // Create disk writer
                let ext = archive_write_disk_new();
                if ext.is_null() {
                    return Err(ArchiveError::format(None, "Failed to create disk writer"));
                }
                let ext_guard = WriteDiskGuard(ext);

                let flags = extract_flags(overwrite, preserve_permissions, preserve_times);
                // R0076-0028: same return-code check as extract-all.
                let option_result = archive_write_disk_set_options(ext, flags);
                if option_result != ARCHIVE_OK {
                    return Err(ArchiveError::format(None, get_archive_error(ext)));
                }

                // Resolve the destination (with path
                // traversal protection) from the validated
                // listing path (R0076-0050).
                let full_path = sanitize_entry_path(&validated_path, dest_path)?;

                // R0076-0035: stage to a sibling tempfile and
                // rename on success, matching the extract-all
                // path, so a copy_data / header / finish failure
                // can never leave a partial file at the caller's
                // destination. Previously the sanitized final
                // path was written in place, so a mid-copy error
                // left a truncated file behind.
                //
                // Honor `!overwrite` before staging (same as
                // extract-all) so a doomed-to-rename-fail copy
                // doesn't run to completion first.
                if !overwrite && full_path.exists() {
                    return Err(ArchiveError::operation_blocked(
                        crate::error::ops::EXTRACT_FILE,
                        format!(
                            "Destination file already exists: '{}' (archive entry: '{}')",
                            full_path.display(),
                            validated_path
                        ),
                    ));
                }

                // Ensure the parent directory exists so the
                // staging file's open() succeeds for entries
                // under directories libarchive would otherwise
                // create itself.
                if let Some(parent) = full_path.parent() {
                    // R0076-0005: create *and* re-verify containment.
                    let canonical_dest = crate::security::canonicalize_dest_base(dest_path)?;
                    crate::security::create_parent_dirs_verified(
                        parent,
                        &canonical_dest,
                        &validated_path,
                    )?;
                }

                let stage = build_staging_path(&full_path)?;
                // AD 0064 / R0076-0040: same destination-fidelity rule as
                // the extract-all path — the CString handed to
                // `archive_entry_set_pathname` is where libarchive puts
                // the bytes, so it must be the destination's raw bytes,
                // not a lossy rendering of them. The staging cleanup on
                // the NUL-rejection arm is preserved. Windows still takes
                // the lossy fallback inside `path_to_cstring`
                // (OI-0065-001).
                let stage_cstr = match path_to_cstring_checked(&stage) {
                    Ok(cstr) => cstr,
                    Err(e) => {
                        let _ = std::fs::remove_file(&stage);
                        return Err(e);
                    }
                };

                archive_entry_set_pathname(entry_ptr, stage_cstr.as_ptr());

                // Write header
                let header_result = archive_write_header(ext, entry_ptr);
                if header_result != ARCHIVE_OK {
                    let error_msg = get_archive_error(ext);
                    let _ = std::fs::remove_file(&stage);
                    return Err(ArchiveError::format(None, error_msg));
                }

                // R0073-0004: same per-entry ceiling rule as
                // the multi-entry path — declared size when
                // libarchive surfaces one, caller's
                // `max_file_size` otherwise. R0001-0014: the shared
                // `_is_set`-aware read, so an undeclared size falls back
                // to the caller cap instead of a zero-byte ceiling.
                let declared = entry_declared_size(entry_ptr);
                let entry_byte_cap = declared.or(max_file_size);

                // R0080-0014 / R0002-0004: mirrors the extract-all guard —
                // the sparse map's end where there is one, the declared size
                // otherwise. No archive-wide budget or cancellation surface
                // here, so `max_bytes` stays the per-entry cap and the
                // cancellation hook is `None`.
                let expected_data_end = entry_sparse_data_end(entry_ptr).or(declared);

                // Copy data — clean up the staging file on any
                // failure (the guards free both handles;
                // R0070-0018 + R0076-0035 partial-file cleanup).
                if let Err(e) = copy_data(
                    archive,
                    ext,
                    &validated_path,
                    entry_byte_cap,
                    crate::error::ops::EXTRACT_FILE,
                    expected_data_end,
                    None,
                ) {
                    let _ = std::fs::remove_file(&stage);
                    return Err(e);
                }

                // Finish
                let finish_result = archive_write_finish_entry(ext);
                if finish_result != ARCHIVE_OK {
                    let error_msg = get_archive_error(ext);
                    let _ = std::fs::remove_file(&stage);
                    return Err(ArchiveError::format(None, error_msg));
                }
                // Close the disk writer before installing, matching the free
                // order the manual ladder maintained. R0002-0031: checked, so
                // a deferred-fixup failure reported only at teardown cannot
                // pass for a successful extraction.
                if let Err(e) = ext_guard.close() {
                    let _ = std::fs::remove_file(&stage);
                    return Err(e);
                }

                // R0076-0035: install atomically now that every
                // libarchive bookkeeping step has succeeded,
                // matching ZIP/7z semantics: overwrite
                // replaces atomically; `!overwrite` commits
                // through the atomic noclobber primitive so the
                // pre-check race window cannot clobber a file
                // that appeared mid-extract (R0079-0016).
                if let Err(e) = install_staged_file(
                    stage.as_path(),
                    full_path.as_path(),
                    overwrite,
                    crate::error::ops::EXTRACT_FILE,
                    &validated_path,
                ) {
                    let _ = std::fs::remove_file(&stage);
                    return Err(e);
                }
                return Ok(());
            }
        }
    }

    /// Extract to memory using direct in-memory extraction (no temp files)
    pub fn extract_to_memory(&self, file_path: &str) -> Result<Vec<u8>> {
        self.extract_to_memory_with_max_bytes(file_path, None)
    }

    /// Extract to memory with an explicit per-entry byte cap.
    ///
    /// `max_bytes`:
    /// - `None` — keep the legacy behavior: a known-size entry caps at
    ///   the declared size + 1 byte; an unknown-size entry caps at
    ///   the internal `MAX_UNKNOWN_MEMORY_EXTRACT` (4 GiB) safety
    ///   ceiling.
    /// - `Some(cap)` — apply `cap` as a hard ceiling regardless of the
    ///   declared size (R0075-0017). Catches the case where a caller
    ///   supplies a tighter `ExtractionLimits::max_file_size` than the
    ///   entry's declared size, AND the case where libarchive returns
    ///   an unknown declared size and the legacy 4 GiB fallback is
    ///   stricter than the caller wants.
    pub fn extract_to_memory_with_max_bytes(
        &self,
        file_path: &str,
        max_bytes: Option<u64>,
    ) -> Result<Vec<u8>> {
        // OI-0076-002: resolve through the shared single-entry gate
        // first — existence, uniqueness, and link/directory policy live
        // in validate_single_entry (closes R0076-0037's missing kind
        // check for memory extraction).
        let entries = self.list_files_metadata_only()?;
        let target = crate::security::validate_single_entry(
            &entries,
            file_path,
            crate::error::ops::EXTRACT_TO_MEMORY,
        )?;
        let target_id = target.id();
        let validated_path = target.path().to_string();

        let c_path = path_to_cstring_checked(&self.path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open. The walk seeks by the
            // stable listing id the gate resolved, so it trusts the listing
            // for the target index.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::EXTRACT_TO_MEMORY,
            )?;
            // Free-on-every-exit guard (R0070-0017).
            let _archive_guard = ReadHandleGuard(archive);

            let mut entry: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut entry_idx: usize = 0;

            loop {
                match next_header_status(archive, &self.path, &mut entry)? {
                    HeaderStatus::Eof => return Err(listing_drift_eof(target_id)),
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(
                            crate::error::ops::EXTRACT_TO_MEMORY,
                            message,
                        ));
                    }
                }

                // R0079-0022: skip — without consuming a positional
                // index — exactly the headers the listing walk skips
                // (`parse_entry` returns `None` for a NULL entry pointer
                // or NULL pathname), so `entry_idx` stays bijective with
                // `list_files_metadata_only` ids.
                if entry.is_null() || archive_entry_pathname(entry).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }

                let current_idx = entry_idx;
                entry_idx += 1;
                if current_idx != target_id {
                    checked_data_skip(archive)?;
                    continue;
                }

                // OI-0076-002 drift guard.
                {
                    let entry_name_raw =
                        CStr::from_ptr(archive_entry_pathname(entry)).to_string_lossy();
                    let entry_name =
                        raw_format_name(&entry_name_raw, self.naming_path(), self.raw_format_bid);
                    if entry_name.as_ref() != validated_path {
                        return Err(listing_drift_mismatch(
                            current_idx,
                            &validated_path,
                            &entry_name,
                        ));
                    }
                }
                // Read data blocks directly into memory.
                //
                // R0081-0052: `archive_entry_size()` returns 0 both for a
                // genuinely empty entry and for one whose size the format
                // never declared, so a known-zero entry must keep
                // `Some(0)` — the declared-size contract below then
                // rejects any byte an empty entry produces — and only a
                // truly unset size falls back to the safety cap.
                // R0001-0014: that `_is_set` probe now lives in the
                // shared `entry_declared_size` helper, which the listing
                // and disk paths route through too.
                let size_usize = match entry_declared_size(entry) {
                    Some(declared) => match usize::try_from(declared) {
                        Ok(s) => Some(s),
                        Err(_) => {
                            return Err(ArchiveError::operation_blocked(
                                crate::error::ops::EXTRACT_TO_MEMORY,
                                format!("Entry too large for memory: {} bytes", declared),
                            ));
                        }
                    },
                    None => None,
                };

                let mut buffer = Vec::new();
                if let Some(size) = size_usize
                    && buffer.try_reserve(size).is_err()
                {
                    return Err(ArchiveError::operation_blocked(
                        crate::error::ops::EXTRACT_TO_MEMORY,
                        format!("Failed to allocate {} bytes", size),
                    ));
                }

                let mut buff: *const c_void = std::ptr::null();
                let mut size: usize = 0;
                let mut offset: c_longlong = 0;

                // Cap arrival bytes so an over-producing decoder
                // is detected rather than silently filling RAM
                // (R0070-0015). When the declared size is 0 /
                // unknown — typical for libarchive's raw
                // single-file streams (`.gz`, `.bz2`, `.xz`) and
                // for some TAR/CPIO entries — fall back to a
                // conservative default cap so a hostile archive
                // cannot grow the buffer until the process is
                // killed (R0071-0004). 4 GiB is generous enough
                // that legitimate single-entry memory extraction
                // succeeds and small enough to refuse the
                // open-ended decompression bomb.
                //
                // R0075-0017: if the caller supplied `max_bytes`,
                // honour the tighter of (caller cap, declared
                // size, fallback cap). This closes the gap where
                // an unknown-size entry would silently expand to
                // the 4 GiB fallback even when the caller's
                // `ExtractionLimits::max_file_size` was much
                // smaller.
                const MAX_UNKNOWN_MEMORY_EXTRACT: u64 = 4 * 1024 * 1024 * 1024; // 4 GiB
                // R0081-0057: keep the archive's own declared ceiling and
                // the caller's policy ceiling distinct so a cap breach is
                // attributed to the right party. `declared_ceiling` is the
                // format's contract (present only for a size-declared
                // entry); the effective `cap` folds in the tighter of the
                // caller's `max_bytes` and the unknown-size fallback.
                let declared_ceiling: Option<u64> = size_usize.map(|s| s as u64);
                let baseline_cap = declared_ceiling.unwrap_or(MAX_UNKNOWN_MEMORY_EXTRACT);
                let cap = match max_bytes {
                    Some(caller_cap) => baseline_cap.min(caller_cap),
                    None => baseline_cap,
                };

                loop {
                    let r = archive_read_data_block(archive, &mut buff, &mut size, &mut offset);
                    if r == ARCHIVE_EOF {
                        break;
                    }
                    if r != ARCHIVE_OK {
                        return Err(ArchiveError::format(None, get_archive_error(archive)));
                    }

                    // R0081-0053: a negative block offset is corrupt
                    // metadata, not a zero offset — reject it before any
                    // accounting rather than coercing it to 0.
                    let block_offset = match u64::try_from(offset) {
                        Ok(o) => o,
                        Err(_) => {
                            return Err(ArchiveError::corruption(
                                file_path.to_string(),
                                format!(
                                    "extract_to_memory: backend reported a negative block offset ({})",
                                    offset
                                ),
                            ));
                        }
                    };

                    // R0081-0055: the supported sparse ordering is monotonic
                    // and non-overlapping — every block starts at or after
                    // the bytes assembled so far. A block whose offset is
                    // behind the current logical position would overwrite
                    // already reconstructed data; the old `saturating_sub`
                    // silently appended it at the end, corrupting the file
                    // while returning success. Reject it as corruption.
                    let assembled = buffer.len() as u64;
                    if block_offset < assembled {
                        return Err(ArchiveError::corruption(
                            file_path.to_string(),
                            format!(
                                "extract_to_memory: backend reported a backward/overlapping block (offset {} precedes {} bytes already assembled)",
                                block_offset, assembled
                            ),
                        ));
                    }

                    // R0081-0056: a positive-sized block with a null buffer
                    // contributes no bytes; accepting it as success would
                    // silently truncate an unknown-size entry. Treat it as
                    // backend corruption.
                    if size > 0 && buff.is_null() {
                        return Err(ArchiveError::corruption(
                            file_path.to_string(),
                            "extract_to_memory: backend reported a non-empty block with a null buffer"
                                .to_string(),
                        ));
                    }

                    // R0079-0023 (kept — see
                    // extract_to_memory_zero_fills_sparse_holes):
                    // `archive_read_data_block` returns only data segments
                    // plus their offset — holes (sparse GNU/pax tar entries)
                    // are the consumer's responsibility, which the disk path
                    // delegates to `archive_write_data_block`. Zero-fill the
                    // gap between the bytes assembled so far and this block's
                    // offset. Gap bytes count against `cap` exactly like
                    // payload bytes, so a hostile offset cannot grow the
                    // buffer past the ceiling.
                    //
                    // This only ever closes a hole that has data after it.
                    // A hole at the END of the entry is followed by no block
                    // at all — R0002-0004 corrected the belief that it
                    // arrived as a zero-length block at the end offset — so
                    // it is filled after the loop instead.
                    let gap = block_offset - assembled;
                    let needed = gap.saturating_add(size as u64);
                    if needed > 0 {
                        if assembled.saturating_add(needed) > cap {
                            // R0081-0057: attribute the breach to the binding
                            // ceiling. A size-declared entry that overruns its
                            // own declared size is archive corruption; a breach
                            // of the (tighter) caller cap or the unknown-size
                            // safety fallback is a policy refusal, not
                            // corruption — and it must name the real limit.
                            return Err(match declared_ceiling {
                                Some(declared) if cap >= declared => ArchiveError::corruption(
                                    file_path.to_string(),
                                    format!(
                                        "extract_to_memory: backend produced more than the declared {} bytes",
                                        declared
                                    ),
                                ),
                                Some(_) => ArchiveError::operation_blocked(
                                    crate::error::ops::EXTRACT_TO_MEMORY,
                                    format!(
                                        "extract_to_memory: output exceeds the caller-configured {} byte limit",
                                        cap
                                    ),
                                ),
                                None => ArchiveError::operation_blocked(
                                    crate::error::ops::EXTRACT_TO_MEMORY,
                                    format!(
                                        "extract_to_memory: unknown-size entry exceeds {} byte safety cap",
                                        cap
                                    ),
                                ),
                            });
                        }
                        if gap > 0 {
                            let Ok(gap_len) = usize::try_from(gap) else {
                                return Err(ArchiveError::operation_blocked(
                                    crate::error::ops::EXTRACT_TO_MEMORY,
                                    format!(
                                        "Entry too large for memory: sparse hole of {} bytes",
                                        gap
                                    ),
                                ));
                            };
                            reserve_or_refuse(&mut buffer, gap_len)?;
                            buffer.resize(buffer.len() + gap_len, 0);
                        }
                        if size > 0 {
                            reserve_or_refuse(&mut buffer, size)?;
                            // `buff` is non-null here (checked above).
                            let slice = std::slice::from_raw_parts(buff as *const u8, size);
                            buffer.extend_from_slice(slice);
                        }
                    }
                }

                // R0002-0004: a sparse entry whose last run ends before its
                // declared size ends in a hole, and no block is reported for
                // it. The bytes are real — the file contains them, and the
                // disk path materialises them because libarchive sizes the
                // file from the header — so assemble them here rather than
                // handing back a buffer shorter than the entry.
                //
                // Guarded by the sparse map, not by "the buffer came up
                // short": for a non-sparse entry a shortfall is exactly the
                // truncation R0075-0025 exists to catch, and must stay an
                // error.
                //
                // The map's end must be *reached*, not merely exist. `buffer`
                // already has its interior gaps zero-filled, so its length is
                // the logical extent the decoder got to; if that falls short
                // of the last run, the entry is short of what it promised and
                // falls through to the corruption check below. Testing only
                // `is_some()` here would zero-pad such an entry into a
                // plausible-looking buffer and return it as success, which the
                // disk path rejects — the two would disagree about the same
                // archive.
                if let Some(declared) = size_usize
                    && buffer.len() < declared
                    && entry_sparse_data_end(entry) == Some(buffer.len() as u64)
                {
                    if declared as u64 > cap {
                        return Err(ArchiveError::operation_blocked(
                            crate::error::ops::EXTRACT_TO_MEMORY,
                            format!(
                                "extract_to_memory: output exceeds the caller-configured {} byte limit",
                                cap
                            ),
                        ));
                    }
                    let fill = declared.saturating_sub(buffer.len());
                    reserve_or_refuse(&mut buffer, fill)?;
                    buffer.resize(declared, 0);
                }

                // R0075-0025: when the header declared a positive
                // size, refuse a short read so a truncated stream
                // surfaces as corruption rather than silent
                // success. Unknown-size streams (declared 0 / -1)
                // are accepted at whatever EOF the decoder
                // delivers — that is the contract for raw
                // gzip/bzip2/xz inputs.
                if let Some(declared) = size_usize
                    && buffer.len() < declared
                {
                    return Err(ArchiveError::corruption(
                        file_path.to_string(),
                        format!(
                            "extract_to_memory: backend returned {} bytes, expected {}",
                            buffer.len(),
                            declared
                        ),
                    ));
                }

                return Ok(buffer);
            }
        }
    }

    /// Get archive path (preserves raw bytes per AD 0064)
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The archive file this read handle is bound to (OI-0001-002), or
    /// `None` for a write-mode handle or one whose open-time `stat`
    /// failed.
    ///
    /// Exists so [`crate::Archive::payload_size_for_ratio`] can
    /// revalidate before the `stat` that produces the compression-ratio
    /// denominator: that stat is a by-path re-resolution the facade does
    /// on its own, outside [`Self::bound_read_handle`]'s bracket, while
    /// the numerator comes from the cached listing.
    pub(crate) fn bound_identity(&self) -> Option<FileIdentity> {
        self.identity
    }

    /// Extract a single file to a stream (Phase 2.4)
    ///
    /// Returns a StreamingExtractor that reads data directly from the archive
    /// using `archive_read_data`, without loading the entire file into memory.
    pub fn extract_to_stream(
        &self,
        file_path: &str,
    ) -> Result<crate::streaming::StreamingExtractor> {
        // OI-0076-002: resolve through the shared single-entry gate
        // first — existence, uniqueness, and link/directory policy live
        // in validate_single_entry (closes R0076-0038's missing kind
        // check for streaming). The reader then seeks by stable listing
        // id, never by name.
        let entries = self.list_files_metadata_only()?;
        let target = crate::security::validate_single_entry(
            &entries,
            file_path,
            crate::error::ops::EXTRACT_TO_STREAM,
        )?;
        let mut reader = LibarchiveStreamReader::open(
            &self.path,
            self.naming_path(),
            self.identity,
            target.id(),
            target.path(),
        )?;
        // The header seek that positioned this reader is a header read like
        // any other, so anything libarchive reported there joins this
        // handle's sink instead of dying with the local.
        for warning in reader.take_backend_warnings() {
            self.record_backend_warning(warning);
        }
        let size = reader.entry_size;
        Ok(crate::streaming::StreamingExtractor::new(
            Box::new(reader),
            size,
        ))
    }

    /// Stream a single entry by its stable listing id (ti-2a6e3153).
    ///
    /// Reuses the OI-0076-002 seek machinery
    /// ([`LibarchiveStreamReader::open`]) but takes the id and normalized
    /// path the caller already resolved instead of routing through
    /// `validate_single_entry`, whose duplicate-path rejection is exactly
    /// what the digest walk must bypass to hash each occurrence of a
    /// duplicate-path tar. The reader still performs the OI-0076-002 drift
    /// guard (it refuses a header whose id maps to a mismatched name), and
    /// derives `entry_size` identically to `extract_to_stream`. The
    /// per-entry limit checks the path-based gate would apply are the
    /// caller's responsibility (see
    /// `ValidatedSource::extract_to_stream_by_id`).
    pub(crate) fn extract_to_stream_by_listing_id(
        &self,
        id: usize,
        validated_path: &str,
    ) -> Result<crate::streaming::StreamingExtractor> {
        let mut reader = LibarchiveStreamReader::open(
            &self.path,
            self.naming_path(),
            self.identity,
            id,
            validated_path,
        )?;
        for warning in reader.take_backend_warnings() {
            self.record_backend_warning(warning);
        }
        let size = reader.entry_size;
        Ok(crate::streaming::StreamingExtractor::new(
            Box::new(reader),
            size,
        ))
    }

    /// Push the entry's decoded payload into `sink` without buffering it
    /// (DEF-004).
    ///
    /// This backend already streams — `LibarchiveStreamReader` reads straight
    /// out of `archive_read_data` — so this is a thin copy loop rather than
    /// new capability. It exists so every backend answers the same question
    /// the same way, which is the point of the trait method: a caller asking
    /// "give me this payload without materialising it" should not have to know
    /// which backend it is talking to.
    pub(crate) fn stream_payload_to_sink_by_listing_id(
        &self,
        id: usize,
        validated_path: &str,
        sink: &mut crate::backend::PayloadChunkSink<'_>,
    ) -> Result<u64> {
        let mut reader = LibarchiveStreamReader::open(
            &self.path,
            self.naming_path(),
            self.identity,
            id,
            validated_path,
        )?;
        for warning in reader.take_backend_warnings() {
            self.record_backend_warning(warning);
        }
        let mut buf = [0u8; 64 * 1024];
        let mut total = 0u64;
        loop {
            let read = std::io::Read::read(&mut reader, &mut buf).map_err(|e| {
                ArchiveError::io(crate::error::ops::EXTRACT_TO_STREAM, self.path.clone(), e)
            })?;
            if read == 0 {
                break;
            }
            sink(&buf[..read])?;
            total += read as u64;
        }
        Ok(total)
    }

    /// Resolve every target's payload in ONE traversal of the archive
    /// (OI-0001-009 / ticgit `82bf8fd4`).
    ///
    /// [`Self::extract_to_stream_by_listing_id`] opens a fresh handle and
    /// re-walks from the first header for every entry, so the digest of a
    /// CRC-less archive re-decoded the whole stream once per member —
    /// quadratic, and on a compressed TAR it re-ran the decompressor from
    /// byte zero each time. This method opens one handle, walks the
    /// headers once in ascending id order, and hands each target a reader
    /// borrowed from that handle.
    ///
    /// **What is preserved verbatim from the per-entry path.** The
    /// positional index is advanced by exactly the same rule
    /// ([`parse_entry`]-invisible headers — NULL entry pointer or NULL
    /// pathname — are skipped *without* consuming an index, R0079-0022),
    /// so `id` keeps meaning the same thing it means in
    /// `list_files_metadata_only`. The OI-0076-002 drift guard still fires
    /// on a name mismatch. Resolution stays keyed on the id: the
    /// `validated_path` is compared, never searched for, so a
    /// duplicate-path tar's two occurrences remain two distinct targets.
    ///
    /// **What is deliberately NOT done here.** No size bound is applied to
    /// the borrowed reader. The DCR-011 exact/ceiling contract belongs to
    /// the caller, which is the only party that knows whether the listing
    /// declared a size at all — inventing one here for an unknown-size
    /// entry is the exact mistake hard constraint 3 forbids.
    ///
    /// Errors from `visit` propagate unchanged so the visitor's own
    /// entry-naming diagnostics survive; the read handle is freed on every
    /// exit by [`ReadHandleGuard`].
    pub(crate) fn visit_payloads_by_listing_id(
        &self,
        targets: &[crate::backend::PayloadTarget<'_>],
        visit: &mut crate::backend::PayloadVisitor<'_>,
    ) -> Result<()> {
        if targets.is_empty() {
            return Ok(());
        }
        // Ascending id order is what makes one forward walk sufficient.
        // The caller passes listing order, which for this backend already
        // is id order; sorting keeps the contract independent of that.
        let mut pending: Vec<&crate::backend::PayloadTarget<'_>> = targets.iter().collect();
        pending.sort_by_key(|t| t.id);

        let c_path = path_to_cstring_checked(&self.path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open. The digest walk resolves
            // every target from the listing in one forward traversal.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::EXTRACT_BY_IDS,
            )?;
            // Free-on-every-exit guard (R0070-0017) — including the early
            // returns below and any error `visit` propagates.
            let _archive_guard = ReadHandleGuard(archive);

            let mut entry: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut entry_idx: usize = 0;
            let mut next = 0usize;

            while next < pending.len() {
                match next_header_status(archive, &self.path, &mut entry)? {
                    // A target the listing promised never arrived: the
                    // archive changed under the cached listing.
                    HeaderStatus::Eof => return Err(listing_drift_eof(pending[next].id)),
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(
                            crate::error::ops::EXTRACT_BY_IDS,
                            message,
                        ));
                    }
                }

                // R0079-0022: skip without consuming a positional index,
                // exactly as the listing walk and the single-entry seek do.
                if entry.is_null() || archive_entry_pathname(entry).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }

                let current_idx = entry_idx;
                entry_idx += 1;
                if current_idx != pending[next].id {
                    checked_data_skip(archive)?;
                    continue;
                }

                let target = pending[next];

                // OI-0076-002 drift guard — refuse a header whose name
                // disagrees with the listing name resolved for this id.
                let name_raw = CStr::from_ptr(archive_entry_pathname(entry)).to_string_lossy();
                let name = raw_format_name(&name_raw, self.naming_path(), self.raw_format_bid);
                if name.as_ref() != target.validated_path {
                    return Err(listing_drift_mismatch(
                        current_idx,
                        target.validated_path,
                        &name,
                    ));
                }

                {
                    let mut reader = BorrowedEntryReader::new(archive);
                    visit(target, &mut reader)?;
                }
                // Drain whatever the visitor left unread so the cursor
                // lands on this entry's end before the next header.
                checked_data_skip(archive)?;
                next += 1;
            }
        }

        Ok(())
    }

    /// Push selected payloads from one bound handle, preserving failure scope.
    #[cfg(feature = "v2-api")]
    pub(crate) fn scan_member_fingerprints(
        &self,
        targets: &[crate::backend::PayloadTarget<'_>],
        sink: &mut dyn crate::member_fingerprints::FingerprintSink,
    ) -> crate::member_fingerprints::ScanResult {
        use crate::member_fingerprints::{OP, read_member};
        let mut pending: Vec<_> = targets.iter().collect();
        pending.sort_by_key(|target| target.id);
        if pending.is_empty() {
            return Ok(());
        }
        let c_path = path_to_cstring_checked(&self.path)?;
        unsafe {
            let archive = Self::bound_read_handle(&self.path, self.identity, &c_path, OP)?;
            let _guard = ReadHandleGuard(archive);
            let mut entry = std::ptr::null_mut();
            let mut entry_idx = 0;
            let mut next = 0;
            while next < pending.len() {
                sink.checkpoint()?;
                match next_header_status(archive, &self.path, &mut entry)? {
                    HeaderStatus::Eof => return Err(listing_drift_eof(pending[next].id).into()),
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(OP, message));
                    }
                }
                if entry.is_null() || archive_entry_pathname(entry).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }
                let id = entry_idx;
                entry_idx += 1;
                if id != pending[next].id {
                    checked_data_skip(archive)?;
                    continue;
                }
                let target = pending[next];
                let raw = CStr::from_ptr(archive_entry_pathname(entry)).to_string_lossy();
                let name = raw_format_name(&raw, self.naming_path(), self.raw_format_bid);
                if name.as_ref() != target.validated_path {
                    return Err(listing_drift_mismatch(id, target.validated_path, &name).into());
                }
                read_member(target, &mut BorrowedEntryReader::new(archive), sink)?;
                checked_data_skip(archive)?;
                next += 1;
            }
        }
        Ok(())
    }

    /// Test archive integrity by verifying checksums for all files
    ///
    /// Streams each file and verifies checksums (libarchive validates during read).
    /// Returns a list of file paths that failed verification.
    ///
    /// R0001-0017: a clean decode is not sufficient — formats without a
    /// backend checksum (plain TAR, CPIO, ISO) report success for a
    /// truncated payload, so each entry's sparse-aware decoded extent is
    /// also compared against its declared size, the same length
    /// invariant [`copy_data`] enforces on the extraction path.
    pub fn test_integrity(&self) -> Result<Vec<String>> {
        let c_path = path_to_cstring_checked(&self.path)?;

        let mut failed_files = Vec::new();

        unsafe {
            // OI-0001-002: identity-bound re-open. An integrity verdict is
            // only meaningful for the file the listing describes.
            let archive = Self::bound_read_handle(
                &self.path,
                self.identity,
                &c_path,
                crate::error::ops::VALIDATE_INTEGRITY,
            )?;
            // Free-on-every-exit guard (R0070-0017).
            let _archive_guard = ReadHandleGuard(archive);

            let mut entry_ptr: *mut LibarchiveEntry = std::ptr::null_mut();

            loop {
                match next_header_status(archive, &self.path, &mut entry_ptr)? {
                    HeaderStatus::Eof => break,
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        self.record_backend_warning(libarchive_advisory(
                            crate::error::ops::VALIDATE_INTEGRITY,
                            message,
                        ));
                    }
                }

                // R0001-0052: the format is only bid once a header has
                // been read, so ask the handle per entry.
                let ctime_is_creation = format_ctime_is_creation(archive);
                let Some(entry) = parse_entry(entry_ptr, ctime_is_creation) else {
                    checked_data_skip(archive)?;
                    continue;
                };

                if entry.entry_type != EntryType::File {
                    checked_data_skip(archive)?;
                    continue;
                }

                // R0001-0014 / R0001-0017: `_is_set`-aware declared size —
                // `None` for a format that never declared one, which skips
                // the length equality check below.
                //
                // R0002-0004: for a sparse entry the blocks stop at the end
                // of the last data run, because libarchive reports nothing
                // for a hole. Comparing against the declared size, which
                // counts the holes, condemned every trailing-hole entry as
                // damaged — the same defect the extraction paths carried.
                let expected_data_end = entry_sparse_data_end(entry_ptr).or(entry.size);
                let path = entry.path;

                // Stream through data — libarchive validates checksums during read
                let mut buf: *const c_void = std::ptr::null();
                let mut size: usize = 0;
                let mut offset: c_longlong = 0;
                let mut failed = false;
                // R0001-0017: highest logical extent (offset + size) any
                // block reached, the same accounting `copy_data` performs,
                // so a hole-bearing entry lands on the end of its last data
                // run — which is what `expected_data_end` carries.
                let mut logical_end: u64 = 0;
                loop {
                    let r = archive_read_data_block(archive, &mut buf, &mut size, &mut offset);
                    if r == ARCHIVE_EOF {
                        break;
                    }
                    if r != ARCHIVE_OK {
                        // R0001-0056 / ticgit cf1474: classify before
                        // recording. `failed_files` means "this entry's
                        // payload is damaged", and two things that are not
                        // that used to land in it.
                        //
                        // A password / encryption failure is an operational
                        // fault, not a payload integrity fault — that half
                        // landed with R0001-0056.
                        //
                        // The other half is cf1474's: a storage or OS
                        // failure. libarchive raises "Error reading ..."
                        // through the same `archive_read_data_block` return
                        // as "Truncated input file", and reporting a failing
                        // disk as a corrupt entry sends the caller to fix the
                        // wrong thing. `classify_libarchive_error_at` splits
                        // them on the message and yields `ArchiveError::Io`
                        // for the operational case, so it propagates here.
                        //
                        // Everything else stays a damaged entry, deliberately.
                        // Promoting every non-checksum `Format` to a typed
                        // abort is what cf1474 rejected up front: it would
                        // turn a truncated tar from a listed failed file into
                        // a hard error and lose the rest of the walk.
                        let classified =
                            classify_libarchive_error_at(&self.path, get_archive_error(archive));
                        if matches!(
                            classified,
                            ArchiveError::Password { .. } | ArchiveError::Io { .. }
                        ) {
                            return Err(classified);
                        }
                        failed = true;
                        // R0080-0019: drain the remaining blocks so the
                        // libarchive cursor stays consistent for the next
                        // entry, but capture the terminal status. The old
                        // `while ... == ARCHIVE_OK {}` could not tell a
                        // clean drain (EOF) from a wedged cursor (error);
                        // a non-EOF terminus means subsequent entries would
                        // be missed or misattributed, so abort the whole
                        // integrity walk with a typed archive error rather
                        // than returning a normal failed-path list.
                        let drain_status = loop {
                            let dr =
                                archive_read_data_block(archive, &mut buf, &mut size, &mut offset);
                            if dr != ARCHIVE_OK {
                                break dr;
                            }
                        };
                        if drain_status != ARCHIVE_EOF {
                            return Err(classify_libarchive_error_at(
                                &self.path,
                                get_archive_error(archive),
                            ));
                        }
                        break;
                    }

                    match u64::try_from(offset) {
                        Ok(block_offset) => {
                            logical_end = logical_end.max(block_offset.saturating_add(size as u64));
                        }
                        // R0001-0017: a negative block offset is corrupt
                        // metadata — the same judgement `copy_data` makes.
                        // Mark the entry damaged but keep reading so the
                        // cursor still lands on this entry's EOF.
                        Err(_) => failed = true,
                    }
                }

                // R0001-0017: a decoder that reached a clean EOF short of
                // (or past) the entry's authoritative declared size did
                // not reproduce the payload, even though no checksum
                // fired. Unknown-size entries skip the check.
                if !failed
                    && let Some(expected) = expected_data_end
                    && logical_end != expected
                {
                    failed = true;
                }

                if failed {
                    failed_files.push(path);
                }
            }
        }

        Ok(failed_files)
    }
}

/// Read state shared by the two entry readers, [`LibarchiveStreamReader`]
/// and [`BorrowedEntryReader`], over one contract for `archive_read_data`:
/// a positive return is that many bytes, zero is this entry's end, and a
/// negative return is a read error.
///
/// R0003-0011: the end and the error used to share one `eof` flag, so a
/// caller that retried after the error — which `std::io::Read` permits —
/// got `Ok(0)`, the clean end of the entry, and a payload cut short by a
/// decoder failure read as a short, complete one. The failure now keeps
/// its message and every later call reports it again, the way
/// `crate::streaming::HardCapReader` repeats its bound verdicts. Neither
/// outcome calls `archive_read_data` again.
enum EntryReadState {
    /// The entry may still have data.
    Reading,
    /// `archive_read_data` returned zero.
    Ended,
    /// `archive_read_data` returned a negative status; holds libarchive's
    /// error text from that call.
    Failed(String),
}

impl EntryReadState {
    /// One `Read::read` step. `read_data` makes the `archive_read_data`
    /// call into the buffer it is handed; `error_text` fetches
    /// libarchive's message after a negative return.
    fn read(
        &mut self,
        buf: &mut [u8],
        read_data: impl FnOnce(&mut [u8]) -> c_longlong,
        error_text: impl FnOnce() -> String,
    ) -> std::io::Result<usize> {
        // Settled outcomes come first, ahead of the empty-buffer shortcut
        // below, as in `HardCapReader`: a failed entry stays failed
        // whatever the caller asks for.
        match self {
            Self::Failed(text) => return Err(entry_read_error(text)),
            Self::Ended => return Ok(0),
            Self::Reading => {}
        }
        if buf.is_empty() {
            return Ok(0);
        }

        let n = read_data(buf);
        if n == 0 {
            *self = Self::Ended;
            Ok(0)
        } else if n < 0 {
            let text = error_text();
            let err = entry_read_error(&text);
            *self = Self::Failed(text);
            Err(err)
        } else {
            Ok(n as usize)
        }
    }
}

/// The entry readers' one read-error producer, so the first report of a
/// failure and every repeat carry the same kind and message.
fn entry_read_error(text: &str) -> std::io::Error {
    std::io::Error::other(format!("libarchive read error: {text}"))
}

/// Reader over the *current* entry of a libarchive handle the walk still
/// owns (OI-0001-009).
///
/// The mirror image of [`LibarchiveStreamReader`]: same
/// `archive_read_data` loop and the same "a negative return is a read
/// error, zero is this entry's EOF" contract — both through
/// [`EntryReadState`] — but it **borrows** the handle instead of owning
/// it, so it has no `Drop` — freeing the handle
/// here would pull it out from under
/// [`LibarchiveArchive::visit_payloads_by_listing_id`], which still has
/// later targets to reach. The lifetime ties the reader to the walk's
/// stack frame; it is handed to the visitor as `&mut dyn Read` and never
/// escapes it.
struct BorrowedEntryReader<'a> {
    archive: *mut Archive,
    state: EntryReadState,
    _handle: std::marker::PhantomData<&'a mut Archive>,
}

impl BorrowedEntryReader<'_> {
    /// # Safety
    /// `archive` must be a live read handle positioned on the header of
    /// the entry whose payload is wanted, and must outlive the reader.
    unsafe fn new(archive: *mut Archive) -> Self {
        Self {
            archive,
            state: EntryReadState::Reading,
            _handle: std::marker::PhantomData,
        }
    }
}

impl std::io::Read for BorrowedEntryReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let archive = self.archive;
        self.state.read(
            buf,
            |buf| unsafe { archive_read_data(archive, buf.as_mut_ptr() as *mut c_void, buf.len()) },
            || unsafe { get_archive_error(archive) },
        )
    }
}

/// Streaming reader that reads directly from a libarchive handle via `archive_read_data`.
///
/// Owns the archive handle and frees it on drop. Positioned at the target entry
/// after construction — subsequent `Read::read` calls pull decompressed data
/// without buffering the entire file in memory.
pub(crate) struct LibarchiveStreamReader {
    archive: *mut Archive,
    /// Entry size if known (from archive_entry_size)
    pub(crate) entry_size: Option<u64>,
    state: EntryReadState,
    /// libarchive's own `ARCHIVE_WARN` text from the header seek that
    /// positioned this reader (OI-0080-006). Same policy as
    /// [`LibarchiveArchive::take_backend_warnings`]: the status is
    /// accepted, so the message must not be lost.
    advisories: Vec<ArchiveWarning>,
}

// SAFETY: The archive handle is exclusively owned by this struct.
// No other code accesses it after construction until drop.
unsafe impl Send for LibarchiveStreamReader {}

impl LibarchiveStreamReader {
    /// Take the advisories libarchive produced while seeking to this
    /// entry, emptying the buffer. Both construction sites drain this into
    /// the owning [`LibarchiveArchive`]'s sink immediately, so callers read
    /// them through [`LibarchiveArchive::take_backend_warnings`].
    fn take_backend_warnings(&mut self) -> Vec<ArchiveWarning> {
        std::mem::take(&mut self.advisories)
    }
    /// Open the archive and position at the gate-validated target entry
    /// for streaming reads.
    ///
    /// OI-0076-002: `target_id` is the stable listing position resolved
    /// by `validate_single_entry`, and `validated_path` the matching
    /// normalized listing name — the walk seeks by index and refuses a
    /// name mismatch instead of re-matching by name.
    /// `identity` is the owning [`LibarchiveArchive`]'s file binding
    /// (OI-0001-002): this reader re-opens the archive by pathname like
    /// every other operation on this backend, and seeks by the stable
    /// listing id the gate resolved, so the seek is only sound against
    /// the file that listing was taken from. Both callers pass
    /// `self.identity`; `None` means the owner never captured one and
    /// the binding is skipped.
    fn open(
        archive_path: &Path,
        naming_path: &Path,
        identity: Option<FileIdentity>,
        target_id: usize,
        validated_path: &str,
    ) -> Result<Self> {
        let c_path = path_to_cstring_checked(archive_path)?;

        unsafe {
            // OI-0001-002: identity-bound re-open — the seek is by
            // stable listing id, so it is only sound against the file
            // that listing was taken from.
            let archive = LibarchiveArchive::bound_read_handle(
                archive_path,
                identity,
                &c_path,
                crate::error::ops::EXTRACT_TO_STREAM,
            )?;
            // Free-on-every-exit guard; disarmed via `mem::forget` on
            // the success path, where ownership of the handle moves to
            // the returned reader (whose Drop frees it).
            let guard = ReadHandleGuard(archive);

            let mut entry: *mut LibarchiveEntry = std::ptr::null_mut();
            let mut entry_idx: usize = 0;
            let mut advisories: Vec<ArchiveWarning> = Vec::new();
            loop {
                match next_header_status(archive, archive_path, &mut entry)? {
                    HeaderStatus::Eof => return Err(listing_drift_eof(target_id)),
                    HeaderStatus::Ok => {}
                    HeaderStatus::Warned(message) => {
                        advisories.push(libarchive_advisory(
                            crate::error::ops::EXTRACT_TO_STREAM,
                            message,
                        ));
                    }
                }

                // R0079-0022: skip — without consuming a positional
                // index — exactly the headers the listing walk skips
                // (`parse_entry` returns `None` for a NULL entry pointer
                // or NULL pathname), so `entry_idx` stays bijective with
                // `list_files_metadata_only` ids.
                if entry.is_null() || archive_entry_pathname(entry).is_null() {
                    checked_data_skip(archive)?;
                    continue;
                }

                let current_idx = entry_idx;
                entry_idx += 1;
                if current_idx != target_id {
                    checked_data_skip(archive)?;
                    continue;
                }

                // OI-0076-002 drift guard.
                let name_raw = CStr::from_ptr(archive_entry_pathname(entry)).to_string_lossy();
                // R0002-0033: this walk holds the live handle, so it asks
                // libarchive directly rather than trusting a cached answer.
                let raw_format_bid =
                    archive_format(archive) & ARCHIVE_FORMAT_BASE_MASK == ARCHIVE_FORMAT_RAW_BASE;
                let name = raw_format_name(&name_raw, naming_path, raw_format_bid);
                if name.as_ref() != validated_path {
                    return Err(listing_drift_mismatch(current_idx, validated_path, &name));
                }

                // R0081-0062: `archive_entry_size()` returns 0 for both a
                // known-empty entry and one whose size the format never
                // declared, so a known zero size must survive as
                // `Some(0)` — downstream stream enforcement can then
                // reject any byte an empty entry over-produces instead of
                // treating it as unknown length. R0001-0014: shared with
                // the listing, disk, and memory paths via
                // `entry_declared_size`.
                let entry_size = entry_declared_size(entry);
                std::mem::forget(guard);
                return Ok(Self {
                    archive,
                    entry_size,
                    state: EntryReadState::Reading,
                    advisories,
                });
            }
        }
    }
}

impl std::io::Read for LibarchiveStreamReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let archive = self.archive;
        self.state.read(
            buf,
            |buf| unsafe { archive_read_data(archive, buf.as_mut_ptr() as *mut c_void, buf.len()) },
            || unsafe { get_archive_error(archive) },
        )
    }
}

impl Drop for LibarchiveStreamReader {
    fn drop(&mut self) {
        if !self.archive.is_null() {
            unsafe {
                archive_read_free(self.archive);
            }
            self.archive = std::ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R0001-0053: seconds and nanoseconds must combine instead of the
    /// subsecond half being dropped on the floor.
    #[test]
    fn libarchive_time_combines_seconds_and_nanoseconds() {
        let t = libarchive_time(10, 500_000_000).expect("epoch + 10.5s is representable");
        let d = t
            .duration_since(std::time::UNIX_EPOCH)
            .expect("post-epoch instant");
        assert_eq!(d.as_secs(), 10);
        assert_eq!(d.subsec_nanos(), 500_000_000);
    }

    /// The crate-wide pre-epoch policy (R0076-0043) must survive the
    /// R0001-0053 nanosecond plumbing.
    #[test]
    fn libarchive_time_drops_pre_epoch_seconds() {
        assert!(libarchive_time(-1, 0).is_none());
        assert!(libarchive_time(-1, 500_000_000).is_none());
    }

    /// A corrupt header can carry any `_nsec` value; an out-of-range one
    /// degrades to the whole second rather than discarding the
    /// timestamp.
    #[test]
    fn libarchive_time_ignores_out_of_range_nanoseconds() {
        for nanos in [-1, 1_000_000_000, 2_000_000_000] {
            let t = libarchive_time(42, nanos).expect("seconds still convert");
            let d = t
                .duration_since(std::time::UNIX_EPOCH)
                .expect("post-epoch instant");
            assert_eq!(d.as_secs(), 42, "nanos = {nanos}");
            assert_eq!(d.subsec_nanos(), 0, "nanos = {nanos}");
        }
    }

    /// R0001-0052: the ZIP base code must sit on the same grid as its
    /// sibling `super::libarchive` format constants, otherwise the
    /// creation-time gate silently never (or always) fires.
    #[test]
    fn zip_format_base_is_a_distinct_masked_base_code() {
        assert_eq!(
            ARCHIVE_FORMAT_ZIP_BASE & ARCHIVE_FORMAT_BASE_MASK,
            ARCHIVE_FORMAT_ZIP_BASE
        );
        assert_ne!(ARCHIVE_FORMAT_ZIP_BASE, ARCHIVE_FORMAT_TAR_BASE);
        assert_ne!(ARCHIVE_FORMAT_ZIP_BASE, ARCHIVE_FORMAT_RAW_BASE);
    }

    // ── DCR-010 / R0001-0001: the kind-allowlist skip is reported ──

    /// One 512-byte ustar header.
    ///
    /// Hand-rolled because neither of the fixture routes works here:
    /// this crate's writer only emits regular files, and a real FIFO or
    /// device node needs `mkfifo`/`mknod` (no libc dependency, and
    /// device nodes need root). libarchive reads the synthesised header
    /// exactly as it reads a GNU tar one, which is all the walk cares
    /// about.
    fn ustar_header(name: &str, typeflag: u8, size: usize) -> [u8; 512] {
        fn put(h: &mut [u8; 512], off: usize, text: &str) {
            h[off..off + text.len()].copy_from_slice(text.as_bytes());
        }

        let mut h = [0u8; 512];
        let name_bytes = name.as_bytes();
        assert!(
            name_bytes.len() < 100,
            "fixture names must fit the ustar name field"
        );
        h[..name_bytes.len()].copy_from_slice(name_bytes);
        // Directory entries need the traversal bit or the entries
        // beneath them cannot be created.
        let mode = if typeflag == b'5' {
            "0000755\0"
        } else {
            "0000644\0"
        };
        put(&mut h, 100, mode);
        put(&mut h, 108, "0000000\0"); // uid
        put(&mut h, 116, "0000000\0"); // gid
        put(&mut h, 124, &format!("{size:011o}\0")); // size
        put(&mut h, 136, "00000000000\0"); // mtime
        h[156] = typeflag;
        put(&mut h, 257, "ustar\0"); // magic
        put(&mut h, 263, "00"); // version
        put(&mut h, 329, "0000000\0"); // devmajor
        put(&mut h, 337, "0000000\0"); // devminor

        // Checksum: unsigned sum of every byte with the checksum field
        // itself read as spaces.
        for b in h[148..156].iter_mut() {
            *b = b' ';
        }
        let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
        put(&mut h, 148, &format!("{sum:06o}\0 "));
        h
    }

    /// Write a tar holding zero-length `specials` (name, ustar typeflag)
    /// followed by one real regular file, so a test can assert both the
    /// skip warnings and that the allowlisted entry still lands.
    fn write_ustar(path: &Path, specials: &[(&str, u8)], regular: (&str, &[u8])) {
        let mut buf: Vec<u8> = Vec::new();
        for (name, typeflag) in specials {
            buf.extend_from_slice(&ustar_header(name, *typeflag, 0));
        }
        buf.extend_from_slice(&ustar_header(regular.0, b'0', regular.1.len()));
        buf.extend_from_slice(regular.1);
        let pad = (512 - regular.1.len() % 512) % 512;
        let padded = buf.len() + pad;
        buf.resize(padded, 0);
        // Two zero blocks mark end-of-archive.
        let with_eoa = buf.len() + 1024;
        buf.resize(with_eoa, 0);
        std::fs::write(path, &buf).expect("write fixture tar");
    }

    /// FIFOs, character devices and block devices are skipped by the
    /// R0001-0001 allowlist, and the skip must reach the caller as
    /// `SkippedUnsupportedEntry` naming the precise kind — never as a
    /// link warning, and never silently. The allowlisted entry in the
    /// same archive still extracts.
    #[test]
    fn special_nodes_are_reported_as_skipped_unsupported_entries() {
        use crate::error::{EntrySkipReason, UnsupportedEntryKind};

        let dir = tempfile::tempdir().expect("tempdir");
        let tar = dir.path().join("special.tar");
        write_ustar(
            &tar,
            &[("pipe", b'6'), ("chardev", b'3'), ("blockdev", b'4')],
            ("real.txt", b"payload"),
        );
        let dest = dir.path().join("out");
        std::fs::create_dir_all(&dest).expect("create dest");

        let archive = LibarchiveArchive::open(&tar).expect("open fixture tar");
        let warnings = archive.extract_all(&dest, None).expect("extract");

        assert_eq!(
            std::fs::read(dest.join("real.txt")).expect("the regular entry must extract"),
            b"payload",
            "one hostile entry must not deny extraction of the rest"
        );
        for skipped in ["pipe", "chardev", "blockdev"] {
            assert!(
                !dest.join(skipped).exists(),
                "{skipped} must never be materialized"
            );
        }

        let mut reported: Vec<(String, UnsupportedEntryKind)> = warnings
            .iter()
            .filter_map(|w| match w {
                ArchiveWarning::SkippedUnsupportedEntry { path, kind, reason } => {
                    assert_eq!(
                        *reason,
                        EntrySkipReason::UnsupportedKindOnExtract,
                        "extraction skips carry the extraction reason"
                    );
                    Some((path.clone(), *kind))
                }
                _ => None,
            })
            .collect();
        // `UnsupportedEntryKind` is deliberately not `Ord`; the path
        // alone gives a stable order for the comparison below.
        reported.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            reported,
            vec![
                ("blockdev".to_string(), UnsupportedEntryKind::BlockDevice),
                ("chardev".to_string(), UnsupportedEntryKind::CharacterDevice),
                ("pipe".to_string(), UnsupportedEntryKind::Fifo),
            ],
            "every skipped special node must be named with its kind; got {warnings:?}"
        );
        assert!(
            !warnings.iter().any(|w| matches!(
                w,
                ArchiveWarning::SkippedSymlink { .. } | ArchiveWarning::SkippedHardLink { .. }
            )),
            "a device node must never be reported as a link: {warnings:?}"
        );
    }

    /// The rendered warning has to be readable on its own — a caller
    /// logging it should see the kind, the path, and why nothing was
    /// written.
    #[test]
    fn skipped_special_node_warning_renders_kind_and_path() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tar = dir.path().join("fifo.tar");
        write_ustar(&tar, &[("var/run/sock.fifo", b'6')], ("keep.txt", b"x"));
        let dest = dir.path().join("out");
        std::fs::create_dir_all(&dest).expect("create dest");

        let archive = LibarchiveArchive::open(&tar).expect("open fixture tar");
        let warnings = archive.extract_all(&dest, None).expect("extract");
        let rendered = warnings
            .iter()
            .map(|w| w.to_string())
            .find(|m| m.contains("var/run/sock.fifo"))
            .unwrap_or_else(|| panic!("no warning mentioned the skipped FIFO: {warnings:?}"));
        assert!(
            rendered.contains("FIFO"),
            "the warning must name the kind: {rendered}"
        );
    }

    /// An archive of only allowlisted kinds must stay warning-free — the
    /// new emission must not fire on regular files or directories.
    #[test]
    fn allowlisted_kinds_emit_no_unsupported_entry_warning() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tar = dir.path().join("plain.tar");
        write_ustar(&tar, &[("adir/", b'5')], ("adir/file.txt", b"data"));
        let dest = dir.path().join("out");
        std::fs::create_dir_all(&dest).expect("create dest");

        let archive = LibarchiveArchive::open(&tar).expect("open fixture tar");
        let warnings = archive.extract_all(&dest, None).expect("extract");
        assert!(
            warnings.is_empty(),
            "files and directories are materialized, not skipped: {warnings:?}"
        );
        assert!(dest.join("adir").is_dir(), "directory entry extracted");
        assert_eq!(
            std::fs::read(dest.join("adir/file.txt")).expect("file entry extracted"),
            b"data"
        );
    }

    /// R0076-0041: the pseudo-entry's byte-exact stem, for `raw_path`.
    ///
    /// A unit test rather than an end-to-end one, and the reason is
    /// environmental rather than stylistic: this needs an archive whose
    /// *filename* is not valid UTF-8, and macOS — the only platform with a
    /// recorded verification run — rejects such a filename at `write` with
    /// `EILSEQ`. The file cannot be created here, so the listing path cannot
    /// be driven with one. `Path` needs no filesystem, so the derivation
    /// itself is testable everywhere; that is what these pin.
    #[cfg(unix)]
    #[test]
    fn raw_pseudo_entry_raw_name_returns_the_stem_bytes_when_lossy() {
        use std::os::unix::ffi::OsStrExt;

        let name = std::ffi::OsStr::from_bytes(b"caf\xFF.gz");
        let got = super::raw_pseudo_entry_raw_name(std::path::Path::new(name));
        assert_eq!(
            got.as_deref(),
            Some(&b"caf\xFF"[..]),
            "the stem's own bytes, not a second lossy rendering"
        );
    }

    /// The control, and it is load-bearing: `raw_path == None` is defined as
    /// "`path` is byte-exact". Returning `Some` for an ASCII stem would make
    /// `None` stop meaning anything.
    #[test]
    fn raw_pseudo_entry_raw_name_is_none_for_a_utf8_stem() {
        assert_eq!(
            super::raw_pseudo_entry_raw_name(std::path::Path::new("plain.gz")),
            None
        );
        assert_eq!(
            super::raw_pseudo_entry_raw_name(std::path::Path::new("한글.gz")),
            None,
            "valid UTF-8 is byte-exact whether or not it is ASCII"
        );
    }

    /// No stem at all is the same case in which `raw_format_name` declines to
    /// remap, so it must not invent a raw name either.
    #[test]
    fn raw_pseudo_entry_raw_name_is_none_without_a_stem() {
        assert_eq!(
            super::raw_pseudo_entry_raw_name(std::path::Path::new("/")),
            None
        );
    }

    // ── R0003-0011: a failed entry read stays failed ──

    /// The shared state on its own, without a handle: after a negative
    /// return every later call — empty buffer included — repeats the first
    /// error's kind and message, and libarchive is not asked again.
    #[test]
    fn entry_read_state_repeats_a_failure_without_reading_again() {
        let mut state = EntryReadState::Reading;
        let first = state
            .read(
                &mut [0u8; 8],
                |_| c_longlong::from(ARCHIVE_FATAL),
                || "decoder gave up".to_string(),
            )
            .expect_err("a negative return is a read error");
        assert_eq!(first.kind(), std::io::ErrorKind::Other);
        assert_eq!(first.to_string(), "libarchive read error: decoder gave up");

        for len in [8, 0, 8] {
            let again = state
                .read(
                    &mut vec![0u8; len],
                    |_| panic!("no read after a failure"),
                    || panic!("no fresh error text after a failure"),
                )
                .expect_err("the failure repeats");
            assert_eq!(again.kind(), first.kind(), "buffer of {len} bytes");
            assert_eq!(
                again.to_string(),
                first.to_string(),
                "buffer of {len} bytes"
            );
        }
    }

    /// The clean end of an entry still reads as `Ok(0)`, every time, and
    /// libarchive is not asked again.
    #[test]
    fn entry_read_state_repeats_a_clean_end_without_reading_again() {
        let mut state = EntryReadState::Reading;
        let mut buf = [0u8; 8];
        let no_error = || -> String { panic!("no error text without a failure") };
        assert_eq!(state.read(&mut buf, |_| 3, no_error).expect("data"), 3);
        assert_eq!(state.read(&mut buf, |_| 0, no_error).expect("end"), 0);
        for _ in 0..3 {
            let n = state
                .read(&mut buf, |_| panic!("no read after the end"), no_error)
                .expect("the end repeats");
            assert_eq!(n, 0);
        }
    }

    /// An empty buffer asks for nothing: libarchive is not called and the
    /// entry is neither ended nor failed by it.
    #[test]
    fn entry_read_state_empty_buffer_settles_nothing() {
        let mut state = EntryReadState::Reading;
        let no_error = || -> String { panic!("no error text without a failure") };
        let n = state
            .read(
                &mut [],
                |_| panic!("an empty buffer reads nothing"),
                no_error,
            )
            .expect("an empty read is not an error");
        assert_eq!(n, 0);
        assert!(matches!(state, EntryReadState::Reading));
        assert_eq!(state.read(&mut [0u8; 4], |_| 4, no_error).expect("data"), 4);
    }

    /// The largest payload one stored deflate block can carry.
    const STORED_BLOCK: usize = 65_535;

    /// How much of the cut-short stream decodes before the cut. It has to
    /// outlast every format bidder's look-ahead — `mtree` reads up to
    /// 1 MiB of a newline-free stream — or bidding meets the cut first and
    /// the open fails instead of the read.
    const DECODABLE_PREFIX: usize = 4 * 1024 * 1024;

    /// Append one stored deflate block header (BTYPE 00, byte-aligned).
    fn stored_block_header(out: &mut Vec<u8>, last: bool, len: usize) {
        let len = u16::try_from(len).expect("a stored block holds at most 65535 bytes");
        out.push(u8::from(last));
        out.extend(len.to_le_bytes());
        out.extend((!len).to_le_bytes());
    }

    /// Write a raw gzip stream that decodes cleanly for
    /// [`DECODABLE_PREFIX`] bytes and then ends inside its final deflate
    /// block, which declares a full block but carries one byte — so
    /// libarchive fails the read that reaches the cut.
    ///
    /// Stored blocks keep the construction exact without a compressor.
    fn write_gzip_cut_short(path: &Path) {
        // Fixed header: magic, deflate, no flags, no mtime, unknown OS.
        let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255];
        let mut left = DECODABLE_PREFIX;
        while left > 0 {
            let len = left.min(STORED_BLOCK);
            stored_block_header(&mut out, false, len);
            out.resize(out.len() + len, b'A');
            left -= len;
        }
        stored_block_header(&mut out, true, STORED_BLOCK);
        out.push(b'A');
        std::fs::write(path, &out).expect("write the cut-short gzip");
    }

    /// Read until the entry reader fails and return that first error. A
    /// clean end is a test failure: the fixture is cut short.
    fn read_until_error(reader: &mut impl std::io::Read) -> std::io::Error {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match reader.read(&mut buf) {
                Ok(0) => panic!("a stream cut short must not end cleanly"),
                Ok(_) => {}
                Err(e) => return e,
            }
        }
    }

    /// Every later read — with a buffer or with an empty one — must repeat
    /// `first`, kind and message alike, and never read as a clean end.
    fn assert_failure_repeats(reader: &mut impl std::io::Read, first: &std::io::Error) {
        assert_eq!(first.kind(), std::io::ErrorKind::Other, "{first}");
        assert!(
            first.to_string().starts_with("libarchive read error: "),
            "the first failure is the entry reader's own: {first}"
        );
        for len in [16, 0, 64 * 1024] {
            let again = reader
                .read(&mut vec![0u8; len])
                .expect_err("a retry after a failed read must fail again, not end the entry");
            assert_eq!(again.kind(), first.kind(), "buffer of {len} bytes");
            assert_eq!(
                again.to_string(),
                first.to_string(),
                "buffer of {len} bytes"
            );
        }
    }

    /// The owned reader behind `extract_to_stream` and the sink copy loop.
    #[test]
    fn owned_entry_reader_repeats_a_failed_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let gz = dir.path().join("payload.gz");
        write_gzip_cut_short(&gz);

        let mut reader = LibarchiveStreamReader::open(&gz, &gz, None, 0, "payload")
            .expect("the cut lies past the header, so the reader opens");
        let first = read_until_error(&mut reader);
        assert_failure_repeats(&mut reader, &first);
    }

    /// The borrowed twin the single-traversal digest walk hands its
    /// visitor (OI-0001-009).
    #[test]
    fn borrowed_entry_reader_repeats_a_failed_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let gz = dir.path().join("payload.gz");
        write_gzip_cut_short(&gz);
        let c_path = path_to_cstring_checked(&gz).expect("path converts");

        unsafe {
            let archive = LibarchiveArchive::open_read_handle(&c_path).expect("open read handle");
            let _guard = ReadHandleGuard(archive);
            let mut entry: *mut LibarchiveEntry = std::ptr::null_mut();
            assert!(
                matches!(
                    next_header_status(archive, &gz, &mut entry).expect("header"),
                    HeaderStatus::Ok
                ),
                "the raw pseudo-entry's header reads cleanly"
            );
            let mut reader = BorrowedEntryReader::new(archive);
            let first = read_until_error(&mut reader);
            assert_failure_repeats(&mut reader, &first);
        }
    }
}
