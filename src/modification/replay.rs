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
use crate::archive::{ArchiveBackend, ArchiveState, WriteArchiveBackend};
use crate::backend::PayloadTarget;
use crate::entry::{ArchiveEntry, EntryType};
use crate::error::{ArchiveError, ArchiveWarning, Result, ops};
use crate::write_namespace::NamespaceTracker;
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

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
    /// The source archive's path, for the errors that name it.
    pub(super) source_path: &'a Path,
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
    /// neither, so with preservation on the directory goes to the backend's
    /// metadata-carrying writer, selected by the same backend match the file
    /// arm uses so the two cannot drift.
    ///
    /// R0003-0010: that writer bypasses `add_directory`, so the replay keeps
    /// the staging namespace itself — skip a header already written, reserve
    /// the path, write, then mark the header emitted — exactly as
    /// `add_directory` does. A queued `add_directory_entry` for the same path
    /// then finds the header already out and writes nothing, so the retained
    /// record, metadata and all, is the only one.
    fn emit_directory(&mut self, entry: &ArchiveEntry) -> Result<()> {
        if !self.preserve {
            // `add_directory` consults and feeds the staging namespace itself.
            return self.new_archive.add_directory(&entry.path);
        }
        let namespace = staging_namespace(&mut self.new_archive.write_namespace)?;
        if namespace.dir_already_emitted(&entry.path) {
            return Ok(());
        }
        namespace.record_dir(ops::COMMIT_CHANGES, &entry.path)?;
        #[cfg(feature = "zip-write")]
        let zip_mtime = self
            .zip_entry(entry)
            .map_or(entry.modified, |zip| zip.modified);
        match &mut self.new_archive.backend {
            #[cfg(feature = "zip-write")]
            ArchiveBackend::Write(WriteArchiveBackend::ZipWriter(w)) => {
                w.add_directory_entry_with_metadata(&entry.path, zip_mtime, entry.permissions)?
            }
            #[cfg(feature = "libarchive")]
            ArchiveBackend::Write(WriteArchiveBackend::Libarchive(b)) => {
                b.add_directory_entry_with_metadata(&entry.path, entry.modified, entry.permissions)?
            }
            #[allow(unreachable_patterns)]
            _ => self.new_archive.add_directory(&entry.path)?,
        }
        staging_namespace(&mut self.new_archive.write_namespace)?.mark_dir_emitted(&entry.path);
        Ok(())
    }

    /// Write a retained file whose payload `reader` yields.
    ///
    /// One match on the backend routing; `preserve` only selects the writer
    /// method at each call site, so the streaming/staging decisions cannot
    /// drift between the metadata-preserving and plain variants. The path is
    /// recorded in the staging namespace before a backend writer that bypasses
    /// it runs (R0003-0010), so the queued adds that follow are checked
    /// against every path the rewrite has already written.
    fn emit_file(&mut self, entry: &ArchiveEntry, mut reader: &mut dyn Read) -> Result<()> {
        let streamable_size = entry.size;
        #[cfg(not(feature = "libarchive"))]
        let _ = streamable_size;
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
            // Libarchive interprets DOS-only timestamps in the local time zone.
            metadata.modified = zip.modified;
            metadata
        });
        match &mut self.new_archive.backend {
            #[cfg(feature = "zip-write")]
            ArchiveBackend::Write(WriteArchiveBackend::ZipWriter(w)) => {
                staging_namespace(&mut self.new_archive.write_namespace)?
                    .record_file(ops::COMMIT_CHANGES, &entry.path)?;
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
            ArchiveBackend::Write(WriteArchiveBackend::Libarchive(b)) => {
                staging_namespace(&mut self.new_archive.write_namespace)?
                    .record_file(ops::COMMIT_CHANGES, &entry.path)?;
                match streamable_size {
                    Some(size) => {
                        if preserve {
                            b.add_file_from_reader_with_metadata(
                                &entry.path,
                                &mut reader,
                                size,
                                entry,
                            )?;
                        } else {
                            b.add_file_from_reader(&entry.path, &mut reader, size)?;
                        }
                    }
                    None => {
                        // R0069-0065: libarchive needs a known entry size in
                        // the header, but the source format reports `None`
                        // (streaming-only formats whose uncompressed size
                        // isn't known until the decoder finishes). Stage to a
                        // tempfile so RAM is bounded by the streaming chunk,
                        // learn the size, then hand the staged file to the
                        // writer.
                        let (mut staged, size) = stage_unknown_size_entry(reader, &entry.path)?;
                        if preserve {
                            b.add_file_from_reader_with_metadata(
                                &entry.path,
                                &mut staged,
                                size,
                                entry,
                            )?;
                        } else {
                            b.add_file_from_reader(&entry.path, &mut staged, size)?;
                        }
                    }
                }
            }
            // `add_file_from_data` records the path in the staging namespace
            // itself.
            _ => {
                let mut data = Vec::new();
                reader
                    .read_to_end(&mut data)
                    .map_err(|e| ArchiveError::io(ops::COMMIT_CHANGES, self.source_path, e))?;
                self.new_archive.add_file_from_data(&entry.path, &data)?;
            }
        }
        Ok(())
    }

    #[cfg(any(feature = "zip-read", feature = "zip-write"))]
    fn zip_entry(&self, entry: &ArchiveEntry) -> Option<&super::ZipSourceEntryView> {
        self.zip_extras
            .and_then(|extras| extras.per_index.get(entry.id))
    }
}

/// The staging archive's namespace tracker.
///
/// `create_private` always gives the staging archive one, so its absence is a
/// broken invariant; the replay refuses rather than write entries no ledger
/// has seen.
fn staging_namespace(slot: &mut Option<NamespaceTracker>) -> Result<&mut NamespaceTracker> {
    slot.as_mut().ok_or_else(|| {
        ArchiveError::operation_blocked(
            ops::COMMIT_CHANGES,
            "the staging archive has no namespace tracker to record retained entries in",
        )
    })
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
