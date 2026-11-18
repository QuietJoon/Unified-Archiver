//! Native Rust 7z backend using the `sevenz-rust2` crate
//!
//! This backend provides native 7z operations with CRC32 support.
//! sevenz-rust2 is a maintained fork with Rust 2024 edition support.

use crate::entry::{ArchiveEntry, EntryType};
use crate::error::{ArchiveError, ArchiveWarning, Result, UnsupportedEntryKind};
use crate::ffi::common::{
    EntryDecodeFailure, StagedEntryWrite, check_extraction_cancelled, entry_cancel_hook,
    map_entry_read_error, normalize_path, read_entry_to_memory_capped, read_retrying,
    unix_mode_is_symlink, write_entry_atomically,
};
use crate::format::ArchiveFormat;
use crate::fs_identity::{FileIdentity, identity_drift};
use crate::options::ProgressCallback;
use crate::payload_window::PayloadWindow;
use crate::security::{canonicalize_dest_base, sanitize_entry_path, sanitize_entry_path_with_base};
use crate::volume_chain::VolumeChain;
use once_cell::sync::OnceCell;
use sevenz_rust2::{ArchiveReader, Password};
use std::path::{Path, PathBuf};

/// Native Rust 7z archive wrapper
///
/// Provides 7z operations with CRC32 from metadata when available.
///
/// **Caching (AD 0065):** the parsed listing is memoised in `listing`
/// so the header/TOC parse is paid once per handle — the first
/// `list_files` call walks a fresh reader; later calls clone the
/// snapshot. Extraction paths still open their own reader because
/// sevenz-rust2's walk API consumes it.
///
/// **Identity binding (OI-0001-002):** because every later operation
/// re-opens the archive *by pathname*, the memoised listing can end up
/// describing a file that is no longer the one being read. `identity`
/// pins the archive file the handle is bound to — the internal
/// `open_reader` binds it on the first re-open and compares on every one
/// after it, so a same-name replacement is refused instead of read.
///
/// **In-place offset reads (DEF-001):** `path` need not name a bare
/// `.7z`. It may name a self-extracting executable whose real archive
/// starts at `payload_offset`, in which case every reader is built over
/// a `PayloadWindow` rather than over the raw `File` — see the
/// crate-internal `open_at_offset`.
pub struct SevenZArchive {
    path: PathBuf,
    password: Option<crate::Password>,
    /// Byte offset of the 7z signature within `path`. `0` for an
    /// ordinary `.7z`; non-zero only for an SFX payload opened where it
    /// lies. See [`Self::open_at_offset`].
    payload_offset: u64,
    listing: OnceCell<std::sync::Arc<Vec<ArchiveEntry>>>,
    /// The archive file this handle is bound to, captured lazily at the
    /// first `open_reader` — normally the listing walk, i.e. exactly
    /// when the AD 0065 snapshot is taken.
    ///
    /// `OnceCell` rather than a plain field because the constructor is
    /// file-untouching (AD 0052): a `stat` in `open()` would move the
    /// missing-file error from the first operation to `open()` and break
    /// the documented first-operation-validation contract.
    identity: OnceCell<FileIdentity>,

    /// The continuation volumes this handle is bound to (R0002-0007).
    ///
    /// `identity` above covers `self.path` and nothing else, but a 7z volume
    /// set is one archive split across files, and every operation rescans the
    /// directory and reopens the parts by name. A `VolumeChain` protects its
    /// descriptors for the length of one operation; it cannot speak for the
    /// next one. So replacing `.002` between listing and extraction served
    /// cached metadata from the first part while reading bytes from a
    /// different archive, with the first part's identity check still passing.
    ///
    /// Binding the ordered `(path, identity)` list on first open and comparing
    /// it on every later open is what closes that. `OnceCell` for the same
    /// reason `identity` is one: the constructor must not touch the
    /// filesystem (AD 0052).
    volume_binding: OnceCell<Vec<(PathBuf, FileIdentity)>>,
}

