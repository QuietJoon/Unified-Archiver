//! Bounded, one-traversal member fingerprints (AD 0079).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::archive::ArchiveState;
use crate::backend::{PayloadTarget, read_backend_view};
use crate::{ArchiveError, ExtractionLimits, ProgressCallback, Result};

pub(crate) const OP: &str = crate::Operation::ResolveMemberFingerprints.as_str();

/// Selection, limits and cancellation for member fingerprint resolution.
///
/// Defaults to every regular file whose listing has no CRC32, with default
/// [`ExtractionLimits`]. Explicit IDs also allow recomputing stored checksums.
#[derive(Default)]
pub struct MemberFingerprintOptions {
    ids: Option<BTreeSet<usize>>,
    limits: ExtractionLimits,
    progress: Option<Box<dyn ProgressCallback>>,
}

impl MemberFingerprintOptions {
    /// Resolve these listing IDs. Repeated IDs are coalesced; an empty selection
    /// performs no payload reads. Unknown IDs and non-files are rejected.
    #[must_use]
    pub fn entry_ids(mut self, ids: impl IntoIterator<Item = usize>) -> Self {
        self.ids = Some(ids.into_iter().collect());
        self
    }

    /// Set the limits applied to this operation.
    #[must_use]
    pub fn limits(mut self, limits: ExtractionLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Report cumulative selected payload bytes and cancel by returning
    /// `ControlFlow::Break(())`. The usual callback re-entrancy constraint applies.
    #[must_use]
    pub fn progress(mut self, progress: Box<dyn ProgressCallback>) -> Self {
        self.progress = Some(progress);
        self
    }
}

impl std::fmt::Debug for MemberFingerprintOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemberFingerprintOptions")
            .field("ids", &self.ids)
            .field("limits", &self.limits)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

/// CRC32 and the number of bytes actually decoded from one regular file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberFingerprint {
    crc32: u32,
    size: u64,
}

impl MemberFingerprint {
    /// CRC32 of the complete decoded payload (including zero for an empty file).
    pub fn crc32(&self) -> u32 {
        self.crc32
    }

    /// Measured uncompressed bytes, including for entries without a declared size.
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// Results of one payload traversal, keyed by stable listing ID.
///
/// The walk stops at its first failure. Completed results survive. A failure
/// while opening/reading a selected member is stored with that member; failures
/// opening or walking the container, cancellation and limits are pass errors.
/// Unvisited IDs are never represented by a successful or empty fingerprint.
#[derive(Debug)]
pub struct MemberFingerprintReport {
    entries: BTreeMap<usize, Result<MemberFingerprint>>,
    unvisited: Vec<usize>,
    pass_error: Option<ArchiveError>,
}

impl MemberFingerprintReport {
    /// Completed fingerprints and, at most, the first failed member.
    pub fn entries(&self) -> &BTreeMap<usize, Result<MemberFingerprint>> {
        &self.entries
    }

    /// Requested IDs without a member result, sorted by ID. This includes a
    /// partly read member interrupted by a limit or cancellation.
    pub fn unvisited_ids(&self) -> &[usize] {
        &self.unvisited
    }

    /// Container traversal, cancellation or policy error, if one stopped the pass.
    pub fn pass_error(&self) -> Option<&ArchiveError> {
        self.pass_error.as_ref()
    }

    /// Whether every requested member produced a complete fingerprint.
    pub fn is_success(&self) -> bool {
        self.pass_error.is_none()
            && self.unvisited.is_empty()
            && self.entries.values().all(Result::is_ok)
    }

    /// Take ownership of member results, unvisited IDs and the pass error.
    pub fn into_parts(
        self,
    ) -> (
        BTreeMap<usize, Result<MemberFingerprint>>,
        Vec<usize>,
        Option<ArchiveError>,
    ) {
        (self.entries, self.unvisited, self.pass_error)
    }
}

/// A backend must retain the scope of its failure; no guessed entry identity.
pub(crate) enum ScanFailure {
    Member { id: usize, error: ArchiveError },
    Pass(ArchiveError),
}

impl From<ArchiveError> for ScanFailure {
    fn from(error: ArchiveError) -> Self {
        Self::Pass(error)
    }
}

impl ScanFailure {
    pub(crate) fn member(id: usize, error: ArchiveError) -> Self {
        Self::Member { id, error }
    }

