//! Replaying a commit's retained entries into the staging archive.
//!
//! A modification commit is a full rewrite: every entry of the source that is
//! not removed is written again, in listing order, before the queued additions.
//! This module owns that first half.
//!
//! **One traversal of the source (R0003-0028).** The payloads come from one
//! ordered walk of the source archive
//! ([`crate::backend::ReadBackend::visit_payloads_by_listing_id`]), which hands
//! each retained file's reader to the writer as the walk passes it. Opening a
//! stream per entry instead walked the source from its first header every
//! time — quadratic in the entry count, and on a solid archive a fresh decode
//! of everything in front of the entry. The walk keeps what the per-entry
//! streams guaranteed: it is bound to the file the listing came from, it
//! addresses entries by listing id (so two records sharing a path stay two),
//! and it refuses a header whose name disagrees with the listing. The
//! per-entry route remains for a source backend that has no such walk.
//!
//! **One ledger for emitted paths (R0003-0010).** Every retained entry is
//! recorded in the staging archive's namespace tracker as it is written — the
//! same ledger `add_directory` and the other queued adds consult — so a
//! directory the source already holds and the caller also queues is written
//! once, with the retained entry's metadata (the first emission wins).

use super::{ZipSourceExtras, dropped_entry_kind, stage_unknown_size_entry};
use crate::archive::ArchiveState;
use crate::backend::PayloadTarget;
use crate::creation::WriteBackend;
use crate::entry::{ArchiveEntry, EntryType};
use crate::error::{ArchiveError, ArchiveWarning, Result, ops};
use std::collections::HashSet;
use std::io::Read;

/// The staging side of the replay: where retained entries are written, and
/// what decides how.
pub(super) struct RetainedSink<'a> {
    /// The staging archive the commit is building.
    pub(super) new_archive: &'a mut ArchiveState,
    /// Listing ids the caller queued for removal.
    pub(super) removed: &'a HashSet<usize>,
    /// `ModificationOptions::preserve_metadata` for this commit.
    pub(super) preserve: bool,
    /// ZIP side-car metadata, present only when both the source and the
    /// staging archive are ZIP.
    // Read only where the side-car's compression methods exist (R0002-0059).
    #[cfg_attr(not(feature = "zip-read"), allow(dead_code))]
    pub(super) zip_extras: Option<&'a ZipSourceExtras>,
    /// FR-022 drop warnings, one per retained link or special entry.
    pub(super) warnings: &'a mut Vec<ArchiveWarning>,
}