impl SevenZArchive {
    /// Open 7z archive for reading.
    ///
    /// **Validation timing (AD 0052):** first-operation validation — the
    /// crate-wide contract, not a per-backend quirk. Only the path is
    /// stored; the 7z header signature, table of contents, and any
    /// LZMA/LZMA2 codec requirements are not parsed until the caller
    /// invokes `list_files`, `extract_*`, or `test_integrity`, so corrupt
    /// or non-7z inputs surface their error from that first operation
    /// rather than from `open()`. The TOC parse is memoised in `listing`
    /// (AD 0065), so it is paid once per handle. Callers who want the
    /// check *now* call [`crate::Archive::validate`] (or
    /// [`crate::backend::ReadBackend::validate`]), which forces exactly
    /// this parse and leaves it cached — it is not `validate_integrity`,
    /// which decodes every payload.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::at_offset(path.as_ref().to_path_buf(), 0)
    }

    /// Open the 7z archive that starts at `offset` bytes into `path`,
    /// reading it where it lies (DEF-001).
    ///
    /// This is the in-place answer to a self-extracting 7z: instead of
    /// copying `[offset, EOF)` out to a tempfile and opening that (AD
    /// 0040, and the payload ceiling that copy forces), every reader is
    /// built over a [`PayloadWindow`] that makes byte `offset` look like
    /// byte 0. No temp space is consumed and no payload-sized copy is
    /// made before the first entry can be listed.
    ///
    /// **No offset agreement check is needed, or possible.**
    /// `sevenz_rust2::Archive::read` requires the six-byte
    /// `7z\xBC\xAF\x27\x1C` signature at *stream position 0* and
    /// searches for nothing, so the window's base is definitionally the
    /// archive start: a wrong `offset` fails the signature check at the
    /// first operation rather than opening something bogus at a
    /// plausible-looking position. Callers that want a cheap pre-flight
    /// (`Archive::try_open_in_place` does) probe the magic themselves
    /// before calling this.
    ///
    /// **Validation timing (AD 0052) is unchanged.** Like
    /// [`SevenZArchive::open`], this parses nothing — it only records
    /// the path and the offset. A payload that carries 7z magic but is
    /// corrupt fails at the *first operation*, exactly as an ordinary
    /// corrupt `.7z` does.
    ///
    /// **`password` composes without interacting with the offset**, which
    /// is why there is one constructor and not a 2x2 matrix: the password
    /// is consulted only when a coder needs it and the offset only when a
    /// reader is built.
    ///
    /// **Modify mode cannot reach this.** `Archive::is_solid` has a
    /// Modify-mode 7z probe that reopens the source by pathname through
    /// `SevenZArchive::open` — i.e. at offset 0, which would answer for
    /// the SFX stub rather than the payload. It is unreachable for an
    /// offset handle: the probe is gated on `ArchiveMode::Modify`, and
    /// offset opens produce Read-mode handles only
    /// (`Archive::try_open_in_place` builds them via `new_read`).
    /// Stated rather than defended against, so that a future
    /// Modify-mode offset open trips this note instead of silently
    /// probing the wrong bytes.
    pub(crate) fn open_at_offset(
        path: impl AsRef<Path>,
        offset: u64,
        password: Option<&str>,
    ) -> Result<Self> {
        let mut archive = Self::at_offset(path.as_ref().to_path_buf(), offset)?;
        archive.password = password.map(crate::Password::new);
        Ok(archive)
    }

    /// The one constructor, so a new field cannot be initialised two
    /// different ways in two places.
    fn at_offset(path: PathBuf, payload_offset: u64) -> Result<Self> {
        Ok(Self {
            path,
            password: None,
            payload_offset,
            listing: OnceCell::new(),
            identity: OnceCell::new(),
            volume_binding: OnceCell::new(),
        })
    }

    /// Open encrypted 7z archive with password.
    ///
    /// Same first-operation validation as [`SevenZArchive::open`].
    /// Password correctness is verified at extraction time; a wrong
    /// password surfaces as `ArchiveError::Password` from the `extract_*`
    /// paths. [`crate::Archive::validate`] parses metadata only, so it
    /// does **not** report a bad password.
    pub fn open_with_password(path: impl AsRef<Path>, password: &str) -> Result<Self> {
        let mut archive = Self::open(path)?;
        archive.password = Some(crate::Password::new(password));
        Ok(archive)
    }

    /// Get archive path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The archive file this handle is bound to, or `None` if no
    /// operation has opened a reader yet.
    ///
    /// Exists so [`crate::Archive::payload_size_for_ratio`] can
    /// revalidate before the `stat` that produces the compression-ratio
    /// denominator: that stat is a by-path re-resolution the facade does
    /// on its own, outside every backend's bracket, while the numerator
    /// comes from the cached listing.
    pub(crate) fn bound_identity(&self) -> Option<FileIdentity> {
        self.identity.get().copied()
    }

    /// Bind — or re-check — the archive file this handle reads from.
    ///
    /// `found` is a *best-effort* capture: `None` means the `stat`
    /// failed. The first successful capture becomes the binding; every
    /// later one must match it. A capture that fails **after** a binding
    /// exists is a refusal, not a skip — a file that vanished under a
    /// live handle is exactly as disqualifying as one that was swapped,
    /// which is the same fail-closed rule
    /// [`FileIdentity::revalidate`] applies.
    /// Compare against an existing binding — never create one.
    ///
    /// The *pre*-open half of [`Self::open_reader`]'s bracket. It cannot
    /// bind, because at that point nothing has proved the file is an
    /// archive at all: AD 0052 makes the first operation the validator,
    /// and a first operation against a 7z a producer is still writing
    /// fails (the 7z directory lives at the end). Binding there recorded
    /// the half-written `len` and then refused the retry against the
    /// finished file as a swap — a permanent refusal on a healthy
    /// archive nobody touched. Binding happens in the post-open half
    /// ([`Self::bind_or_check_identity`]) instead, once the native open
    /// has succeeded.
    ///
    /// No swap coverage is lost: once a binding exists this compares on
    /// every call, before the native open reads a byte.
    fn check_identity_if_bound(&self, found: Option<FileIdentity>, op: &'static str) -> Result<()> {
        let Some(&expected) = self.identity.get() else {
            return Ok(());
        };
        match found {
            Some(found) if found == expected => Ok(()),
            found => Err(identity_drift(expected, found, &self.path, op)),
        }
    }

    fn bind_or_check_identity(&self, found: Option<FileIdentity>, op: &'static str) -> Result<()> {
        let expected = match found {
            // The first successful capture wins and becomes the binding.
            // `get_or_init` returns the *winner's* value, so a racing
            // loser is compared against it instead of silently
            // overwriting it.
            Some(found) => *self.identity.get_or_init(|| found),
            None => match self.identity.get() {
                // Never bound and still unable to stat: capture stays
                // best-effort, and the native open below remains the
                // authority on whether the file is usable at all.
                None => return Ok(()),
                Some(&expected) => expected,
            },
        };
        match found {
            Some(found) if found == expected => Ok(()),
            found => Err(identity_drift(expected, found, &self.path, op)),
        }
    }

    /// Open a 7z ArchiveReader with the stored path and password.
    ///
    /// Maps wrong-password / encryption-required failures to
    /// [`ArchiveError::Password`] (R0070-0049). The previous mapping
    /// collapsed every sevenz-rust2 error onto `ArchiveError::Format`,
    /// breaking the API contract that says wrong passwords surface as
    /// `Password { .. }`.
    ///
    /// # Identity binding (OI-0001-002)
    ///
    /// Every 7z operation routes through here, so this is the one place
    /// the by-pathname re-open happens — and therefore the one place the
    /// handle can be bound to the archive *file*. The native open is
    /// bracketed: [`Self::check_identity_if_bound`] before, so the reader
    /// is built from the file this handle is bound to, and
    /// [`Self::bind_or_check_identity`] after, so a swap *during* the
    /// open cannot leave a foreign reader in the caller's hands. The
    /// first *successful* open binds; on the facade path that is the
    /// listing walk, i.e. exactly when the AD 0065 snapshot is taken, so
    /// the snapshot and every later read provably describe one file.
    /// A failed open binds nothing, which is what keeps the AD 0052
    /// retry-a-still-being-written-archive shape working — see
    /// [`Self::check_identity_if_bound`].
    ///
    /// A drift here is [`ArchiveError::OperationBlocked`] carrying
    /// "identity changed" — deliberately a different variant *and* a
    /// disjoint vocabulary from the per-entry name/cardinality guards,
    /// which stay `ArchiveError::Format` with "listing drift" and are
    /// **not** superseded: they still catch a same-inode same-length
    /// in-place rewrite, any same-length replacement off Unix, the
    /// accepted stat-to-open window, and plain index-bookkeeping bugs.
    ///
    /// `op` is the caller's operation label, so the refusal names the
    /// public call the user actually made rather than a fixed
    /// open-family placeholder.
    ///
    /// Identity comes from a path `stat` rather than an `fstat` of the
    /// descriptor being read. Since DEF-001 this method *does* own the
    /// `File` — the in-place window has to be built over it — so an
    /// `fstat` binding is now mechanically possible and would close the
    /// residual stat-to-open window that DCR-007 / R0081 I6 accept.
    /// It is deliberately not done here: it would change what the
    /// binding *is* for every 7z handle, which is a change to the
    /// identity contract rather than to offset reads, and belongs to
    /// its own ticket alongside the same move for the other backends.
    /// The residual window is unchanged by this ticket, not widened.
    /// The source this handle reads from: one file, or the volumes of a
    /// numerically split set that the archive actually consumes.
    ///
    /// **Why this is cheap for the common case.** A `.7z` with no numeric
    /// suffix cannot be a volume member, so the name is checked first and an
    /// ordinary archive never pays for a directory scan.
    ///
    /// **Which volumes are read (ticgit f8a4c499).** A byte-split set has
    /// nothing in its bytes to mark a boundary between volumes, but the
    /// archive does say where it *ends*: the 32-byte start header at the front
    /// of `.001` records the offset and size of the end header, so
    /// `32 + next_header_offset + next_header_size` is the archive's whole
    /// length. The chain is the shortest prefix of the named volumes whose
    /// cumulative length reaches that end, opened one volume at a time — a
    /// volume past it is never opened, never joined and never reported as
    /// consumed. A `.004` left over from an older, longer run is therefore not
    /// part of the archive, and a complete `.001` beside a stray `.003` reads
    /// on its own although the names call the set incomplete.
    ///
    /// **Why a missing volume is refused here and not while reading.** A hole
    /// before the declared end is invisible to the reader — the later parts
    /// simply land at the wrong offsets and the archive reads as corrupt.
    /// That is the opposite of RAR, where a volume names itself and its
    /// absence is reportable. So the chain is refused as
    /// [`ArchiveError::MissingVolume`], naming the path to supply, as soon as
    /// the volumes present run out short of the declared end, rather than
    /// surfacing later as "Invalid 7z", which would send the caller looking
    /// for a damaged file instead of a missing one. That includes a set
    /// truncated at its tail, which its names alone cannot reveal.
    ///
    /// **When the start header declares nothing usable** — zeroed (an archive
    /// whose writer never finished), failing its CRC, or not a 7z start header
    /// at all — there is no end to cut at, and the set is refused rather than
    /// joined by name. Joining every named volume is what the cut exists to
    /// stop: for a zeroed header sevenz-rust2 searches the tail of whatever it
    /// is given for an end header, so a stray past the real end could supply
    /// one and be reported as consumed. A name report that finds a gap makes
    /// the refusal a [`ArchiveError::MissingVolume`] (the gap cannot be ruled
    /// out); with the names complete it is a `Format` error naming the start
    /// header. A lone `.001` is not a set and keeps the parser's own handling.
    ///
    /// **Once a chain is bound** (R0002-0007), later operations reopen exactly
    /// that chain and compare every part's identity — see
    /// [`Self::reopen_bound_chain`]. Re-deriving it instead would let a
    /// replaced part change the arithmetic first: a shortened `.002` reads as
    /// a missing volume past the end rather than as the swap it is.
    fn volume_chain_for(&self, op: &'static str) -> Result<VolumeChain> {
        if let Some(bound) = self.volume_binding.get() {
            return self.reopen_bound_chain(bound, op);
        }
        let Some(candidates) = self.volume_candidates()? else {
            let file = std::fs::File::open(&self.path)
                .map_err(|e| ArchiveError::io("open", self.path.clone(), e))?;
            return VolumeChain::single(file)
                .map_err(|e| ArchiveError::io("measure", self.path.clone(), e));
        };
        let (chain, paths) = self.consumed_chain(&candidates)?;
        // R0002-0007: bind the whole ordered chain, not just the first part.
        self.bind_or_check_volume_set(&paths, &chain, op)?;
        Ok(chain)
    }

    /// Reopen the chain this handle bound, part by part, and refuse it unless
    /// every part is still the file that was bound (R0002-0007).
    ///
    /// The binding is the archive the cached listing describes, so this is
    /// the chain a later operation must read: the same paths, each still
    /// carrying the identity it had. Files that appeared since — a stray
    /// past the declared end, a second spelling of a volume number — are not
    /// part of it and are not opened; whether they would change the chain is
    /// a question for a fresh handle, which derives its own.
    fn reopen_bound_chain(
        &self,
        bound: &[(PathBuf, FileIdentity)],
        op: &'static str,
    ) -> Result<VolumeChain> {
        let paths: Vec<PathBuf> = bound.iter().map(|(path, _)| path.clone()).collect();
        let gone = |path: &Path, e: std::io::Error| {
            ArchiveError::operation_blocked(
                op.to_string(),
                format!(
                    "7z volume set for {} changed since this handle was opened: volume {} can \
                     no longer be opened ({e}). The cached listing describes the original set, \
                     so {op} is refused — reopen the archive to operate on the current volumes",
                    self.path.display(),
                    path.display()
                ),
            )
        };
        let Some((first, rest)) = paths.split_first() else {
            return Err(ArchiveError::operation_blocked(
                op.to_string(),
                "7z volume binding is empty; this is a library invariant bug",
            ));
        };
        let mut chain =
            VolumeChain::open(std::slice::from_ref(first)).map_err(|e| gone(first, e))?;
        for path in rest {
            chain.push(path).map_err(|e| gone(path, e))?;
        }
        self.bind_or_check_volume_set(&paths, &chain, op)?;
        Ok(chain)
    }

    /// Open the prefix of `candidates.run` the archive needs, and return it
    /// with the paths it was opened from (ticgit f8a4c499).
    ///
    /// Volumes are opened one at a time and only while the chain is short of
    /// what it needs — first the start header, then the declared end — so the
    /// parts the chain holds are exactly the parts it opened.
    fn consumed_chain(&self, candidates: &VolumeCandidates) -> Result<(VolumeChain, Vec<PathBuf>)> {
        let open_error = |e| ArchiveError::io("open volume", self.path.clone(), e);
        let run = &candidates.run;
        let Some(first) = run.first() else {
            // Volume 1 itself is absent or ambiguous: nothing can be read.
            return Err(candidates.cannot_continue(&self.path, Shortfall::FirstVolume));
        };

        let mut chain = VolumeChain::open(std::slice::from_ref(first)).map_err(open_error)?;
        let mut used = 1;
        let header_end = self.payload_offset.saturating_add(START_HEADER_LEN);
        while chain.total_len() < header_end && used < run.len() {
            chain.push(&run[used]).map_err(open_error)?;
            used += 1;
        }
        if chain.total_len() < header_end {
            // The start header itself continues into a volume that is not
            // there, so the archive certainly needs it.
            let have = chain.total_len();
            return Err(candidates.cannot_continue(&self.path, Shortfall::StartHeader { have }));
        }

        let declared = declared_end(&mut chain, self.payload_offset)
            .map_err(|e| ArchiveError::io("read start header", self.path.clone(), e))?;
        let end = match declared {
            Ok(end) => end,
            Err(why) => return Err(candidates.no_declared_end(&self.path, first, why)),
        };
        while chain.total_len() < end && used < run.len() {
            chain.push(&run[used]).map_err(open_error)?;
            used += 1;
        }
        if chain.total_len() < end {
            let have = chain.total_len();
            return Err(
                candidates.cannot_continue(&self.path, Shortfall::DeclaredEnd { end, have })
            );
        }

        std::io::Seek::rewind(&mut chain)
            .map_err(|e| ArchiveError::io("rewind volume chain", self.path.clone(), e))?;
        Ok((chain, run[..used].to_vec()))
    }

    /// The volume files the memoised listing read, in read order — `.001`
    /// first, since that is where the start header is — an empty list when
    /// that is the file the handle was opened on alone, or `None` until a
    /// listing has succeeded (ticgit f8a4c499).
    ///
    /// That is the chain [`Self::volume_chain_for`] bound, cut at the start
    /// header's declared end. The facade turns the empty list into the path
    /// the caller opened.
    pub(crate) fn consumed_volumes(&self) -> Option<Vec<PathBuf>> {
        self.listing.get()?;
        Some(
            self.volume_binding
                .get()
                .map(|bound| bound.iter().map(|(path, _)| path.clone()).collect())
                .unwrap_or_default(),
        )
    }

    /// Bind the ordered volume set on first use, and refuse any later open
    /// whose set differs (R0002-0007).
    ///
    /// Three things can change between operations and all three are refused:
    /// a part's contents (its identity differs), the membership of the chain
    /// (a part added or removed), and its order (a rename that reshuffles the
    /// numbering). Any of them means the cached listing describes an archive
    /// that no longer exists on disk.
    ///
    /// The chain is the volumes the archive consumes, cut at the start
    /// header's declared end (ticgit f8a4c499), and once bound it is reopened
    /// by path ([`Self::reopen_bound_chain`]) rather than re-derived from the
    /// directory. So a file that appears after the listing — a stray past
    /// the declared end, or a second spelling of a volume number — is not a
    /// change of membership: it holds none of the bytes the listing
    /// describes, and the bound handle never opens it. A replaced, renamed or
    /// removed part of the chain still refuses.
    ///
    /// Identities come from the chain's own `fstat`s on descriptors it already
    /// holds, so the comparison names the exact inodes about to be read rather
    /// than whatever a fresh path `stat` would find.
    ///
    /// Like [`Self::bind_or_check_identity`], the first successful capture
    /// wins: `get_or_init` returns the winner's value, so a racing loser is
    /// compared against the binding instead of overwriting it.
    fn bind_or_check_volume_set(
        &self,
        paths: &[PathBuf],
        chain: &VolumeChain,
        op: &'static str,
    ) -> Result<()> {
        let found: Vec<(PathBuf, FileIdentity)> =
            paths.iter().cloned().zip(chain.part_identities()).collect();
        let expected = self.volume_binding.get_or_init(|| found.clone());
        if *expected == found {
            return Ok(());
        }

        // Name the first difference. A caller staring at a refusal needs to
        // know which part moved, not merely that something did.
        let detail = expected
            .iter()
            .zip(found.iter())
            .find(|(was, now)| was != now)
            .map(|(was, now)| {
                if was.0 == now.0 {
                    format!(
                        "volume {} changed (bound to {:?}, now {:?})",
                        was.0.display(),
                        was.1,
                        now.1
                    )
                } else {
                    format!(
                        "volume order changed ({} took the place of {})",
                        now.0.display(),
                        was.0.display()
                    )
                }
            })
            .unwrap_or_else(|| {
                format!(
                    "the volume set changed size (bound to {} part(s), now {})",
                    expected.len(),
                    found.len()
                )
            });

        Err(ArchiveError::operation_blocked(
            op.to_string(),
            format!(
                "7z volume set for {} changed since this handle was opened: {detail}.                  The cached listing describes the original set, so {op} is refused                  rather than run against bytes the safety gate never saw — reopen                  the archive to operate on the current volumes",
                self.path.display()
            ),
        ))
    }

    /// The volumes a chain may be built from when `self.path` belongs to a
    /// numeric volume set of more than one file, or `None` when it is an
    /// ordinary single-file archive.
    ///
    /// A lone `.001` is just a file with an odd name and stays a single-file
    /// archive, exactly as before ticgit f8a4c499.
    fn volume_candidates(&self) -> Result<Option<VolumeCandidates>> {
        use crate::format::multipart::{VolumeScheme, parse_volume_name, parse_volume_set_for};

        // Cheap gate: only a `.NNN`-suffixed name can be a member.
        let name = self.path.file_name().map(|n| n.to_string_lossy());
        let is_numeric_member = name
            .as_deref()
            .and_then(parse_volume_name)
            .is_some_and(|parsed| parsed.scheme == VolumeScheme::Numeric);
        if !is_numeric_member {
            return Ok(None);
        }

        // R0002-0022 / R0002-0023: the shared discovery helper. It propagates
        // per-entry enumeration failures instead of discarding them (a
        // permission error is not evidence that a part is absent) and admits
        // only regular files (a directory or FIFO named `set.7z.002` is not a
        // volume, and used to complete a set and then fail at open with an
        // unrelated error). The public inspection path already did both; this
        // path did neither, so the same sibling meant different things to
        // `Archive::multipart_info` and to extraction.
        //
        // `self.path` is re-added because `parse_volume_set_for` anchors on it
        // and needs it present among the candidates.
        let mut siblings = crate::format::multipart::regular_file_siblings(&self.path)?;
        siblings.push(self.path.clone());

        let report = parse_volume_set_for(&self.path, &siblings);
        let Some(set) = report.set() else {
            return Ok(None);
        };
        if set.scheme != VolumeScheme::Numeric || set.volumes.len() <= 1 {
            return Ok(None);
        }
        Ok(Some(VolumeCandidates::new(
            &self.path,
            set,
            report.defects(),
        )))
    }

    /// Physical size of the whole payload when this archive is a split set
    /// (R0002-0020), or `None` for an ordinary single-file archive.
    ///
    /// The ratio gate's denominator comes from a `stat` of the pathname the
    /// handle was opened with — one `.001`, one part. Its numerator is the
    /// total uncompressed size of every entry in the archive, which spans all
    /// of them. On a four-part set the ratio therefore reads roughly four
    /// times its real value, and a healthy archive is refused as a
    /// decompression bomb.
    ///
    /// The length is taken from a freshly opened [`VolumeChain`], which is the
    /// same call the decode path makes: it opens every part the archive
    /// consumes, and `bind_or_check_volume_set` checks each against the
    /// identities this handle bound at its first open. So the denominator is
    /// measured from the same files the numerator will be decoded out of,
    /// rather than from a separate stat of names that could have changed in
    /// between — and a stray volume past the declared end, which holds none
    /// of the archive's bytes, is not counted as payload (ticgit f8a4c499).
    pub(crate) fn multipart_payload_len(&self, op: &'static str) -> Result<Option<u64>> {
        if self.volume_binding.get().is_none() && self.volume_candidates()?.is_none() {
            return Ok(None);
        }
        Ok(Some(self.volume_chain_for(op)?.total_len()))
    }

    fn open_reader(&self, op: &'static str) -> Result<SevenZReader> {
        self.open_payload_reader(op).map(|(reader, _source)| reader)
    }

    /// [`Self::open_reader`], plus the record of the archive-file reads the
    /// returned reader makes, which the payload routes need to tell a
    /// decoder failure from a failure reading the file (ticgit f748a5fc).
    fn open_payload_reader(&self, op: &'static str) -> Result<(SevenZReader, SourceFault)> {
        self.check_identity_if_bound(FileIdentity::capture(&self.path), op)?;
        let password = self
            .password
            .as_ref()
            .map(crate::Password::as_str)
            .map_or_else(Password::empty, Password::from);
        // DEF-001: the source is a window, not the raw file, so an SFX
        // payload at `payload_offset` is read where it lies. At offset 0
        // the window is the whole file and this is what
        // `ArchiveReader::open` did anyway — that call is just
        // `File::open` + `ArchiveReader::new` — modulo the one `fstat`
        // `PayloadWindow::from_file` needs to freeze the window length.
        //
        // Opening the `File` here also means a missing or unreadable
        // archive now surfaces as a typed `ArchiveError::Io` instead of
        // being funnelled through the sevenz error-*text* classifier
        // below as an "Invalid 7z" format error. That is a deliberate
        // improvement in precision, not an accident: a file that cannot
        // be opened is not a format failure.
        // OI-0080-004: a 7z volume set is a byte split of one archive, so the
        // source is the concatenation of its parts. `volume_chain_for` returns
        // a chain of one for an ordinary archive, which reads exactly as the
        // `File` did before — the split case is not a second code path.
        let chain = self.volume_chain_for(op)?;
        let total_len = chain.total_len();
        let window = PayloadWindow::from_sized(chain, self.payload_offset, total_len)
            .map_err(|e| ArchiveError::io("open payload window", self.path.clone(), e))?;
        let source = SourceFault::default();
        let tapped = SourceTap {
            inner: window,
            fault: source.clone(),
        };
        let mut reader = ArchiveReader::new(tapped, password).map_err(|e| {
            // 1d8e9e75: an encoded header in a method this build cannot
            // decode is a missing codec, not a damaged archive.
            if let Some(gap) = codec_gap(&e) {
                return gap;
            }
            let msg = e.to_string();
            // R0075-0027: phrase-based classifier so an archive whose
            // generic error text incidentally mentions "password" /
            // "encrypted" doesn't get reclassified as a password
            // failure. The phrases below are the ones sevenz-rust2
            // surfaces for genuine encryption failures
            // (wrong password, missing password, AES-specific guard).
            if is_sevenz_encryption_message(&msg) {
                ArchiveError::password(format!("7z: {}", msg))
            } else {
                ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    format!("Invalid 7z: {}", msg),
                )
            }
        })?;

        // R0002-0009: LZMA2's dictionary — the sliding history window the
        // decoder must allocate up front — comes from the archive header, and
        // upstream multiplies that reservation by its thread count (the LZMA2
        // arm of `add_decoder` is the only place `threads` is consulted). A
        // few-hundred-byte hostile .7z therefore reserves the declared window
        // once per worker, which no output-size cap can prevent: those caps
        // count bytes produced, and this allocation happens before the first
        // byte comes out. Clamping to one worker removes the multiplication
        // and the per-worker whole-block decode buffer. It does not bound the
        // declared window itself — that ceiling is deliberately not built here.
        reader.set_thread_count(1);
        // Close the bracket: a replacement that landed between the stat
        // above and the open just now is caught here, before the caller
        // ever sees the reader.
        self.bind_or_check_identity(FileIdentity::capture(&self.path), op)?;
        Ok((reader, source))
    }

    /// Check if archive uses solid compression
    ///
    /// 7z solid compression compresses multiple files together in a single stream,
    /// providing better compression ratios but requiring sequential decompression.
    ///
    /// # Returns
    /// * `Ok(true)` - Archive uses solid compression
    /// * `Ok(false)` - Archive uses non-solid (independent file) compression
    /// * `Err(...)` - I/O error or invalid archive
    pub fn is_solid(&self) -> Result<bool> {
        // `ops` has no `is_solid` label and adding one is a change to
        // `crate::error`, not to this backend; `LIST_FILES` is the honest
        // stand-in — the probe parses exactly the TOC the listing walk
        // parses, and reports nothing else.
        let reader = self.open_reader(crate::error::ops::LIST_FILES)?;

        let archive = reader.archive();

        // sevenz-rust2 provides direct access to solid flag
        Ok(archive.is_solid)
    }

    /// Modification time from 7z metadata (NtTime → SystemTime).
    ///
    /// R0075-0048: NtTime is `u64` 100-ns intervals since 1601-01-01;
    /// hostile or corrupt archives can carry values that overflow when
    /// subtracted from the Unix-epoch baseline or multiplied to
    /// nanoseconds. Use checked arithmetic and drop the timestamp when
    /// it cannot be represented as a valid `SystemTime` rather than
    /// panicking in debug or wrapping in release. Shared by listing and
    /// the extraction-time metadata application (R0079-0019).
    fn entry_modified_time(entry: &sevenz_rust2::ArchiveEntry) -> Option<std::time::SystemTime> {
        entry
            .has_last_modified_date
            .then(|| Self::nt_time_to_system_time(u64::from(entry.last_modified_date)))
            .flatten()
    }

    /// Creation time from 7z metadata, when the entry carries one
    /// (R0002-0062).
    fn entry_created_time(entry: &sevenz_rust2::ArchiveEntry) -> Option<std::time::SystemTime> {
        entry
            .has_creation_date
            .then(|| Self::nt_time_to_system_time(u64::from(entry.creation_date)))
            .flatten()
    }

    /// Access time from 7z metadata, when the entry carries one (R0002-0062).
    fn entry_accessed_time(entry: &sevenz_rust2::ArchiveEntry) -> Option<std::time::SystemTime> {
        entry
            .has_access_date
            .then(|| Self::nt_time_to_system_time(u64::from(entry.access_date)))
            .flatten()
    }

    /// The shared NtTime → `SystemTime` conversion (R0002-0062 extracted it
    /// from the modification-time accessor so creation and access times use
    /// the same checked arithmetic rather than a second copy of it).
    fn nt_time_to_system_time(nt_time: u64) -> Option<std::time::SystemTime> {
        let unix_epoch_nt: u64 = 116_444_736_000_000_000; // NT time at Unix epoch
        // R0001-0059: NT time starts at 1601-01-01, so every timestamp
        // between 1601 and the Unix epoch is a *valid* instant that
        // `checked_sub(unix_epoch_nt)` turned into `None`, silently
        // dropping the archive's modification time. `SystemTime`
        // represents pre-epoch instants fine — subtract the gap FROM
        // `UNIX_EPOCH` instead. The R0075-0048 contract is unchanged:
        // every step stays checked, so a hostile value still yields
        // `None` rather than panicking in debug or wrapping in release.
        let (delta_nt, is_after_epoch) = match nt_time.checked_sub(unix_epoch_nt) {
            Some(delta_nt) => (delta_nt, true),
            // `checked_sub` only returns `None` when `nt_time <
            // unix_epoch_nt`, so this subtraction cannot underflow.
            None => (unix_epoch_nt - nt_time, false),
        };
        // R0002-0063: split the interval into seconds and sub-second ticks
        // instead of converting the whole thing to nanoseconds.
        // `delta_nt.checked_mul(100)` required the entire span to fit in a
        // `u64` of nanoseconds, which caps the representable range at about
        // 584 years either side of 1970 — so a timestamp past roughly 2554 was
        // dropped as unrepresentable even though `Duration` holds it easily
        // (its seconds field is a `u64` on its own). NT time is 100-ns ticks,
        // so ten million ticks make a second and the remainder scales to
        // nanoseconds with no risk of overflow: the remainder is below 10^7,
        // and 10^7 * 100 is below 10^9.
        const TICKS_PER_SEC: u64 = 10_000_000;
        let delta = std::time::Duration::new(
            delta_nt / TICKS_PER_SEC,
            ((delta_nt % TICKS_PER_SEC) * 100) as u32,
        );
        if is_after_epoch {
            std::time::UNIX_EPOCH.checked_add(delta)
        } else {
            std::time::UNIX_EPOCH.checked_sub(delta)
        }
    }

    /// Unix permission bits from the 7z attribute field's upper half
    /// (the p7zip convention used by `parse_entry` for listing).
    /// `None` when the archive carries no attributes or no Unix mode at
    /// all — Windows-created 7z archives are not given a synthetic mode
    /// (R0079-0019).
    ///
    /// R0002-0058: presence is decided by the whole upper half, not by
    /// whether any *permission* bit is set. `0o100000` — a regular file with
    /// no permissions, `chmod 000`, a deliberate and meaningful state — masks
    /// to zero permission bits, so the old `mode != 0` test reported it as
    /// "no Unix mode recorded" and metadata preservation then extracted it at
    /// the umask default. An intentionally unreadable file came back readable.
    ///
    /// The upper half is where p7zip writes the mode and nowhere else: a
    /// Windows-created archive leaves it zero and sets only lower-half
    /// attributes, so `upper != 0` is exactly "a Unix mode is recorded" —
    /// including a mode that happens to be all type bits and no permissions.
    fn entry_unix_mode(entry: &sevenz_rust2::ArchiveEntry) -> Option<u32> {
        if !entry.has_windows_attributes {
            return None;
        }
        let upper = entry.windows_attributes >> 16;
        (upper != 0).then_some(upper & 0o7777)
    }

    /// Link probe shared by listing and every extract/integrity path
    /// (R0075-0049 / R0075-0053): Unix S_IFLNK in the attribute word's
    /// upper half (p7zip convention), or the Windows reparse-point bit
    /// (FILE_ATTRIBUTE_REPARSE_POINT, 0x0400) in the lower half.
    fn entry_is_link(entry: &sevenz_rust2::ArchiveEntry) -> bool {
        entry.has_windows_attributes
            && (unix_mode_is_symlink(entry.windows_attributes >> 16)
                || (entry.windows_attributes & 0x0400) != 0)
    }

    /// Classify a 7z entry into an [`EntryType`] — the single source of
    /// truth for this backend, so listing, extraction, the progress
    /// denominator, and the integrity walk agree on every entry's kind.
    ///
    /// R0001-0022: the attribute word's upper half carries the Unix mode
    /// on p7zip-created archives (the same half [`Self::entry_unix_mode`]
    /// reads), so FIFO, socket, and character/block-device modes are
    /// reachable here. Decoding only `S_IFLNK` and falling back to the
    /// TOC directory flag classified all of them as regular files and
    /// decoded them under file semantics. Decode `S_IFMT` in full and map
    /// every unsupported kind to [`EntryType::Other`], which the
    /// extraction paths skip and `validate_single_entry` already refuses.
    /// Mirrors `classify_zip_entry_type` (R0081-0076 / R0081-0077),
    /// including the zero-nibble fallthrough: Windows-created archives
    /// carry no Unix mode, so their upper half is `0` and the TOC flag
    /// decides. Advances OI-0080-007.
    fn classify_entry_type(entry: &sevenz_rust2::ArchiveEntry) -> EntryType {
        const S_IFMT: u32 = 0o170000;
        const S_IFLNK: u32 = 0o120000;
        const S_IFDIR: u32 = 0o040000;
        const S_IFREG: u32 = 0o100000;

        // R0075-0049: classify links before directories so a
        // reparse-point entry whose `is_directory` flag is set does not
        // bypass the link policy. Matches the ordering used by the ZIP
        // backend.
        if Self::entry_is_link(entry) {
            return EntryType::Symlink;
        }

        if entry.has_windows_attributes {
            match (entry.windows_attributes >> 16) & S_IFMT {
                S_IFLNK => return EntryType::Symlink,
                S_IFDIR => return EntryType::Directory,
                S_IFREG => return EntryType::File,
                0 => {} // no type nibble recorded — fall through to the TOC flag
                _ => return EntryType::Other, // FIFO / char / block device / socket / ...
            }
        }

        if entry.is_directory {
            EntryType::Directory
        } else {
            EntryType::File
        }
    }

    /// CRC32 from 7z metadata, gated on the optional kCRC digest being
    /// present (R0079-0005) and fitting in `u32` (R0070-0050).
    ///
    /// `sevenz_rust2::ArchiveEntry::crc` defaults to 0 when the archive
    /// omits the digest, so the value is meaningless unless `has_crc`
    /// is set — reading it unconditionally surfaced `Some(0)` for
    /// CRC-less entries and made `verify_crc32` extraction fail
    /// spuriously on valid data. Returns `None` in both failure modes
    /// so callers elide verification rather than comparing against a
    /// bogus value.
    fn entry_crc32(entry: &sevenz_rust2::ArchiveEntry) -> Option<u32> {
        (entry.has_crc && entry.crc <= u32::MAX as u64).then_some(entry.crc as u32)
    }

    /// Compute the order in which `ArchiveReader::for_each_entries`
    /// visits `archive.files` indices (R0079-0004).
    ///
    /// sevenz-rust2 0.19 walks block by block — per block the contiguous
    /// run `files[block_first_file_index[b]..][..num_unpack_sub_streams]`
    /// — then makes a second pass over block-less files
    /// (`file_block_index == None`) in `files` order.
    /// 7-Zip writes no-stream entries (directories, empty files) ahead
    /// of stream entries in the TOC, so callback order differs from
    /// `list_files()` order for essentially every real-world archive.
    /// The per-block sub-stream count is crate-private upstream;
    /// `BlockDecoder::entry_count` is its public accessor and reads
    /// only archive metadata (the dummy source is never touched).
    ///
    /// The returned order is validated to be an exact permutation of
    /// `0..files_len` (R0081-0073 / R0081-0074): a corrupt stream map
    /// is rejected as [`ArchiveError::corruption`] rather than clamped
    /// into a truncated or non-permutation walk that would map callback
    /// positions onto the wrong listing entries.
    fn visit_order(&self, archive: &sevenz_rust2::Archive) -> Result<Vec<usize>> {
        let files_len = archive.files.len();
        let mut order = Vec::with_capacity(files_len);
        let password = Password::empty();
        let mut dummy = std::io::Cursor::new([0u8; 0]);
        for block_index in 0..archive.blocks.len() {
            let count =
                sevenz_rust2::BlockDecoder::new(1, block_index, archive, &password, &mut dummy)
                    .entry_count();
            // R0081-0073: a missing first-file index or a sub-stream run
            // that overruns `files` is corrupt stream metadata, not a
            // range to clamp — the previous `unwrap_or(files_len)` /
            // `.min(files_len)` silently truncated the block (or emptied
            // it), dropping entries from the walk. Reject it instead.
            let start = archive
                .stream_map
                .block_first_file_index
                .get(block_index)
                .copied()
                .ok_or_else(|| {
                    ArchiveError::corruption(
                        self.path.display().to_string(),
                        format!(
                            "7z stream map: block {} has no first-file index",
                            block_index
                        ),
                    )
                })?;
            let end = start
                .checked_add(count)
                .filter(|&end| end <= files_len)
                .ok_or_else(|| {
                    ArchiveError::corruption(
                        self.path.display().to_string(),
                        format!(
                            "7z stream map: block {} sub-stream run {}..{}+{} overruns {} files",
                            block_index, start, start, count, files_len
                        ),
                    )
                })?;
            order.extend(start..end);
        }
        for (file_index, block_idx) in archive.stream_map.file_block_index.iter().enumerate() {
            if block_idx.is_none() {
                order.push(file_index);
            }
        }
        // R0081-0074: the extract walk's length-only guard (R0080-0027)
        // cannot see overlapping block runs that duplicate some indices
        // while omitting others — the vector length can still match yet
        // callback positions map to the wrong listing entries. Require
        // `order` to be an exact permutation of `0..files_len`: every
        // file index present exactly once.
        let mut seen = vec![false; files_len];
        for &index in &order {
            let slot = seen.get_mut(index).ok_or_else(|| {
                ArchiveError::corruption(
                    self.path.display().to_string(),
                    format!(
                        "7z visit order: index {} out of range for {} files",
                        index, files_len
                    ),
                )
            })?;
            if *slot {
                return Err(ArchiveError::corruption(
                    self.path.display().to_string(),
                    format!(
                        "7z visit order: file index {} visited more than once",
                        index
                    ),
                ));
            }
            *slot = true;
        }
        if let Some(missing) = seen.iter().position(|visited| !visited) {
            return Err(ArchiveError::corruption(
                self.path.display().to_string(),
                format!("7z visit order: file index {} is never visited", missing),
            ));
        }
        Ok(order)
    }

    /// Per-file encryption flags derived from block coders, indexed by
    /// `archive.files` position. Shared by listing (encryption status)
    /// and the extraction paths (password-suspect error
    /// classification, R0079-0006).
    fn encrypted_file_flags(&self, archive: &sevenz_rust2::Archive) -> Result<Vec<bool>> {
        // R0001-0021: the returned vector is built by iterating
        // `file_block_index`, so it is sized by the stream map — but every
        // consumer indexes it by `archive.files` position and defaults a
        // missing slot with `.unwrap_or(false)`. A stream map shorter than
        // the file table therefore reported trailing files as
        // *unencrypted*, suppressing listing's encryption status and
        // disarming the password-suspect classification for exactly those
        // entries. Require the mapping to cover every file and fail closed
        // on a mismatch, matching the R0081-0075 block-index check below.
        let files_len = archive.files.len();
        let mapping_len = archive.stream_map.file_block_index.len();
        if mapping_len != files_len {
            return Err(ArchiveError::corruption(
                self.path.display().to_string(),
                format!(
                    "7z stream map: file-block index covers {} entries but the table of contents declares {} files",
                    mapping_len, files_len
                ),
            ));
        }

        let aes_id = sevenz_rust2::EncoderMethod::ID_AES256_SHA256;
        let encrypted_blocks: Vec<bool> = archive
            .blocks
            .iter()
            .map(|block| {
                block
                    .coders
                    .iter()
                    .any(|coder| coder.encoder_method_id() == aes_id)
            })
            .collect();
        // R0081-0075: a file that references a block index past the end
        // of `blocks` is corrupt metadata — the previous
        // `.unwrap_or(false)` reported it as unencrypted, masking the
        // corruption and potentially misclassifying a later password
        // failure. Surface it as corruption instead. The per-entry
        // lookup stays O(1), so the AD 0065 cached listing path is not
        // slowed.
        archive
            .stream_map
            .file_block_index
            .iter()
            .enumerate()
            .map(|(file_index, block_idx)| match block_idx {
                Some(idx) => encrypted_blocks.get(*idx).copied().ok_or_else(|| {
                    ArchiveError::corruption(
                        self.path.display().to_string(),
                        format!(
                            "7z stream map: file {} references block {} but only {} blocks exist",
                            file_index,
                            idx,
                            encrypted_blocks.len()
                        ),
                    )
                }),
                None => Ok(false),
            })
            .collect()
    }

    /// Map an error returned by `ArchiveReader::for_each_entries` onto
    /// the crate error contract (R0079-0006).
    ///
    /// The default `7z a -p` shape encrypts content but not the
    /// header, so `open()` succeeds with any password and the typed
    /// `PasswordRequired` / `MaybeBadPassword` failures only surface
    /// during block decode — they must classify as
    /// [`ArchiveError::Password`], not `Format`.
    ///
    /// R0001-0061: everything else used to flatten onto
    /// [`ArchiveError::format`], so a failure to *read the archive file*
    /// was indistinguishable from a damaged archive. Reuse the crate's
    /// existing corruption-vs-operational judgement
    /// ([`sevenz_read_error_is_corruption`]) on the wrapped source and
    /// keep an operational failure's `Io` shape — the walk-level
    /// counterpart of the distinction the payload reads draw through
    /// [`PayloadReader`] (R0080-0030, f748a5fc). Advances OI-0080-007.
    ///
    /// 1d8e9e75: a block whose coder this build has no decoder for fails
    /// here, when the walk builds that block's decoder — the archive lists
    /// normally, because the table of contents names the method without
    /// needing it. That is [`ArchiveError::CodecUnavailable`] (see
    /// [`codec_gap`]), so a caller can tell a missing codec from damage.
    fn map_walk_error(&self, error: sevenz_rust2::Error, context: &str) -> ArchiveError {
        if matches!(
            error,
            sevenz_rust2::Error::PasswordRequired | sevenz_rust2::Error::MaybeBadPassword(_)
        ) {
            return ArchiveError::password(format!("7z: {}", error));
        }
        if let Some(gap) = codec_gap(&error) {
            return gap;
        }
        let described = format!("{}: {}", context, error);
        match error {
            sevenz_rust2::Error::Io(source, _) | sevenz_rust2::Error::FileOpen(source, _)
                if !sevenz_read_error_is_corruption(&source) =>
            {
                // The archive path is the resource that failed: upstream's
                // `Io` / `FileOpen` wrappers only carry source-side reads
                // and opens of the archive itself.
                ArchiveError::io(
                    "read",
                    self.path.clone(),
                    std::io::Error::new(source.kind(), described),
                )
            }
            _ => ArchiveError::format(Some(ArchiveFormat::SevenZip), described),
        }
    }

    /// Reclassify a decode-side failure as a password error when it
    /// came from an encrypted block and a password was supplied
    /// (R0079-0006).
    ///
    /// A wrong password does not surface as a typed upstream error
    /// from inside the callbacks: AES decodes garbage, which fails as
    /// a decoder error or as a CRC/size mismatch — both `Corruption`
    /// since every payload read goes through [`PayloadReader`]
    /// (ticgit f748a5fc). Upstream's `MaybeBadPassword` wrapping only
    /// applies to errors *returned* from the callback, which the
    /// stash-and-`Ok(false)` pattern never does. `Io` errors — a failed
    /// read of the archive file, or a write-side failure — and all
    /// errors on unencrypted entries keep their original
    /// classification: a password cannot make the file unreadable.
    ///
    /// **This mapping is lossy, and deliberately so (OI-0080-007 item
    /// 1).** A genuinely damaged payload decoded with the *correct*
    /// password fails identically and is reported as `Password` too, so
    /// the typed error cannot tell a wrong passphrase from damaged
    /// media. That is a property of 7z AES-256, which carries no
    /// authentication tag and no password-verification value — unlike
    /// RAR5's per-file check value or ZIP's AES/ZipCrypto verification
    /// bytes, both of which let their backends keep the two apart. There
    /// is nothing better to compute here: at this point the information
    /// does not exist.
    ///
    /// The ruling was to document the ambiguity rather than invent a
    /// typed shape for it (no `PasswordOrCorruption`, no `ambiguous`
    /// flag) — a typed marker would advertise a distinction the format
    /// cannot supply. The caller-facing statement, including what a
    /// caller can do instead, lives on [`ArchiveError::Password`];
    /// `ArchiveError` is `#[non_exhaustive]`, so adding a shape later
    /// stays non-breaking.
    fn classify_decode_error(&self, error: ArchiveError, entry_encrypted: bool) -> ArchiveError {
        if !entry_encrypted || self.password.is_none() {
            return error;
        }
        if matches!(error, ArchiveError::Corruption { .. }) {
            ArchiveError::password(format!(
                "7z: decoding an encrypted entry failed with the supplied password (likely wrong password): {}",
                error
            ))
        } else {
            error
        }
    }

    /// Skip the entry the walk is currently on, keeping the block cursor
    /// aligned.
    ///
    /// Returns what the `for_each_entries` callback should return, stashing
    /// any drain failure in `stash` the way every other fatal condition in
    /// these callbacks is stashed — the callback's own error type can only
    /// carry a `sevenz_rust2::Error`, which would flatten ours.
    fn skip_entry(
        &self,
        entry: &sevenz_rust2::ArchiveEntry,
        entry_reader: &mut dyn std::io::Read,
        skip: Skip<'_>,
        stash: &mut Option<ArchiveError>,
    ) -> std::result::Result<bool, sevenz_rust2::Error> {
        if !skip.placement.followed_in_block {
            return Ok(true);
        }
        let mut payload = PayloadReader {
            inner: entry_reader,
            source: skip.source,
        };
        match drain_skipped_entry(&mut payload, entry, skip.poll) {
            Ok(()) => Ok(true),
            Err(e) => {
                *stash = Some(self.classify_decode_error(e, skip.encrypted));
                Ok(false)
            }
        }
    }

    /// List all files in 7z archive with CRC32 from metadata
    ///
    /// CRC32 is read from 7z headers when available.
    /// Encryption status is determined from block coders (not password presence).
    ///
    /// **Caching (AD 0065 / OI-0065-003).** The first call parses the
    /// TOC and stores the result; subsequent calls share the snapshot
    /// via `Arc::clone`.
    pub fn list_files(&self) -> Result<std::sync::Arc<Vec<ArchiveEntry>>> {
        self.list_files_budgeted(None)
    }

    /// Budgeted listing (OI-0080-003). `budget = Some(n)` aborts before
    /// building our `Vec<ArchiveEntry>` when the TOC declares more than `n`
    /// entries. Residual: sevenz-rust2 materialized `archive.files` when the
    /// reader was constructed, so the budget bounds only OUR allocation, not
    /// the library-internal TOC. The budget applies only to the first
    /// materialization; a cache hit ignores it, and an aborted parse does not
    /// populate `listing`.
    pub fn list_files_budgeted(
        &self,
        budget: Option<usize>,
    ) -> Result<std::sync::Arc<Vec<ArchiveEntry>>> {
        self.listing
            .get_or_try_init(|| self.walk_listing(budget).map(std::sync::Arc::new))
            .map(std::sync::Arc::clone)
    }

    fn walk_listing(&self, budget: Option<usize>) -> Result<Vec<ArchiveEntry>> {
        // First call on the facade path: this is where the handle binds
        // to the archive file, so the AD 0065 snapshot below and every
        // later re-open are provably reading one file (OI-0001-002).
        let reader = self.open_reader(crate::error::ops::LIST_FILES)?;
        let archive = reader.archive();

        // OI-0080-003: `archive.files` is the TOC sevenz-rust2 already parsed
        // on reader construction; reject before allocating our `Vec` past the
        // budget (see trait rustdoc for the residual).
        if let Some(budget) = budget
            && archive.files.len() > budget
        {
            return Err(crate::security::too_many_entries_parsed(budget));
        }

        let encrypted_files = self.encrypted_file_flags(archive)?;
        // R0002-0002: only an entry that is the sole member of its block has
        // a compressed size of its own to publish.
        let placements = block_placements(archive);

        let mut entries = Vec::new();

        for (index, entry) in archive.files.iter().enumerate() {
            let is_encrypted = encrypted_files.get(index).copied().unwrap_or(false);
            let placement = placements.get(index).copied().unwrap_or_default();

            let mut parsed_entry = self.parse_entry(entry, is_encrypted, placement)?;

            // CRC32 from 7z metadata (R0079-0005): only file entries
            // that actually carry the optional kCRC digest get a
            // value — directories and CRC-less entries report `None`
            // per the `ArchiveEntry` contract, matching the ZIP/RAR
            // backends.
            if parsed_entry.entry_type == EntryType::File {
                parsed_entry.crc32 = Self::entry_crc32(entry);
            }

            parsed_entry.id = index;
            entries.push(parsed_entry);
        }

        Ok(entries)
    }

    /// Parse 7z entry into ArchiveEntry
    fn parse_entry(
        &self,
        entry: &sevenz_rust2::ArchiveEntry,
        is_encrypted: bool,
        placement: BlockPlacement,
    ) -> Result<ArchiveEntry> {
        // Normalize path separators to forward slashes
        let path = normalize_path(&entry.name);

        // R0001-0022: classify through the shared 7z decoder. It keeps
        // the symlink-before-directory ordering (R0075-0049) and maps
        // special Unix modes (FIFO/char/block/socket) to
        // `EntryType::Other` instead of silently reporting them as
        // regular files.
        let entry_type = Self::classify_entry_type(entry);
        let is_dir = entry_type == EntryType::Directory;

        let size = if is_dir { None } else { Some(entry.size) };

        // R0072-0010: directory entries carry no payload, so the
        // `ArchiveEntry` contract requires `compressed_size = None` for
        // them. Previously 7z surfaced `Some(entry.compressed_size)`
        // unconditionally, which broke cross-format consumers comparing
        // directory invariants.
        //
        // R0002-0002: a solid block's members share one compressed stream
        // and have no compressed size of their own, so they report `None`
        // too — see `BlockPlacement::sole_member` for why the alternative
        // was not just inaccurate but extraction-blocking.
        let compressed_size = if is_dir || !placement.sole_member {
            None
        } else {
            Some(entry.compressed_size)
        };

        let modified = Self::entry_modified_time(entry);

        let mut entry_parsed = ArchiveEntry::file(path, 0).build_unchecked();
        entry_parsed.entry_type = entry_type;
        entry_parsed.size = size;
        entry_parsed.compressed_size = compressed_size;
        entry_parsed.modified = modified;
        // R0002-0062: each gated on its own presence flag.
        entry_parsed.created = Self::entry_created_time(entry);
        entry_parsed.accessed = Self::entry_accessed_time(entry);
        entry_parsed.is_encrypted = is_encrypted;
        // R0075-0050: surface 7z attributes on the entry when the
        // archive carries them. The lower 16 bits store Windows
        // file attributes; the upper 16 bits store Unix mode (when
        // produced by p7zip on Unix). Map the Windows half into
        // `attributes.windows`; the Unix permissions half is masked
        // into `permissions` if non-zero.
        //
        // R0002-0062: `created` and `accessed` are now populated. The comment
        // here used to record that the gap was unbuilt rather than upstream —
        // sevenz-rust2 publishes `has_creation_date` / `creation_date` and
        // `has_access_date` / `access_date` right beside the
        // `has_last_modified_date` pair this function already read, and the
        // NT-time conversion was already present. Each field is filled only
        // when its own presence flag is set, so an archive that records no
        // creation date still reports `None` rather than a fabricated instant.
        if entry.has_windows_attributes {
            let win_attrs = entry.windows_attributes;
            entry_parsed.permissions = Self::entry_unix_mode(entry);
            // Lower 16 bits are the canonical Windows file-attribute
            // bitmap.
            entry_parsed.attributes = Some(crate::entry::FileAttributes {
                windows: Some(win_attrs & 0xFFFF),
                unix_xattr: None,
                archive_specific: None,
            });
        }

        Ok(entry_parsed)
    }

    /// Extract all files to destination directory
    pub fn extract_all(
        &self,
        dest_path: &Path,
        progress: Option<&mut Box<dyn ProgressCallback>>,
    ) -> Result<Vec<ArchiveWarning>> {
        self.extract_all_with_options(dest_path, progress, true, true, true, false, None)
    }

    /// Extract all files with options. When `selection` is `Some`, only entries
    /// whose positional index (matching `list_files()` order) is in the set are
    /// materialized; the archive is traversed once per AD 0029.
    ///
    /// `preserve_permissions` / `preserve_times` (R0079-0019) apply the
    /// TOC's Unix mode bits (p7zip attribute convention) / NT-time
    /// modification timestamp to each staged file before the atomic
    /// install.
    #[allow(clippy::too_many_arguments)]
    pub fn extract_all_with_options(
        &self,
        dest_path: &Path,
        mut progress: Option<&mut Box<dyn ProgressCallback>>,
        overwrite: bool,
        preserve_permissions: bool,
        preserve_times: bool,
        verify_crc32: bool,
        selection: Option<&std::collections::HashSet<usize>>,
    ) -> Result<Vec<ArchiveWarning>> {
        let mut warnings: Vec<ArchiveWarning> = Vec::new();
        let (mut reader, source) = self.open_payload_reader(crate::error::ops::EXTRACT)?;

        // R0079-0004: for_each_entries visits entries block-major (stream
        // files per block, then no-stream files), not in TOC order.
        // Precompute the visit order so `selection` indices always mean
        // `list_files()` order.
        let visit_order = self.visit_order(reader.archive())?;
        let encrypted_files = self.encrypted_file_flags(reader.archive())?;

        // R0080-0027: pin the validated listing so the extraction walk can
        // be cross-checked against it per visited position (extends the
        // R0080-0009 listing-drift philosophy to 7z). Cached after the
        // first call (AD 0065), so this is a metadata-only parse.
        let listing = self.list_files()?;

        // Calculate total size for progress (selected entries only when
        // filtering). R0080-0064: exclude links as well as directories so
        // the denominator matches what the extraction loop actually writes
        // — the loop skips both, and `test_integrity` in this file uses the
        // same predicate. Counting link sizes here left progress unable to
        // reach 100% naturally. R0001-0022: the shared classifier now also
        // excludes `EntryType::Other` (FIFO/device/socket), which the loop
        // skips too.
        let total_bytes: u64 = if progress.is_some() {
            reader
                .archive()
                .files
                .iter()
                .enumerate()
                .filter(|(_, e)| Self::classify_entry_type(e) == EntryType::File)
                .filter(|(idx, _)| match selection {
                    Some(sel) => sel.contains(idx),
                    None => true,
                })
                .map(|(_, e)| e.size)
                .fold(0u64, u64::saturating_add)
        } else {
            0
        };

        let mut bytes_processed = 0u64;
        let mut extraction_error: Option<ArchiveError> = None;
        let mut callback_pos: usize = 0;
        // R0001-0060: directory metadata is applied in a post-walk pass —
        // `(output path, unix mode, mtime)` per extracted directory entry.
        let mut pending_dir_metadata: Vec<(PathBuf, Option<u32>, Option<std::time::SystemTime>)> =
            Vec::new();
        // Canonicalize the destination once — every entry's sanitize
        // pass compares against the same stable base.
        let canonical_dest = canonicalize_dest_base(dest_path)?;

        // R0002-0001: which entries must be drained rather than merely
        // skipped, so the shared block cursor stays where the TOC says.
        let placements = block_placements(reader.archive());

        // Extract using for_each_entries
        let result = reader.for_each_entries(|entry, entry_reader| {
            // R0079-0024: upstream discards the per-block stop flag, so
            // `Ok(false)` only terminates the current block — later
            // blocks and the no-stream pass keep invoking the callback.
            // Stop doing work once a fatal error is recorded.
            if extraction_error.is_some() {
                return Ok(false);
            }

            // Check cancellation
            if let Err(e) = check_extraction_cancelled(
                &mut progress,
                bytes_processed,
                total_bytes,
                crate::error::ops::EXTRACT_ALL,
            ) {
                extraction_error = Some(e);
                return Ok(false);
            }

            // R0079-0004: translate the callback position back to the
            // `files` index so selection matches `list_files()` order.
            let Some(current_idx) = visit_order.get(callback_pos).copied() else {
                extraction_error = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    "Extract: archive walk visited more entries than the table of contents declares",
                ));
                return Ok(false);
            };
            callback_pos += 1;

            // R0080-0027: cross-check the walked entry's name against the
            // cached listing at this position. `entry.name` is available in
            // the callback, so a walk that yields a different entry than the
            // validated listing at `current_idx` — a stale AD 0065 cache or
            // a rewritten archive — is caught before any bytes are written.
            let normalized_path = normalize_path(&entry.name);
            match listing.get(current_idx) {
                Some(listed) if listed.path == normalized_path => {}
                Some(listed) => {
                    extraction_error = Some(ArchiveError::corruption(
                        normalized_path.clone(),
                        format!(
                            "Extract: listing drift at index {} — expected '{}', walked '{}'",
                            current_idx, listed.path, normalized_path
                        ),
                    ));
                    return Ok(false);
                }
                None => {
                    extraction_error = Some(ArchiveError::corruption(
                        normalized_path.clone(),
                        format!(
                            "Extract: walk visited index {} beyond the {} listed entries",
                            current_idx,
                            listing.len()
                        ),
                    ));
                    return Ok(false);
                }
            }

            // A skipped entry that must be drained is read under the same
            // per-chunk cancellation check a written one is.
            let entry_encrypted = encrypted_files.get(current_idx).copied().unwrap_or(false);
            let placement = placements.get(current_idx).copied().unwrap_or_default();
            let mut cancel_poll = || {
                check_extraction_cancelled(
                    &mut progress,
                    bytes_processed,
                    total_bytes,
                    crate::error::ops::EXTRACT_ALL,
                )
            };
            let skip = Skip {
                placement,
                encrypted: entry_encrypted,
                source: &source,
                poll: Some(&mut cancel_poll),
            };

            if let Some(sel) = selection
                && !sel.contains(&current_idx) {
                    return self.skip_entry(entry, entry_reader, skip, &mut extraction_error);
                }

            // R0075-0053 / R0075-0052: classify and skip link entries
            // *before* sanitising the destination path so a symlink
            // whose archive name carries a traversal pattern surfaces
            // as a `SkippedSymlink` warning rather than as an
            // `InvalidPath` error. Warning paths use the same
            // normalised string that listing/filtering uses so UI
            // consumers can correlate by string match.
            let entry_type = Self::classify_entry_type(entry);
            if entry_type == EntryType::Symlink {
                warnings.push(ArchiveWarning::SkippedSymlink {
                    path: normalized_path.clone(),
                    target: None,
                });
                // A 7z symlink's target path IS its payload, so it occupies
                // stream bytes exactly like a file does (R0002-0001).
                return self.skip_entry(entry, entry_reader, skip, &mut extraction_error);
            }
            // R0001-0022: special Unix modes (FIFO/char/block/socket) are
            // neither regular files nor directories; skip them rather than
            // materializing a plain file, exactly as the ZIP backend does
            // for `EntryType::Other` (R0081-0077). Report every selected skip
            // using the raw mode: entry_unix_mode strips the file-type bits.
            if entry_type == EntryType::Other {
                let kind = entry.has_windows_attributes
                    .then_some(entry.windows_attributes >> 16)
                    .and_then(UnsupportedEntryKind::from_unix_mode)
                    .unwrap_or(UnsupportedEntryKind::Other);
                warnings.push(ArchiveWarning::skipped_unsupported_entry(normalized_path, kind));
                return self.skip_entry(entry, entry_reader, skip, &mut extraction_error);
            }

            // Sanitize entry path to prevent path traversal (link
            // entries already handled above).
            let entry_path =
                match sanitize_entry_path_with_base(&normalized_path, dest_path, &canonical_dest) {
                    Ok(path) => path,
                    Err(e) => {
                        extraction_error = Some(e);
                        return Ok(false);
                    }
                };

            // Create parent directories
            if let Some(parent) = entry_path.parent() {
                // R0076-0005: create *and* re-verify containment.
                if let Err(e) = crate::security::create_parent_dirs_verified(
                    parent,
                    &canonical_dest,
                    &normalized_path,
                ) {
                    extraction_error = Some(e);
                    return Ok(false);
                }
            }

            if entry_type == EntryType::Directory {
                // Create directory
                if let Err(e) = std::fs::create_dir_all(&entry_path) {
                    extraction_error = Some(ArchiveError::io("create_dir", entry_path.clone(), e));
                    return Ok(false);
                }
                // R0001-0060: `preserve_permissions` / `preserve_times`
                // reached only the file writer, so extracted directories
                // kept the umask mode and the creation-time mtime even when
                // preservation was requested. Record the metadata and apply
                // it after the walk (deepest-first): installing a child
                // re-stamps its parent's mtime, and a restrictive archived
                // mode applied up front could block that install outright.
                let dir_mode = preserve_permissions
                    .then(|| Self::entry_unix_mode(entry))
                    .flatten();
                let dir_modified = preserve_times
                    .then(|| Self::entry_modified_time(entry))
                    .flatten();
                if dir_mode.is_some() || dir_modified.is_some() {
                    pending_dir_metadata.push((entry_path.clone(), dir_mode, dir_modified));
                }
            } else {
                // Extract file through the shared staged-write pipeline
                // (Exact budget, optional CRC, metadata preservation,
                // atomic commit). Errors that came off the decoder get
                // the password-suspect reclassification (R0079-0006);
                // stage/metadata/commit errors pass through it unchanged
                // (the classifier only rewrites Corruption).
                let mut cancel_check =
                    entry_cancel_hook(&mut progress, bytes_processed, total_bytes);
                let mut payload = PayloadReader {
                    inner: entry_reader,
                    source: &source,
                };
                match write_entry_atomically(
                    &mut payload,
                    StagedEntryWrite {
                        output_path: &entry_path,
                        entry_path: &normalized_path,
                        op: crate::error::ops::EXTRACT_ALL,
                        overwrite,
                        expected_crc: if verify_crc32 {
                            Self::entry_crc32(entry)
                        } else {
                            None
                        },
                        declared_size: entry.size,
                        unix_mode: preserve_permissions
                            .then(|| Self::entry_unix_mode(entry))
                            .flatten(),
                        modified: preserve_times
                            .then(|| Self::entry_modified_time(entry))
                            .flatten(),
                    },
                    Some(&mut cancel_check),
                ) {
                    Ok(bytes_written) => bytes_processed += bytes_written,
                    Err(e) => {
                        extraction_error = Some(self.classify_decode_error(e, entry_encrypted));
                        return Ok(false);
                    }
                }
            }

            Ok(true) // Continue extraction
        });

        // R0001-0023: the stashed callback error is the *real* cause — a
        // cancellation, a path refusal, a cap breach, a listing-drift
        // corruption. Returning `Ok(false)` to abort the walk can itself
        // make upstream surface an error, so mapping `result` first
        // overwrote the typed cause with a generic `Format`. Prefer the
        // stash; only map the upstream result when nothing was recorded.
        // Advances OI-0080-007.
        if let Some(err) = extraction_error {
            return Err(err);
        }

        result.map_err(|e| self.map_walk_error(e, "Extract"))?;

        // R0080-0027: guard against a truncated upstream walk. Out-of-range
        // callback positions already error above, but a walk that invokes
        // the callback for *fewer* entries than the TOC declares would
        // otherwise leave selected entries silently unextracted and still
        // report a forced 100% progress. Require every declared position to
        // have been visited.
        if callback_pos != visit_order.len() {
            return Err(ArchiveError::corruption(
                self.path.display().to_string(),
                format!(
                    "Extract: archive walk visited {} of {} declared entries",
                    callback_pos,
                    visit_order.len()
                ),
            ));
        }

        // R0001-0060: apply the deferred directory metadata now that every
        // payload is installed. Deepest-first (descending component count)
        // so stamping a parent cannot be undone by a child install, and so
        // a read-only archived mode on a parent is applied only after its
        // children are already in place.
        pending_dir_metadata
            .sort_by_key(|(path, _, _)| std::cmp::Reverse(path.components().count()));
        for (path, unix_mode, modified) in &pending_dir_metadata {
            apply_directory_metadata(path, *unix_mode, *modified)?;
        }

        // R0070-0037: honor cancellation in the final callback the
        // same way the per-entry path does.
        check_extraction_cancelled(
            &mut progress,
            total_bytes,
            total_bytes,
            crate::error::ops::EXTRACT_ALL,
        )?;

        Ok(warnings)
    }

    /// Extract a single file by path
    pub fn extract_file(&self, file_path: &str, dest_path: &Path) -> Result<()> {
        self.extract_file_with_options(file_path, dest_path, true, false)
    }

    /// Legacy single-file surface; metadata preservation defaults to on,
    /// matching `ExtractionOptions::default()` (R0079-0019).
    pub fn extract_file_with_options(
        &self,
        file_path: &str,
        dest_path: &Path,
        overwrite: bool,
        verify_crc32: bool,
    ) -> Result<()> {
        self.extract_file_with_options_preserve(
            file_path,
            dest_path,
            overwrite,
            true,
            true,
            verify_crc32,
        )
    }

    /// Metadata-aware variant of [`Self::extract_file_with_options`]
    /// (R0079-0019): `preserve_permissions` / `preserve_times` apply the
    /// TOC's Unix mode bits / NT-time modification timestamp to the
    /// staged file before the atomic install.
    pub fn extract_file_with_options_preserve(
        &self,
        file_path: &str,
        dest_path: &Path,
        overwrite: bool,
        preserve_permissions: bool,
        preserve_times: bool,
        verify_crc32: bool,
    ) -> Result<()> {
        // OI-0076-002: resolve through the shared single-entry gate
        // before opening the extraction reader — existence, uniqueness,
        // and link/directory policy live in validate_single_entry
        // (directory entries now error at the gate instead of
        // materializing, R0076-0060).
        let listing = self.list_files()?;
        let validated = crate::security::validate_single_entry(
            &listing,
            file_path,
            crate::error::ops::EXTRACT_FILE,
        )?;
        let target_id = validated.id();
        let validated_path = validated.path().to_string();

        let (mut reader, source) = self.open_payload_reader(crate::error::ops::EXTRACT_FILE)?;

        // R0079-0006: per-entry encryption flags for password-suspect
        // error classification; callback positions translate through
        // the R0079-0004 visit order.
        let visit_order = self.visit_order(reader.archive())?;
        let encrypted_files = self.encrypted_file_flags(reader.archive())?;
        let entry_encrypted = encrypted_files.get(target_id).copied().unwrap_or(false);

        let mut found = false;
        // Sanitize the validated listing path (R0076-0050) to prevent
        // path traversal.
        let output_path = sanitize_entry_path(&validated_path, dest_path)?;
        let mut extraction_error: Option<ArchiveError> = None;
        let mut callback_pos: usize = 0;
        // R0002-0001: entries walked past on the way to the target still have
        // to be consumed when a later member of their block reads after them.
        let placements = block_placements(reader.archive());

        let result = reader.for_each_entries(|entry, entry_reader| {
            // R0079-0024: upstream discards the per-block stop flag, so
            // `Ok(false)` only terminates the current block. Stop
            // decoding later blocks once the target has been handled or
            // a fatal error is recorded.
            if found || extraction_error.is_some() {
                return Ok(false);
            }
            // R0076-0059: seek by stable listing id, never by name scan;
            // the callback position translates through the R0079-0004
            // visit order.
            let Some(current_idx) = visit_order.get(callback_pos).copied() else {
                extraction_error = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    "Extract: archive walk visited more entries than the table of contents declares",
                ));
                return Ok(false);
            };
            callback_pos += 1;

            if current_idx != target_id {
                let skip = Skip {
                    placement: placements.get(current_idx).copied().unwrap_or_default(),
                    encrypted: encrypted_files.get(current_idx).copied().unwrap_or(false),
                    source: &source,
                    poll: None,
                };
                return self.skip_entry(entry, entry_reader, skip, &mut extraction_error);
            }
            found = true;

            // OI-0076-002 drift guard: the AD 0065 listing snapshot can
            // go stale if the archive is rewritten on disk between
            // listing and extraction — never extract a mismatched entry.
            let walked_path = normalize_path(&entry.name);
            if walked_path != validated_path {
                extraction_error = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    format!(
                        "single-entry listing drift at index {}: expected '{}', found '{}'",
                        current_idx, validated_path, walked_path
                    ),
                ));
                return Ok(false);
            }

            // Create parent directories
            if let Some(parent) = output_path.parent() {
                // R0076-0005: create *and* re-verify containment.
                let verified = crate::security::canonicalize_dest_base(dest_path).and_then(
                    |canonical_dest| {
                        crate::security::create_parent_dirs_verified(
                            parent,
                            &canonical_dest,
                            &validated_path,
                        )
                    },
                );
                if let Err(e) = verified {
                    extraction_error = Some(e);
                    return Ok(false);
                }
            }

            // Extract file through the shared staged-write pipeline
            // (Exact budget, optional CRC, metadata preservation,
            // atomic commit). Decoder errors get the
            // password-suspect reclassification (R0079-0006);
            // stage/metadata/commit errors pass through it unchanged
            // (the classifier only rewrites Corruption).
            let mut payload = PayloadReader {
                inner: entry_reader,
                source: &source,
            };
            if let Err(e) = write_entry_atomically(
                &mut payload,
                StagedEntryWrite {
                    output_path: &output_path,
                    entry_path: &validated_path,
                    op: crate::error::ops::EXTRACT_FILE,
                    overwrite,
                    expected_crc: if verify_crc32 {
                        Self::entry_crc32(entry)
                    } else {
                        None
                    },
                    declared_size: entry.size,
                    unix_mode: preserve_permissions
                        .then(|| Self::entry_unix_mode(entry))
                        .flatten(),
                    modified: preserve_times
                        .then(|| Self::entry_modified_time(entry))
                        .flatten(),
                },
                None,
            ) {
                extraction_error = Some(self.classify_decode_error(e, entry_encrypted));
                return Ok(false);
            }

            Ok(false) // Stop extraction
        });

        // R0001-0023: prefer the typed error the callback stashed over the
        // upstream walk error the abort may have produced (see the
        // `extract_all_with_options` note).
        if let Some(err) = extraction_error {
            return Err(err);
        }

        // R0002-0021: the target's own block already produced and verified it.
        ignore_walk_error_after_delivery(found, result, |e| self.map_walk_error(e, "Extract"))?;

        if !found {
            return Err(ArchiveError::format(
                Some(ArchiveFormat::SevenZip),
                format!("File '{}' not found in archive", file_path),
            ));
        }

        Ok(())
    }

    /// Extract a single file to memory
    pub fn extract_to_memory(&self, file_path: &str) -> Result<Vec<u8>> {
        self.extract_to_memory_capped(file_path, None, crate::error::ops::EXTRACT_TO_MEMORY)
    }

    /// Cap-aware extract-to-memory: `max_bytes` is honoured *before*
    /// buffering — an entry whose TOC-declared size exceeds the cap is
    /// rejected up front instead of being fully decoded and post-checked
    /// (R0076-0062). Backend `extract_to_memory_with_limit` routes here.
    ///
    /// R5 (ti-581bcda4): `op` labels every error this path can raise, so a
    /// refusal raised on behalf of `Archive::extract_to_stream` is not
    /// mislabelled `extract_to_memory` (R0071-0010).
    pub(crate) fn extract_to_memory_capped(
        &self,
        file_path: &str,
        max_bytes: Option<u64>,
        op: &'static str,
    ) -> Result<Vec<u8>> {
        // OI-0076-002: resolve through the shared single-entry gate
        // before opening the extraction reader — existence, uniqueness,
        // and link/directory policy live in validate_single_entry
        // (R0076-0060).
        let listing = self.list_files()?;
        // R5 (ti-581bcda4): `op`, not a hard-coded `extract_to_memory`.
        let validated = crate::security::validate_single_entry(&listing, file_path, op)?;
        let target_id = validated.id();
        let validated_path = validated.path().to_string();

        self.extract_to_memory_by_listing_id(target_id, &validated_path, max_bytes, op)
    }

    /// Id-addressed core of [`Self::extract_to_memory_capped`]: everything
    /// after the by-path single-entry gate.
    ///
    /// `target_id` is a stable listing id — an index into `archive.files`,
    /// which [`Self::list_files_budgeted`] assigns positionally — and
    /// `validated_path` is the normalized listing name the caller already
    /// resolved for it. The walk still translates callback positions
    /// through the R0079-0004 visit order and still applies the
    /// OI-0076-002 drift guard; what it deliberately does *not* do is
    /// re-run `validate_single_entry`, whose uniqueness half is precisely
    /// what an id-addressed seek exists to bypass.
    fn extract_to_memory_by_listing_id(
        &self,
        target_id: usize,
        validated_path: &str,
        max_bytes: Option<u64>,
        op: &'static str,
    ) -> Result<Vec<u8>> {
        // `op` already distinguishes the memory path from the by-id
        // stream path this method also serves, so an identity refusal
        // names the public call the caller actually made (R5 /
        // ti-581bcda4, same reason the gate errors are labelled).
        let (mut reader, source) = self.open_payload_reader(op)?;

        // R0079-0006: per-entry encryption flags for password-suspect
        // error classification; callback positions translate through
        // the R0079-0004 visit order.
        let visit_order = self.visit_order(reader.archive())?;
        let encrypted_files = self.encrypted_file_flags(reader.archive())?;
        let entry_encrypted = encrypted_files.get(target_id).copied().unwrap_or(false);

        let mut result: Option<Vec<u8>> = None;
        let mut extraction_error: Option<ArchiveError> = None;
        let mut callback_pos: usize = 0;
        // R0002-0001: see the note in the extract-to-disk path.
        let placements = block_placements(reader.archive());

        let extract_result = reader.for_each_entries(|entry, entry_reader| {
            // R0079-0024: upstream discards the per-block stop flag, so
            // `Ok(false)` only terminates the current block. Stop
            // decoding later blocks once the target has been handled or
            // a fatal error is recorded.
            if result.is_some() || extraction_error.is_some() {
                return Ok(false);
            }
            // R0076-0059: seek by stable listing id, never by name scan;
            // the callback position translates through the R0079-0004
            // visit order.
            let Some(current_idx) = visit_order.get(callback_pos).copied() else {
                extraction_error = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    "Extract: archive walk visited more entries than the table of contents declares",
                ));
                return Ok(false);
            };
            callback_pos += 1;

            if current_idx != target_id {
                let skip = Skip {
                    placement: placements.get(current_idx).copied().unwrap_or_default(),
                    encrypted: encrypted_files.get(current_idx).copied().unwrap_or(false),
                    source: &source,
                    poll: None,
                };
                return self.skip_entry(entry, entry_reader, skip, &mut extraction_error);
            }

            // OI-0076-002 drift guard: the AD 0065 listing snapshot can
            // go stale if the archive is rewritten on disk between
            // listing and extraction — never extract a mismatched entry.
            let walked_path = normalize_path(&entry.name);
            if walked_path != validated_path {
                extraction_error = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    format!(
                        "single-entry listing drift at index {}: expected '{}', found '{}'",
                        current_idx, validated_path, walked_path
                    ),
                ));
                return Ok(false);
            }

            // Shared bounds contract (R0070-0015): over-produce is
            // corruption; `require_exact` because the 7z TOC size is
            // authoritative, so a short read surfaces as corruption
            // rather than silent success (R0075-0051). The caller
            // cap is enforced before buffering (R0076-0062).
            let mut payload = PayloadReader {
                inner: entry_reader,
                source: &source,
            };
            match read_entry_to_memory_capped(
                &mut payload,
                entry.size,
                max_bytes,
                validated_path,
                // R5 (ti-581bcda4): carry the caller's operation label.
                op,
                None,
                true,
            ) {
                Ok(buffer) => {
                    result = Some(buffer);
                    Ok(false) // Stop extraction
                }
                Err(e) => {
                    extraction_error = Some(self.classify_decode_error(e, entry_encrypted));
                    Ok(false)
                }
            }
        });

        // R0001-0023: prefer the typed error the callback stashed over the
        // upstream walk error the abort may have produced (see the
        // `extract_all_with_options` note).
        if let Some(err) = extraction_error {
            return Err(err);
        }

        // R0002-0021: see `ignore_walk_error_after_delivery`.
        ignore_walk_error_after_delivery(result.is_some(), extract_result, |e| {
            self.map_walk_error(e, "Extract")
        })?;

        result.ok_or_else(|| {
            ArchiveError::format(
                Some(ArchiveFormat::SevenZip),
                format!("File '{}' not found in archive", validated_path),
            )
        })
    }

    /// Stream one entry addressed by its stable listing id rather than by
    /// path (ti-2a6e3153 for tar; DCR-012 for AE-2 ZIP; this method closes
    /// the same hole for 7z).
    ///
    /// **Why 7z needs this at all.** A 7z file entry lists `crc32: None`
    /// whenever its record carries no optional kCRC digest — see
    /// [`Self::entry_crc32`], which gates on `entry.has_crc`. 7-Zip itself
    /// writes no-stream entries (empty files) that way, and nothing in the
    /// format obliges a writer to store the digest for a streamed member
    /// either. Such an entry routes through the content-multiset digest
    /// walk's streaming arm. Before this method existed the walk hit the
    /// `ReadBackend::extract_to_stream_by_listing_id` trait default, fell
    /// back to the by-*path* stream, and a 7z holding the same path twice
    /// with a CRC-less occurrence stopped digesting at
    /// `security::validate_single_entry` with `OperationBlocked` — the
    /// OI-0076-002 defect, reached through 7z instead of ZIP.
    ///
    /// **What still guards this path.** The id-addressed walk keeps the
    /// OI-0076-002 drift guard (a header whose normalized name disagrees
    /// with `validated_path` is refused, so a stale AD 0065 listing cannot
    /// redirect the read) and the R0070-0015 exact-size bound. Only the
    /// uniqueness half of the single-entry gate is skipped.
    ///
    /// Same buffered-adapter caveat as [`Self::extract_to_stream`]:
    /// sevenz-rust2 exposes no owned entry-level `Read` (AD 0035 /
    /// DEF-004), so the entry is materialized in full before the cursor is
    /// handed back.
    ///
    /// The forward in `crate::backend` is what makes any of this reachable;
    /// calling this inherent method directly cannot detect a missing one.
    /// Prove it from the facade.
    /// Push the entry's decoded payload into `sink` without buffering it
    /// (DEF-004).
    ///
    /// `sevenz-rust2` exposes no owned per-entry reader — the data reader is
    /// scoped to the `for_each_entries` callback — which is why this backend
    /// has always buffered. AD-0035 priced two ways to manufacture an owned
    /// reader anyway and called both disproportionate; it never considered not
    /// needing one. Inside the callback the reader is perfectly usable, so a
    /// sink turns the upstream limit into a non-issue.
    ///
    /// Bounding is the caller's, per the trait contract.
    pub(crate) fn stream_payload_to_sink_by_listing_id(
        &self,
        target_id: usize,
        validated_path: &str,
        sink: &mut crate::backend::PayloadChunkSink<'_>,
    ) -> Result<u64> {
        let op = crate::error::ops::EXTRACT_TO_STREAM;
        let (mut reader, source) = self.open_payload_reader(op)?;
        let visit_order = self.visit_order(reader.archive())?;

        let mut total: u64 = 0;
        let mut done = false;
        let mut stashed: Option<ArchiveError> = None;
        let mut callback_pos: usize = 0;
        // R0002-0001: see the note in the extract-to-disk path.
        let placements = block_placements(reader.archive());

        let walk = reader.for_each_entries(|entry, entry_reader| {
            if done || stashed.is_some() {
                return Ok(false);
            }
            let Some(current_idx) = visit_order.get(callback_pos).copied() else {
                stashed = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    "Extract: archive walk visited more entries than the table of contents declares",
                ));
                return Ok(false);
            };
            callback_pos += 1;
            if current_idx != target_id {
                let skip = Skip {
                    placement: placements.get(current_idx).copied().unwrap_or_default(),
                    encrypted: false,
                    source: &source,
                    poll: None,
                };
                return self.skip_entry(entry, entry_reader, skip, &mut stashed);
            }

            // Same drift guard as the buffering path: the AD 0065 snapshot can
            // go stale between listing and read.
            let walked_path = normalize_path(&entry.name);
            if walked_path != validated_path {
                stashed = Some(ArchiveError::format(
                    Some(ArchiveFormat::SevenZip),
                    format!(
                        "single-entry listing drift at index {}: expected '{}', found '{}'",
                        current_idx, validated_path, walked_path
                    ),
                ));
                return Ok(false);
            }

            let mut buf = [0u8; 64 * 1024];
            let mut payload = PayloadReader {
                inner: entry_reader,
                source: &source,
            };
            loop {
                match read_retrying(&mut payload, &mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Err(e) = sink(&buf[..n]) {
                            stashed = Some(e);
                            return Ok(false);
                        }
                        total += n as u64;
                    }
                    // f748a5fc: the decoder failing is damage; reading the
                    // archive file failing keeps this route's `Io`.
                    Err(e) if EntryDecodeFailure::is_carried_by(&e) => {
                        stashed = Some(map_entry_read_error(e, Path::new(validated_path)));
                        return Ok(false);
                    }
                    Err(e) => {
                        stashed = Some(ArchiveError::io(
                            op,
                            std::path::PathBuf::from(validated_path),
                            e,
                        ));
                        return Ok(false);
                    }
                }
            }
            done = true;
            Ok(false)
        });

        if let Some(err) = stashed {
            return Err(err);
        }
        // R0002-0021: see `ignore_walk_error_after_delivery`. 1d8e9e75: the
        // walk error goes through the same classification as every other
        // route's, so a missing codec is `CodecUnavailable` here too.
        ignore_walk_error_after_delivery(done, walk, |e| self.map_walk_error(e, "Extract"))?;
        if !done {
            return Err(ArchiveError::format(
                Some(ArchiveFormat::SevenZip),
                format!("entry id {target_id} ('{validated_path}') was not reached by the walk"),
            ));
        }
        Ok(total)
    }

    #[cfg(feature = "v2-api")]
    pub(crate) fn scan_member_fingerprints(
        &self,
        targets: &[crate::backend::PayloadTarget<'_>],
        sink: &mut dyn crate::member_fingerprints::FingerprintSink,
    ) -> crate::member_fingerprints::ScanResult {
        use crate::member_fingerprints::{OP, ScanFailure, ScanResult, read_member};
        if targets.is_empty() {
            return Ok(());
        }
        let mut reader = self.open_reader(OP)?;
        let order = self.visit_order(reader.archive())?;
        let placements = block_placements(reader.archive());
        let targets: std::collections::BTreeMap<_, _> =
            targets.iter().map(|target| (target.id, target)).collect();
        let mut remaining = targets.len();
        let mut position = 0;
        let mut stopped: Option<ScanResult> = None;
        let walk = reader.for_each_entries(|entry, payload| {
            let step = (|| -> ScanResult {
                sink.checkpoint()?;
                let id = *order.get(position).ok_or_else(|| {
                    ArchiveError::corruption(
                        self.path.display().to_string(),
                        "7z fingerprint walk exceeds its file table",
                    )
                })?;
                position += 1;
                if let Some(target) = targets.get(&id) {
                    if normalize_path(&entry.name) != target.validated_path {
                        return Err(ArchiveError::corruption(
                            self.path.display().to_string(),
                            format!("Listing drift at entry {id}"),
                        )
                        .into());
                    }
                    read_member(target, payload, sink)?;
                    remaining -= 1;
                } else if placements[id].followed_in_block {
                    // A solid block shares a decoder. Consume skipped bytes once
                    // to align the next member, polling cancellation as we go.
                    let mut read = 0u64;
                    let mut buf = [0u8; 8192];
                    loop {
                        sink.checkpoint()?;
                        let want = (entry.size.saturating_sub(read).saturating_add(1))
                            .min(buf.len() as u64) as usize;
                        let n = read_retrying(payload, &mut buf[..want])
                            .map_err(|error| ArchiveError::io(OP, self.path.clone(), error))?;
                        if n == 0 {
                            break;
                        }
                        read = read.saturating_add(n as u64);
                        if read > entry.size {
                            break;
                        }
                    }
                    if read != entry.size {
                        return Err(ArchiveError::corruption(
                            self.path.display().to_string(),
                            format!("Cannot align solid block after skipped entry {id}"),
                        )
                        .into());
                    }
                }
                Ok(())
            })();
            if step.is_err() || remaining == 0 {
                stopped = Some(step);
                // Ok(false) stops only the current block upstream. An error
                // stops the entire traversal, including later decoder setup.
                return Err(sevenz_rust2::Error::Other(
                    "fingerprint traversal stopped".into(),
                ));
            }
            Ok(true)
        });
        if let Some(result) = stopped {
            return result;
        }
        walk.map_err(|error| ScanFailure::Pass(self.map_walk_error(error, OP)))?;
        Err(ArchiveError::corruption(
            self.path.display().to_string(),
            "7z fingerprint walk did not reach every requested ID",
        )
        .into())
    }

    pub(crate) fn extract_to_stream_by_listing_id(
        &self,
        id: usize,
        validated_path: &str,
    ) -> Result<crate::streaming::StreamingExtractor> {
        let data = self.extract_to_memory_by_listing_id(
            id,
            validated_path,
            None,
            crate::error::ops::EXTRACT_TO_STREAM,
        )?;
        Ok(crate::streaming::StreamingExtractor::from_bytes(data))
    }

    /// Extract a single file to a stream
    ///
    /// Note: Currently loads the entire file into memory before wrapping in a cursor.
    /// The sevenz-rust2 API uses a callback-based extraction model that doesn't
    /// support streaming reads — see AD 0035 for the investigation and deferral
    /// of true entry-level streaming.
    pub fn extract_to_stream(
        &self,
        file_path: &str,
    ) -> Result<crate::streaming::StreamingExtractor> {
        self.extract_to_stream_with_limit(file_path, None)
    }

    /// Streaming variant of [`Self::extract_to_memory_capped`].
    ///
    /// R0001-0011: the 7z stream path used to inherit the
    /// `ReadBackend::extract_to_stream_with_limit` trait default, which
    /// materializes the whole entry first and caps only the returned
    /// reader. Routing through the capped memory path rejects an entry
    /// whose TOC-declared size exceeds `max_bytes` before buffering
    /// (R0076-0062), so a caller-chosen budget binds pre-materialization.
    ///
    /// Buffered adapter either way: sevenz-rust2 0.19.4 exposes no owned
    /// entry-level `Read` (all public APIs are either callback-scoped
    /// `&mut dyn Read` or return `Vec<u8>`), deferred per AD 0035 until
    /// upstream exposes an owned reader. For a solid block the decoder
    /// still works through preceding members to reach the target — the cap
    /// bounds our buffer, not that decode work.
    pub(crate) fn extract_to_stream_with_limit(
        &self,
        file_path: &str,
        max_bytes: Option<u64>,
    ) -> Result<crate::streaming::StreamingExtractor> {
        // R5 (ti-581bcda4): label the refusal with the public operation the
        // caller actually invoked.
        let data = self.extract_to_memory_capped(
            file_path,
            max_bytes,
            crate::error::ops::EXTRACT_TO_STREAM,
        )?;
        Ok(crate::streaming::StreamingExtractor::from_bytes(data))
    }

    /// Test archive integrity by verifying CRC32 for all files
    ///
    /// Streams each entry through an 8KB buffer; sevenz-rust2 verifies
    /// CRC32 during decompression. Per-entry payload corruption — a CRC
    /// mismatch or a decode-class read error — is recorded as a failed
    /// path; a genuine archive-file I/O error (open/read on the archive
    /// itself) propagates as `Err` (R0080-0030). Returns a list of paths
    /// that failed.
    ///
    /// A third outcome exists (OI-0080-007 item 2): if the shared
    /// solid-block cursor cannot be re-aligned after a corrupt entry,
    /// the scan stops with
    /// [`ArchiveError::IntegrityScanAborted`](crate::error::ArchiveError::IntegrityScanAborted)
    /// rather than continuing from an unknown offset and recording
    /// healthy later entries as corrupt. That error carries the verdicts
    /// already reached; entries after the abort point are *untested*.
    ///
    /// # Known upstream hazard: corrupt LZMA2 payloads
    ///
    /// A 7z archive whose LZMA2-compressed region is damaged can hang
    /// this call indefinitely. The hang is inside sevenz-rust2's
    /// decoder, in a single `read` that never returns — measured on a
    /// two-entry 80 KB fixture, one `read` entered and no second one,
    /// still running past a five-minute timeout. Both loops here are
    /// bounded by the declared unpacked size and so terminate on their
    /// own, but no bound in this crate can interrupt a call that does
    /// not return. Callers that must stay responsive on untrusted input
    /// should run this on a thread they can abandon.
    pub fn test_integrity(&self) -> Result<Vec<String>> {
        let (mut reader, source) =
            self.open_payload_reader(crate::error::ops::VALIDATE_INTEGRITY)?;

        // R0001-0025: the validated visit-order mapping (R0079-0004 /
        // R0081-0073 / R0081-0074) is the declared-entry census. Building
        // it here also rejects a corrupt stream map before any decode.
        let visit_order = self.visit_order(reader.archive())?;

        let mut failed_files = Vec::new();
        // R0080-0030: a genuine archive-file I/O error is operational, not
        // an integrity failure. The `for_each_entries` callback can only
        // return `sevenz_rust2::Error`, so stash the typed error here and
        // surface it after the walk to keep its true `Io` shape instead of
        // flattening it to a `Format` error.
        let mut operational_error: Option<ArchiveError> = None;
        let mut callback_pos: usize = 0;
        // R0002-0001: a non-regular 7z entry can still own stream bytes — a
        // symlink's target path is its payload — so skipping one inside a
        // solid block has to consume them.
        let placements = block_placements(reader.archive());

        // Single-pass: sevenz-rust2 verifies CRC32 during decompression.
        // R0070-0051: skip non-regular entries (directories, symlinks,
        // reparse points). Extraction policy already drops these, so
        // including them in the integrity walk yielded inconsistent
        // failure counts vs the file-only `validated` accounting.
        // R0001-0022: the shared classifier also skips `EntryType::Other`
        // (FIFO/device/socket), which extraction skips too.
        let walk = reader.for_each_entries(|entry, mut entry_reader| {
            if operational_error.is_some() {
                return Ok(false);
            }
            // R0001-0025: count every callback so the post-walk
            // completeness check can prove the whole file table was
            // visited, and reject a walk that overruns the declared
            // census — the same guard the extraction paths apply.
            let Some(current_idx) = visit_order.get(callback_pos).copied() else {
                operational_error = Some(ArchiveError::corruption(
                    self.path.display().to_string(),
                    "test_integrity: archive walk visited more entries than the table of contents declares",
                ));
                return Ok(false);
            };
            callback_pos += 1;

            if Self::classify_entry_type(entry) != EntryType::File {
                let skip = Skip {
                    placement: placements.get(current_idx).copied().unwrap_or_default(),
                    encrypted: false,
                    source: &source,
                    poll: None,
                };
                return self.skip_entry(entry, &mut entry_reader, skip, &mut operational_error);
            }

            let path = normalize_path(&entry.name);
            let mut buf = [0u8; 8192];
            let mut payload = PayloadReader {
                inner: &mut entry_reader,
                source: &source,
            };
            // R0001-0024: count the decoded bytes. The drain loop only
            // checked for decoder errors, so an entry that ends early and
            // carries no kCRC digest (`has_crc == false` — upstream then
            // interposes no `Crc32VerifyingReader`) drained cleanly and was
            // reported as valid. The 7z TOC size is authoritative (the same
            // premise `extract_to_memory` encodes as `require_exact`,
            // R0075-0051), so require exact equality.
            let mut bytes_read: u64 = 0;
            loop {
                // Bounded by the declared size, plus exactly one byte so
                // an over-producing decoder is *detected* rather than
                // looped on. Unbounded, this does not terminate: on a
                // damaged LZMA2 solid block the decoder neither errors
                // nor ends, it keeps returning bytes, and `test_integrity`
                // hangs forever on an 80 KB archive. Each iteration
                // either breaks or advances `bytes_read` by at least one,
                // so the loop is now provably finite.
                let budget = entry.size.saturating_sub(bytes_read).saturating_add(1);
                let want = (buf.len() as u64).min(budget) as usize;
                match read_retrying(&mut payload, &mut buf[..want]) {
                    Ok(0) => break,
                    Ok(n) => {
                        bytes_read = bytes_read.saturating_add(n as u64);
                        if bytes_read > entry.size {
                            break;
                        }
                        continue;
                    }
                    Err(e) => {
                        // R0080-0030: a decoder-reported CRC mismatch or
                        // a corrupt/truncated compressed stream is an
                        // integrity failure recorded against the entry;
                        // a genuine archive-file I/O error is operational
                        // and propagates as the true error. f748a5fc: the
                        // payload reader knows which of the two it was,
                        // including a decoder error such as lzma-rust2's
                        // "dist overflow" that no error kind identifies.
                        if !EntryDecodeFailure::is_carried_by(&e) {
                            operational_error =
                                Some(ArchiveError::io("read", self.path.clone(), e));
                            return Ok(false);
                        }
                        // R0075-0054: drain remaining data after a
                        // CRC failure so the solid-stream cursor stays
                        // aligned for the next entry.
                        //
                        // OI-0080-007 item 2: a drain error means that
                        // re-alignment did *not* happen. The original
                        // reasoning for swallowing it — "persistent
                        // stream damage will surface again on the next
                        // entry's own read loop" — is the weak half: a
                        // misaligned cursor need not error next, it can
                        // hand back structurally plausible bytes from
                        // the wrong offset, and then a healthy entry is
                        // recorded as corrupt. Every verdict after this
                        // point is untrustworthy, so the scan stops and
                        // says so, carrying the verdicts it did reach.
                        let abort_reason = drain_to_realign(
                            &mut payload,
                            &mut buf,
                            entry.size.saturating_sub(bytes_read),
                        );

                        // The entry that failed is a real verdict and is
                        // kept either way; the abort is about every
                        // entry *after* it.
                        failed_files.push(path.clone());
                        if let Err(reason) = abort_reason {
                            operational_error = Some(ArchiveError::integrity_scan_aborted(
                                self.path.display().to_string(),
                                path,
                                reason,
                                failed_files.clone(),
                            ));
                            return Ok(false);
                        }
                        return Ok(true);
                    }
                }
            }
            // R0001-0024: a clean early EOF is an integrity failure, not a
            // pass — record the short entry instead of reporting success.
            if bytes_read != entry.size {
                let overproduced = bytes_read > entry.size;
                failed_files.push(path.clone());
                // OI-0080-007 item 2: a *short* entry ended cleanly, so
                // the cursor is where the table of contents says and the
                // walk can go on. An entry that decoded *past* its
                // declared size did not — the shared solid-block cursor
                // is beyond the next entry's start, so every later
                // verdict would be read from the wrong offset.
                if overproduced {
                    operational_error = Some(ArchiveError::integrity_scan_aborted(
                        self.path.display().to_string(),
                        path,
                        format!(
                            "the entry decoded past its declared size of {} bytes, so the \
                             solid-block cursor is no longer where the table of contents says \
                             it is",
                            entry.size
                        ),
                        failed_files.clone(),
                    ));
                    return Ok(false);
                }
            }
            Ok(true)
        });

        // R0001-0023: prefer the typed error the callback stashed over the
        // upstream walk error the abort may have produced (see the
        // `extract_all_with_options` note).
        if let Some(err) = operational_error {
            return Err(err);
        }

        walk.map_err(|e| self.map_walk_error(e, "test_integrity"))?;

        // R0001-0025: prove the whole file table was tested. The walk's
        // per-callback bound above rejects an overrun; this rejects a
        // truncated walk that would otherwise return an incomplete
        // "everything passed" report. `visit_order` is an exact
        // permutation of `0..files.len()` (R0081-0074), so equality here
        // means every declared entry position was visited exactly once.
        if callback_pos != visit_order.len() {
            return Err(ArchiveError::corruption(
                self.path.display().to_string(),
                format!(
                    "test_integrity: archive walk visited {} of {} declared entries",
                    callback_pos,
                    visit_order.len()
                ),
            ));
        }

        Ok(failed_files)
    }
}

