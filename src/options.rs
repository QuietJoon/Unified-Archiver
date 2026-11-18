//! Configuration options for archive operations

use crate::ArchiveFormat;
use crate::entry::ArchiveEntry;
use crate::password::Password;
use crate::security::ExtractionLimits;
use std::path::PathBuf;

mod writable_format;

pub use writable_format::WritableFormat;

/// Entry filter type alias for filtering archive entries.
///
/// Filters are invoked synchronously during selective extraction, so the
/// trait object only needs to be `Send` (R0070-0071). The earlier
/// `Send + Sync` bound rejected reasonable closures whose captures
/// were `Send` but not `Sync` (e.g. `Cell`-bearing accumulators).
///
/// **`FnMut` (R0075-0080).** The bound is `FnMut`, not `Fn`, so
/// stateful closures (counters, accumulators, dedup tables) work
/// without interior-mutability shims. Plain `Fn` closures still
/// satisfy `FnMut`, so existing call sites that boxed an `Fn` closure
/// keep compiling — but `Box<dyn Fn>` itself does not coerce to
/// `Box<dyn FnMut>`, so callers building the filter through an
/// intermediate alias must rebox. Use [`entry_filter_from_fn`] when
/// you have a function-pointer or known-`Fn` closure and want it
/// lifted into `EntryFilter` without the `Box::new` ceremony.
pub type EntryFilter = Box<dyn FnMut(&ArchiveEntry) -> bool + Send>;

/// Helper: lift an `Fn`-bounded closure into the `FnMut`-typed
/// [`EntryFilter`] (R0075-0080 source-compat shim).
pub fn entry_filter_from_fn<F>(f: F) -> EntryFilter
where
    F: Fn(&ArchiveEntry) -> bool + Send + 'static,
{
    Box::new(f)
}

/// Configuration for archive extraction operations
///
/// Build one with [`ExtractionOptions::new`] and chain the setters:
///
/// ```
/// use unified_archive::ExtractionOptions;
///
/// let options = ExtractionOptions::new("./output")
///     .with_overwrite(true)
///     .with_verify_crc32(true);
///
/// assert!(options.overwrite());
/// ```
///
/// # Naming rule
///
/// Setters are consuming and `with_`-prefixed; read accessors take the
/// field's bare name when the value is `Copy`, the `_ref` suffix when a
/// reference is returned, and `has_` when the field is a boxed callback
/// that cannot be handed out ([`Self::has_progress`] records why).
///
/// The two halves compete for one name and one of them had to move.
/// [`CompressionOptions::level`](method@CompressionOptions::level) was
/// already a *getter*, so that type's level setter could never be
/// `level`; `ExtractionOptions::overwrite` was already a *setter*, so
/// this type's getter could never be `overwrite`. The getters are the
/// half that is released on [`CompressionOptions`] and the half every
/// external reader will use once the fields are demoted, so the setters
/// moved. They had shipped in no release when they did (they landed
/// after 0.4.0), which is why this costs nothing outside the crate.
///
/// The typed builders — [`ZipCompressionOptions`],
/// [`SevenZCompressionOptions`], [`LibarchiveCompressionOptions`] — are
/// deliberately left alone. Every method on a builder is a setter, so
/// nothing competes for a name there and there is no reason to churn a
/// released surface.
///
/// [`Default`] is still implemented and still compiles outside this
/// crate, but its `destination` is the process working directory. Prefer
/// `new`: an options value whose destination nobody chose is almost
/// always a mistake, even though the `overwrite: false` default keeps it
/// a loud one.
///
/// # Encapsulation timeline (OI-0076-005)
///
/// - **0.4.x** — fields `pub`, no `#[non_exhaustive]`, one setter
///   ([`password`](method@Self::password)). A struct literal, usually
///   with `..Default::default()`, was the normal way to build one.
/// - **0.5.0, landed** — the struct is `#[non_exhaustive]` and carries a
///   constructor plus one setter per field. External crates can no longer
///   build it with a struct literal; that includes the
///   `..Default::default()` form, which does **not** escape the
///   attribute. The fields stay `pub`, so reading them and assigning to
///   them (`opts.overwrite = true`) both still compile, in this crate and
///   outside it. This half buys exactly one thing — a tenth field can be
///   added without a major bump — and enforces nothing. There is no
///   cross-field invariant here for a checked constructor to enforce:
///   `destination` is made mandatory by [`new`](method@Self::new)'s
///   signature, [`Password`] is UTF-8 by construction, and
///   [`ExtractionLimits`] validates its own numbers in its own builder.
/// - **0.5.0, landed** — the read accessors exist, one per field, and the
///   setters moved to `with_`-prefixed names to make room for them. This
///   is the half the demotion was waiting on: until it landed, demoting
///   the fields would have left every one of them *unreadable* from
///   outside the crate — a strictly worse break than `#[non_exhaustive]`.
/// - **0.5.0, landed** — the fields are non-`pub`. Unlike
///   [`CompressionOptions`], no field here carries an invariant that
///   assignment can break, so this buys freedom to change the
///   representation, not safety. Worth stating plainly: no part of this
///   timeline makes the type safer than it was.
///
///   The fields are `pub(crate)`, not private. That is the whole of what
///   the encapsulation is for — a caller outside this crate can no longer
///   reach past the constructors — and it keeps the crate's own
///   construction sites, which are covered by its tests, spelled the way
///   they read best. Making them private too would buy in-crate
///   discipline at the cost of routing every internal write through a
///   consuming setter, and no invariant on this type depends on it.
#[non_exhaustive]
pub struct ExtractionOptions {
    /// Destination directory
    pub(crate) destination: PathBuf,

    /// Password for encrypted archives
    pub(crate) password: Option<Password>,

    /// Overwrite existing files (default: false, fails with error if files exist)
    pub(crate) overwrite: bool,

    /// Preserve permissions (Unix mode bits) on extracted entries
    /// (R0079-0019). Each backend below says whether explicit directory
    /// entries are covered as well as files.
    ///
    /// Per-backend behaviour:
    /// - **ZIP**: the mode bits from the central directory are applied
    ///   (masked to the permission bits). A Unix-made entry carries its
    ///   own mode; for a DOS/Windows-made entry the `zip` crate derives one
    ///   from the attributes (`0o664` for a file, `0o775` for a directory,
    ///   without the write bits when the read-only attribute is set). An
    ///   entry with no usable attributes (all zero, or made by another kind
    ///   of host) keeps the default mode: the staging file's for a file,
    ///   the umask's for a directory. Explicit directory entries are
    ///   covered: their modes are applied once every entry is written,
    ///   deepest directory first (R0003-0009).
    /// - **7z**: applied when the archive stores a Unix mode in the
    ///   attribute field's upper half (the p7zip convention). Explicit
    ///   directory entries are covered the same way, once every entry is
    ///   written, deepest directory first (R0001-0060).
    /// - **RAR / RAR5**: honoured as an opt-out (R0001-0046). The UnRAR
    ///   library stamps the entry's mode on the file it writes, so
    ///   `false` is applied *after* that write: the staged file keeps the
    ///   extractor's own `0o600` staging mode instead of the archived
    ///   one (R0080-0023 / R0081-0067). `true` restores the mode UnRAR
    ///   applied. Unix only — on other platforms the flag makes no
    ///   difference for this backend. Explicit directory entries are not
    ///   covered: UnRAR creates each directory and sets its mode itself.
    /// - **Libarchive-backed (TAR family, ISO, raw compressed
    ///   streams)**: honoured via `ARCHIVE_EXTRACT_PERM`, for explicit
    ///   directory entries as for files.
    ///
    /// No effect on non-Unix platforms for the native Rust backends
    /// (ZIP / 7z).
    pub(crate) preserve_permissions: bool,

    /// Preserve modification times on extracted entries (R0079-0019).
    /// Each backend below says whether explicit directory entries are
    /// covered as well as files.
    ///
    /// Per-backend behaviour:
    /// - **ZIP**: the modification time is applied to each extracted
    ///   file and explicit directory entry — the `0x5455` extended
    ///   timestamp when the record carries one (R0001-0062), otherwise the
    ///   DOS-precision (2-second) value. Directories are stamped once every
    ///   entry is written, so their children do not change it again
    ///   (R0003-0009).
    /// - **7z**: the NT-time modification timestamp is applied when the
    ///   archive carries one. Explicit directory entries are covered the
    ///   same way, stamped once every entry is written (R0001-0060).
    /// - **RAR / RAR5**: honoured as an opt-out (R0001-0046). The UnRAR
    ///   library stamps the archived modification time on the file it
    ///   writes, so `false` overrides it with the current time after the
    ///   staged write (R0080-0023 / R0081-0067); `true` keeps the
    ///   archived timestamp. Explicit directory entries are not covered:
    ///   UnRAR sets a directory's time itself when it reaches the entry,
    ///   whatever the flag says, and a child installed after that changes
    ///   it again. The exception is a time before 1970, which UnRAR cannot
    ///   set: on Unix, with the flag on, it is applied once every entry is
    ///   written.
    /// - **Libarchive-backed (TAR family, ISO, raw compressed
    ///   streams)**: honoured via `ARCHIVE_EXTRACT_TIME`, for explicit
    ///   directory entries as for files. libarchive stamps a directory
    ///   when the extraction closes, so its children do not change it
    ///   again.
    ///
    /// Only the modification time is restored by the native Rust
    /// backends; accessed/created times are listing-only metadata
    /// (OI-0065-002).
    pub(crate) preserve_times: bool,