impl RetainedSink<'_> {
    /// Whether `entry` is a retained file, whose payload the replay must read
    /// from the source. Agrees with [`Self::replay_unless_payload`] by
    /// construction: that method answers `true` for exactly these entries.
    fn needs_payload(&self, entry: &ArchiveEntry) -> bool {
        !self.removed.contains(&entry.id) && entry.entry_type == EntryType::File
    }

    /// Replay `entry` if it needs no payload, and say whether it does.
    ///
    /// A removed entry is skipped, a link or special entry is dropped with its
    /// warning, and a directory is written. A retained file is left alone and
    /// answered with `true`; the caller supplies its payload to
    /// [`Self::emit_file`].
    fn replay_unless_payload(&mut self, entry: &ArchiveEntry) -> Result<bool> {
        if self.removed.contains(&entry.id) {
            return Ok(false);
        }

        // link/special entries are dropped per FR-022; documented on the
        // public `commit_changes` rustdoc. The shared predicate keeps this
        // replay and the `validate_pending_commit` namespace gate in lockstep
        // (R0079-0037).
        //
        // Dropping is lossy, so it must not be silent: emit one warning per
        // dropped entry naming the path and the kind. `dropped_entry_kind` is
        // the same function `rewrite_drops_entry_type` is defined in terms of,
        // so a dropped entry can never fail to produce a warning.
        if let Some(kind) = dropped_entry_kind(entry.entry_type) {
            self.warnings
                .push(ArchiveWarning::dropped_unsupported_entry(
                    entry.path.as_str(),
                    kind,
                ));
            return Ok(false);
        }

        // Branch on `EntryType` (R0070-0006 / R0070-0007): running every
        // retained entry through the file-payload pipeline turned directories
        // into zero-byte files and materialized link payloads as regular
        // files.
        match entry.entry_type {
            EntryType::Directory => {
                self.emit_directory(entry)?;
                Ok(false)
            }
            // Handled by the FR-022 skip above; the arm stays so a new
            // `EntryType` variant forces a decision here.
            EntryType::Symlink | EntryType::HardLink | EntryType::Other => Ok(false),
            EntryType::File => Ok(true),
        }
    }

    /// Write a retained directory, at most once per path.
    ///
    /// R0002-0028: a retained directory carries mtime and mode like a retained
    /// file does, and `preserve_metadata` governs both. `add_directory` writes
    /// neither, so with preservation on the directory's mtime and mode are
    /// handed to the metadata-carrying `add_directory_with_metadata`; with it
    /// off, the writer's defaults apply.
    ///
    /// R0003-0010: the directory goes through `add_directory_with_metadata`,
    /// which consults and feeds the staging namespace itself — skip a header
    /// already written, reserve the path and mark the header emitted, then
    /// write (both undone if the write fails). A queued `add_directory_entry`
    /// for the same path then finds the header already out and writes
    /// nothing, so the retained record, metadata and all, is the only one.
    fn emit_directory(&mut self, entry: &ArchiveEntry) -> Result<()> {
        let (mtime, mode) = if self.preserve {
            (
                self.zip_entry(entry)
                    .map_or(entry.modified, |zip| zip.modified),
                entry.permissions,
            )
        } else {
            (None, None)
        };
        self.new_archive
            .add_directory_with_metadata(&entry.path, mtime, mode)
    }

    /// Write a retained file whose payload `reader` yields.
    ///
    /// One match on the backend routing; `preserve` only selects the writer
    /// method at each call site, so the streaming/staging decisions cannot
    /// drift between the metadata-preserving and plain variants. The write
    /// runs inside the staging archive's namespace transaction
    /// (`staged_file_add`), which reserves the path first (R0003-0010), so the
    /// queued adds that follow are checked against every path the rewrite has
    /// already written.
    fn emit_file(&mut self, entry: &ArchiveEntry, mut reader: &mut dyn Read) -> Result<()> {
        // Only the ZIP writer consumes this; without `zip-write` the
        // side-car lookup has no destination.
        // The field only exists under `zip-read`, and its only consumer is
        // the `zip-write` writer below (R0002-0059).
        #[cfg(feature = "zip-read")]
        #[cfg_attr(not(feature = "zip-write"), allow(unused_variables))]
        let compression_override = self.zip_entry(entry).map(|zip| zip.compression);
        #[cfg(not(feature = "zip-read"))]
        #[allow(unused_variables)]
        let compression_override: Option<()> = None;

        let preserve = self.preserve;
        #[cfg(feature = "zip-write")]
        let zip_metadata = self.zip_entry(entry).filter(|_| preserve).map(|zip| {
            let mut metadata = entry.clone();
            // Keep the ZIP listing's interpretation of the Timestamps.
            // Libarchive interprets DOS-only values in the local time zone.
            metadata.modified = zip.modified;
            metadata
        });
        self.new_archive
            .staged_file_add(ops::COMMIT_CHANGES, &entry.path, |backend| {
                match backend {
                    #[cfg(feature = "zip-write")]
                    WriteBackend::Zip(w) => {
                        if preserve {
                            w.add_file_from_reader_with_metadata(
                                &entry.path,
                                &mut reader,
                                zip_metadata.as_ref().unwrap_or(entry),
                                compression_override,
                            )?;
                        } else {
                            w.add_file_from_reader(&entry.path, &mut reader)?;
                        }
                    }
                    #[cfg(feature = "libarchive")]
                    WriteBackend::Libarchive(b) => {
                        let mut staged: std::fs::File;
                        let (mut payload, size): (&mut dyn Read, u64) = match entry.size {
                            Some(size) => (&mut reader, size),
                            None => {
                                // R0069-0065: libarchive needs a known entry size in
                                // the header, but the source format reports `None`
                                // (streaming-only formats whose uncompressed size
                                // isn't known until the decoder finishes). Stage to a
                                // tempfile so RAM is bounded by the streaming chunk,
                                // learn the size, then hand the staged file to the
                                // writer.
                                let (file, size) =
                                    stage_unknown_size_entry(&mut *reader, &entry.path)?;
                                staged = file;
                                (&mut staged, size)
                            }
                        };
                        if preserve {
                            b.add_file_from_reader_with_metadata(
                                &entry.path,
                                &mut payload,
                                size,
                                entry,
                            )?;
                        } else {
                            b.add_file_from_reader(&entry.path, &mut payload, size)?;
                        }
                    }
                }
                Ok(())
            })
    }

    fn zip_entry(&self, entry: &ArchiveEntry) -> Option<&super::ZipSourceEntryView> {
        self.zip_extras
            .and_then(|extras| extras.per_index.get(entry.id))
    }
}