/// Apply preserved directory metadata after extraction (R0001-0060).
///
/// The file path applies metadata to the *staged* handle before the
/// atomic install (`common::apply_preserved_metadata`);
/// directories have no staging step, so they are stamped in place once
/// every child is written. `unix_mode` is masked to the permission bits
/// (matching the `ArchiveEntry::permissions` contract) and is a no-op on
/// non-Unix platforms, exactly as the file path does.
///
/// The timestamp is applied before the mode so a restrictive archived
/// mode cannot block the handle the timestamp needs; `chmod` touches
/// `ctime`, never `mtime`, so the order is otherwise immaterial.
fn apply_directory_metadata(
    path: &Path,
    unix_mode: Option<u32>,
    modified: Option<std::time::SystemTime>,
) -> Result<()> {
    if let Some(mtime) = modified {
        let dir = open_directory_for_metadata(path)
            .map_err(|e| ArchiveError::io("open_dir", path.to_path_buf(), e))?;
        dir.set_modified(mtime)
            .map_err(|e| ArchiveError::io("set_times", path.to_path_buf(), e))?;
    }
    #[cfg(unix)]
    if let Some(mode) = unix_mode {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode & 0o7777))
            .map_err(|e| ArchiveError::io("set_permissions", path.to_path_buf(), e))?;
    }
    #[cfg(not(unix))]
    let _ = unix_mode;
    Ok(())
}