    /// Verify CRC32 checksums during extraction (AD 0062 A.3).
    ///
    /// Per-backend behaviour:
    /// - **ZIP**: explicit per-entry CRC32 verification is honoured.
    /// - **7z**: CRC32 always validates regardless of this flag (the
    ///   codec checks integrity unconditionally); set to `false` to
    ///   express "I do not require CRC32" without changing behaviour.
    /// - **RAR / RAR5**: same as 7z — CRC32 always validates.
    /// - **Libarchive-backed (TAR family, ISO, raw compressed streams)**:
    ///   no per-entry CRC32 is surfaced; `verify_crc32 = true` returns
    ///   [`ArchiveError::Unsupported`](crate::ArchiveError::Unsupported). The wrapping codec's built-in
    ///   integrity check still runs.
    pub(crate) verify_crc32: bool,

    /// Resource limits for extraction (zip bomb protection)
    pub(crate) limits: ExtractionLimits,

    /// Filter: only extract matching paths
    pub(crate) filter: Option<EntryFilter>,

    /// Progress callback
    pub(crate) progress: Option<Box<dyn ProgressCallback>>,
}

impl ExtractionOptions {
    /// The documented defaults, with `destination` set.
    ///
    /// Prefer this over [`Default::default`], which leaves `destination`
    /// at the process working directory. Every other field keeps its
    /// default; chain the setters below to change them.
    ///
    /// ```
    /// use unified_archive::ExtractionOptions;
    ///
    /// let options = ExtractionOptions::new("./output").with_overwrite(true);
    /// assert!(options.overwrite());
    /// ```
    pub fn new(destination: impl Into<PathBuf>) -> Self {
        Self {
            destination: destination.into(),
            ..Self::default()
        }
    }

    // ── Setters ──────────────────────────────────────────────────────────
    //
    // Consuming and `with_`-prefixed; see the naming rule on the type.

    /// Set the password used to open an encrypted archive during
    /// extraction, consuming and returning `self` for chaining off
    /// [`new`](method@Self::new) or [`ExtractionOptions::default`].
    ///
    /// The password is stored as a [`Password`], which is UTF-8 by
    /// construction and redacts itself in `Debug`/`Display`.
    pub fn with_password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(Password::new(password));
        self
    }

    /// Overwrite files that already exist at the destination.
    ///
    /// Takes a `bool` rather than coming as a `with_`/`without_` pair
    /// because an explicit `false` is a case callers exercise on purpose.
    pub fn with_overwrite(mut self, overwrite: bool) -> Self {
        self.overwrite = overwrite;
        self
    }

    /// Preserve Unix mode bits on extracted files and, except on RAR,
    /// explicit directory entries.
    ///
    /// See the `preserve_permissions` field for the per-backend
    /// behaviour, which differs — for RAR this flag is an opt-*out*.
    pub fn with_preserve_permissions(mut self, preserve: bool) -> Self {
        self.preserve_permissions = preserve;
        self
    }

    /// Preserve modification times on extracted files and, except on RAR,
    /// explicit directory entries.
    ///
    /// See the `preserve_times` field for the per-backend behaviour.
    pub fn with_preserve_times(mut self, preserve: bool) -> Self {
        self.preserve_times = preserve;
        self
    }

    /// Verify CRC32 checksums during extraction.
    ///
    /// See the `verify_crc32` field: for 7z and RAR the check is
    /// unconditional and this flag only records the caller's intent, and
    /// for the libarchive-backed formats `true` is an error rather than a
    /// no-op.
    pub fn with_verify_crc32(mut self, verify: bool) -> Self {
        self.verify_crc32 = verify;
        self
    }

    /// Install a configured [`ExtractionLimits`] (zip-bomb protection).
    pub fn with_limits(mut self, limits: ExtractionLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Extract only the entries the closure accepts.
    ///
    /// The closure is boxed into an [`EntryFilter`] here, so the call
    /// site writes neither `Some` nor `Box::new`. A plain `Fn` closure
    /// satisfies the `FnMut` bound, and an already-built [`EntryFilter`]
    /// can be passed too (it is itself `FnMut + Send + 'static`);
    /// [`entry_filter_from_fn`] remains for callers who need the boxed
    /// alias as a *value* rather than as an argument.
    ///
    /// Clearing a filter, or installing an already-boxed
    /// [`EntryFilter`], goes through [`Self::with_boxed_filter`].
    pub fn with_filter(
        mut self,
        filter: impl FnMut(&ArchiveEntry) -> bool + Send + 'static,
    ) -> Self {
        self.filter = Some(Box::new(filter));
        self
    }

    /// Install an already-boxed [`EntryFilter`], or clear the filter with
    /// `None`.
    ///
    /// [`Self::with_filter`] takes a closure and boxes it, which cannot
    /// express either of these: a `Box<dyn FnMut…>` does not itself
    /// implement `FnMut`, and there is no closure that means "no filter".
    /// Both used to be field assignment (`options.filter = None`), so
    /// this is the spelling that replaces it under the OI-0076-005 field
    /// demotion rather than a new capability.
    pub fn with_boxed_filter(mut self, filter: Option<EntryFilter>) -> Self {
        self.filter = filter;
        self
    }

    /// Report progress through `callback`.
    ///
    /// The callback is boxed here. Any `FnMut(u64, Option<u64>) ->
    /// ControlFlow<()> + Send` closure satisfies [`ProgressCallback`]
    /// through its blanket impl, so the common case needs no `Box::new`.
    ///
    /// An *already boxed* `Box<dyn ProgressCallback>` does not satisfy
    /// this bound — there is no impl of the trait for the box — so moving
    /// a boxed callback between values, and clearing one, both go through
    /// [`Self::with_boxed_progress`].
    pub fn with_progress(mut self, callback: impl ProgressCallback + 'static) -> Self {
        self.progress = Some(Box::new(callback));
        self
    }

    /// Install an already-boxed progress callback, or clear it with
    /// `None`.
    ///
    /// The counterpart to [`Self::with_boxed_filter`], and for the same
    /// reason: `options.progress = None` and moving a box between values
    /// were both field assignment, which the OI-0076-005 demotion
    /// removes. This is their replacement spelling.
    pub fn with_boxed_progress(mut self, callback: Option<Box<dyn ProgressCallback>>) -> Self {
        self.progress = callback;
        self
    }

    // ── Read accessors ───────────────────────────────────────────────────
    //
    // One per field, so that demoting the fields (OI-0076-005) does not
    // take anything away. Bare name for `Copy` values, `_ref` where a
    // reference is returned, `has_` for the two boxed callbacks.

    /// The directory extraction writes into.
    pub fn destination_ref(&self) -> &std::path::Path {
        &self.destination
    }

    /// The configured password, if any.
    ///
    /// [`Password`] redacts itself in `Debug`/`Display`; reach the
    /// plaintext through its own accessor, which is the single audited
    /// point where it is exposed.
    pub fn password_ref(&self) -> Option<&Password> {
        self.password.as_ref()
    }

    /// Whether existing destination files are overwritten.
    pub fn overwrite(&self) -> bool {
        self.overwrite
    }

    /// Whether Unix mode bits are applied to extracted entries.
    pub fn preserve_permissions(&self) -> bool {
        self.preserve_permissions
    }

    /// Whether archived modification times are restored.
    pub fn preserve_times(&self) -> bool {
        self.preserve_times
    }

    /// Whether per-entry CRC32 verification was requested.
    ///
    /// This is the caller's *request*, not a statement about what the
    /// backend does: 7z and RAR verify unconditionally, and the
    /// libarchive-backed formats reject `true` outright. See the field.
    pub fn verify_crc32(&self) -> bool {
        self.verify_crc32
    }

    /// The resource limits applied by the pre-extraction safety gate.
    pub fn limits_ref(&self) -> &ExtractionLimits {
        &self.limits
    }

    /// Whether a selective-extraction filter is installed.
    ///
    /// Presence only, deliberately. See [`Self::has_progress`] for why
    /// neither callback is handed out.
    pub fn has_filter(&self) -> bool {
        self.filter.is_some()
    }

    /// Whether a progress callback is installed.
    ///
    /// Presence only, and this is a decision rather than an oversight
    /// (OI-0076-005). Both `filter` and `progress` are `FnMut` trait
    /// objects holding caller-owned state, so there are three shapes an
    /// accessor could take and all three are worse than `bool`:
    ///
    /// * `&Box<dyn …>` is useless — the trait's only method takes
    ///   `&mut self`, so a shared reference cannot call it.
    /// * `&mut Box<dyn …>` lets a caller drive the callback outside any
    ///   extraction, so a progress report can describe bytes nobody
    ///   moved and a filter's accumulator can be advanced behind the
    ///   extractor's back.
    /// * `take`/`into_inner` hands back the box and leaves the options
    ///   value silently no longer reporting — the exact failure the
    ///   removed `Clone` impl caused (R0070-0068), reintroduced through
    ///   a different door.
    ///
    /// A caller who needs the callback back should keep its own handle
    /// (an `Arc<Mutex<_>>` capture is the usual shape); the options value
    /// owns the box for the duration of the extraction it configures.
    pub fn has_progress(&self) -> bool {
        self.progress.is_some()
    }
}