    pub(crate) fn consumer(id: usize, error: ArchiveError) -> Self {
        match error {
            ArchiveError::Corruption { .. } => Self::member(id, error),
            _ => Self::Pass(error),
        }
    }
}

pub(crate) type ScanResult = std::result::Result<(), ScanFailure>;

/// The push shape also works inside UnRAR's synchronous data callback.
pub(crate) trait FingerprintSink {
    fn checkpoint(&mut self) -> Result<()>;
    fn begin(&mut self, target: &PayloadTarget<'_>) -> Result<()>;
    fn chunk(&mut self, target: &PayloadTarget<'_>, bytes: &[u8]) -> Result<()>;
    fn finish(&mut self, target: &PayloadTarget<'_>) -> Result<()>;
}

/// Drain a selected borrowed reader without materializing its payload.
pub(crate) fn read_member(
    target: &PayloadTarget<'_>,
    reader: &mut dyn std::io::Read,
    sink: &mut dyn FingerprintSink,
) -> ScanResult {
    sink.begin(target)?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        // R0003-0023: an `Interrupted` read is retried, not reported as the
        // member's failure, so the sink sees real data only.
        let n = crate::ffi::common::read_retrying(reader, &mut buf).map_err(|error| {
            let path = Path::new(target.validated_path);
            let error = fingerprint_read_error(error, path, path);
            ScanFailure::member(target.id, error)
        })?;
        if n == 0 {
            break;
        }
        sink.chunk(target, &buf[..n])
            .map_err(|error| ScanFailure::consumer(target.id, error))?;
    }
    sink.finish(target)
        .map_err(|error| ScanFailure::consumer(target.id, error))
}

pub(crate) fn fingerprint_read_error(
    error: std::io::Error,
    member_path: &Path,
    io_path: &Path,
) -> ArchiveError {
    use crate::ffi::common::{EntryDecodeFailure, map_entry_read_error};
    if EntryDecodeFailure::is_carried_by(&error) {
        return map_entry_read_error(error, member_path);
    }
    ArchiveError::io(OP, io_path, error)
}

struct Collector<'a> {
    options: &'a mut MemberFingerprintOptions,
    entries: BTreeMap<usize, Result<MemberFingerprint>>,
    compressed_sizes: BTreeMap<usize, Option<u64>>,
    archive_size: u64,
    declared_total: Option<u64>,
    total: u64,
    size: u64,
    hasher: crc32fast::Hasher,
}

impl FingerprintSink for Collector<'_> {
    fn checkpoint(&mut self) -> Result<()> {
        notify(&mut self.options.progress, self.total, self.declared_total)
    }

    fn begin(&mut self, _target: &PayloadTarget<'_>) -> Result<()> {
        self.size = 0;
        self.hasher = crc32fast::Hasher::new();
        self.checkpoint()
    }

    fn chunk(&mut self, target: &PayloadTarget<'_>, bytes: &[u8]) -> Result<()> {
        let size = self.size.checked_add(bytes.len() as u64).ok_or_else(|| {
            ArchiveError::operation_blocked(OP, "Decoded member size exceeds u64::MAX")
        })?;
        let total = self.total.checked_add(bytes.len() as u64).ok_or_else(|| {
            ArchiveError::operation_blocked(OP, "Decoded total size exceeds u64::MAX")
        })?;
        let limits = &self.options.limits;
        if limits.max_file_size().exceeded_by(size) || limits.max_total_size().exceeded_by(total) {
            return Err(ArchiveError::operation_blocked(
                OP,
                format!(
                    "Decoded payload for entry {} exceeds the member or total byte limit",
                    target.id
                ),
            ));
        }
        if target.declared_size.is_some_and(|declared| size > declared) {
            return Err(ArchiveError::corruption(
                target.validated_path,
                "Decoded payload exceeds its declared size",
            ));
        }
        if let Some(compressed) = self.compressed_sizes[&target.id] {
            limits.check_ratio(size, compressed, target.validated_path, OP)?;
        }
        limits.check_ratio(total, self.archive_size, "Selected payload", OP)?;
        self.size = size;
        self.total = total;
        self.hasher.update(bytes);
        self.checkpoint()
    }