/// Open a directory handle that `SetFileTime` / `futimens` accept
/// (R0001-0060).
///
/// Unix opens the directory read-only — `futimens` needs no write
/// access. Windows refuses `File::open` on a directory outright: the
/// handle must carry `FILE_FLAG_BACKUP_SEMANTICS`, and setting
/// timestamps needs `FILE_WRITE_ATTRIBUTES` rather than `GENERIC_WRITE`.
fn open_directory_for_metadata(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x0000_0100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        std::fs::OpenOptions::new()
            .access_mode(FILE_WRITE_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
    }
    #[cfg(not(windows))]
    {
        std::fs::File::open(path)
    }
}

/// Consume what is left of a corrupt entry so the shared solid-block
/// cursor lands on the next entry's first byte, and report whether that
/// re-alignment actually succeeded.
///
/// `Ok(())` means the cursor is where the table of contents says it is
/// and the scan may continue. `Err(reason)` means it is not, and every
/// later verdict would be decoded from the wrong offset — the caller
/// turns that into
/// [`ArchiveError::IntegrityScanAborted`](crate::error::ArchiveError::IntegrityScanAborted)
/// rather than continuing and blaming healthy entries (OI-0080-007
/// item 2).
///
/// `remaining` is the entry's declared unpacked size minus what was
/// already decoded; the 7z table of contents is authoritative for it
/// (R0075-0051). Bounding by it also makes this loop provably finite —
/// each iteration either returns or reduces `remaining` by at least one.
///
/// Split out from the walk callback because the two failure branches
/// cannot be produced by any 7z archive that can be built and read on
/// this host: a COPY-stored entry reaches its CRC comparison only once
/// its byte budget is spent, so the drain that follows sees a clean EOF,
/// and the LZMA2 route is unusable because a corrupt LZMA2 stream hangs
/// inside sevenz-rust2's decoder before the drain is ever reached (see
/// the note on `test_integrity`). Taking a `Read` makes both branches
/// reachable from a test.
fn drain_to_realign(
    reader: &mut impl std::io::Read,
    buf: &mut [u8],
    remaining: u64,
) -> std::result::Result<(), String> {
    drain_entry(reader, buf, remaining, None).map_err(|stop| match stop {
        DrainStop::Read(e) => format!("{CURSOR_LOST}: {e}"),
        DrainStop::Overrun => OVERRUN.to_string(),
        // No poll was passed, so nothing can ask the drain to stop.
        DrainStop::Polled(e) => e.to_string(),
    })
}