impl Default for ExtractionOptions {
    fn default() -> Self {
        Self {
            destination: PathBuf::from("."),
            password: None,
            overwrite: false,
            preserve_permissions: true,
            preserve_times: true,
            // AD 0062 A.3: default `false`; see the `verify_crc32`
            // field rustdoc for per-backend semantics.
            verify_crc32: false,
            limits: ExtractionLimits::default(),
            filter: None,
            progress: None,
        }
    }
}

/// Compression level for archive creation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressionLevel {
    Store,
    Fastest,
    Fast,
    Normal,
    Maximum,
    Ultra,
}

/// Configuration for archive creation operations.
///
/// Does not implement [`Clone`] — the `progress` field is a trait
/// object that cannot be deep-cloned. Use
/// [`CompressionOptions::strip_progress`] to obtain a fresh value
/// without progress reporting (R0070-0068).
///
/// **This is the loose path (OI-0081-002).** The struct is a flat bag of
/// fields shared across formats, so it can hold combinations no backend
/// honours: `password` is rejected at [`crate::Archive::create`] for
/// every format (MADR-0027), `split_size` is rejected for every format
/// (DEF-002), and `format` may name a read-only format
/// ([`ArchiveFormat::can_create`]). None of those are caught until
/// create time.
///
/// Prefer the typed builders, which do not have the fields that would
/// make them wrong: [`ZipCompressionOptions`],
/// [`SevenZCompressionOptions`], and [`LibarchiveCompressionOptions`]
/// (the last constructed from a [`WritableFormat`], so a read-only
/// format cannot be selected). When the format is only known at
/// runtime, [`CompressionOptions::try_new`] moves the creatability
/// check to construction and
/// [`CompressionOptions::for_writable`] skips it entirely.
/// [`CompressionOptions::validate_for_format`] remains available to
/// preflight a value built the loose way; see that method for which
/// invariants stay runtime checks and why.
///
/// # Encapsulation timeline (OI-0076-005)
///
/// This type is still the flat public-field bag R0075-0081 froze for the
/// 0.3 line, and R0076-0095 recorded why: struct-literal source-compat.
/// That freeze now has an end date.
///
/// - **0.4.x (now)** — fields stay `pub`; every field also has a read
///   accessor ([`format`](method@Self::format),
///   [`level`](method@Self::level),
///   [`split_size`](method@Self::split_size),
///   [`password_ref`](Self::password_ref),
///   [`has_progress`](Self::has_progress)). Write new code against the
///   accessors and the checked constructors: that code needs no edit
///   when the fields are demoted.
/// - **0.5.0, landed** — the struct is `#[non_exhaustive]`. External
///   crates can no longer build it with a struct literal; that includes
///   the `..Default::default()` form, which does **not** escape the
///   attribute. The fields are still `pub`, so reading them and assigning
///   to them (`opts.level = …`) both still compile, in this crate and
///   outside it. This half buys one thing only — a sixth field can be
///   added without a major bump — and enforces nothing:
///   [`Self::validate_for_format`] is still what rejects a bad
///   combination, and [`crate::Archive::create`] still calls it.
/// - **0.5.0, landed** — every field is non-`pub` (`pub(crate)`; see
///   [`ExtractionOptions`] for why that visibility and not private).
///   Three of them are demoted because *mutation is what breaks an
///   invariant*:
///   `password` and `split_size` are the two whose validity depends on the
///   format and which no backend can honour today, so assigning them is
///   the only way to turn a valid value into one
///   [`Self::validate_for_format`] refuses; and `format` itself, because
///   reassigning it after construction is exactly what defeats the
///   [`WritableFormat`] invariant [`Self::for_writable`] and
///   [`Self::try_new`] establish. `level` and `progress` carry no
///   cross-field invariant and are demoted only for uniformity. The
///   setter pair this half was blocked on has landed:
///   [`Self::with_level`], [`Self::with_progress`] and
///   [`Self::with_boxed_progress`], the last covering the two shapes
///   assignment used to be the only spelling for — clearing the callback
///   and moving an already-boxed one between values.
/// - **0.6.0** — [`Self::new`] is removed; construct through
///   [`Self::for_writable`], [`Self::try_new`], or a typed builder.
#[non_exhaustive]
pub struct CompressionOptions {
    /// Output archive format
    pub(crate) format: ArchiveFormat,

    /// Compression level
    pub(crate) level: CompressionLevel,

    /// Password for encryption.
    ///
    /// **Currently always rejected by [`crate::Archive::create`]** (per
    /// MADR-0027 / R0070-0069 — encrypted archive creation is deferred
    /// behind an explicit opt-in that has not shipped). Setting this
    /// field to `Some(_)` therefore makes the value unusable; there is
    /// no format for which it is accepted.
    ///
    /// The field is kept (rather than removed) so that assigning it stays a
    /// compiling, in-place edit for the callers that already do — the
    /// struct-literal source-compat that used to be the reason is gone with
    /// `#[non_exhaustive]`, but `opts.password = …` still works. The typed
    /// builders expose no password setter at all, so an encrypted-creation
    /// request is unrepresentable there (R0081-0005). The field returns to
    /// being meaningful when the opt-in lands (OI-0081-006).
    ///
    /// **Becomes non-`pub` in 0.5.0** (OI-0076-005). Read it through
    /// [`Self::password_ref`]. Mutating it is what turns a valid value
    /// into one `Archive::create` refuses, which is why it is the field
    /// being demoted rather than merely documented.
    pub(crate) password: Option<Password>,

    /// Split archive into parts (bytes per part).
    ///
    /// **Currently always rejected by [`crate::Archive::create`]** — no
    /// backend implements end-to-end split-volume creation (DEF-002), so
    /// `Some(_)` is wrong for every format, not just some of them. The
    /// typed builders omit the field entirely.
    ///
    /// **Becomes non-`pub` in 0.5.0** (OI-0076-005), read through
    /// [`Self::split_size`](method@Self::split_size). No setter replaces
    /// it: DEF-002 makes every `Some(_)` invalid for every format, so
    /// there is no argument worth accepting. When split-volume creation
    /// ships, the knob returns on the typed builder for the format that
    /// implements it, not on this shared bag.
    pub(crate) split_size: Option<u64>,

    /// Progress callback
    pub(crate) progress: Option<Box<dyn ProgressCallback>>,
}

// `CompressionOptions` deliberately does NOT implement `Clone`. The
// `progress` field holds a `Box<dyn ProgressCallback>` which cannot be
// cloned without silently dropping it, and the prior `Clone` impl did
// exactly that — a cloned options value stopped emitting progress without
// the caller noticing. Callers that need a fresh options
// value without progress reporting can use `strip_progress`, which makes
// the intent explicit.
impl CompressionOptions {
    /// Return a copy of these options with `progress` cleared.
    ///
    /// Use this when you need to hand options to another operation that
    /// shouldn't receive progress events. The original callback remains
    /// on `self` unless you assign the returned value back.
    pub fn strip_progress(&self) -> Self {
        Self {
            format: self.format,
            level: self.level,
            password: self.password.clone(),
            split_size: self.split_size,
            progress: None,
        }
    }