/// The walk passed a retained file without delivering its payload.
///
/// The walk's contract is every target exactly once, in ascending id order,
/// and the replay only takes this route for a listing whose retained files
/// are already in that order — so this is a broken invariant rather than a
/// property of the archive.
fn replay_order_violation(entry: &ArchiveEntry) -> ArchiveError {
    ArchiveError::operation_blocked(
        ops::COMMIT_CHANGES,
        format!(
            "the source walk did not deliver retained entry '{}' (id {}) in listing order",
            entry.path, entry.id
        ),
    )
}

impl ArchiveState {
    /// Replay every retained entry of `self` into `sink`, in listing order.
    ///
    /// Returns how many times the source was opened and walked for payloads:
    /// one for the single traversal, one per retained file on the per-entry
    /// route, zero when nothing retained has a payload.
    pub(super) fn replay_retained_entries(&self, sink: &mut RetainedSink<'_>) -> Result<usize> {
        let entries = self.list_files()?;
        match self.replay_single_pass(entries, sink)? {
            Some(walks) => Ok(walks),
            None => self.replay_per_entry(entries, sink),
        }
    }

    /// Replay with one traversal of the source. `Ok(None)` means this route
    /// does not apply and nothing has been written; the caller falls back to
    /// [`Self::replay_per_entry`].
    ///
    /// The walk hands payloads over in ascending id order, while the rewrite
    /// must keep listing order. The two coincide for the libarchive reader the
    /// modify path uses (AD-0071) — its ids are listing positions — and the
    /// route is declined, before anything is written, for a listing where
    /// they would not. Entries without a payload (directories, dropped links,
    /// removed entries) are replayed between payloads as the listing reaches
    /// them, so the output order is the per-entry route's exactly.
    fn replay_single_pass(
        &self,
        entries: &[ArchiveEntry],
        sink: &mut RetainedSink<'_>,
    ) -> Result<Option<usize>> {
        let targets: Vec<PayloadTarget<'_>> = entries
            .iter()
            .filter(|entry| sink.needs_payload(entry))
            .map(|entry| PayloadTarget {
                id: entry.id,
                validated_path: entry.path.as_str(),
                declared_size: entry.size,
            })
            .collect();
        if targets.windows(2).any(|pair| pair[0].id >= pair[1].id) {
            return Ok(None);
        }

        // Position in `entries` of the next entry to replay.
        let mut cursor = 0usize;
        // Whether the walk reached the visitor at all: only a walk the backend
        // does not implement, refused before anything was written, may fall
        // back to the per-entry route.
        let mut delivered = false;
        let outcome = {
            let mut visit = |target: &PayloadTarget<'_>, reader: &mut dyn Read| -> Result<()> {
                delivered = true;
                while let Some(entry) = entries.get(cursor) {
                    cursor += 1;
                    if entry.id == target.id {
                        return sink.emit_file(entry, reader);
                    }
                    if sink.replay_unless_payload(entry)? {
                        return Err(replay_order_violation(entry));
                    }
                }
                Err(ArchiveError::operation_blocked(
                    ops::COMMIT_CHANGES,
                    format!(
                        "the source walk delivered entry id {} ('{}'), which the listing does not \
                         hold after the entries already replayed",
                        target.id, target.validated_path
                    ),
                ))
            };
            crate::backend::dispatch_read_archive(self, ops::COMMIT_CHANGES, |b| {
                b.visit_payloads_by_listing_id(&targets, &mut visit)
            })
        };
        match outcome {
            Ok(()) => {}
            Err(ArchiveError::NotImplemented { .. }) if !delivered => return Ok(None),
            Err(e) => return Err(e),
        }

        // Everything listed after the last payload.
        for entry in &entries[cursor..] {
            if sink.replay_unless_payload(entry)? {
                return Err(replay_order_violation(entry));
            }
        }
        Ok(Some(usize::from(!targets.is_empty())))
    }

    /// Replay with one source stream per retained file.
    ///
    /// Each stream reopens the source and walks it from the first header to
    /// the entry (see [`Self::retained_stream`]), so this costs a traversal
    /// per retained file. It is the route for a source backend with no
    /// single-traversal walk.
    pub(super) fn replay_per_entry(
        &self,
        entries: &[ArchiveEntry],
        sink: &mut RetainedSink<'_>,
    ) -> Result<usize> {
        let src = self.validated_source();
        let mut walks = 0usize;
        for entry in entries {
            if !sink.replay_unless_payload(entry)? {
                continue;
            }
            let mut stream = Self::retained_stream(&src, entry)?;
            walks += 1;
            sink.emit_file(entry, &mut stream)?;
        }
        Ok(walks)
    }
}