const CURSOR_LOST: &str = "the solid-block cursor could not be re-aligned after a corrupt entry";
const OVERRUN: &str = "the entry decoded past its declared size, so the solid-block cursor is no \
                       longer where the table of contents says it is";

/// Why [`drain_entry`] stopped before the entry ended cleanly.
enum DrainStop {
    /// Reading the entry failed. The error is kept whole so the caller can
    /// tell a decoder failure from a failed read of the archive file.
    Read(std::io::Error),
    /// The entry decoded past its declared size.
    Overrun,
    /// The caller's poll asked to stop, with the error to report.
    Polled(ArchiveError),
}

/// Read what is left of an entry and throw it away, so the shared
/// solid-block cursor lands on the next entry's first byte.
///
/// `remaining` bounds the loop exactly as [`drain_to_realign`] describes.
/// `poll`, when given, is called after every chunk and its error ends the
/// drain: the extraction paths pass their progress callback here, so a
/// skipped member is read under the same per-chunk cancellation check a
/// written one is.
fn drain_entry<R: std::io::Read + ?Sized>(
    reader: &mut R,
    buf: &mut [u8],
    mut remaining: u64,
    mut poll: Option<&mut dyn FnMut() -> Result<()>>,
) -> std::result::Result<(), DrainStop> {
    debug_assert!(!buf.is_empty(), "drain needs somewhere to put the bytes");
    loop {
        if remaining == 0 {
            // Budget spent. If the reader still has data the entry
            // over-produced, which is the same misalignment by a
            // different route.
            return match read_retrying(reader, &mut buf[..1]) {
                Ok(0) => Ok(()),
                Ok(_) => Err(DrainStop::Overrun),
                Err(e) => Err(DrainStop::Read(e)),
            };
        }
        let want = (buf.len() as u64).min(remaining) as usize;
        match read_retrying(reader, &mut buf[..want]) {
            Ok(0) => return Ok(()),
            Ok(n) => remaining = remaining.saturating_sub(n as u64),
            Err(e) => return Err(DrainStop::Read(e)),
        }
        if let Some(poll) = poll.as_deref_mut() {
            poll().map_err(DrainStop::Polled)?;
        }
    }
}