    /// Validate that this configuration's `format` field is compatible
    /// with the other settings.
    ///
    /// Reports an [`ArchiveError::OperationBlocked`](crate::ArchiveError::OperationBlocked) when the
    /// configuration combines a format with a field that is
    /// unsupported, out-of-scope, or feature-gated. Today the rules
    /// are:
    ///
    /// - `password` with **any** format is rejected (MADR-0027 —
    ///   encrypted archive creation is deferred behind an explicit
    ///   opt-in that has not shipped).
    /// - `split_size` set to `Some(_)` is rejected for every format
    ///   because end-to-end split-archive creation is not yet
    ///   implemented (DEF-002).
    /// - `format` itself is checked against
    ///   [`ArchiveFormat::can_create`]; non-creatable formats are
    ///   rejected with the same error
    ///   [`Archive::create`](crate::Archive::create) would surface.
    ///
    /// Calling this is optional — `Archive::create` performs the same
    /// gates internally. The method exists so callers can preflight
    /// before constructing the writer (e.g. UI confirmation flows
    /// that want to validate the configuration without touching the
    /// filesystem).
    ///
    /// # Why these are runtime checks (OI-0081-002)
    ///
    /// An unexplained runtime check reads like a redundant one, so each
    /// rule below states what keeps it out of the type system. On the
    /// typed builders — [`ZipCompressionOptions`],
    /// [`SevenZCompressionOptions`],
    /// [`LibarchiveCompressionOptions`] — every rule marked *encodable*
    /// **is** encoded: those types have no `password` field, no
    /// `split_size` field, and the libarchive builder's primary
    /// constructor takes a [`WritableFormat`]. This method exists for
    /// values built the loose way (public fields / [`Self::new`]), where
    /// nothing has checked them yet.
    ///
    /// - **`password` — encodable, and encoded on the typed builders.**
    ///   It survives as a runtime check here only because
    ///   `CompressionOptions` keeps its 0.3 public-field shape, so the
    ///   field cannot be removed without a source break. It is not a
    ///   permanent runtime rule: when the encrypted-creation opt-in
    ///   lands (OI-0081-006) the accepted set becomes build- and
    ///   format-dependent, and the check becomes genuinely dynamic.
    /// - **`split_size` — encodable, and encoded on the typed builders**
    ///   (the field does not exist there). Same reason as `password`
    ///   for why the loose path still needs the check.
    /// - **`format` vs [`ArchiveFormat::can_create`] — encodable, and
    ///   encoded as [`WritableFormat`].** Use
    ///   [`Self::for_writable`] or [`Self::try_new`] to have this
    ///   rejected at construction instead. The check stays here because
    ///   [`Self::new`] and the public `format` field accept any
    ///   `ArchiveFormat`.
    /// - **Codec availability — *not* encodable.** TAR.ZST / TAR.LZ4 /
    ///   TAR.LZMA creation needs a libarchive built with the matching
    ///   write filter. That is a property of the linked C library
    ///   discovered by asking it, not of the Rust type, so it cannot be
    ///   proven at compile time and is not checked here either — it
    ///   surfaces at writer construction (R0070-0041). A
    ///   `WritableFormat` therefore still admits a create call that
    ///   fails on a build lacking the codec.
    /// - **Output path state — *not* encodable.** Pre-existence,
    ///   permissions, and free space are decided by the filesystem at
    ///   open time; the writers use `create_new(true)` so there is no
    ///   preflight to hoist.
    ///
    /// See R0075-0081, R0081-0005, R0081-0006 for the review history.
    pub fn validate_for_format(&self) -> crate::error::Result<()> {
        use crate::error::{ArchiveError, ops};
        if !self.format.can_create() {
            return Err(ArchiveError::operation_blocked(
                ops::CREATE,
                format!(
                    "format {:?} is not supported for creation via Archive::create",
                    self.format
                ),
            ));
        }
        if self.password.is_some() {
            return Err(ArchiveError::operation_blocked(
                ops::CREATE,
                format!(
                    "encrypted creation for {:?} is not supported (MADR-0027); password must be None",
                    self.format
                ),
            ));
        }
        if self.split_size.is_some() {
            return Err(ArchiveError::operation_blocked(
                ops::CREATE,
                "split_size is not supported by any backend yet (DEF-002); leave it None",
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for CompressionOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompressionOptions")
            .field("format", &self.format)
            .field("level", &self.level)
            .field("password", &self.password.as_ref().map(|_| "***"))
            .field("split_size", &self.split_size)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

impl CompressionOptions {
    /// Create new compression options with defaults.
    ///
    /// Accepts any [`ArchiveFormat`], including read-only ones — the
    /// creatability check is deferred to
    /// [`Self::validate_for_format`] / [`crate::Archive::create`]. Use
    /// [`Self::for_writable`] (format known at compile time) or
    /// [`Self::try_new`] (format known at runtime) to have that
    /// rejected at construction instead (OI-0081-002).
    ///
    /// # Deprecation timeline (OI-0076-005)
    ///
    /// - **0.4.x** — kept, un-attributed, because the crate still called
    ///   this itself and the gate is warning-free.
    /// - **0.5.0** — **attributed, as of this change.** The 139 in-crate
    ///   call sites moved first: 132 literal formats to
    ///   [`Self::for_writable`], 7 computed ones to [`Self::try_new`]. Two
    ///   deliberate uses remain, each carrying `#[allow(deprecated)]` and a
    ///   comment — they assert that this constructor still accepts a
    ///   non-creatable format and defers the rejection, which is the
    ///   back-compat guarantee, and neither replacement can express a
    ///   non-creatable format at all.
    /// - **0.6.0** — removed. Migrate to [`Self::for_writable`] when the
    ///   format is a literal and [`Self::try_new`] when it is computed;
    ///   both reject a read-only format at construction instead of at the
    ///   create call.
    #[deprecated(
        since = "0.5.0",
        note = "accepts read-only formats and defers the rejection to Archive::create; use CompressionOptions::for_writable for a literal format or ::try_new for a computed one (OI-0081-002). Removed in 0.6.0."
    )]
    pub fn new(format: ArchiveFormat) -> Self {
        Self::with_defaults(format)
    }

    /// The field defaults, shared by the loose and the checked
    /// constructors.
    ///
    /// Split out so [`Self::for_writable`] does not have to call
    /// [`Self::new`] — which is deprecated, and which would make the
    /// checked path depend on the loose one. The dependency cannot run the
    /// other way either: `new` accepts formats `for_writable` rejects by
    /// construction.
    fn with_defaults(format: ArchiveFormat) -> Self {
        Self {
            format,
            level: CompressionLevel::Normal,
            password: None,
            split_size: None,
            progress: None,
        }
    }

    /// Create new compression options for a format that is creatable by
    /// construction (OI-0081-002).
    ///
    /// Because [`WritableFormat`] carries the
    /// [`ArchiveFormat::can_create`] invariant, the resulting value can
    /// never fail the creatability arm of
    /// [`Self::validate_for_format`]. The remaining fields default to
    /// the same values [`Self::new`] uses, so the value also passes the
    /// `password` and `split_size` arms unless the caller sets them.
    ///
    /// ```
    /// use unified_archive::options::{CompressionOptions, WritableFormat};
    ///
    /// let opts = CompressionOptions::for_writable(WritableFormat::TAR_GZIP);
    /// assert!(opts.validate_for_format().is_ok());
    /// ```
    #[must_use]
    pub fn for_writable(format: WritableFormat) -> Self {
        Self::with_defaults(format.format())
    }

    /// Create new compression options, rejecting a non-creatable format
    /// at construction time (OI-0081-002).
    ///
    /// The runtime-format counterpart to [`Self::for_writable`]: use it
    /// when the format comes from a CLI argument, config file, or
    /// extension sniff and you want the rejection at the point the
    /// value is built rather than at the create call.
    ///
    /// # Errors
    ///
    /// The same
    /// [`ArchiveError::OperationBlocked`](crate::ArchiveError::OperationBlocked)
    /// [`crate::Archive::create`] would report for that format.
    pub fn try_new(format: ArchiveFormat) -> crate::error::Result<Self> {
        Ok(Self::for_writable(WritableFormat::new(format)?))
    }

    /// Get the archive format.
    ///
    /// Accessor for [`Self::format`](field@Self::format); see the
    /// type-level encapsulation timeline for why new code should prefer
    /// it over the field.
    pub fn format(&self) -> ArchiveFormat {
        self.format
    }

    /// The requested compression level. Accessor for
    /// [`Self::level`](field@Self::level).
    pub fn level(&self) -> CompressionLevel {
        self.level
    }

    /// The requested split size in bytes per part. Accessor for
    /// [`Self::split_size`](field@Self::split_size).
    ///
    /// Always rejected by [`crate::Archive::create`] today (DEF-002), so a
    /// `Some(_)` here means the value will not create an archive.
    pub fn split_size(&self) -> Option<u64> {
        self.split_size
    }

    /// The configured creation password, if any. Read accessor for
    /// [`Self::password`](field@Self::password).
    ///
    /// Named `password_ref` because `password` is the (deprecated)
    /// builder setter. Always rejected by [`crate::Archive::create`]
    /// today (MADR-0027), so a `Some(_)` here means the value will not
    /// create an archive.
    pub fn password_ref(&self) -> Option<&Password> {
        self.password.as_ref()
    }

    /// Whether a progress callback is attached. Accessor for
    /// [`Self::progress`](field@Self::progress) — the callback itself is
    /// a `&mut`-invoked trait object, so only its presence is
    /// observable, which is also all `Debug` reports.
    pub fn has_progress(&self) -> bool {
        self.progress.is_some()
    }

    /// Set the compression level, consuming and returning `self`.
    ///
    /// Named `with_level` because [`Self::level`] is the getter and one
    /// name cannot be both; see the naming rule on
    /// [`ExtractionOptions`]. The typed builders keep a bare `level`
    /// setter — they have no getter to collide with.
    ///
    /// Carries no cross-field invariant: every
    /// [`CompressionLevel`] is representable for every writable format,
    /// and a backend that cannot honour a level maps it to the nearest
    /// one it has rather than failing. Nothing here can produce a value
    /// [`Self::validate_for_format`] refuses.
    pub fn with_level(mut self, level: CompressionLevel) -> Self {
        self.level = level;
        self
    }

    /// Report creation progress through `callback`, consuming and
    /// returning `self`.
    ///
    /// The callback is boxed here, so a bare closure needs no
    /// `Box::new`. An *already boxed* `Box<dyn ProgressCallback>` does
    /// not satisfy the bound — there is no impl of the trait for the box
    /// — so use [`Self::with_boxed_progress`] to move one between values.
    ///
    /// This type does not implement [`Clone`], because the box cannot be
    /// deep-cloned; [`Self::strip_progress`] produces a fresh value
    /// without the callback (R0070-0068).
    pub fn with_progress(mut self, callback: impl ProgressCallback + 'static) -> Self {
        self.progress = Some(Box::new(callback));
        self
    }

    /// Install an already-boxed progress callback.
    ///
    /// The only spelling that can move a `Box<dyn ProgressCallback>`
    /// between values, because the box does not itself implement the
    /// trait. Passing `None` clears the callback — which field
    /// assignment used to be the only way to do, and which the field
    /// demotion of OI-0076-005 would otherwise have removed outright.
    pub fn with_boxed_progress(mut self, callback: Option<Box<dyn ProgressCallback>>) -> Self {
        self.progress = callback;
        self
    }

    /// Set the encryption password, consuming and returning `self`.
    ///
    /// The password is stored as a [`Password`], which is UTF-8 by
    /// construction and redacts itself in `Debug`/`Display`.
    ///
    /// # Deprecated because it can only build an invalid value
    ///
    /// [`Archive::create`](crate::Archive::create) rejects a password
    /// for **every** format (MADR-0027), so every value this setter
    /// produces fails [`Self::validate_for_format`]. There is no
    /// argument that makes it work today, which is why it is deprecated
    /// rather than merely documented (OI-0081-002). The typed builders
    /// have no password setter at all.
    ///
    /// This is not a removal notice: encrypted creation is deferred, not
    /// refused (MADR-0027 as amended 2026-07-20), and the setter becomes
    /// meaningful again — with the deprecation lifted — when the
    /// explicit opt-in tracked as OI-0081-006 ships.
    ///
    /// **Deliberately carries no removal version** (OI-0076-005). Unlike
    /// [`Self::new`] and [`LibarchiveCompressionOptions::new`], which are
    /// scheduled out, this deprecation is *suspended, not sunset*: the
    /// method stays through 0.5.0 and 0.6.0 and the attribute comes off
    /// when OI-0081-006 lands. A caller seeing this warning has nothing
    /// to migrate to and no deadline to meet — the signal is only "this
    /// cannot work yet".
    #[deprecated(
        since = "0.5.0",
        note = "encrypted creation is not supported (MADR-0027): every value this produces is rejected by Archive::create. No removal date — the deprecation lifts when the opt-in of OI-0081-006 ships."
    )]
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(Password::new(password));
        self
    }
}