    fn finish(&mut self, target: &PayloadTarget<'_>) -> Result<()> {
        if target
            .declared_size
            .is_some_and(|declared| self.size != declared)
        {
            return Err(ArchiveError::corruption(
                target.validated_path,
                format!(
                    "Decoded {} bytes, expected {:?}",
                    self.size, target.declared_size
                ),
            ));
        }
        let crc32 = std::mem::take(&mut self.hasher).finalize();
        self.entries.insert(
            target.id,
            Ok(MemberFingerprint {
                crc32,
                size: self.size,
            }),
        );
        Ok(())
    }
}

fn notify(
    progress: &mut Option<Box<dyn ProgressCallback>>,
    processed: u64,
    total: Option<u64>,
) -> Result<()> {
    if let Some(progress) = progress
        && progress.on_progress(processed, total).is_break()
    {
        return Err(ArchiveError::Cancelled { operation: OP });
    }
    Ok(())
}

fn restate_policy(error: ArchiveError) -> ArchiveError {
    match error {
        ArchiveError::OperationBlocked { reason, .. } => {
            ArchiveError::operation_blocked(OP, reason)
        }
        error => error,
    }
}

pub(crate) fn resolve(
    archive: &ArchiveState,
    mut options: MemberFingerprintOptions,
) -> Result<MemberFingerprintReport> {
    notify(&mut options.progress, 0, None)?;
    let listing = archive
        .list_files_for_limits_budgeted(Some(options.limits.max_entry_count().as_usize()))
        .map_err(restate_policy)?;
    crate::security::check_archive_entry_count(listing.len(), &options.limits)
        .map_err(restate_policy)?;
    // A collapsed ZIP listing cannot establish that the default CRC-less
    // selection is empty: an omitted record may be the one needing a decode.
    if options.ids.as_ref().is_none_or(|ids| !ids.is_empty())
        && !archive.collapsed_names()?.is_empty()
    {
        return Err(ArchiveError::operation_blocked(
            OP,
            "ZIP listing omits duplicate records; member fingerprint coverage is incomplete",
        ));
    }
    let mut selected = Vec::new();
    if let Some(ids) = &options.ids {
        let by_id: BTreeMap<_, _> = listing.iter().map(|entry| (entry.id, entry)).collect();
        for &id in ids {
            let entry = *by_id.get(&id).ok_or_else(|| {
                ArchiveError::operation_blocked(
                    OP,
                    crate::error::invalid_id_reason(id, listing.len()),
                )
            })?;
            if !entry.is_file() {
                return Err(ArchiveError::operation_blocked(
                    OP,
                    format!("Entry {id} is not a regular file"),
                ));
            }
            selected.push(entry);
        }
    } else {
        selected.extend(
            listing
                .iter()
                .filter(|entry| entry.is_file() && entry.crc32.is_none()),
        );
    }
    crate::security::check_extraction_safe(&selected, &options.limits).map_err(restate_policy)?;
    let archive_size = if selected.is_empty() {
        0
    } else {
        archive.payload_size_for_ratio(OP)?
    };
    crate::security::check_archive_ratio(&selected, archive_size, &options.limits, OP)?;
    let targets: Vec<_> = selected
        .iter()
        .map(|entry| PayloadTarget {
            id: entry.id,
            validated_path: &entry.path,
            declared_size: entry.size,
        })
        .collect();
    let declared_total = selected
        .iter()
        .try_fold(0u64, |sum, entry| sum.checked_add(entry.size?));
    let compressed_sizes = selected
        .iter()
        .map(|entry| (entry.id, entry.compressed_size))
        .collect();
    let mut collector = Collector {
        options: &mut options,
        entries: BTreeMap::new(),
        compressed_sizes,
        archive_size,
        declared_total,
        total: 0,
        size: 0,
        hasher: crc32fast::Hasher::new(),
    };
    let result = if targets.is_empty() {
        Ok(())
    } else {
        read_backend_view(&archive.backend)
            .ok_or_else(|| ArchiveError::write_mode_only(OP))?
            .scan_member_fingerprints(&targets, &mut collector)
    };
    let pass_error = match result {
        Ok(()) => None,
        Err(ScanFailure::Member { id, error }) => {
            collector
                .entries
                .insert(id, Err(archive.restate_staged_volume_error(OP, error)));
            None
        }
        Err(ScanFailure::Pass(error)) => Some(archive.restate_staged_volume_error(OP, error)),
    };
    let unvisited = targets
        .iter()
        .filter(|target| !collector.entries.contains_key(&target.id))
        .map(|target| target.id)
        .collect();
    Ok(MemberFingerprintReport {
        entries: collector.entries,
        unvisited,
        pass_error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{ErrorKind, Read};

    /// Larger than one 64 KiB read, so the second failure lands between two
    /// reads of the same member.
    const PAYLOAD_LEN: usize = 200_000;

    fn payload() -> Vec<u8> {
        (0..PAYLOAD_LEN).map(|i| (i * 7 % 251) as u8).collect()
    }

    fn target() -> PayloadTarget<'static> {
        PayloadTarget {
            id: 3,
            validated_path: "dir/member.bin",
            declared_size: Some(PAYLOAD_LEN as u64),
        }
    }

    /// Fails at each listed offset once with `failure`, then hands out the
    /// bytes from there, never reading across the next failure point.
    struct ScriptedReader {
        data: Vec<u8>,
        pos: usize,
        fail_at: Vec<usize>,
        failure: ErrorKind,
    }

    impl Read for ScriptedReader {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.fail_at.first() == Some(&self.pos) {
                self.fail_at.remove(0);
                return Err(std::io::Error::new(self.failure, "scripted read failure"));
            }
            let stop = self.fail_at.first().copied().unwrap_or(self.data.len());
            let n = buf.len().min(stop - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    /// Records what `read_member` hands the sink.
    #[derive(Default)]
    struct Recorder {
        begun: usize,
        chunk_lens: Vec<usize>,
        bytes: Vec<u8>,
        finished: usize,
    }

    impl FingerprintSink for Recorder {
        fn checkpoint(&mut self) -> Result<()> {
            Ok(())
        }

        fn begin(&mut self, _target: &PayloadTarget<'_>) -> Result<()> {
            self.begun += 1;
            Ok(())
        }

        fn chunk(&mut self, _target: &PayloadTarget<'_>, bytes: &[u8]) -> Result<()> {
            self.chunk_lens.push(bytes.len());
            self.bytes.extend_from_slice(bytes);
            Ok(())
        }

        fn finish(&mut self, _target: &PayloadTarget<'_>) -> Result<()> {
            self.finished += 1;
            Ok(())
        }
    }

    /// An `Interrupted` read is retried: the sink receives every real byte
    /// once, gets no chunk for a failed attempt, and the member finishes.
    #[test]
    fn read_member_retries_an_interrupted_read() {
        let mut reader = ScriptedReader {
            data: payload(),
            pos: 0,
            fail_at: vec![0, 70_000],
            failure: ErrorKind::Interrupted,
        };
        let mut sink = Recorder::default();

        match read_member(&target(), &mut reader, &mut sink) {
            Ok(()) => {}
            Err(ScanFailure::Member { id, error }) => {
                panic!("an interrupted read is retried, got member {id}: {error:?}")
            }
            Err(ScanFailure::Pass(error)) => {
                panic!("an interrupted read is retried, got pass error {error:?}")
            }
        }
        assert!(reader.fail_at.is_empty(), "both interruptions were served");
        assert_eq!(sink.bytes, payload());
        assert!(
            sink.chunk_lens.iter().all(|&n| n > 0),
            "no chunk for a failed attempt: {:?}",
            sink.chunk_lens
        );
        assert_eq!((sink.begun, sink.finished), (1, 1));
    }

    /// Any other read error still fails the member it was reading, as
    /// `Io { operation: OP }` on the member's path with the reader's error
    /// kept as the source.
    #[test]
    fn read_member_reports_any_other_read_error_against_the_member() {
        for kind in [ErrorKind::Other, ErrorKind::BrokenPipe, ErrorKind::TimedOut] {
            let mut reader = ScriptedReader {
                data: payload(),
                pos: 0,
                fail_at: vec![70_000],
                failure: kind,
            };
            let mut sink = Recorder::default();

            match read_member(&target(), &mut reader, &mut sink) {
                Err(ScanFailure::Member {
                    id: 3,
                    error:
                        ArchiveError::Io {
                            operation,
                            path,
                            source,
                        },
                }) => {
                    assert_eq!(operation, OP, "{kind:?}");
                    assert_eq!(path, std::path::Path::new("dir/member.bin"), "{kind:?}");
                    assert_eq!(source.kind(), kind, "{kind:?}");
                }
                Err(ScanFailure::Member { id, error }) => {
                    panic!("{kind:?}: expected Io on member 3, got member {id}: {error:?}")
                }
                Err(ScanFailure::Pass(error)) => {
                    panic!("{kind:?}: expected a member failure, got pass error {error:?}")
                }
                Ok(()) => panic!("{kind:?}: a non-Interrupted read error must fail the member"),
            }
            assert_eq!(
                sink.finished, 0,
                "{kind:?}: a failed member is not finished"
            );
        }
    }
}