/// The source type every 7z reader in this module is built over.
type SevenZReader = ArchiveReader<SourceTap<PayloadWindow<VolumeChain>>>;

/// The first failure reading the archive file under a 7z reader
/// (ticgit f748a5fc).
///
/// A decoder does not always pass a failed read of its input on as that
/// failure. lzma-rust2's LZMA range decoder answers one with a filler byte,
/// so what reaches the caller is "dist overflow" or a CRC mismatch — which
/// reads exactly like damaged data. Recording every failure where the
/// archive file is read is what lets a payload error be reported as `Io`
/// when the file was at fault and as `Corruption` only when it was not.
#[derive(Clone, Default)]
struct SourceFault(std::sync::Arc<std::sync::Mutex<Option<std::io::Error>>>);

impl SourceFault {
    fn slot(&self) -> std::sync::MutexGuard<'_, Option<std::io::Error>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Keep `e` (the first failure wins) and hand the decoder a copy of it.
    /// `Interrupted` is not a failure — every read loop retries it — so it
    /// passes through unrecorded.
    fn record(&self, e: std::io::Error) -> std::io::Error {
        if e.kind() == std::io::ErrorKind::Interrupted {
            return e;
        }
        let copy = std::io::Error::new(e.kind(), e.to_string());
        let mut slot = self.slot();
        if slot.is_none() {
            *slot = Some(e);
        }
        copy
    }