impl Default for CompressionOptions {
    fn default() -> Self {
        // ZIP is creatable, so the checked constructor expresses this
        // exactly and the default value carries the invariant.
        Self::for_writable(WritableFormat::ZIP)
    }
}

/// Per-format ZIP compression options (R0075-0081).
///
/// Use this builder when you know the output is ZIP at compile time —
/// the type system rules out passing fields that ZIP creation does
/// not honour (e.g. `split_size`, which is reserved for split-volume
/// support that ZIP creation does not yet implement, and `password`,
/// which is rejected by `Archive::create` per MADR-0027).
///
/// Pair with [`crate::Archive::create_zip`].
pub struct ZipCompressionOptions {
    pub(crate) level: CompressionLevel,
    pub(crate) progress: Option<Box<dyn ProgressCallback>>,
}

impl ZipCompressionOptions {
    /// Create options with defaults (Normal level, no progress).
    #[must_use]
    pub fn new() -> Self {
        Self {
            level: CompressionLevel::Normal,
            progress: None,
        }
    }

    /// Set the compression level.
    #[must_use]
    pub fn level(mut self, l: CompressionLevel) -> Self {
        self.level = l;
        self
    }

    /// Set a progress callback.
    #[must_use]
    pub fn progress(mut self, p: Box<dyn ProgressCallback>) -> Self {
        self.progress = Some(p);
        self
    }
}

impl Default for ZipCompressionOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for ZipCompressionOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZipCompressionOptions")
            .field("level", &self.level)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

impl From<ZipCompressionOptions> for CompressionOptions {
    fn from(opts: ZipCompressionOptions) -> Self {
        Self {
            format: ArchiveFormat::Zip,
            level: opts.level,
            password: None,
            split_size: None,
            progress: opts.progress,
        }
    }
}

/// Per-format 7-Zip compression options (R0075-0081).
///
/// Surfaces only the fields 7-Zip creation honours today. Create-time
/// encryption is deferred behind an explicit opt-in that has not
/// shipped (MADR-0027, amended 2026-07-20), so this builder
/// deliberately exposes no `password` field — an encrypted 7-Zip is
/// unrepresentable here rather than constructible into a state that
/// `Archive::create_seven_zip` is guaranteed to reject (R0081-0005).
///
/// Pair with [`crate::Archive::create_seven_zip`].
pub struct SevenZCompressionOptions {
    pub(crate) level: CompressionLevel,
    pub(crate) progress: Option<Box<dyn ProgressCallback>>,
}

impl SevenZCompressionOptions {
    /// Create options with defaults.
    #[must_use]
    pub fn new() -> Self {
        Self {
            level: CompressionLevel::Normal,
            progress: None,
        }
    }

    /// Set the compression level.
    #[must_use]
    pub fn level(mut self, l: CompressionLevel) -> Self {
        self.level = l;
        self
    }

    /// Set a progress callback.
    #[must_use]
    pub fn progress(mut self, p: Box<dyn ProgressCallback>) -> Self {
        self.progress = Some(p);
        self
    }
}

impl Default for SevenZCompressionOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for SevenZCompressionOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SevenZCompressionOptions")
            .field("level", &self.level)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

impl From<SevenZCompressionOptions> for CompressionOptions {
    fn from(opts: SevenZCompressionOptions) -> Self {
        Self {
            format: ArchiveFormat::SevenZip,
            level: opts.level,
            // Encrypted 7-Zip creation is not supported (MADR-0027) and the
            // typed builder no longer surfaces a password field, so this
            // is always `None` (R0081-0005).
            password: None,
            split_size: None,
            progress: opts.progress,
        }
    }
}

/// Per-format libarchive compression options (R0075-0081).
///
/// Use for libarchive-backed creation formats that are not ZIP.
/// Constructed with the target format up front so the call site
/// documents what's being created.
///
/// **Construct with [`WritableFormat`]** —
/// [`Self::for_writable`] (compile-time format) or [`Self::try_new`]
/// (runtime format). Both refuse a format
/// [`ArchiveFormat::can_create`] rejects, so the "options that
/// `Archive::create_libarchive` is guaranteed to reject" state of
/// OI-0081-002 is no longer reachable through them.
///
/// Two rejections survive as runtime checks and are *not* encoded here:
/// ZIP is diverted to [`crate::Archive::create_zip`] by
/// [`crate::Archive::create_libarchive`] (ZIP is creatable, just not by
/// this backend), and codec availability for TAR.ZST / TAR.LZ4 /
/// TAR.LZMA depends on how the linked libarchive was built. See
/// [`CompressionOptions::validate_for_format`] for why each stays
/// dynamic.
///
/// Pair with [`crate::Archive::create_libarchive`].
pub struct LibarchiveCompressionOptions {
    pub(crate) format: ArchiveFormat,
    pub(crate) level: CompressionLevel,
    pub(crate) progress: Option<Box<dyn ProgressCallback>>,
}

impl LibarchiveCompressionOptions {
    /// Create options for a libarchive-creatable format. The format
    /// is validated at `Archive::create_libarchive` time; passing a
    /// non-libarchive-creatable format here defers the rejection to
    /// the call.
    ///
    /// # Deprecated in favour of the checked constructors
    ///
    /// This is the loose path OI-0081-002 was filed against: it accepts
    /// any [`ArchiveFormat`], so `new(ArchiveFormat::Rar)` builds an
    /// options value whose only possible outcome is an error at the
    /// create call. Migrate to [`Self::for_writable`] when the format is
    /// a literal, or [`Self::try_new`] when it is computed. Behaviour is
    /// unchanged for callers that keep using it.
    ///
    /// **Removed in 0.6.0** (OI-0076-005). It has no *production* call
    /// sites left — the only two remaining are deliberate
    /// `#[allow(deprecated)]` pins asserting that the loose
    /// constructor keeps accepting a non-creatable format — so the
    /// deadline is the downstream migration window rather
    /// than an internal one: deprecated since 0.5.0, present through
    /// 0.5.0, gone in 0.6.0.
    #[deprecated(
        since = "0.5.0",
        note = "accepts non-creatable formats and defers the rejection to Archive::create_libarchive; use LibarchiveCompressionOptions::for_writable or ::try_new (OI-0081-002). Removed in 0.6.0."
    )]
    pub fn new(format: ArchiveFormat) -> Self {
        Self {
            format,
            level: CompressionLevel::Normal,
            progress: None,
        }
    }

    /// Create options for a format that is creatable by construction
    /// (OI-0081-002).
    ///
    /// ```
    /// use unified_archive::options::{LibarchiveCompressionOptions, WritableFormat};
    ///
    /// let opts = LibarchiveCompressionOptions::for_writable(WritableFormat::TAR);
    /// assert_eq!(opts.format(), unified_archive::ArchiveFormat::Tar);
    /// ```
    #[must_use]
    pub fn for_writable(format: WritableFormat) -> Self {
        Self {
            format: format.format(),
            level: CompressionLevel::Normal,
            progress: None,
        }
    }

    /// Create options for a runtime-supplied format, rejecting
    /// non-creatable formats at construction time (OI-0081-002).
    ///
    /// # Errors
    ///
    /// The same
    /// [`ArchiveError::OperationBlocked`](crate::ArchiveError::OperationBlocked)
    /// [`crate::Archive::create_libarchive`] would report for that
    /// format.
    pub fn try_new(format: ArchiveFormat) -> crate::error::Result<Self> {
        Ok(Self::for_writable(WritableFormat::new(format)?))
    }

    /// The target format these options were built for.
    pub fn format(&self) -> ArchiveFormat {
        self.format
    }

    /// Set the compression level.
    ///
    /// Applies to the compression filter wrapping the tar stream. For
    /// uncompressed [`ArchiveFormat::Tar`] there is no filter, so the
    /// level has nothing to act on and is not applied — that is inherent
    /// to the format rather than a per-backend quirk, so the level knob
    /// is kept on the shared builder instead of being split away into a
    /// levelless tar-only type.
    #[must_use]
    pub fn level(mut self, l: CompressionLevel) -> Self {
        self.level = l;
        self
    }

    /// Set a progress callback.
    #[must_use]
    pub fn progress(mut self, p: Box<dyn ProgressCallback>) -> Self {
        self.progress = Some(p);
        self
    }
}

impl std::fmt::Debug for LibarchiveCompressionOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LibarchiveCompressionOptions")
            .field("format", &self.format)
            .field("level", &self.level)
            .field("progress", &self.progress.is_some())
            .finish()
    }
}

impl From<LibarchiveCompressionOptions> for CompressionOptions {
    fn from(opts: LibarchiveCompressionOptions) -> Self {
        Self {
            format: opts.format,
            level: opts.level,
            password: None,
            split_size: None,
            progress: opts.progress,
        }
    }
}

/// Progress callback trait for long-running operations.
///
/// Callbacks are invoked through `&mut self` from a single thread per
/// archive operation, so the bound is `Send` only — `Sync` is not
/// required (R0070-0070). This lets `FnMut` closures with non-`Sync`
/// captures (`Cell`, `RefCell`, etc.) participate without
/// `Mutex<RefCell<…>>` boilerplate.
///
/// # Re-entrancy constraint
///
/// The callback **must not** perform any archive operation (open,
/// list, extract, create, etc.) from inside [`on_progress`]. Backends
/// invoke it synchronously while holding backend-internal state, and
/// for UnRAR the call happens while the process-global UnRAR lock is
/// held. Re-entering the archiver on the same thread during a UnRAR
/// operation is detected and rejected precisely because it would
/// otherwise deadlock the non-reentrant lock and hang every UnRAR
/// operation in the process (R0081-0063). Do work that touches
/// archives after the operation returns, not from within the
/// callback.
///
/// [`on_progress`]: ProgressCallback::on_progress
pub trait ProgressCallback: Send {
    /// Called periodically during operations
    ///
    /// # Arguments
    /// * `processed` - Number of bytes processed
    /// * `total` - Total bytes to process (if known)
    ///
    /// # Returns
    /// * `ControlFlow::Continue(())` to continue extraction
    /// * `ControlFlow::Break(())` to cancel extraction
    fn on_progress(&mut self, processed: u64, total: Option<u64>) -> std::ops::ControlFlow<()>;
}

// Implement ProgressCallback for FnMut closures
impl<F> ProgressCallback for F
where
    F: FnMut(u64, Option<u64>) -> std::ops::ControlFlow<()> + Send,
{
    fn on_progress(&mut self, processed: u64, total: Option<u64>) -> std::ops::ControlFlow<()> {
        self(processed, total)
    }
}

/// Rate limiter for progress callbacks
///
/// Throttles progress callback frequency using `Instant`-based timing.
/// Default interval is 16ms (~60 updates/sec).
pub struct RateLimiter {
    interval: std::time::Duration,
    /// `None` flags "first call must always pass". We previously
    /// initialised this to `Instant::now() - interval`, but for very
    /// large intervals that subtraction underflows on platforms where
    /// `Instant` is monotonic from boot (R0070-0072). The flag form
    /// is allocation-free and lets `with_interval(Duration::MAX)`
    /// behave the same as the default constructor.
    last_update: Option<std::time::Instant>,
}

impl RateLimiter {
    /// Create a new rate limiter with default 16ms interval (~60 updates/sec)
    pub fn new() -> Self {
        Self {
            interval: std::time::Duration::from_millis(16),
            last_update: None,
        }
    }

    /// Create a rate limiter with a custom interval
    pub fn with_interval(interval: std::time::Duration) -> Self {
        Self {
            interval,
            last_update: None,
        }
    }

    /// Check if enough time has elapsed since last update
    pub fn should_update(&mut self) -> bool {
        let now = std::time::Instant::now();
        match self.last_update {
            None => {
                self.last_update = Some(now);
                true
            }
            Some(prev) if now.duration_since(prev) >= self.interval => {
                self.last_update = Some(now);
                true
            }
            _ => false,
        }
    }