    /// The recorded failure, if reading the archive file has failed.
    fn take(&self) -> Option<std::io::Error> {
        self.slot().take()
    }
}

/// The archive-file source under every 7z reader: passes reads and seeks
/// through and records their first failure in a [`SourceFault`].
struct SourceTap<R> {
    inner: R,
    fault: SourceFault,
}

impl<R: std::io::Read> std::io::Read for SourceTap<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.read(buf).map_err(|e| self.fault.record(e))
    }
}

impl<R: std::io::Seek> std::io::Seek for SourceTap<R> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(pos).map_err(|e| self.fault.record(e))
    }
}

/// An entry's payload reader as the read routes hand it on, so the shared
/// copy helpers report a decoder failure as `Corruption` naming the entry
/// and a failure reading the archive file as `Io` (ticgit f748a5fc).
///
/// Once reading the archive file has failed, the next read returns that
/// failure, once — the real cause, whatever the decoder made of it, including
/// nothing at all: a decoder that swallowed it may still hand back bytes,
/// and those are not the entry's. Any other error is the decoder's own and
/// comes out marked as an [`EntryDecodeFailure`]. `Interrupted` passes
/// through untouched for the read loop to retry.
struct PayloadReader<'a, R: ?Sized> {
    inner: &'a mut R,
    source: &'a SourceFault,
}

impl<R: std::io::Read + ?Sized> std::io::Read for PayloadReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let result = self.inner.read(buf);
        if let Some(fault) = self.source.take() {
            return Err(fault);
        }
        result.map_err(|e| {
            if e.kind() == std::io::ErrorKind::Interrupted {
                e
            } else {
                EntryDecodeFailure(e).into_io()
            }
        })
    }
}

/// What a 7z codec gap tells the caller to do about it (1d8e9e75).
///
/// Not the crate-wide codec table behind [`ArchiveError::codec_unavailable`]:
/// that table points at system packages and libarchive, and neither can
/// add a method to the 7z reader, which is compiled in.
const SEVENZ_CODEC_GAP_ADVICE: &str = "This build reads 7z with its built-in sevenz-rust2 \
                                       decoder, which has no decoder for it, and installing a \
                                       system package does not add one. Extract the archive \
                                       with 7-Zip, or re-create it with a method this build \
                                       reads, such as LZMA2.";

/// `Some(CodecUnavailable)` when `error` says this build has no decoder for
/// a coder the archive uses (1d8e9e75).
///
/// sevenz-rust2 raises `UnsupportedCompressionMethod` for a method it was
/// built without (Deflate, Deflate64, zstd, Brotli and LZ4 in this build)
/// or does not know, and `Unsupported` for coder chains it cannot assemble
/// (multi-stream coders other than BCJ2, too many coders). Both are raised
/// while building a block's decoder, after the table of contents has
/// parsed and its CRC has checked out, so they describe what this build
/// can decode, not damage. `codec` is upstream's own name for what is
/// missing.
fn codec_gap(error: &sevenz_rust2::Error) -> Option<ArchiveError> {
    let codec = match error {
        sevenz_rust2::Error::UnsupportedCompressionMethod(method) => method.clone(),
        sevenz_rust2::Error::Unsupported(what) => what.to_string(),
        _ => return None,
    };
    Some(ArchiveError::CodecUnavailable {
        codec,
        format: ArchiveFormat::SevenZip,
        install_instructions: SEVENZ_CODEC_GAP_ADVICE.to_string(),
    })
}

/// Where each file sits inside its compression block.
///
/// Two independent questions are answered from one census because both
/// turn on the same fact — how many files share a block — and computing
/// it twice would let the two answers drift apart.
///
/// Membership is counted from the public `stream_map.file_block_index`;
/// upstream's own `num_unpack_sub_streams` is crate-private. Anything the
/// census cannot account for resolves to the conservative answer for each
/// field: no per-entry compressed size, and drain before skipping.
#[derive(Clone, Copy, Default)]
struct BlockPlacement {
    /// Sole member of its block, so upstream's `compressed_size`
    /// describes this entry and nothing else (R0002-0002).
    ///
    /// `sevenz-rust2` credits a block's whole pack size to that block's
    /// FIRST file (`reader.rs`, at the comment "set `compressed_size` of
    /// first file in block") and leaves every other file at the `Default`
    /// `0`. For a non-solid archive that is exactly right: one block holds
    /// one file, so the block's pack size *is* that file's compressed
    /// size. For a solid block it is wrong twice over — the first member
    /// is credited with the compressed bytes of every member, and members
    /// 2..N report `0`.
    ///
    /// The `0` was the damaging half. `SecurityLimits::check_ratio` reads
    /// zero-compressed-with-nonzero-uncompressed as an undefined ratio and
    /// refuses the operation (R0069-0015) — a deliberate anti-bomb rule
    /// that a well-formed archive should never trip. Publishing `Some(0)`
    /// therefore did not merely mislead a caller reading the field: it
    /// made every solid-block member after the first impossible to
    /// extract, through every path that gates on the ratio.
    ///
    /// Solid compression has no per-entry compressed size to report. That
    /// is what solid *means*: the members share one compressed stream, and
    /// no division of its bytes among them exists to be reported. `None`
    /// is the honest answer and is already a supported state rather than a
    /// new one — `check_single_entry_safe` falls back to the archive-level
    /// ratio gate for entries without a per-entry compressed size
    /// (R0071-0003), so the bomb defence stays armed.
    ///
    /// Residual, deliberately not addressed here: upstream reads only
    /// `pack_sizes[block_first_pack_stream_index[b]]`, so a single-file
    /// block built from several packed streams (BCJ2 binds four) still
    /// under-reports. That under-report inflates the apparent ratio, which
    /// is the fail-closed direction, and no fixture in this repo produces
    /// such a block.
    sole_member: bool,

    /// A later file in this same block reads after this one, so skipping
    /// this entry without consuming it misaligns the shared cursor
    /// (R0002-0001).
    ///
    /// False for the last member of a block as well as for a lone member:
    /// in both cases nothing else reads from this block decoder, and
    /// `ArchiveReader::for_each_entries` builds a fresh `BlockDecoder`
    /// (which re-seeks) for the next block. Misalignment is strictly a
    /// within-block effect, and draining where it cannot occur would be
    /// pure waste — in a non-solid archive, enough waste to decode an
    /// entire archive in order to extract one small file from it.
    followed_in_block: bool,
}

/// Census `archive.files` into [`BlockPlacement`]s, indexed by file
/// position.
fn block_placements(archive: &sevenz_rust2::Archive) -> Vec<BlockPlacement> {
    let mapping = &archive.stream_map.file_block_index;

    let mut population: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    // Tracked explicitly rather than assuming a block's files are a
    // contiguous run of indices: the "is anyone behind me" question has a
    // wrong answer that silently corrupts data, so it is worth answering
    // from the mapping itself rather than from a layout convention.
    let mut last_in_block: std::collections::HashMap<usize, usize> =
        std::collections::HashMap::new();
    for (file_index, block_index) in mapping
        .iter()
        .enumerate()
        .filter_map(|(i, b)| b.map(|b| (i, b)))
    {
        *population.entry(block_index).or_insert(0) += 1;
        last_in_block
            .entry(block_index)
            .and_modify(|last| *last = (*last).max(file_index))
            .or_insert(file_index);
    }

    (0..archive.files.len())
        .map(|file_index| {
            let Some(block_index) = mapping.get(file_index).copied().flatten() else {
                return BlockPlacement::default();
            };
            BlockPlacement {
                sole_member: population.get(&block_index).copied() == Some(1),
                followed_in_block: last_in_block
                    .get(&block_index)
                    .is_some_and(|last| file_index < *last),
            }
        })
        .collect()
}

/// Consume a skipped entry so the shared solid-block cursor stays aligned
/// (R0002-0001).
///
/// `sevenz-rust2` layers every entry's reader over ONE decoder per block
/// (`reader.rs`, `BlockDecoder::for_each_entries`), the bounded view it hands
/// the callback is advanced only by reading, and the crate defines no `Drop`
/// for it — the single `impl Drop` in the whole crate is `AutoFinisher`, a
/// writer facility. So returning `Ok(true)` without consuming leaves the
/// cursor parked *before* this entry's bytes, and the next member of the same
/// block decodes its predecessor's payload as its own. Upstream's solid
/// `read_file` shows the required discipline: it `read_to_end`s every entry it
/// walks past and throws the bytes away.
///
/// Call only when [`BlockPlacement::followed_in_block`] is set. Where nothing
/// reads after this entry the decode is pure waste, and in a non-solid archive
/// — one block per file — it would mean decoding an entire archive to extract
/// one small file from it.
///
/// A failure here is not recoverable by continuing. It means either that the
/// cursor could not be advanced (every later member of the block would read
/// from the wrong offset) or that the skipped entry failed its own CRC, in
/// which case the block's decoder state cannot certify what it produces next.
/// Callers abort and say which entry did it, rather than returning bytes they
/// cannot stand behind.
///
/// `reader` is the entry's [`PayloadReader`], so a decoder failure is
/// reported as `Corruption` naming this entry and a failed read of the
/// archive file as `Io` (ticgit f748a5fc). `poll` is checked after each
/// 64 KiB chunk, the cadence a written entry's copy uses.
fn drain_skipped_entry<R: std::io::Read + ?Sized>(
    reader: &mut R,
    entry: &sevenz_rust2::ArchiveEntry,
    poll: Option<&mut dyn FnMut() -> Result<()>>,
) -> Result<()> {
    let mut buf = [0u8; 64 * 1024];
    drain_entry(reader, &mut buf, entry.size, poll).map_err(|stop| match stop {
        DrainStop::Read(e) => map_entry_read_error(e, Path::new(&normalize_path(&entry.name))),
        DrainStop::Overrun => ArchiveError::format(
            Some(ArchiveFormat::SevenZip),
            format!("7z solid block: {OVERRUN}"),
        ),
        DrainStop::Polled(e) => e,
    })
}

/// What a walk callback needs to skip the entry it is on, beyond the entry
/// itself.
struct Skip<'a> {
    placement: BlockPlacement,
    /// The entry is encrypted, so a decode failure on it gets the same
    /// password-suspect reading a written entry's does (R0079-0006).
    encrypted: bool,
    source: &'a SourceFault,
    /// Asked after each drained chunk whether to stop: the extraction
    /// paths' progress callback, or `None` where the call has none.
    poll: Option<&'a mut dyn FnMut() -> Result<()>>,
}

/// What does a walk error mean once the requested entry has already been
/// delivered (R0002-0021)?
///
/// Nothing, and it must not be reported. `ArchiveReader::for_each_entries`
/// loops the blocks and discards `BlockDecoder::for_each_entries`'s stop flag
/// (upstream `reader.rs`), so the callback returning `Ok(false)` ends only the
/// current block — the next block's decode stack is still built. If that later
/// block is unsupported, credential-requiring, or structurally broken, its
/// construction fails and the failure comes back as the *walk's* error, after
/// the caller's file has already been written and its CRC verified.
///
/// A single-target read is finished at that point. The entry came out of its
/// own block, its checksum was checked there, and a later block's decoder is
/// independent of it — reporting that failure hands the caller an error for an
/// operation that succeeded, next to the output it asked for.
///
/// This is deliberately only for the single-target paths. `extract_all` and
/// `test_integrity` walk every block on purpose, so for them a later block
/// failing is exactly the news they exist to deliver.
fn ignore_walk_error_after_delivery<E>(
    delivered: bool,
    walk: std::result::Result<(), E>,
    map: impl FnOnce(E) -> ArchiveError,
) -> Result<()> {
    if delivered {
        return Ok(());
    }
    walk.map_err(map)
}

/// Does a `for_each_entries` walk error's I/O source mark a corrupt archive
/// rather than a genuine archive-file I/O error (R0080-0030)?
///
/// [`SevenZArchive::map_walk_error`] asks this about the error a walk itself
/// returns. A failed read *inside* an entry's payload is classified by
/// [`PayloadReader`] instead, which does not have to guess from the error's
/// shape (ticgit f748a5fc).
///
/// sevenz-rust2 surfaces a decoder-detected CRC mismatch as
/// `io::Error::other(sevenz_rust2::Error::ChecksumVerificationFailed)` and
/// other decode/format faults as `io::Error::other(Error::…)`; the inner
/// value downcasts to the crate's error type. A real read failure on the
/// underlying archive file propagates as a plain OS `io::Error` whose inner
/// value is not a `sevenz_rust2::Error` (or is its `Io` / `FileOpen`
/// wrapper), while a corrupt/truncated codec stream shows up as a plain
/// `InvalidData` / `UnexpectedEof`.
fn sevenz_read_error_is_corruption(e: &std::io::Error) -> bool {
    if let Some(inner) = e
        .get_ref()
        .and_then(|i| i.downcast_ref::<sevenz_rust2::Error>())
    {
        return !matches!(
            inner,
            sevenz_rust2::Error::Io(..) | sevenz_rust2::Error::FileOpen(..)
        );
    }
    matches!(
        e.kind(),
        std::io::ErrorKind::InvalidData | std::io::ErrorKind::UnexpectedEof
    )
}

/// Phrase-based encryption-error classifier for sevenz-rust2 errors.
///
/// R0075-0027: previously the classifier accepted any message
/// containing `password` / `encrypted` / `aes` and treated it as a
/// password failure. That misfires on archives whose error text
/// mentions any of those words for an unrelated reason. Restrict to
/// canonical phrases the upstream crate emits for genuine encryption
/// failures.
fn is_sevenz_encryption_message(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    const ENCRYPTION_PHRASES: &[&str] = &[
        "password required",
        "password is required",
        "wrong password",
        "bad password",
        "invalid password",
        "incorrect password",
        "password mismatch",
        "passphrase required",
        "passphrase incorrect",
        "wrong passphrase",
        "incorrect passphrase",
        "bad passphrase",
        "decryption failed",
        "decryption error",
        "encrypted file",
        "encrypted archive requires",
        "aes-256 encryption",
        "aes encryption requires",
    ];
    ENCRYPTION_PHRASES.iter().any(|p| lower.contains(p))
}

/// Length of a 7z start header: signature (6), version (2), start-header
/// CRC (4), next-header offset (8), next-header size (8), next-header CRC (4).
const START_HEADER_LEN: u64 = 32;

/// The six-byte signature every 7z archive opens with.
const SEVEN_Z_SIGNATURE: [u8; 6] = *b"7z\xBC\xAF\x27\x1C";

/// Why a start header declares no end that a chain can be cut at
/// (ticgit f8a4c499).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoDeclaredEnd {
    /// The bytes do not open with the 7z signature.
    NoSignature,
    /// CRC and fields all zero: an archive whose writer never came back to
    /// fill the start header in. sevenz-rust2 searches the tail of its source
    /// for the end header instead (`try_to_locale_end_header`).
    Unfinished,
    /// The stored CRC does not match the twenty bytes it covers.
    CrcMismatch,
    /// `32 + next_header_offset + next_header_size` overflows `u64`.
    Overflow,
}

impl NoDeclaredEnd {
    fn describe(self) -> &'static str {
        match self {
            Self::NoSignature => "it does not open with the 7z signature",
            Self::Unfinished => {
                "it is all zero, as an archive whose writer never finished leaves it"
            }
            Self::CrcMismatch => "its CRC does not match the fields it covers",
            Self::Overflow => "the end it declares is past any possible file",
        }
    }
}

/// Where the archive starting at `payload_offset` in `source` declares that
/// it ends, as an offset into `source` (ticgit f8a4c499).
///
/// Reads the 32-byte start header through the chain, so a header that spans
/// a volume boundary is read like any other bytes, and leaves the position
/// wherever the read left it — the caller rewinds before handing the chain
/// on. The caller makes sure the chain is long enough to hold the header; a
/// chain that is not fails the read.
fn declared_end(
    source: &mut VolumeChain,
    payload_offset: u64,
) -> std::io::Result<std::result::Result<u64, NoDeclaredEnd>> {
    use std::io::{Read, Seek, SeekFrom};

    source.seek(SeekFrom::Start(payload_offset))?;
    let mut header = [0u8; START_HEADER_LEN as usize];
    source.read_exact(&mut header)?;
    Ok(parse_declared_end(&header).and_then(|len| {
        payload_offset
            .checked_add(len)
            .ok_or(NoDeclaredEnd::Overflow)
    }))
}

/// The archive length a 7z start header declares —
/// `32 + next_header_offset + next_header_size` — or why it cannot be
/// trusted to say.
///
/// The shapes that declare nothing are the ones sevenz-rust2 itself would not
/// follow: no signature, a CRC that does not match, and the all-zero header
/// of an unfinished archive (zero CRC and zero fields — the one shape it
/// answers by searching the tail instead; a zero CRC over non-zero fields is
/// a plain mismatch). A sum past `u64` declares nothing either: no source is
/// that long.
fn parse_declared_end(
    header: &[u8; START_HEADER_LEN as usize],
) -> std::result::Result<u64, NoDeclaredEnd> {
    let field = |range: std::ops::Range<usize>| -> u64 {
        let mut bytes = [0u8; 8];
        bytes[..range.len()].copy_from_slice(&header[range]);
        u64::from_le_bytes(bytes)
    };
    if header[..6] != SEVEN_Z_SIGNATURE {
        return Err(NoDeclaredEnd::NoSignature);
    }
    let stored_crc = field(8..12);
    if stored_crc == 0 && header[12..32].iter().all(|&b| b == 0) {
        return Err(NoDeclaredEnd::Unfinished);
    }
    if stored_crc != u64::from(crc32fast::hash(&header[12..32])) {
        return Err(NoDeclaredEnd::CrcMismatch);
    }
    START_HEADER_LEN
        .checked_add(field(12..20))
        .and_then(|sum| sum.checked_add(field(20..28)))
        .ok_or(NoDeclaredEnd::Overflow)
}

/// The volumes of a numeric set that a chain may be built from, read off the
/// name report (ticgit f8a4c499).
///
/// Only an unbroken run from volume 1 can be chained: a byte split carries no
/// boundary marks, so a part after a gap would land at the wrong offset. The
/// run stops at the first number that is absent or claimed by more than one
/// file; whether that matters depends on whether the archive needs bytes past
/// it, which only the start header can say.
#[derive(Debug)]
struct VolumeCandidates {
    /// The set's base name, for diagnostics.
    base: String,
    /// Volumes `1..=n`, each claimed by exactly one file, in order.
    run: Vec<PathBuf>,
    /// What stops the run after volume `n`.
    beyond: RunEnd,
    /// Whether any named volume is numbered past the gap — what makes an
    /// absent number a hole in the names rather than the end of them.
    named_past_gap: bool,
    /// The name report's continuity defects, which still decide the set when
    /// the start header declares no end to cut at.
    defects: Vec<crate::format::multipart::VolumeSetDefect>,
}

/// Why a [`VolumeCandidates::run`] stops where it does.
#[derive(Debug)]
enum RunEnd {
    /// No file claims the next number; this is the path it would have.
    Absent(PathBuf),
    /// More than one file claims the next number.
    Ambiguous { number: u32, paths: Vec<PathBuf> },
}

/// How far a chain got before it ran out (ticgit f8a4c499).
#[derive(Debug, Clone, Copy)]
enum Shortfall {
    /// Volume 1 itself cannot be had, so there is no start header to read.
    FirstVolume,
    /// The volumes present end inside the 32-byte start header.
    StartHeader { have: u64 },
    /// The start header declares `end` bytes; the volumes present hold `have`.
    DeclaredEnd { end: u64, have: u64 },
}

impl VolumeCandidates {
    /// Read the run off `set`, spelling every path — the ones found and the
    /// one missing — against `anchor`'s directory exactly as `anchor` spells
    /// it, so a consumed list and a diagnostic name files the way the caller
    /// named the one it opened.
    fn new(
        anchor: &Path,
        set: &crate::format::multipart::VolumeSet,
        defects: &[crate::format::multipart::VolumeSetDefect],
    ) -> Self {
        let respell = |path: &Path| match path.file_name() {
            Some(name) => anchor.with_file_name(name),
            None => path.to_path_buf(),
        };
        let mut by_number: std::collections::BTreeMap<u32, Vec<PathBuf>> =
            std::collections::BTreeMap::new();
        for volume in &set.volumes {
            by_number
                .entry(volume.number)
                .or_default()
                .push(respell(&volume.path));
        }

        let mut run = Vec::new();
        let mut next = 1u32;
        let beyond = loop {
            match by_number.remove(&next) {
                None => break RunEnd::Absent(anchor.with_file_name(set.expected_name(next))),
                Some(paths) if paths.len() > 1 => {
                    break RunEnd::Ambiguous {
                        number: next,
                        paths,
                    };
                }
                Some(mut paths) => run.push(paths.remove(0)),
            }
            // Volume numbers are at most nine digits, so this cannot wrap
            // before `by_number` runs out and the loop breaks.
            next += 1;
        };

        Self {
            base: set.base.clone(),
            run,
            beyond,
            named_past_gap: !by_number.is_empty(),
            defects: defects.to_vec(),
        }
    }

    /// The refusal for a chain that ends before the archive does — always
    /// [`ArchiveError::MissingVolume`], naming the absent volume when one
    /// path names it, and the claimants when the next number is ambiguous.
    fn cannot_continue(&self, archive: &Path, shortfall: Shortfall) -> ArchiveError {
        let (volume, claim) = match &self.beyond {
            RunEnd::Absent(path) => (Some(path.clone()), String::new()),
            RunEnd::Ambiguous { number, paths } => (
                None,
                format!(
                    ": volume {number} is claimed by more than one file ({})",
                    paths
                        .iter()
                        .map(|p| format!("`{}`", p.display()))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        };
        let reach = match shortfall {
            Shortfall::FirstVolume => {
                "The first volume holds the start header every read begins at".to_string()
            }
            Shortfall::StartHeader { have } => format!(
                "The volumes before the gap hold {have} bytes, which ends inside the \
                 {START_HEADER_LEN}-byte start header itself"
            ),
            Shortfall::DeclaredEnd { end, have } => format!(
                "Its start header declares {end} bytes and the volumes before the gap hold {have}"
            ),
        };
        ArchiveError::missing_volume(
            archive,
            volume,
            format!(
                "7z volume set {} is incomplete{claim}. {reach}. A split 7z set is a plain byte \
                 split, so nothing past the gap can be read — supply the volume and retry.",
                self.base
            ),
        )
    }

    /// The refusal for a set whose start header (read from `first`) declares
    /// no end to cut the chain at.
    ///
    /// The names decide which refusal: with a gap in them the gap cannot be
    /// ruled out, which is a [`ArchiveError::MissingVolume`] — the class every
    /// incomplete set was refused with before the cut existed — naming the
    /// hole when one path does; with the names complete nothing is known to
    /// be missing, and the start header is what is wrong, so the refusal is a
    /// `Format` error that says so. Neither joins the named volumes: that
    /// would report a stray as consumed whenever it could pass for the rest of
    /// the archive.
    fn no_declared_end(&self, archive: &Path, first: &Path, why: NoDeclaredEnd) -> ArchiveError {
        let header = format!(
            "the start header of `{}` declares no usable end ({})",
            first.display(),
            why.describe()
        );
        if self.defects.is_empty() {
            return ArchiveError::format(
                Some(ArchiveFormat::SevenZip),
                format!(
                    "7z volume set {}: {header}, so which of the {} named volumes the archive \
                     spans cannot be told from its bytes. Refused rather than joining every \
                     named volume, which would take in a stray volume left by another run.",
                    self.base,
                    self.run.len()
                ),
            );
        }
        let volume = match &self.beyond {
            RunEnd::Absent(path) if self.named_past_gap => Some(path.clone()),
            _ => None,
        };
        ArchiveError::missing_volume(
            archive,
            volume,
            format!(
                "7z volume set {} is incomplete by name ({:?}), and {header}, so whether the \
                 archive needs the volumes past the gap cannot be told from its bytes. Supply \
                 every volume and retry.",
                self.base, self.defects,
            ),
        )
    }
}

#[cfg(test)]
mod tests;