    /// Check if callback should be called (alias for should_update)
    pub fn should_call(&mut self) -> bool {
        self.should_update()
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

/// Progress + cancellation hook for SFX payload staging (R0075-0003).
///
/// When opening a self-extracting archive has to stage the embedded
/// archive payload, it copies the payload into a tempfile so a normal
/// backend can re-open it at offset zero. Large payloads (multi-GB
/// installers) make this copy observable, so the public open API can carry
/// a hook that observes cumulative bytes copied and may abort the copy
/// partway through. A ZIP, RAR or 7z payload read in place (DCR-015) is
/// never copied, so the hook never fires for it.
///
/// Build with [`SfxStagingProgress::new`] for an observe-only callback,
/// or [`SfxStagingProgress::with_cancel`] when the closure also needs
/// to signal cancellation. Pass the value, wrapped in `Some`, to
/// `v2::ReadArchive::open_with_sfx_progress`, or to
/// [`Archive::open_with_sfx_progress_and_limits`](crate::Archive::open_with_sfx_progress_and_limits)
/// to stage under a caller-chosen payload ceiling.
///
/// # Cancellation
///
/// When `with_cancel`'s callback returns `false`, staging aborts and the
/// open returns
/// [`ArchiveError::Cancelled { operation: "sfx_staging" }`](crate::ArchiveError::Cancelled).
/// The partial tempfile is dropped automatically.
pub struct SfxStagingProgress {
    cb: Box<dyn FnMut(u64) -> bool + Send>,
}

impl SfxStagingProgress {
    /// Wrap an observe-only progress callback. The closure cannot
    /// cancel staging — for cancellation use [`Self::with_cancel`].
    pub fn new(cb: impl FnMut(u64) + Send + 'static) -> Self {
        let mut cb = cb;
        Self {
            cb: Box::new(move |b| {
                cb(b);
                true
            }),
        }
    }

    /// Wrap a callback that may signal cancellation by returning
    /// `false`. The closure receives cumulative bytes copied.
    pub fn with_cancel(cb: impl FnMut(u64) -> bool + Send + 'static) -> Self {
        Self { cb: Box::new(cb) }
    }

    /// Invoke the callback with the running byte count. Returns
    /// `false` when the caller requested cancellation.
    #[cfg_attr(not(feature = "sfx"), allow(dead_code))]
    pub(crate) fn emit(&mut self, bytes: u64) -> bool {
        (self.cb)(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ops::ControlFlow;

    // ── ExtractionOptions defaults ──

    #[test]
    fn test_extraction_options_default() {
        let opts = ExtractionOptions::default();
        assert_eq!(opts.destination, PathBuf::from("."));
        assert!(opts.password.is_none());
        assert!(!opts.overwrite);
        assert!(opts.preserve_permissions);
        assert!(opts.preserve_times);
        // AD 0062 A.3: defaults to false (opt-in CRC verification);
        // a `true` request against libarchive-backed formats now
        // returns `Unsupported` so it must be set consciously.
        assert!(!opts.verify_crc32);
        assert!(opts.filter.is_none());
        assert!(opts.progress.is_none());
    }

    #[test]
    fn test_extraction_options_custom() {
        let opts = ExtractionOptions {
            destination: PathBuf::from("/tmp/extract"),
            password: Some("secret".to_string().into()),
            overwrite: true,
            preserve_permissions: false,
            preserve_times: false,
            verify_crc32: false,
            limits: ExtractionLimits::default(),
            filter: None,
            progress: None,
        };
        assert_eq!(opts.destination, PathBuf::from("/tmp/extract"));
        assert_eq!(opts.password.as_ref().map(Password::as_str), Some("secret"));
        assert!(opts.overwrite);
        assert!(!opts.preserve_permissions);
        assert!(!opts.preserve_times);
        assert!(!opts.verify_crc32);
    }

    // ── CompressionOptions ──

    #[test]
    fn test_compression_options_new() {
        let opts = CompressionOptions::for_writable(WritableFormat::SEVEN_ZIP);
        assert_eq!(opts.format(), ArchiveFormat::SevenZip);
        assert_eq!(opts.level, CompressionLevel::Normal);
        assert!(opts.password.is_none());
        assert!(opts.split_size.is_none());
        assert!(opts.progress.is_none());
    }

    #[test]
    fn test_compression_options_default() {
        let opts = CompressionOptions::default();
        assert_eq!(opts.format(), ArchiveFormat::Zip);
        assert_eq!(opts.level, CompressionLevel::Normal);
    }

    #[test]
    fn test_compression_options_with_password() {
        let mut opts = CompressionOptions::for_writable(WritableFormat::ZIP);
        opts.password = Some("pw123".into());
        assert_eq!(opts.password.as_ref().map(Password::as_str), Some("pw123"));
    }

    #[test]
    #[allow(deprecated)] // exercising the deprecated loose path on purpose
    fn test_compression_options_password_builder() {
        // R0081 I5: the builder-setter stores a `Password` and the
        // infallible accessor reads it back. Non-UTF-8 is unrepresentable
        // because construction only accepts `impl Into<String>`, so the
        // fallible `password_as_str` path (AD 0042) is gone.
        let opts = CompressionOptions::for_writable(WritableFormat::ZIP).password("builder-pw");
        assert_eq!(
            opts.password.as_ref().map(Password::as_str),
            Some("builder-pw")
        );
    }

    #[test]
    fn test_extraction_options_password_builder() {
        let opts = ExtractionOptions::default().with_password("open-pw");
        assert_eq!(opts.password_ref().map(Password::as_str), Some("open-pw"));
    }

    /// Every `ExtractionOptions` field is readable through an accessor.
    ///
    /// This is the property the field demotion of OI-0076-005 depends on:
    /// demoting a field whose only reader was `opts.field` would take the
    /// value away rather than encapsulate it. The test asserts coverage
    /// field by field, so adding a tenth field without an accessor fails
    /// here rather than at the demotion.
    #[test]
    fn extraction_options_expose_every_field_through_an_accessor() {
        let limits = ExtractionLimits::builder()
            .max_entry_count(crate::security::Cap::Limited(7))
            .build();
        let opts = ExtractionOptions::new("/tmp/dest")
            .with_password("pw")
            .with_overwrite(true)
            .with_preserve_permissions(false)
            .with_preserve_times(false)
            .with_verify_crc32(true)
            .with_limits(limits)
            .with_filter(|e: &ArchiveEntry| e.path.ends_with(".txt"))
            .with_progress(|_: u64, _: Option<u64>| std::ops::ControlFlow::Continue(()));

        assert_eq!(opts.destination_ref(), std::path::Path::new("/tmp/dest"));
        assert_eq!(opts.password_ref().map(Password::as_str), Some("pw"));
        assert!(opts.overwrite());
        assert!(!opts.preserve_permissions());
        assert!(!opts.preserve_times());
        assert!(opts.verify_crc32());
        assert_eq!(
            opts.limits_ref().max_entry_count(),
            crate::security::Cap::Limited(7)
        );
        assert!(opts.has_filter());
        assert!(opts.has_progress());
    }

    /// The accessors report the defaults, not just what a setter last
    /// wrote — a getter that returned its own argument would pass the
    /// test above and still be wrong.
    #[test]
    fn extraction_options_accessors_report_the_defaults() {
        let opts = ExtractionOptions::new("out");
        assert_eq!(opts.destination_ref(), std::path::Path::new("out"));
        assert!(opts.password_ref().is_none());
        assert!(!opts.overwrite());
        assert!(opts.preserve_permissions());
        assert!(opts.preserve_times());
        assert!(!opts.verify_crc32());
        assert!(!opts.has_filter());
        assert!(!opts.has_progress());
    }

    /// The two shapes that used to be field assignment now have setters.
    ///
    /// Clearing a callback back to `None` and moving an already-boxed one
    /// between values were both spelled `opts.progress = …`. The field
    /// demotion removes that spelling, so each needs a replacement or the
    /// demotion silently deletes a capability (OI-0076-005).
    #[test]
    fn boxed_setters_replace_the_two_assignment_only_shapes() {
        let boxed: Box<dyn ProgressCallback> =
            Box::new(|_: u64, _: Option<u64>| std::ops::ControlFlow::Continue(()));
        let opts = ExtractionOptions::new("out").with_boxed_progress(Some(boxed));
        assert!(opts.has_progress(), "an already-boxed callback installs");

        let opts = opts.with_boxed_progress(None);
        assert!(!opts.has_progress(), "None clears it");

        let filter: EntryFilter = Box::new(|e: &ArchiveEntry| e.path.is_empty());
        let opts = opts.with_boxed_filter(Some(filter));
        assert!(opts.has_filter(), "an already-boxed filter installs");
        assert!(!opts.with_boxed_filter(None).has_filter(), "None clears it");
    }

    /// `CompressionOptions` gains the setter pair its own encapsulation
    /// timeline named as the blocker on demoting `level` and `progress`.
    #[test]
    fn compression_options_level_and_progress_have_setters() {
        let opts = CompressionOptions::for_writable(WritableFormat::ZIP)
            .with_level(CompressionLevel::Ultra)
            .with_progress(|_: u64, _: Option<u64>| std::ops::ControlFlow::Continue(()));
        assert_eq!(opts.level(), CompressionLevel::Ultra);
        assert!(opts.has_progress());

        let boxed: Box<dyn ProgressCallback> =
            Box::new(|_: u64, _: Option<u64>| std::ops::ControlFlow::Continue(()));
        let opts = opts.with_boxed_progress(Some(boxed));
        assert!(opts.has_progress());
        assert!(!opts.with_boxed_progress(None).has_progress());
    }

    #[test]
    fn test_compression_options_with_split_size() {
        let mut opts = CompressionOptions::for_writable(WritableFormat::SEVEN_ZIP);
        opts.split_size = Some(1024 * 1024); // 1MB
        assert_eq!(opts.split_size, Some(1_048_576));
    }

    // ── OI-0081-002: typed builder invariants ──

    #[test]
    fn compression_options_for_writable_passes_validation() {
        for &writable in WritableFormat::ALL {
            let opts = CompressionOptions::for_writable(writable);
            assert_eq!(opts.format(), writable.format());
            assert!(
                opts.validate_for_format().is_ok(),
                "{:?} built from a WritableFormat must validate",
                writable.format()
            );
        }
    }

    #[test]
    fn compression_options_try_new_rejects_read_only_formats() {
        for format in [
            ArchiveFormat::Rar,
            ArchiveFormat::Rar5,
            ArchiveFormat::Iso,
            ArchiveFormat::Gzip,
            ArchiveFormat::Bzip2,
            ArchiveFormat::Xz,
            ArchiveFormat::Zst,
            ArchiveFormat::Lz4,
            ArchiveFormat::Lzma,
        ] {
            assert!(
                CompressionOptions::try_new(format).is_err(),
                "{format:?} is not creatable and must be rejected at construction"
            );
            // The loose constructor still builds it — that is precisely
            // the gap the checked constructor closes, so this arm must keep
            // using the deprecated path: it is the back-compat guarantee,
            // not an unmigrated call site.
            #[allow(deprecated)]
            let loose_rejects = CompressionOptions::new(format)
                .validate_for_format()
                .is_err();
            assert!(
                loose_rejects,
                "{format:?} must still be rejected on the loose path"
            );
        }
        assert!(CompressionOptions::try_new(ArchiveFormat::Zip).is_ok());
    }

    #[test]
    fn libarchive_options_checked_constructors() {
        let opts = LibarchiveCompressionOptions::for_writable(WritableFormat::TAR_GZIP)
            .level(CompressionLevel::Fast);
        assert_eq!(opts.format(), ArchiveFormat::TarGzip);
        assert_eq!(opts.level, CompressionLevel::Fast);

        assert!(LibarchiveCompressionOptions::try_new(ArchiveFormat::Tar).is_ok());
        assert!(LibarchiveCompressionOptions::try_new(ArchiveFormat::Rar).is_err());
        assert!(LibarchiveCompressionOptions::try_new(ArchiveFormat::Iso).is_err());
    }

    #[test]
    fn typed_builders_lower_to_valid_compression_options() {
        // Nothing a typed builder can express violates the runtime
        // gates: no password field, no split_size field, and the
        // libarchive builder's checked constructors only accept
        // creatable formats.
        let zip: CompressionOptions = ZipCompressionOptions::new()
            .level(CompressionLevel::Maximum)
            .into();
        assert!(zip.validate_for_format().is_ok());
        assert!(zip.password.is_none() && zip.split_size.is_none());

        let seven: CompressionOptions = SevenZCompressionOptions::new().into();
        assert!(seven.validate_for_format().is_ok());
        assert!(seven.password.is_none() && seven.split_size.is_none());

        for &writable in WritableFormat::ALL {
            let lowered: CompressionOptions =
                LibarchiveCompressionOptions::for_writable(writable).into();
            assert!(
                lowered.validate_for_format().is_ok(),
                "libarchive builder for {:?} must lower to a valid value",
                writable.format()
            );
        }
    }

    #[test]
    #[allow(deprecated)] // the deprecated paths must keep behaving until removal
    fn deprecated_loose_paths_still_behave() {
        // `#[deprecated]` is a migration signal, not a behaviour change:
        // both loose paths must keep producing exactly what they did.
        let opts = CompressionOptions::for_writable(WritableFormat::ZIP).password("pw");
        assert_eq!(opts.password.as_ref().map(Password::as_str), Some("pw"));
        assert!(
            opts.validate_for_format().is_err(),
            "a password is rejected for every format (MADR-0027)"
        );

        // Deliberately the deprecated path: this assertion is the
        // back-compat guarantee that the loose constructor keeps
        // accepting a non-creatable format instead of failing early.
        #[allow(deprecated)]
        let loose = LibarchiveCompressionOptions::new(ArchiveFormat::Rar);
        assert_eq!(loose.format(), ArchiveFormat::Rar);
    }

    // ── OI-0076-005: read accessors mirror the fields ──

    #[test]
    fn compression_options_accessors_agree_with_the_fields() {
        let mut opts = CompressionOptions::for_writable(WritableFormat::TAR_XZ);
        assert_eq!(opts.format(), opts.format);
        assert_eq!(opts.level(), opts.level);
        assert_eq!(opts.split_size(), opts.split_size);
        assert!(opts.password_ref().is_none());
        assert!(!opts.has_progress());

        opts.level = CompressionLevel::Ultra;
        opts.split_size = Some(4096);
        opts.password = Some("pw".into());
        opts.progress = Some(Box::new(|_p: u64, _t: Option<u64>| {
            std::ops::ControlFlow::Continue(())
        }));

        assert_eq!(opts.level(), CompressionLevel::Ultra);
        assert_eq!(opts.split_size(), Some(4096));
        assert_eq!(opts.password_ref().map(Password::as_str), Some("pw"));
        assert!(opts.has_progress());

        // `has_progress` is the observable half of the field, and it is
        // what `strip_progress` clears.
        assert!(!opts.strip_progress().has_progress());
    }

    #[test]
    fn split_size_is_rejected_for_every_writable_format() {
        for &writable in WritableFormat::ALL {
            let mut opts = CompressionOptions::for_writable(writable);
            opts.split_size = Some(1_048_576);
            assert!(
                opts.validate_for_format().is_err(),
                "split_size must be rejected for {:?} (DEF-002)",
                writable.format()
            );
        }
    }

    #[test]
    fn typed_builder_debug_reports_progress_presence_only() {
        let zip = format!("{:?}", ZipCompressionOptions::new());
        assert!(zip.contains("progress: false"), "{zip}");

        let seven = format!(
            "{:?}",
            SevenZCompressionOptions::new().progress(Box::new(|_p: u64, _t: Option<u64>| {
                std::ops::ControlFlow::Continue(())
            }))
        );
        assert!(seven.contains("progress: true"), "{seven}");

        let libarchive = format!(
            "{:?}",
            LibarchiveCompressionOptions::for_writable(WritableFormat::TAR_XZ)
        );
        assert!(libarchive.contains("TarXz"), "{libarchive}");
    }

    // ── CompressionLevel ──

    #[test]
    fn test_compression_level_debug() {
        assert_eq!(format!("{:?}", CompressionLevel::Store), "Store");
        assert_eq!(format!("{:?}", CompressionLevel::Fastest), "Fastest");
        assert_eq!(format!("{:?}", CompressionLevel::Fast), "Fast");
        assert_eq!(format!("{:?}", CompressionLevel::Normal), "Normal");
        assert_eq!(format!("{:?}", CompressionLevel::Maximum), "Maximum");
        assert_eq!(format!("{:?}", CompressionLevel::Ultra), "Ultra");
    }

    #[test]
    fn test_compression_level_clone_copy() {
        let level = CompressionLevel::Maximum;
        let copied = level; // Copy
        assert_eq!(level, copied);
    }

    #[test]
    fn test_compression_level_equality() {
        assert_eq!(CompressionLevel::Normal, CompressionLevel::Normal);
        assert_ne!(CompressionLevel::Store, CompressionLevel::Ultra);
    }

    // ── ProgressCallback trait ──

    #[test]
    fn test_progress_callback_closure() {
        let mut calls = Vec::new();
        let mut callback = |processed: u64, total: Option<u64>| -> ControlFlow<()> {
            calls.push((processed, total));
            ControlFlow::Continue(())
        };

        let result = callback.on_progress(100, Some(1000));
        assert!(matches!(result, ControlFlow::Continue(())));
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0], (100, Some(1000)));
    }

    #[test]
    fn test_progress_callback_cancellation() {
        let mut callback =
            |_processed: u64, _total: Option<u64>| -> ControlFlow<()> { ControlFlow::Break(()) };

        let result = callback.on_progress(50, Some(100));
        assert!(matches!(result, ControlFlow::Break(())));
    }

    #[test]
    fn test_progress_callback_with_none_total() {
        let mut called = false;
        let mut callback = |_processed: u64, total: Option<u64>| -> ControlFlow<()> {
            assert!(total.is_none());
            called = true;
            ControlFlow::Continue(())
        };

        let _ = callback.on_progress(42, None);
        assert!(called);
    }

    // ── RateLimiter ──

    #[test]
    fn test_rate_limiter_first_call_passes() {
        let mut limiter = RateLimiter::new();
        // First call should always pass
        assert!(limiter.should_update());
    }

    #[test]
    fn test_rate_limiter_throttles_immediate_second_call() {
        let mut limiter = RateLimiter::new();
        assert!(limiter.should_update()); // first call passes
        assert!(!limiter.should_update()); // immediate second call blocked
    }

    #[test]
    fn test_rate_limiter_should_call_alias() {
        let mut limiter = RateLimiter::new();
        assert!(limiter.should_call()); // first call passes
        assert!(!limiter.should_call()); // immediate second call blocked
    }

    #[test]
    fn test_rate_limiter_custom_interval() {
        let mut limiter = RateLimiter::with_interval(std::time::Duration::from_millis(1));
        assert!(limiter.should_update()); // first call passes
        // Sleep just past the interval
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert!(limiter.should_update()); // should pass after interval
    }

    #[test]
    fn test_rate_limiter_default() {
        let mut limiter = RateLimiter::default();
        assert!(limiter.should_update());
        assert!(!limiter.should_update()); // throttled
    }

    // ── EntryFilter ──

    #[test]
    fn test_entry_filter_usage() {
        use crate::entry::ArchiveEntry;

        let mut filter: EntryFilter = Box::new(|entry: &ArchiveEntry| entry.path.ends_with(".txt"));

        let txt_entry = ArchiveEntry::file("readme.txt", 0).build().unwrap();
        let bin_entry = ArchiveEntry::file("data.bin", 1).build().unwrap();

        assert!(filter(&txt_entry));
        assert!(!filter(&bin_entry));
    }
}
