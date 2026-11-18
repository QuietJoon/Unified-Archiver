//! Staleness and conformance checks for the Diataxis manual bundle
//! (ticgit c8d771eb).
//!
//! The bundle under `manual/` is derived one-way from `docs/` and the code.
//! Nothing re-checked it after generation, so it drifted: the 2026-08-06
//! hygiene batch falsified ten claims that the 2026-08-07 sync had to repair
//! by hand, including a message quoted verbatim on two reference pages and
//! five citations of a record id that no longer exists. These checks make
//! that class visible from `cargo test`, which — with no CI in this repo — is
//! the only place they will ever actually run.
//!
//! Four checks, in the profile's own vocabulary:
//!
//! * **(a) quoted strings resolve in the source.** A backticked message on a
//!   page must be anchorable to a real string literal in `src/**` or
//!   `build.rs`, a backticked repo path must exist, and a "`<file>` still
//!   says X" claim must actually be quoting that file.
//! * **(b) record ids resolve.** Every `AD`/`MADR`/`DCR`/`DD`/`IG`/`OI`/`DEF`
//!   id a page cites must exist in the catalogue.
//! * **(c) rust fences carry a known marker**, so the snippet lane in
//!   `tests/manual_snippets.rs` knows what it is allowed to compile.
//! * **(d) frontmatter is structurally sound**, and source drift is reported
//!   in the profile's `OK` / `stale` / `conflicted` / `orphaned` / `unknown`
//!   vocabulary.
//!
//! ## What these checks do *not* cover
//!
//! They cover quoted **text**, not claims about behaviour. Of the ten claims
//! the hygiene batch falsified, this design catches the encrypted-creation
//! quotation and the record-id citations. It does **not** catch the
//! `Cancelled` label-set claim (the string `"extract_file"` genuinely exists
//! in `src/error.rs`; the defect was which label reaches which code path) or
//! the DEF-004 backend count. Closing this ticket does not mean "the manual
//! is verified".
//!
//! ## Ownership
//!
//! This target owns record-id **resolution** inside `manual/**/en/`.
//! `tests/record_citations_test.rs` (ticgit dd119253) owns **subject
//! matching** repo-wide and resolution everywhere else. Both share
//! `tests/common/records.rs`.
//!
//! ## Why (d) is report-only by default
//!
//! Under the honest rule — one `git status`, one `git log`, and no mtime
//! fallback — every page is `stale` right now, because the tree moved through
//! 0.3.1 and the StreamBound work after the bundle was generated, and 13 of
//! 27 pages fail the canonical body hash because the 0.3.1 release edited
//! English page bodies without re-hashing. Both are real findings and both
//! would make this suite red on arrival, which is how a suite gets ignored.
//! So the census reports, `UA_MANUAL_STRICT=1` (or the `#[ignore]`d
//! `strict_bundle_is_in_sync`) enforces, and the flip belongs to whoever owns
//! the release ritual. Rewriting `synced_hash` from a test would destroy the
//! only hand-edit signal the bundle has and is refused outright.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};
use std::process::Command;

#[path = "common/manual_pages.rs"]
mod manual_pages;
#[path = "common/records.rs"]
mod records;

use manual_pages::{
    Page, bundle_root, canonical_body, concept_pages, fences, inline_spans, is_reserved, repo_root,
    reserved_pages, sha256_hex, source_literals, source_text, strip_fences,
};

// ---------------------------------------------------------------------------
// Vacuity floors — a parser regression that empties a corpus would otherwise
// make every check below pass silently. These are floors, not exact counts,
// so ordinary authoring does not churn them.
// ---------------------------------------------------------------------------

const MIN_CONCEPT_PAGES: usize = 20;
const MIN_SOURCE_LITERALS: usize = 1_000;
const MIN_RUST_FENCES: usize = 60;
const MIN_RECORD_CITATIONS: usize = 40;
const MIN_MESSAGE_CANDIDATES: usize = 10;
const MIN_LITERAL_CANDIDATES: usize = 1;
const MIN_PATH_CANDIDATES: usize = 20;

/// Fence info strings the bundle is allowed to use.
///
/// `rust` means "checked standalone" and is what `tests/manual_snippets.rs`
/// compiles. `rust,fragment` means "declared incomplete, never compiled".
/// The marker rides in the info string because GitHub and mdBook key
/// highlighting off its first token, so `rust,fragment` still renders as
/// Rust. Any other info string fails, which is what catches a typo'd language
/// tag or a snippet smuggled in under an unknown marker.
const ALLOWED_FENCE_INFO: &[&str] = &["", "rust", "rust,fragment", "text", "bash", "cmd", "toml"];

/// Extensions that make a backticked, space-free, slash-bearing span look
/// like a repo path worth resolving.
const PATH_EXTENSIONS: &[&str] = &[
    ".rs", ".toml", ".md", ".yaml", ".yml", ".lock", ".sh", ".json", ".txt",
];

const EXEMPT_FILE: &str = "tests/fixtures/manual/checks_exempt.txt";

// ---------------------------------------------------------------------------
// Exemptions
// ---------------------------------------------------------------------------

/// One exemption: a page, the exact normalized candidate span it excuses, and
/// why.
///
/// The manual profile's "unknown producer keys are preserved" rule would have
/// allowed a page-local `checks_exempt:` frontmatter key, which diffs next to
/// the quotation it excuses. That is the nicer home, but adding it means
/// editing pages in `manual/`, so this repo uses the profile's documented
/// fallback: a test-side table keyed by page path. Same three fields, same
/// hygiene rules.
#[derive(Debug, Clone)]
struct Exemption {
    page: String,
    candidate: String,
    why: String,
    used: std::cell::Cell<bool>,
}

const MIN_EXEMPT_REASON: usize = 30;
const MAX_EXEMPTIONS: usize = 12;

fn load_exemptions() -> Vec<Exemption> {
    let path = repo_root().join(EXEMPT_FILE);
    // OI-0056-010: an unreadable table used to become an empty one, so
    // `exemption_table_hygiene` and both consuming checks passed over
    // nothing. The file is tracked, so a read failure is a broken checkout.
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read the tracked exemption table {}: {e}. An empty table would silently \
             re-arm every exempted candidate, so this is a failure rather than a default.",
            path.display()
        )
    });
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(" :: ").collect();
        assert_eq!(
            parts.len(),
            3,
            "{EXEMPT_FILE} line {}: expected `<page> :: <candidate> :: <reason>`, got {line:?}",
            n + 1
        );
        out.push(Exemption {
            page: parts[0].trim().to_string(),
            candidate: parts[1].trim().to_string(),
            why: parts[2].trim().to_string(),
            used: std::cell::Cell::new(false),
        });
    }
    out
}

fn exempt(list: &[Exemption], page: &str, candidate: &str) -> bool {
    for e in list {
        if e.page == page && e.candidate == candidate {
            e.used.set(true);
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Small shared helpers
// ---------------------------------------------------------------------------

/// Assert the bundle is present.
///
/// OI-0056-010: this was `skip_if_no_bundle() -> bool`, and eleven lanes
/// began with `if skip_if_no_bundle() { return; }` — so a checkout without
/// `manual/` reported all eleven as passed. `manual/` is tracked in this
/// repository, so its absence is a broken checkout rather than a supported
/// configuration, and the honest response is a failure naming the missing
/// directory.
fn require_bundle() {
    assert!(
        bundle_root().is_some(),
        "manual/ is not present in this checkout, so every check in this file would be vacuous. \
         The bundle is tracked in-repo — restore it (`git checkout -- manual`) before running \
         this suite."
    );
}

fn stripped(page: &Page) -> String {
    strip_fences(&page.canonical_body)
}

/// A span that is exactly `"..."` — the (a1) literal rule's candidate shape.
fn is_quoted_literal(span: &str) -> bool {
    span.len() >= 3
        && span.starts_with('"')
        && span.ends_with('"')
        && !span[1..span.len() - 1].contains('"')
}

/// A span that looks like a formatted message: it has whitespace and at least
/// one `{...}` placeholder, and is not Rust struct syntax.
fn is_message_candidate(span: &str) -> bool {
    if !span.contains(' ') {
        return false;
    }
    if span.contains("{ ") || span.contains(" }") {
        // `Single { path: PathBuf }`, `Format { format: None, .. }`.
        return false;
    }
    let mut i = 0;
    let b: Vec<char> = span.chars().collect();
    while i < b.len() {
        if b[i] == '{' {
            let mut j = i + 1;
            let mut inner = String::new();
            while j < b.len() && b[j] != '}' {
                inner.push(b[j]);
                j += 1;
            }
            if j < b.len() && !inner.contains(char::is_whitespace) {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// A span that names a file in this repo, slash or not. Used by (a4), where
/// `Cargo.toml` is as much a claim subject as `src/error.rs`.
fn names_a_repo_file(span: &str) -> bool {
    if span.contains(char::is_whitespace) || span.starts_with("http") {
        return false;
    }
    PATH_EXTENSIONS.iter().any(|e| span.ends_with(e)) && repo_root().join(span).is_file()
}

fn looks_like_repo_path(span: &str) -> bool {
    if span.contains(char::is_whitespace) || !span.contains('/') {
        return false;
    }
    if span.starts_with("http") || span.starts_with('<') {
        return false;
    }
    PATH_EXTENSIONS.iter().any(|e| span.ends_with(e))
}

// ---------------------------------------------------------------------------
// (a2) source-anchored message resolution
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Anchor {
    /// Matched: every segment of the chosen literal occurs in the quote, in
    /// order.
    Matched { file: String, literal: String },
    /// The chosen literal has a segment the quote does not contain.
    Missing {
        file: String,
        literal: String,
        segment: String,
    },
    /// No literal in the corpus has any segment inside the quote.
    Unanchored,
}

/// Resolves a quoted message against the source corpus.
///
/// The naive rule — "the manual's quote must appear verbatim in `src/`" —
/// does not work, because a page routinely fills a placeholder in:
/// `src/error.rs` carries `"Entry '{}' is a {}; refusing to materialize per
/// FR-022 link-skip policy"` while the page writes `is a symbolic link;`.
/// So the match is **source-anchored**: pick the literal whose longest
/// placeholder-free segment occurs in the quote, then require *every* segment
/// of that literal to occur in the quote, in order. A drifted quote fails on
/// a specific named segment, which is the diagnostic that matters.
fn anchor_message(quote: &str) -> Anchor {
    anchor_message_in(quote, source_literals())
}

/// [`anchor_message`] over a given corpus, so the selection rule can be
/// pinned on synthetic literals.
///
/// Several literals can tie for the longest anchoring segment — a family of
/// messages sharing a long prefix and differing at the end. Every tied
/// literal is tried for a complete ordered match before any is reported
/// drifted (R0003-0077); taking only the first one visited rejected a correct
/// quote of a later one. With no complete match, the first tied literal in
/// corpus order names the missing segment, so the diagnostic is
/// deterministic.
///
/// Only the tied literals are tried. A shorter literal that happens to occur
/// whole inside the quote does not rescue it: the quote is anchored to the
/// message it shares the longest run with, and if that message has drifted
/// the quote has too.
fn anchor_message_in(quote: &str, literals: &[manual_pages::Literal]) -> Anchor {
    let mut best_len = 0usize;
    let mut tied: Vec<&manual_pages::Literal> = Vec::new();
    for lit in literals {
        let longest = lit
            .segments
            .iter()
            .filter(|seg| quote.contains(seg.as_str()))
            .map(|seg| seg.chars().count())
            .max()
            .unwrap_or(0);
        if longest == 0 || longest < best_len {
            continue;
        }
        if longest > best_len {
            best_len = longest;
            tied.clear();
        }
        tied.push(lit);
    }
    let Some(first) = tied.first() else {
        return Anchor::Unanchored;
    };
    if let Some(lit) = tied
        .iter()
        .find(|lit| first_missing_segment(quote, lit).is_none())
    {
        return Anchor::Matched {
            file: lit.file.clone(),
            literal: lit.text.clone(),
        };
    }
    let segment = first_missing_segment(quote, first)
        .expect("a literal with no complete match has a missing segment")
        .to_string();
    Anchor::Missing {
        file: first.file.clone(),
        literal: first.text.clone(),
        segment,
    }
}

/// The first segment of `lit` that does not occur in `quote` after the
/// segments before it, or `None` when every segment occurs in order.
fn first_missing_segment<'a>(quote: &str, lit: &'a manual_pages::Literal) -> Option<&'a str> {
    let mut cursor = 0usize;
    for seg in &lit.segments {
        match quote[cursor..].find(seg.as_str()) {
            Some(i) => cursor += i + seg.len(),
            None => return Some(seg.as_str()),
        }
    }
    None
}

// ---------------------------------------------------------------------------
// (d) drift classification — a pure function, so it is testable without a
// synthetic worktree
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceState {
    Ok,
    Changed,
    Orphaned,
    /// The working tree has uncommitted changes to this source, so the drift
    /// answer is not knowable from commit times. The profile's own rule: "if
    /// undecidable, report as `unknown`, never guess."
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PageState {
    Ok,
    Stale,
    Conflicted,
    Orphaned,
    Unknown,
}

fn classify(hand_edited: bool, sources: &[SourceState]) -> PageState {
    if sources.contains(&SourceState::Orphaned) {
        return PageState::Orphaned;
    }
    let changed = sources.contains(&SourceState::Changed);
    if hand_edited && changed {
        return PageState::Conflicted;
    }
    if sources.contains(&SourceState::Unknown) {
        return PageState::Unknown;
    }
    if changed {
        return PageState::Stale;
    }
    if hand_edited {
        return PageState::Conflicted;
    }
    PageState::Ok
}

/// Runs git in the repository and returns its raw stdout; `None` when git
/// could not run or failed, which [`git_failure_reason`] then explains.
///
/// Raw bytes rather than text: the drift queries ask for NUL-delimited
/// output, and a path that is not valid UTF-8 must be reported by the parser
/// that meets it rather than converted lossily here.
fn git(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo_root())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

/// The drift census's two git queries (R0003-0031). Both ask for
/// NUL-delimited output, in which git writes every path verbatim. The default
/// line format quotes a path holding a double quote or a non-ASCII character
/// (and, in `git status`, a space) and escapes its bytes, writes a rename as
/// `old -> new`, and `git status` lists a wholly untracked directory as a
/// single `dir/` line, so a source could be missing from both answers and
/// read as unchanged.
const STATUS_ARGS: &[&str] = &["status", "--porcelain=v1", "-z", "--untracked-files=all"];

/// `git log` with each commit's committer time (strict ISO 8601, which
/// [`parse_rfc3339`] reads) behind a `\x01` marker, then the paths it
/// touched; see [`parse_log_z`].
fn log_args(since: &str) -> Vec<String> {
    vec![
        "log".to_string(),
        "-z".to_string(),
        "--name-only".to_string(),
        "--format=%x01%cI".to_string(),
        format!("--since={since}"),
    ]
}

/// Paths named by `git status --porcelain=v1 -z` output.
///
/// Each record is `XY PATH`, NUL-terminated. A rename or copy (`R` or `C` in
/// either status column) is followed by its original path as a separate
/// NUL-terminated field, and both paths count as touched. A path that is not
/// valid UTF-8, or a record of the wrong shape, is an error rather than a
/// path that matches nothing.
fn parse_status_z(out: &[u8]) -> Result<BTreeSet<String>, String> {
    let mut set = BTreeSet::new();
    let mut fields = out.split(|b| *b == 0);
    while let Some(record) = fields.next() {
        if record.is_empty() {
            continue; // after the final terminator
        }
        if record.len() < 4 || record[2] != b' ' {
            return Err(format!(
                "git status: malformed record {:?}",
                String::from_utf8_lossy(record)
            ));
        }
        set.insert(utf8_path("git status", &record[3..])?);
        if matches!(record[0], b'R' | b'C') || matches!(record[1], b'R' | b'C') {
            let Some(original) = fields.next().filter(|f| !f.is_empty()) else {
                return Err(format!(
                    "git status: rename or copy record {:?} has no original path",
                    String::from_utf8_lossy(record)
                ));
            };
            set.insert(utf8_path("git status", original)?);
        }
    }
    Ok(set)
}

/// Last commit instant (Unix seconds) per path, from [`log_args`] output.
///
/// The layout `git log -z --name-only` produces: a commit's header field is
/// `\x01` and its date; when the commit touched files, the next field opens
/// with a `\n` and every path is its own NUL-terminated field. A commit that
/// touched nothing (a merge, an empty commit) is a header followed directly
/// by the next header. A path keeps the latest instant of the commits that
/// touched it.
fn parse_log_z(out: &[u8]) -> Result<BTreeMap<String, i64>, String> {
    let mut map: BTreeMap<String, i64> = BTreeMap::new();
    let mut current: Option<i64> = None;
    let mut after_header = false;
    for field in out.split(|b| *b == 0) {
        if field.is_empty() {
            continue; // after the final terminator
        }
        if let Some(date) = field.strip_prefix(b"\x01") {
            let date = std::str::from_utf8(date).map_err(|e| {
                format!(
                    "git log: commit time {:?} is not valid UTF-8: {e}",
                    String::from_utf8_lossy(date)
                )
            })?;
            let instant = parse_rfc3339(date).map_err(|e| format!("git log: commit time: {e}"))?;
            current = Some(instant);
            after_header = true;
            continue;
        }
        let path = if after_header {
            field.strip_prefix(b"\n").ok_or_else(|| {
                format!(
                    "git log: expected a newline before the first path of a commit, got {:?}",
                    String::from_utf8_lossy(field)
                )
            })?
        } else {
            field
        };
        after_header = false;
        let Some(instant) = current else {
            return Err(format!(
                "git log: path {:?} before any commit header",
                String::from_utf8_lossy(path)
            ));
        };
        map.entry(utf8_path("git log", path)?)
            .and_modify(|t| *t = (*t).max(instant))
            .or_insert(instant);
    }
    Ok(map)
}

fn utf8_path(query: &str, bytes: &[u8]) -> Result<String, String> {
    std::str::from_utf8(bytes).map(str::to_string).map_err(|e| {
        format!(
            "{query}: path {:?} is not valid UTF-8 ({e}), so it cannot be compared with a \
             page's `sources:` entries",
            String::from_utf8_lossy(bytes)
        )
    })
}

/// Seconds since the Unix epoch for an RFC 3339 timestamp:
/// `YYYY-MM-DDTHH:MM:SS`, optional fractional seconds (ignored), then `Z` or
/// a `+HH:MM` / `-HH:MM` offset.
///
/// The drift census compares a source's commit time, which git writes in
/// the committer's own offset (`+09:00` here), with a page's `generated.at`,
/// which is UTC (`Z`). Compared as text those order wrongly whenever the two
/// fall within the offset of each other (R0003-0030): `09:00+09:00` is the
/// instant `00:00Z`, yet sorts after `01:00Z`. Both sides are therefore
/// parsed to instants, with the calendar checked (month length, leap years)
/// so a malformed value is reported instead of ordered.
fn parse_rfc3339(s: &str) -> Result<i64, String> {
    let bad = |why: &str| format!("`{s}` is not an RFC 3339 timestamp: {why}");
    let b = s.as_bytes();
    let digits = |range: std::ops::Range<usize>| -> Result<i64, String> {
        let part = b.get(range.clone()).ok_or_else(|| bad("it is too short"))?;
        if !part.iter().all(u8::is_ascii_digit) {
            return Err(bad(&format!("expected digits at byte {}", range.start)));
        }
        Ok(part.iter().fold(0i64, |n, d| n * 10 + i64::from(d - b'0')))
    };
    let separator = |at: usize, want: u8| -> Result<(), String> {
        match b.get(at) {
            Some(c) if *c == want => Ok(()),
            _ => Err(bad(&format!("expected `{}` at byte {at}", want as char))),
        }
    };
    let year = digits(0..4)?;
    separator(4, b'-')?;
    let month = digits(5..7)?;
    separator(7, b'-')?;
    let day = digits(8..10)?;
    separator(10, b'T')?;
    let hour = digits(11..13)?;
    separator(13, b':')?;
    let minute = digits(14..16)?;
    separator(16, b':')?;
    let second = digits(17..19)?;
    let mut i = 19;
    if b.get(i) == Some(&b'.') {
        let fraction = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        if fraction == 0 {
            return Err(bad("a `.` with no fractional digits"));
        }
        i += 1 + fraction;
    }
    let offset = match b.get(i) {
        Some(b'Z') if i + 1 == b.len() => 0,
        Some(sign @ (b'+' | b'-')) if i + 6 == b.len() => {
            let hours = digits(i + 1..i + 3)?;
            separator(i + 3, b':')?;
            let minutes = digits(i + 4..i + 6)?;
            if hours > 23 || minutes > 59 {
                return Err(bad("the UTC offset is out of range"));
            }
            let magnitude = hours * 3600 + minutes * 60;
            if *sign == b'+' { magnitude } else { -magnitude }
        }
        _ => {
            return Err(bad(
                "expected `Z` or a `+HH:MM` / `-HH:MM` offset at the end",
            ));
        }
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(bad("the month is out of range")),
    };
    if day < 1 || day > month_days {
        return Err(bad("the day is out of range for its month"));
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err(bad("the time of day is out of range"));
    }
    // Days from 1970-01-01 to the civil date (proleptic Gregorian calendar).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Ok(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

/// Why a git query came back empty, distinguished well enough to act on.
///
/// The census used to report every failure as "not a git worktree (or git is
/// unavailable)". That is one of at least three causes, and it sends a reader
/// to check the wrong thing: on this repository git is installed, the
/// directory *is* a worktree, and `git status` succeeds — what fails is
/// history traversal, because an object referenced by the commit graph cannot
/// be read. Naming the cause is the difference between a one-line fix and an
/// afternoon.
fn git_failure_reason() -> String {
    let root = repo_root();
    match Command::new("git")
        .arg("--version")
        .current_dir(&root)
        .output()
    {
        Err(e) => return format!("git could not be executed: {e}"),
        Ok(o) if !o.status.success() => return "`git --version` failed".to_string(),
        Ok(_) => {}
    }
    let in_worktree = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(&root)
        .output()
        .is_ok_and(|o| o.status.success());
    if !in_worktree {
        return "not a git worktree".to_string();
    }
    // git runs and this is a worktree, so one specific query failed. The
    // history walk is the one that traverses parents, so it is the one that
    // surfaces an unreadable object; report its own words.
    match Command::new("git")
        .args(["log", "-z", "--name-only", "--format=%x01%cI"])
        .current_dir(&root)
        .output()
    {
        Ok(o) if !o.status.success() => {
            let stderr = String::from_utf8_lossy(&o.stderr);
            let first = stderr
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("no stderr")
                .trim();
            format!(
                "git is present and this is a worktree, but the history could not be traversed: {first}"
            )
        }
        _ => "a git query failed, but re-running it here succeeded".to_string(),
    }
}

/// Paths with uncommitted changes, as repo-relative strings, every untracked
/// file listed on its own. `Err` names why the question could not be
/// answered: git could not run here, or its output could not be read.
fn dirty_paths() -> Result<BTreeSet<String>, String> {
    let out = git(STATUS_ARGS).ok_or_else(git_failure_reason)?;
    parse_status_z(&out)
}

/// Last commit instant per path, for commits at or after `since`. One
/// `git log` for the whole bundle, not one per source.
fn last_commit_times(since: &str) -> Result<BTreeMap<String, i64>, String> {
    let args = log_args(since);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = git(&args).ok_or_else(git_failure_reason)?;
    parse_log_z(&out)
}

// ---------------------------------------------------------------------------
// Tests: corpus and extractors
// ---------------------------------------------------------------------------

#[test]
fn extractor_finds_the_expected_corpus() {
    require_bundle();
    let pages = concept_pages();
    assert!(
        pages.len() >= MIN_CONCEPT_PAGES,
        "only {} concept pages found (expected >= {MIN_CONCEPT_PAGES})",
        pages.len()
    );
    assert!(
        source_literals().len() >= MIN_SOURCE_LITERALS,
        "only {} anchorable source literals found (expected >= {MIN_SOURCE_LITERALS}); \
         the Rust literal lexer has probably regressed",
        source_literals().len()
    );

    let mut rust_fences = 0usize;
    let mut messages = 0usize;
    let mut literals = 0usize;
    let mut paths = 0usize;
    let mut record_cites = 0usize;
    for page in &pages {
        for f in fences(&page.canonical_body) {
            if f.info.split(',').next() == Some("rust") {
                rust_fences += 1;
            }
        }
        let body = stripped(page);
        for span in inline_spans(&body) {
            if is_quoted_literal(&span.text) {
                literals += 1;
            }
            if is_message_candidate(&span.text) {
                messages += 1;
            }
            if looks_like_repo_path(&span.text) {
                paths += 1;
            }
        }
        record_cites += records::scan_ids(
            &page.canonical_body,
            &["MADR", "AD", "DCR", "DD", "IG", "OI", "DEF"],
            0,
        )
        .len();
    }
    assert!(
        rust_fences >= MIN_RUST_FENCES,
        "only {rust_fences} rust fences"
    );
    assert!(
        messages >= MIN_MESSAGE_CANDIDATES,
        "only {messages} message candidates"
    );
    assert!(
        literals >= MIN_LITERAL_CANDIDATES,
        "only {literals} literal candidates"
    );
    assert!(paths >= MIN_PATH_CANDIDATES, "only {paths} path candidates");
    assert!(
        record_cites >= MIN_RECORD_CITATIONS,
        "only {record_cites} record citations"
    );
}

#[test]
fn inline_spans_span_line_breaks() {
    // The bug that made the line-oriented prototype miss the exact quotation
    // this ticket was filed over.
    let body = "Text before `encrypted creation for {:?} is not supported\n\
                (MADR-0027); password must be None` and text after.\n";
    let spans = inline_spans(body);
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert_eq!(
        spans[0].text,
        "encrypted creation for {:?} is not supported (MADR-0027); password must be None"
    );
}

#[test]
fn struct_shaped_spans_are_not_message_candidates() {
    for s in [
        "Single { path: PathBuf }",
        "Format { format: None, message: \"x\" }",
        "ExtractionOptions { overwrite: true }",
    ] {
        assert!(
            !is_message_candidate(s),
            "{s:?} must not be a message candidate"
        );
    }
    for s in [
        "encrypted creation for {:?} is not supported",
        "Entry '{}' is a {}; refusing to materialize",
    ] {
        assert!(is_message_candidate(s), "{s:?} must be a message candidate");
    }
}

#[test]
fn fenced_code_is_not_scanned_for_spans() {
    let body = "Before.\n\n```rust\nlet s = `not a span`;\n```\n\nAfter `a real span`.\n";
    let spans = inline_spans(&strip_fences(body));
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert_eq!(spans[0].text, "a real span");
}

#[test]
fn fence_reader_follows_commonmark_fence_rules() {
    // R0003-0058. `fences` and `strip_fences` share one scanner, so each case
    // checks both. `span_texts` is what the inline-span checks would see.
    let span_texts = |body: &str| -> Vec<String> {
        inline_spans(&strip_fences(body))
            .into_iter()
            .map(|s| s.text)
            .collect()
    };

    // A four-backtick block quoting a three-backtick example: the inner line
    // is content, not the closer.
    let body = "Before.\n\n````rust\nlet a = 1;\n```\nlet b = `x`;\n````\n\nAfter `a span`.\n";
    let f = fences(body);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].info, "rust");
    assert_eq!(f[0].content, "let a = 1;\n```\nlet b = `x`;\n");
    assert_eq!(f[0].body_line, 3);
    assert_eq!(f[0].offset, body.find("````rust").unwrap());
    assert_eq!(span_texts(body), ["a span"]);

    // A tilde block is a fence, and a backtick line inside it is content.
    let body = "~~~rust\nlet s = `x`;\n```\n~~~\nAfter `a span`.\n";
    let f = fences(body);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].info, "rust");
    assert_eq!(f[0].content, "let s = `x`;\n```\n");
    assert_eq!(span_texts(body), ["a span"]);

    // A closer may be longer than its opener, but never carries an info
    // string and is never the other fence character.
    let body = "```text\na\n```rust\n~~~\n`````\nafter\n";
    let f = fences(body);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].content, "a\n```rust\n~~~\n");
    assert_eq!(strip_fences(body), "\n\n\n\n\nafter\n");

    // An unterminated block runs to the end of the body in both readers.
    let body = "Intro `x`.\n```rust\nlet `y` = 1;\n";
    let f = fences(body);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].content, "let `y` = 1;\n");
    assert_eq!(strip_fences(body), "Intro `x`.\n\n\n");
    assert_eq!(span_texts(body), ["x"]);

    // The three-backtick case reads as it always did.
    let body = "```rust\nfn main() {}\n```\n`after`\n";
    let f = fences(body);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].info.as_str(), f[0].body_line), ("rust", 1));
    assert_eq!(f[0].content, "fn main() {}\n");
    assert_eq!(span_texts(body), ["after"]);

    // A backtick run whose info string holds a backtick is inline code.
    let body = "```not a fence```\nprose\n";
    assert!(fences(body).is_empty());
    assert_eq!(strip_fences(body), body);
}

#[test]
fn canonical_body_hash_matches_the_awk_definition() {
    // The profile defines the body as everything after the SECOND `---` line.
    // A `---` inside the body is content, not a delimiter.
    let doc = "---\ntitle: x\n---\nbody line one\n---\nbody line three\n";
    let (body, _) = canonical_body(doc);
    assert_eq!(body, "body line one\n---\nbody line three\n");
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "SHA-256 is wrong, so every hash comparison below is meaningless"
    );
    // A file with no frontmatter hashes the empty string rather than its body.
    assert_eq!(canonical_body("no frontmatter here\n").0, "");

    require_bundle();
    // At least one live page must reproduce its stored hash, or the pipeline
    // reproduction is wrong rather than the bundle being stale.
    let matching = concept_pages()
        .iter()
        .filter(|p| p.synced_hash() == Some(p.body_hash().as_str()))
        .count();
    assert!(
        matching > 0,
        "no live page reproduces its stored synced_hash; the canonical-body \
         reproduction disagrees with the profile's awk|shasum pipeline"
    );
}

#[test]
fn korean_mirrors_are_never_read() {
    require_bundle();
    for p in manual_pages::walk_manual() {
        let r = manual_pages::rel(&p);
        assert!(
            !r.ends_with(".ko.md") && !r.split('/').any(|s| s == "ko"),
            "translation artifact reached the page walker: {r}"
        );
    }
    // Translations are generated and Git-ignored, so a clean checkout need not
    // contain any. Build the negative controls ourselves, with English pages
    // that must still be returned so an empty walk cannot pass this test.
    let fixture = tempfile::tempdir().unwrap();
    // An ancestor outside the bundle must not affect language filtering.
    let root = fixture.path().join("ko/manual");
    let english = ["reference/user/en/page.md", "reference/user/koala/page.md"];
    let mirrors = [
        "reference/user/en/page.ko.md",
        "reference/user/en/page.ko.extra.md",
        "reference/user/ko/page.md",
        "reference/user/ko/nested/page.md",
    ];
    for relative in english.iter().chain(mirrors.iter()) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"fixture page\n").unwrap();
        assert!(path.is_file(), "missing fixture: {}", path.display());
    }
    assert_eq!(
        manual_pages::walk_manual_at(&root),
        english.map(|relative| root.join(relative)),
        "the walker must retain English controls and exclude every Korean mirror"
    );
}

/// Restores a path's permission bits when dropped, so a fixture made
/// unreadable can still be cleaned up when an assertion fails.
#[cfg(unix)]
struct ModeGuard {
    path: std::path::PathBuf,
    mode: u32,
}

#[cfg(unix)]
impl ModeGuard {
    fn set(path: &Path, mode: u32) -> Self {
        use std::os::unix::fs::PermissionsExt;
        let old = fs::metadata(path).unwrap().permissions().mode();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        Self {
            path: path.to_path_buf(),
            mode: old,
        }
    }
}

#[cfg(unix)]
impl Drop for ModeGuard {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = fs::set_permissions(&self.path, fs::Permissions::from_mode(self.mode)) {
            eprintln!("could not restore the mode of {}: {e}", self.path.display());
        }
    }
}

#[test]
fn unreadable_manual_entries_are_reported() {
    // R0003-0057: the walker returned early on a directory it could not
    // list, dropped entries it could not read, and `load_page` turned a read
    // failure into an empty page. Each is now an error naming the path and
    // the OS error.
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("manual");
    let page = root.join("reference/user/en/page.md");
    fs::create_dir_all(page.parent().unwrap()).unwrap();
    fs::write(&page, b"---\ntitle: x\n---\nbody\n").unwrap();
    assert_eq!(
        manual_pages::try_walk_manual_at(&root).unwrap(),
        std::slice::from_ref(&page)
    );
    assert!(manual_pages::try_load_page(&page).is_ok());

    // A page that is not UTF-8 is an error, not an empty page.
    let garbled = root.join("reference/user/en/garbled.md");
    fs::write(&garbled, b"---\ntitle: \xff\n---\nbody\n").unwrap();
    let err = manual_pages::try_load_page(&garbled).unwrap_err();
    assert!(
        err.contains(&garbled.display().to_string()) && err.contains("UTF-8"),
        "{err}"
    );
    fs::remove_file(&garbled).unwrap();

    #[cfg(unix)]
    {
        // A dangling symlink: the walk cannot read its metadata.
        let dangling = root.join("reference/user/en/dangling.md");
        std::os::unix::fs::symlink(root.join("no-such-page.md"), &dangling).unwrap();
        let err = manual_pages::try_walk_manual_at(&root).unwrap_err();
        assert!(
            err.contains(&dangling.display().to_string()) && err.contains("os error"),
            "{err}"
        );
        fs::remove_file(&dangling).unwrap();

        // A directory that cannot be listed.
        let locked = root.join("how-to/user/en");
        fs::create_dir_all(&locked).unwrap();
        fs::write(locked.join("hidden.md"), b"hidden\n").unwrap();
        {
            let _restore = ModeGuard::set(&locked, 0o000);
            if fs::read_dir(&locked).is_ok() {
                eprintln!(
                    "skipped the unreadable-directory case: this user can list a mode-000 \
                     directory (running as root?)"
                );
            } else {
                let err = manual_pages::try_walk_manual_at(&root).unwrap_err();
                assert!(
                    err.contains(&locked.display().to_string()) && err.contains("os error"),
                    "{err}"
                );
            }
        }

        // A page that cannot be read.
        let locked_page = root.join("reference/user/en/locked.md");
        fs::write(&locked_page, b"---\ntitle: x\n---\n").unwrap();
        {
            let _restore = ModeGuard::set(&locked_page, 0o000);
            if fs::read(&locked_page).is_ok() {
                eprintln!(
                    "skipped the unreadable-page case: this user can read a mode-000 file \
                     (running as root?)"
                );
            } else {
                let err = manual_pages::try_load_page(&locked_page).unwrap_err();
                assert!(
                    err.contains(&locked_page.display().to_string()) && err.contains("os error"),
                    "{err}"
                );
            }
        }

        // A translation mirror is still rejected by path before anything
        // about it is read, so an unreadable one is not an error.
        let mirror = root.join("reference/user/ko");
        fs::create_dir_all(&mirror).unwrap();
        let _restore = ModeGuard::set(&mirror, 0o000);
        let walked = manual_pages::try_walk_manual_at(&root).unwrap();
        assert!(walked.iter().all(|p| !p.starts_with(&mirror)), "{walked:?}");
    }
}

#[test]
fn frontmatter_rejects_repeated_keys() {
    // R0003-0078. A well-formed block in both `sources:` forms parses.
    let ok = "---\ntitle: x\nsynced_hash: abc\ngenerated:\n  by: tool\n  at: 2026-08-05T14:29:24Z\n\
              sources:\n  - { id: a, resource: Cargo.toml }\n  - id: b\n    resource: build.rs\n---\nbody\n";
    let (fm, _) = manual_pages::parse_frontmatter(ok).unwrap().unwrap();
    assert_eq!(
        fm.sources,
        [
            ("a".to_string(), "Cargo.toml".to_string()),
            ("b".to_string(), "build.rs".to_string())
        ]
    );
    assert_eq!(fm.get("synced_hash"), Some("abc"));

    // (what, text, key, line of the repeat, line of the first)
    let cases = [
        (
            "a doubled scalar",
            "---\nsynced_hash: abc\ntitle: x\nsynced_hash: def\n---\n",
            "synced_hash",
            4,
            2,
        ),
        (
            "a doubled `generated` field",
            "---\ngenerated:\n  at: 2026-08-05T14:29:24Z\n  at: 2026-08-06T00:00:00Z\n---\n",
            "at",
            4,
            3,
        ),
        (
            "a repeated `sources:` section",
            "---\nsources:\n  - { id: a, resource: Cargo.toml }\ntitle: x\nsources:\n  - { id: b, resource: build.rs }\n---\n",
            "sources",
            5,
            2,
        ),
        (
            "a doubled field in an inline-map entry",
            "---\nsources:\n  - { id: a, resource: Cargo.toml, resource: build.rs }\n---\n",
            "resource",
            3,
            3,
        ),
        (
            "a doubled field in a block entry",
            "---\nsources:\n  - id: a\n    resource: Cargo.toml\n    resource: build.rs\n---\n",
            "resource",
            5,
            4,
        ),
    ];
    for (what, text, key, line, first) in cases {
        let err = manual_pages::parse_frontmatter(text).expect_err(what);
        assert!(
            err.contains(&format!("line {line}: key `{key}`"))
                && err.contains(&format!("first set on line {first})")),
            "{what}: {err}"
        );
    }

    // The same key in different mappings is not a repeat: a top-level `at`
    // beside `generated.at`, and `id` in two entries.
    let distinct = "---\nat: top\ngenerated:\n  at: 2026-08-05T14:29:24Z\nsources:\n  \
                    - { id: a, resource: Cargo.toml }\n  - { id: b, resource: build.rs }\n---\n";
    assert!(manual_pages::parse_frontmatter(distinct).unwrap().is_some());
}

#[test]
fn every_manual_page_loads() {
    // R0003-0057 / R0003-0078 against the live bundle: every English page,
    // reserved files included, is listed, read and parsed without error.
    require_bundle();
    let root = bundle_root().unwrap();
    let paths = manual_pages::try_walk_manual_at(&root).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        paths.len() >= MIN_CONCEPT_PAGES,
        "only {} pages walked",
        paths.len()
    );
    let failures: Vec<String> = paths
        .iter()
        .filter_map(|p| manual_pages::try_load_page(p).err())
        .collect();
    assert!(
        failures.is_empty(),
        "{} manual page(s) do not load:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

#[test]
fn reserved_files_are_excluded() {
    require_bundle();
    let reserved: Vec<String> = reserved_pages().iter().map(|p| p.rel.clone()).collect();
    assert!(
        reserved.contains(&"manual/log.md".to_string()),
        "{reserved:?}"
    );
    assert!(
        reserved.iter().any(|r| r.ends_with("/index.md")),
        "{reserved:?}"
    );
    for p in concept_pages() {
        assert!(!is_reserved(&p.rel), "{} should be reserved", p.rel);
    }
}

// ---------------------------------------------------------------------------
// (a) quoted strings resolve in the source
// ---------------------------------------------------------------------------

#[test]
fn quoted_strings_resolve_in_source() {
    require_bundle();
    let exemptions = load_exemptions();
    let corpus = source_text();
    let mut findings = Vec::new();
    let mut checked = 0usize;

    for page in concept_pages() {
        let body = stripped(&page);
        for span in inline_spans(&body) {
            // (a1) exact literal rule
            if is_quoted_literal(&span.text) {
                checked += 1;
                if !corpus.contains(&span.text) && !exempt(&exemptions, &page.rel, &span.text) {
                    findings.push(format!(
                        "\n{}  (body line {})\n  span    : {}\n  \
                         verdict : no such string literal in src/ or build.rs\n  \
                         fix     : quote the literal as the code writes it, or add a line to\n  \
                         \x20         {EXEMPT_FILE} with a reason.\n",
                        page.rel, span.line, span.text
                    ));
                }
                continue;
            }
            // (a2) source-anchored message rule
            if is_message_candidate(&span.text) {
                checked += 1;
                if exempt(&exemptions, &page.rel, &span.text) {
                    continue;
                }
                match anchor_message(&span.text) {
                    Anchor::Matched { file, literal } => {
                        let _ = (file, literal);
                    }
                    Anchor::Missing {
                        file,
                        literal,
                        segment,
                    } => findings.push(format!(
                        "\n{}  (body line {})\n  page says      : {}\n  \
                         anchored to    : {file}\n  source literal : {literal:?}\n  \
                         missing segment: {segment:?}\n  \
                         verdict        : the page quotes a message the code no longer emits.\n  \
                         fix            : requote from the source literal.\n",
                        page.rel, span.line, span.text
                    )),
                    Anchor::Unanchored => findings.push(format!(
                        "\n{}  (body line {})\n  page says: {}\n  \
                         verdict  : no source literal shares a {}-char run with this quote.\n  \
                         fix      : requote from the source, or — if the message really is \
                         built by concatenation — add a line to {EXEMPT_FILE} with a reason.\n",
                        page.rel,
                        span.line,
                        span.text,
                        manual_pages::MIN_SEGMENT
                    )),
                }
            }
        }
    }
    assert!(
        checked > 0,
        "no quoted-string candidates were examined at all"
    );
    assert!(
        findings.is_empty(),
        "{n} quoted string(s) do not resolve in the source ({checked} candidates checked):\n{b}",
        n = findings.len(),
        b = findings.join("")
    );
}

#[test]
fn message_anchor_detects_a_seeded_defect() {
    // The anti-vacuity regression for (a2), and the one that encodes the
    // incident: `src/options.rs` says `(MADR-0027)`, the pre-2026-08-07 pages
    // said `(AD 0027)`.
    let good = "encrypted creation for {:?} is not supported (MADR-0027); password must be None";
    match anchor_message(good) {
        Anchor::Matched { file, literal } => {
            assert!(
                file.starts_with("src/"),
                "the quotation must anchor to a source file, got {file}"
            );
            assert!(
                literal.contains("MADR-0027"),
                "the anchoring literal must be the real one, got {literal:?}"
            );
        }
        other => panic!("the live quotation must anchor cleanly, got {other:?}"),
    }
    let seeded = "encrypted creation for {:?} is not supported (AD 0027); password must be None";
    match anchor_message(seeded) {
        Anchor::Missing { segment, .. } => assert!(
            segment.contains("MADR-0027"),
            "the missing segment must name the id that drifted, got {segment:?}"
        ),
        other => panic!("the seeded defect must be caught, got {other:?}"),
    }
}

#[test]
fn tied_anchor_literals_are_each_tried() {
    // R0003-0077: two messages sharing their longest segment tie, and the
    // first one visited used to decide alone, so a correct quote of the
    // second was reported as missing a segment of the first.
    fn lit(text: &str) -> manual_pages::Literal {
        manual_pages::Literal {
            file: "src/synthetic.rs".to_string(),
            text: text.to_string(),
            segments: manual_pages::placeholder_free_segments(text),
        }
    }
    let missing = lit("the archive could not be opened because {} was missing");
    let locked = lit("the archive could not be opened because {} was locked by another process");
    assert_eq!(
        missing.segments[0], locked.segments[0],
        "the two literals must tie on their longest segment"
    );
    let in_order = [missing.clone(), locked.clone()];
    let reversed = [locked.clone(), missing.clone()];
    let quote_missing = "the archive could not be opened because a.zip was missing";
    let quote_locked =
        "the archive could not be opened because a.zip was locked by another process";
    for corpus in [&in_order, &reversed] {
        for (quote, want) in [(quote_missing, &missing), (quote_locked, &locked)] {
            match anchor_message_in(quote, corpus) {
                Anchor::Matched { literal, .. } => assert_eq!(literal, want.text),
                other => panic!("{quote:?} quotes {:?} exactly, got {other:?}", want.text),
            }
        }
    }

    // A quote neither literal matches is reported against the first tied
    // literal in corpus order, so the diagnostic is deterministic.
    let drifted = "the archive could not be opened because a.zip was deleted";
    for (corpus, want, segment) in [
        (&in_order, &missing, " was missing"),
        (&reversed, &locked, " was locked by another process"),
    ] {
        match anchor_message_in(drifted, corpus) {
            Anchor::Missing {
                literal,
                segment: got,
                ..
            } => {
                assert_eq!(literal, want.text);
                assert_eq!(got, segment);
            }
            other => panic!("the drifted quote must be caught, got {other:?}"),
        }
    }

    // A shorter literal occurring whole inside the quote does not rescue it:
    // the quote is anchored to the message it shares the longest run with.
    let with_short = [missing.clone(), lit("could not be opened because")];
    match anchor_message_in(drifted, &with_short) {
        Anchor::Missing { literal, .. } => assert_eq!(literal, missing.text),
        other => panic!("a shorter literal must not mask the drift, got {other:?}"),
    }

    assert!(matches!(
        anchor_message_in("an unrelated sentence entirely", &in_order),
        Anchor::Unanchored
    ));
}

#[test]
fn cited_paths_exist() {
    require_bundle();
    let exemptions = load_exemptions();
    let root = repo_root();
    let mut findings = Vec::new();
    for page in concept_pages() {
        let body = stripped(&page);
        for span in inline_spans(&body) {
            if !looks_like_repo_path(&span.text) {
                continue;
            }
            let candidate = root.join(&span.text);
            // Only resolve paths whose parent directory exists in this repo;
            // that alone removes tutorial fixtures such as `notes/todo.txt`.
            let Some(parent) = candidate.parent() else {
                continue;
            };
            if !parent.is_dir() {
                continue;
            }
            if candidate.exists() || exempt(&exemptions, &page.rel, &span.text) {
                continue;
            }
            findings.push(format!(
                "\n{}  (body line {})\n  cites path: {}\n  \
                 verdict   : no such file, but `{}` exists so the page means this repo.\n  \
                 fix       : correct the path, or add a line to {EXEMPT_FILE} with a reason.\n",
                page.rel,
                span.line,
                span.text,
                manual_pages::rel(parent)
            ));
        }
    }
    assert!(
        findings.is_empty(),
        "{n} cited path(s) do not exist:\n{b}",
        n = findings.len(),
        b = findings.join("")
    );
}

/// Markers that turn a sentence into a checkable claim about a named file.
const FILE_CLAIM_VERBS: &[&str] = &[
    " still says ",
    " still describes ",
    " still documents ",
    " still lists ",
    " still names ",
    " reads ",
];

/// (a4) "`<file>` still says `<quote>`" — the class that burned the bundle:
/// four such observations were falsified within a day of being written.
///
/// Zero live candidates today. It is implemented anyway so the class is
/// checkable the moment such a sentence is written again.
fn file_scoped_claim_findings(pages: &[Page]) -> (usize, Vec<String>) {
    let root = repo_root();
    let mut candidates = 0usize;
    let mut findings = Vec::new();
    for page in pages {
        let body = stripped(page);
        let spans = inline_spans(&body);
        for (i, span) in spans.iter().enumerate() {
            // A file reference here need not contain a slash: the class this
            // rule exists for is "`Cargo.toml` still says X" as much as
            // "`src/error.rs` still says X".
            if !names_a_repo_file(&span.text) {
                continue;
            }
            let Some(next) = spans.get(i + 1) else {
                continue;
            };
            let between = &body[span.offset..next.offset];
            // The claim and its quote must be in the same paragraph.
            if between.contains("\n\n") {
                continue;
            }
            let Some(verb) = FILE_CLAIM_VERBS.iter().find(|v| between.contains(**v)) else {
                continue;
            };
            let target = root.join(&span.text);
            if !target.is_file() {
                continue;
            }
            candidates += 1;
            let Ok(text) = fs::read_to_string(&target) else {
                continue;
            };
            let normalized: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if normalized.contains(&next.text) {
                continue;
            }
            findings.push(format!(
                "\n{}  (body line {})\n  claims  : `{}`{}`{}`\n  \
                 verdict : that text does not occur in {}.\n  \
                 fix     : requote it, or drop the claim.\n",
                page.rel, span.line, span.text, verb, next.text, span.text
            ));
        }
    }
    (candidates, findings)
}

#[test]
fn file_scoped_claims_quote_their_file() {
    require_bundle();
    let (_, findings) = file_scoped_claim_findings(&concept_pages());
    assert!(
        findings.is_empty(),
        "{n} \"<file> still says X\" claim(s) do not match the file:\n{b}",
        n = findings.len(),
        b = findings.join("")
    );

    // Zero live candidates today, so the rule is exercised against a fixture.
    let fixture = repo_root().join("tests/fixtures/manual/anchor_cases.md");
    assert!(fixture.is_file(), "missing fixture {}", fixture.display());
    let page = manual_pages::load_page(&fixture);
    let (candidates, findings) = file_scoped_claim_findings(std::slice::from_ref(&page));
    assert!(
        candidates >= 2,
        "the fixture must produce at least two file-scoped claims, got {candidates}"
    );
    assert_eq!(
        findings.len(),
        1,
        "the fixture's true claim must pass and its false one must fail:\n{}",
        findings.join("")
    );
    assert!(
        findings[0].contains("name = \"unified-archive-that-does-not-exist\""),
        "the wrong finding was reported:\n{}",
        findings[0]
    );
}

// ---------------------------------------------------------------------------
// (b) record ids resolve
// ---------------------------------------------------------------------------

/// Series the manual cites. `R`-prefixed review ids have a different shape
/// (`R0080-0006`, no separator) and are deliberately out of scope here: they
/// live in record bodies, and resolving them costs a 2 MB read for no
/// observed defect.
const CITED_SERIES: &[&str] = &["MADR", "AD", "DCR", "DD", "IG", "OI", "DEF"];

/// A double-quoted occurrence is a *mention* of a retired id, not a citation.
/// This is a documented bundle convention, not a suppression: it is how
/// `manual/explanation/user/en/one-api-many-backends.md` names the id older
/// documents used, and it is why this check needs no exemption list at all.
fn is_quoted_mention(text: &str, offset: usize) -> bool {
    let before = &text[..offset];
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let line_end = text[offset..]
        .find('\n')
        .map(|i| offset + i)
        .unwrap_or(text.len());
    let line = &text[line_start..line_end];
    let col = offset - line_start;
    let quotes_before = line[..col].matches('"').count();
    quotes_before % 2 == 1
}

fn unresolved_ids(page: &Page) -> Vec<String> {
    unresolved_ids_against(page, records::record_index(), records::ledger_ids())
}

/// [`unresolved_ids`] against a given catalogue and ledger, so resolution
/// can be pinned on fixture registers.
fn unresolved_ids_against(
    page: &Page,
    catalogue: &BTreeMap<String, records::Record>,
    ledger: &BTreeSet<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut scan = |text: &str, where_: &str| {
        for m in records::scan_ids(text, CITED_SERIES, 0) {
            if catalogue.contains_key(&m.id) || ledger.contains(&m.id) {
                continue;
            }
            if is_quoted_mention(text, m.offset) {
                continue;
            }
            out.push(format!(
                "\n{}  ({where_} line {})\n  cites   : {}\n  \
                 verdict : no record file and no ledger entry carries this id.\n  \
                 fix     : cite the surviving id; or, if you mean the retired one, write it\n  \
                 \x20        in double quotes so it reads as a mention.\n",
                page.rel,
                records::line_of(text, m.offset),
                m.raw
            ));
        }
    };
    scan(&page.canonical_body, "body");
    if let Some(fm) = &page.frontmatter {
        let tagline = fm.tags.join(", ");
        for m in records::scan_ids(&tagline, CITED_SERIES, 0) {
            if !catalogue.contains_key(&m.id) && !ledger.contains(&m.id) {
                out.push(format!(
                    "\n{}  (frontmatter tags)\n  cites   : {}\n  \
                     verdict : no record file and no ledger entry carries this id.\n",
                    page.rel, m.raw
                ));
            }
        }
    }
    out
}

#[test]
fn record_ids_resolve() {
    require_bundle();
    let mut findings = Vec::new();
    for page in concept_pages() {
        findings.extend(unresolved_ids(&page));
    }
    assert!(
        findings.is_empty(),
        "{n} record id(s) cited by the manual do not resolve:\n{b}",
        n = findings.len(),
        b = findings.join("")
    );
}

#[test]
fn record_index_resolves_known_ids() {
    // Pins the id parser against exactly the shapes a naive regex got wrong.
    let idx = records::record_index();
    for id in [
        "IG-004-01",
        "IG-020-003",
        "MADR-0014",
        "AD-0001",
        "MADR-0027",
    ] {
        assert!(idx.contains_key(id), "{id} should resolve");
    }
    for id in ["AD-0027", "AD-9999", "MADR-9999"] {
        assert!(!idx.contains_key(id), "{id} should NOT resolve");
    }
    assert_eq!(
        records::filename_id_prefix("MADR-0014-r0001-sfx-probable-confidence-clamp.md").as_deref(),
        Some("MADR-0014")
    );
    assert_eq!(
        records::filename_id_prefix("IG-0061-0094-0123-tempfile-tempdir.md").as_deref(),
        Some("IG-0061-0094-0123")
    );
    assert_eq!(records::filename_id_prefix("readme.md"), None);
}

#[test]
fn double_quoted_ids_are_mentions_not_citations() {
    let mention = "the record older documents call \"AD 0027\" is now MADR-0027";
    let m = records::scan_ids(mention, &["AD"], 0);
    assert_eq!(m.len(), 1);
    assert!(
        is_quoted_mention(mention, m[0].offset),
        "a double-quoted id must read as a mention"
    );
    let citation = "refused per AD 0027 in the creation path";
    let m = records::scan_ids(citation, &["AD"], 0);
    assert!(
        !is_quoted_mention(citation, m[0].offset),
        "a bare id must read as a citation"
    );
    let backticked = "refused per `AD 0027` in the creation path";
    let m = records::scan_ids(backticked, &["AD"], 0);
    assert!(
        !is_quoted_mention(backticked, m[0].offset),
        "a backticked id is still a citation"
    );
}

#[test]
fn ledger_ids_come_from_declarations() {
    // R0003-0075: every OI/DEF-shaped token anywhere in a register used to
    // count as declared, so a typo in a cross-reference made itself resolve.
    let register = "# Open issues\n\n\
                    ## OI-0001-001: A declared entry\n\n\
                    Related: OI-9999-999, which nobody ever filed, and DEF-999.\n\n\
                    ### OI-0001-002 — a declaration at a deeper level\n\n\
                    ## Notes on OI-0001-003\n";
    let declared = records::declared_ledger_ids(register, records::LedgerForm::Headings);
    assert_eq!(
        declared,
        BTreeSet::from(["OI-0001-001".to_string(), "OI-0001-002".to_string()])
    );
    let manifest = "| ID | Status | Notes |\n|----|--------|-------|\n\
                    | DEF-001 | open | see DEF-777 |\n\
                    | ~~DEF-003~~ | closed | |\n\
                    | DEF-004 and DEF-005 | x | |\n";
    let stubs = records::declared_ledger_ids(manifest, records::LedgerForm::TableRows);
    assert_eq!(
        stubs,
        BTreeSet::from(["DEF-001".to_string(), "DEF-003".to_string()])
    );

    // A page citing a declared id and a prose-only one: only the prose-only
    // one is unresolved.
    let ledger: BTreeSet<String> = declared.into_iter().chain(stubs).collect();
    let body = "Fixed under OI-0001-001 and DEF-003; compare OI-9999-999 and DEF-777.\n";
    let page = Page {
        path: std::path::PathBuf::from("manual/synthetic.md"),
        rel: "manual/synthetic.md".to_string(),
        text: body.to_string(),
        frontmatter: None,
        canonical_body: body.to_string(),
        body_offset: 0,
    };
    let unresolved = unresolved_ids_against(&page, &BTreeMap::new(), &ledger);
    assert_eq!(unresolved.len(), 2, "{unresolved:?}");
    assert!(unresolved[0].contains("OI-9999-999"), "{unresolved:?}");
    assert!(unresolved[1].contains("DEF-777"), "{unresolved:?}");

    // The live registers still declare a healthy number of ids.
    let live = records::ledger_ids();
    assert!(
        live.iter().filter(|id| id.starts_with("OI-")).count() >= 50
            && live.iter().filter(|id| id.starts_with("DEF-")).count() >= 5,
        "the declaration reader found too few ids; a register's heading or table shape has \
         probably changed: {live:?}"
    );
}

// ---------------------------------------------------------------------------
// (c) fence markers
// ---------------------------------------------------------------------------

#[test]
fn rust_fences_carry_a_known_marker() {
    require_bundle();
    let mut findings = Vec::new();
    let mut total = 0usize;
    for page in concept_pages() {
        for f in fences(&page.canonical_body) {
            total += 1;
            if ALLOWED_FENCE_INFO.contains(&f.info.as_str()) {
                continue;
            }
            findings.push(format!(
                "\n{}  (body line {})\n  fence info: ```{}\n  \
                 allowed   : {:?}\n  \
                 verdict   : unknown fence marker; `rust` is compiled by\n  \
                 \x20           tests/manual_snippets.rs, `rust,fragment` is declared\n  \
                 \x20           incomplete and skipped.\n",
                page.rel, f.body_line, f.info, ALLOWED_FENCE_INFO
            ));
        }
    }
    assert!(total >= MIN_RUST_FENCES, "only {total} fenced blocks found");
    assert!(
        findings.is_empty(),
        "{n} fenced block(s) carry an unknown marker:\n{b}",
        n = findings.len(),
        b = findings.join("")
    );
}

// ---------------------------------------------------------------------------
// (d) structure and drift
// ---------------------------------------------------------------------------

#[test]
fn page_frontmatter_and_sources_are_structurally_sound() {
    require_bundle();
    let root = repo_root();
    let mut problems = Vec::new();
    for page in concept_pages() {
        let Some(fm) = &page.frontmatter else {
            problems.push(format!("{}: concept page has no frontmatter", page.rel));
            continue;
        };
        for key in ["type", "title", "audience", "synced_hash"] {
            if fm.get(key).map(|v| v.is_empty()).unwrap_or(true) {
                problems.push(format!("{}: missing frontmatter key `{key}:`", page.rel));
            }
        }
        match fm.generated.get("at") {
            Some(at) if at.ends_with('Z') && parse_rfc3339(at).is_ok() => {}
            Some(at) if at.ends_with('Z') => problems.push(format!(
                "{}: `generated.at` is unparseable: {}",
                page.rel,
                parse_rfc3339(at).unwrap_err()
            )),
            other => problems.push(format!(
                "{}: `generated.at` is missing or not a UTC (`Z`) timestamp: {other:?}",
                page.rel
            )),
        }
        problems.extend(source_findings(&page, &root));
    }
    for page in reserved_pages() {
        if page.rel == "manual/index.md" {
            continue; // carries only `okf_version`, by profile
        }
        if page.frontmatter.is_some() {
            problems.push(format!(
                "{}: reserved file must not carry concept frontmatter",
                page.rel
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "{n} structural problem(s) in the manual bundle:\n  {b}",
        n = problems.len(),
        b = problems.join("\n  ")
    );
}

/// Why a `sources:` entry does not name a repository file the drift census
/// can examine (R0003-0040).
#[derive(Debug, Clone, PartialEq, Eq)]
enum SourceProblem {
    EmptyId,
    EmptyResource,
    /// An absolute path: `Path::join` replaces the repository root with it.
    Absolute,
    /// A `..`, `.`, root or prefix component; only plain names stay inside
    /// the repository.
    LeavesRepository(String),
    /// Nothing at the path. The profile calls this `orphaned`.
    Missing,
    /// Something other than a regular file, such as a directory. A symlink
    /// to a regular file is accepted: git records the link, and its target
    /// is what the page was written from.
    NotAFile,
    /// The path exists but its metadata could not be read.
    Unreadable(String),
}

impl SourceProblem {
    fn describe(&self) -> String {
        match self {
            Self::EmptyId => "has an empty `id`".to_string(),
            Self::EmptyResource => "has an empty `resource`".to_string(),
            Self::Absolute => "is an absolute path; sources are repository-relative".to_string(),
            Self::LeavesRepository(c) => {
                format!(
                    "has a `{c}` component; a source must be a plain path inside the repository"
                )
            }
            Self::Missing => "no longer exists (the profile calls this `orphaned`)".to_string(),
            Self::NotAFile => "is not a regular file (a directory, say)".to_string(),
            Self::Unreadable(e) => format!("cannot be examined: {e}"),
        }
    }
}

/// The structure check's findings for a page's `sources:` list, each naming
/// the page and the entry.
fn source_findings(page: &Page, root: &Path) -> Vec<String> {
    let Some(fm) = &page.frontmatter else {
        return Vec::new();
    };
    if fm.sources.is_empty() {
        return vec![format!("{}: declares no `sources:`", page.rel)];
    }
    fm.sources
        .iter()
        .enumerate()
        .filter_map(|(n, (id, resource))| {
            let problem = source_entry_problem(root, id, resource)?;
            Some(format!(
                "{}: `sources:` entry {} (id {id:?}, resource {resource:?}) {}",
                page.rel,
                n + 1,
                problem.describe()
            ))
        })
        .collect()
}

/// The first problem with a `sources:` entry's id or resource, if any.
fn source_entry_problem(root: &Path, id: &str, resource: &str) -> Option<SourceProblem> {
    if id.is_empty() {
        return Some(SourceProblem::EmptyId);
    }
    resource_problem(root, resource)
}

/// Whether `resource` names a regular file inside the repository at `root`.
///
/// `root.join(resource).exists()` used to be the whole check, and it held
/// for an empty resource (the join is the repository root), for a directory,
/// for an absolute path anywhere, and for a `../` path out of the repository.
/// The census then had no file to compare and reported the page in sync
/// forever.
fn resource_problem(root: &Path, resource: &str) -> Option<SourceProblem> {
    if resource.is_empty() {
        return Some(SourceProblem::EmptyResource);
    }
    let path = Path::new(resource);
    if path.is_absolute() || path.has_root() {
        return Some(SourceProblem::Absolute);
    }
    if let Some(c) = path
        .components()
        .find(|c| !matches!(c, Component::Normal(_)))
    {
        return Some(SourceProblem::LeavesRepository(
            c.as_os_str().to_string_lossy().into_owned(),
        ));
    }
    match fs::metadata(root.join(path)) {
        Ok(meta) if meta.is_file() => None,
        Ok(_) => Some(SourceProblem::NotAFile),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(SourceProblem::Missing),
        Err(e) => Some(SourceProblem::Unreadable(e.to_string())),
    }
}

/// One source's drift state.
///
/// A source that does not name a repository file is never `Ok`: it is
/// `Orphaned`, or `Unknown` when its metadata could not be read. An
/// uncommitted source is `Unknown`, and so is every source of a page whose
/// `generated.at` is not a timestamp (`None`). A source committed after the
/// page was generated, compared as instants, is `Changed`.
fn source_state(
    root: &Path,
    resource: &str,
    generated_at: Option<i64>,
    dirty: &BTreeSet<String>,
    commits: &BTreeMap<String, i64>,
) -> (SourceState, Option<SourceProblem>) {
    match resource_problem(root, resource) {
        Some(p @ SourceProblem::Unreadable(_)) => (SourceState::Unknown, Some(p)),
        Some(p) => (SourceState::Orphaned, Some(p)),
        None if dirty.contains(resource) => (SourceState::Unknown, None),
        None => match generated_at {
            None => (SourceState::Unknown, None),
            Some(at) if commits.get(resource).is_some_and(|t| *t > at) => {
                (SourceState::Changed, None)
            }
            Some(_) => (SourceState::Ok, None),
        },
    }
}

/// The value written for the earliest instant among `(instant, value)`
/// pairs. Choosing it as the smallest string picked the wrong page whenever
/// offsets differed (R0003-0030).
fn earliest_by_instant<'a>(stamps: impl IntoIterator<Item = (i64, &'a str)>) -> Option<&'a str> {
    stamps
        .into_iter()
        .min_by_key(|(instant, _)| *instant)
        .map(|(_, value)| value)
}

struct Census {
    lines: Vec<String>,
    counts: BTreeMap<&'static str, usize>,
    stale_or_worse: usize,
    hash_mismatches: usize,
    reason: Option<String>,
    /// Pages whose `generated.at` is missing or is not a timestamp, with the
    /// value. Such a page is classified `unknown`, and the census tests fail
    /// on it rather than order its value as text.
    malformed: Vec<String>,
}

fn census() -> Census {
    let pages = concept_pages();
    let mut malformed = Vec::new();
    let generated: Vec<Option<i64>> = pages
        .iter()
        .map(|p| {
            let at = p.frontmatter.as_ref()?.generated.get("at");
            match at.map(|at| parse_rfc3339(at)) {
                Some(Ok(t)) => Some(t),
                Some(Err(e)) => {
                    malformed.push(format!("{}: `generated.at` {e}", p.rel));
                    None
                }
                None => {
                    malformed.push(format!("{}: `generated.at` is missing", p.rel));
                    None
                }
            }
        })
        .collect();
    // The `--since` bound is the earliest page, chosen by instant. git parses
    // the value itself, so it is passed as written.
    let earliest = earliest_by_instant(pages.iter().zip(&generated).filter_map(|(p, t)| {
        Some((
            *t.as_ref()?,
            p.frontmatter.as_ref()?.generated.get("at")?.as_str(),
        ))
    }))
    .unwrap_or("2020-01-01T00:00:00Z")
    .to_string();

    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut lines = Vec::new();
    let mut stale_or_worse = 0usize;
    let mut hash_mismatches = 0usize;

    // The mtime fallback is deliberately absent. The profile only ever
    // offered it for non-git checkouts, and in a git worktree it flagged all
    // 27 pages with no signal at all. Outside a worktree we emit exactly one
    // `unknown` line naming the reason and stop; we never guess.
    let (dirty, commits) = match (dirty_paths(), last_commit_times(&earliest)) {
        (Ok(dirty), Ok(commits)) => (dirty, commits),
        (Err(why), _) | (_, Err(why)) => {
            return Census {
                lines: vec![format!(
                    "unknown: source drift is not decidable ({why}); no mtime guess is made"
                )],
                counts,
                stale_or_worse: 0,
                hash_mismatches: 0,
                reason: Some(why),
                malformed,
            };
        }
    };

    let root = repo_root();
    for (page, generated_at) in pages.iter().zip(&generated) {
        let Some(fm) = &page.frontmatter else {
            continue;
        };
        let hand_edited = page.synced_hash() != Some(page.body_hash().as_str());
        if hand_edited {
            hash_mismatches += 1;
        }
        let mut states = Vec::new();
        let mut detail = Vec::new();
        if generated_at.is_none() {
            detail.push("generated.at=not a timestamp".to_string());
        }
        for (_, resource) in &fm.sources {
            let (state, problem) = source_state(&root, resource, *generated_at, &dirty, &commits);
            match &problem {
                Some(p) => detail.push(format!("{resource:?}={state:?} ({})", p.describe())),
                None if state != SourceState::Ok => detail.push(format!("{resource}={state:?}")),
                None => {}
            }
            states.push(state);
        }
        let state = classify(hand_edited, &states);
        let label = match state {
            PageState::Ok => "ok",
            PageState::Stale => "stale",
            PageState::Conflicted => "conflicted",
            PageState::Orphaned => "orphaned",
            PageState::Unknown => "unknown",
        };
        *counts.entry(label).or_insert(0) += 1;
        if state != PageState::Ok {
            stale_or_worse += 1;
            lines.push(format!(
                "{label:<11} {}  hand_edited={hand_edited}  {}",
                page.rel,
                detail.join(" ")
            ));
        }
    }
    Census {
        lines,
        counts,
        stale_or_worse,
        hash_mismatches,
        reason: None,
        malformed,
    }
}

#[test]
fn drift_classification_prefers_unknown_over_a_guess() {
    // The regression for the actual complaint in the ticket: an uncommitted
    // edit to a source makes the answer unknowable, and `unknown` is the only
    // honest verdict. Exercised on the classifier directly rather than
    // against a synthetic worktree, so the rule is pinned without a
    // subprocess.
    assert_eq!(
        classify(false, &[SourceState::Ok, SourceState::Ok]),
        PageState::Ok
    );
    assert_eq!(
        classify(false, &[SourceState::Ok, SourceState::Unknown]),
        PageState::Unknown,
        "a dirty source must report unknown, never stale"
    );
    assert_eq!(
        classify(false, &[SourceState::Changed, SourceState::Ok]),
        PageState::Stale
    );
    assert_eq!(
        classify(true, &[SourceState::Changed]),
        PageState::Conflicted,
        "a hand-edited page over a changed source is `conflicted`, not `stale`"
    );
    assert_eq!(classify(true, &[SourceState::Ok]), PageState::Conflicted);
    assert_eq!(
        classify(false, &[SourceState::Unknown, SourceState::Orphaned]),
        PageState::Orphaned,
        "a vanished source outranks an undecidable one"
    );
}

#[test]
fn drift_compares_timestamps_as_instants() {
    // R0003-0030, the review's example: a commit at 09:00+09:00 is the
    // instant 00:00Z, an hour *before* a page generated at 01:00Z on the
    // same date, yet sorts after it as text.
    let root = repo_root();
    let dirty = BTreeSet::new();
    let source = "Cargo.toml";
    let (commit, generated) = ("2026-10-22T09:00:00+09:00", "2026-10-22T01:00:00Z");
    assert!(commit > generated, "the text order this case exists for");
    let commits = BTreeMap::from([(source.to_string(), parse_rfc3339(commit).unwrap())]);
    assert_eq!(
        source_state(
            &root,
            source,
            Some(parse_rfc3339(generated).unwrap()),
            &dirty,
            &commits
        )
        .0,
        SourceState::Ok,
        "a source committed before the page was generated has not changed"
    );

    // The reverse, with a negative offset: 01:00-09:00 is 10:00Z, after a
    // page generated at 09:00Z, yet sorts before it as text.
    let (commit, generated) = ("2026-10-22T01:00:00-09:00", "2026-10-22T09:00:00Z");
    assert!(commit < generated, "the text order this case exists for");
    let commits = BTreeMap::from([(source.to_string(), parse_rfc3339(commit).unwrap())]);
    assert_eq!(
        source_state(
            &root,
            source,
            Some(parse_rfc3339(generated).unwrap()),
            &dirty,
            &commits
        )
        .0,
        SourceState::Changed,
        "a source committed after the page was generated has changed"
    );

    // The `--since` bound is the earliest page by instant, not the smallest
    // string: here the text minimum is the latest of the three.
    let values = [
        "2026-10-22T09:00:00+09:00", // 00:00Z
        "2026-10-22T01:00:00Z",      // 01:00Z
        "2026-10-21T20:30:00-05:00", // 01:30Z
    ];
    let stamps: Vec<(i64, &str)> = values
        .iter()
        .map(|v| (parse_rfc3339(v).unwrap(), *v))
        .collect();
    assert_eq!(values.iter().min(), Some(&"2026-10-21T20:30:00-05:00"));
    assert_eq!(
        earliest_by_instant(stamps),
        Some("2026-10-22T09:00:00+09:00")
    );

    // A page whose `generated.at` is not a timestamp has no instant to
    // compare with, so its sources are undecidable rather than ordered.
    assert_eq!(
        source_state(&root, source, None, &dirty, &BTreeMap::new()).0,
        SourceState::Unknown
    );
}

#[test]
fn rfc3339_reader_checks_syntax_and_calendar() {
    assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Ok(0));
    assert_eq!(parse_rfc3339("2000-03-01T00:00:00Z"), Ok(951_868_800));
    assert_eq!(parse_rfc3339("2024-02-29T12:00:00Z"), Ok(1_709_208_000));
    assert_eq!(
        parse_rfc3339("2026-08-05T23:29:24+09:00"),
        parse_rfc3339("2026-08-05T14:29:24Z")
    );
    assert_eq!(
        parse_rfc3339("2026-08-05T14:29:24.750Z"),
        parse_rfc3339("2026-08-05T14:29:24Z"),
        "fractional seconds are accepted and ignored"
    );
    for bad in [
        "",
        "2026-08-05",
        "2026-08-05T14:29:24",
        "2026-08-05 14:29:24Z",
        "2026-08-05T14:29:24z",
        "2026-02-29T00:00:00Z",
        "1900-02-29T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-00-10T00:00:00Z",
        "2026-08-00T00:00:00Z",
        "2026-08-05T24:00:00Z",
        "2026-08-05T14:60:00Z",
        "2026-08-05T14:29:60Z",
        "2026-08-05T14:29:24+24:00",
        "2026-08-05T14:29:24+0900",
        "2026-08-05T14:29:24Zjunk",
        "2026-08-05T14:29:24.Z",
        "２026-08-05T14:29:24Z",
    ] {
        let err = parse_rfc3339(bad).expect_err(bad);
        assert!(err.contains(&format!("`{bad}`")), "{err}");
    }
}

#[test]
fn drift_git_output_is_read_from_nul_delimited_fields() {
    // R0003-0031, on the raw bytes git writes with `-z`: a space, a
    // non-ASCII name, ` -> ` inside a name, a rename and a copy (new path,
    // then the original as its own field), and a file in an untracked
    // directory, listed on its own because of `--untracked-files=all`.
    let status = b" M docs/with space.md\0\
                   ?? manual/new dir/sub/caf\xc3\xa9.md\0\
                   R  docs/renamed -> y.md\0docs/plain.md\0\
                   C  docs/copy.md\0docs/orig.md\0\
                   D  gone.md\0";
    assert_eq!(
        parse_status_z(status).unwrap(),
        BTreeSet::from(
            [
                "docs/with space.md",
                "manual/new dir/sub/café.md",
                "docs/renamed -> y.md",
                "docs/plain.md",
                "docs/copy.md",
                "docs/orig.md",
                "gone.md",
            ]
            .map(String::from)
        )
    );
    let err = parse_status_z(b"?? docs/bad\xff.md\0").unwrap_err();
    assert!(err.contains("not valid UTF-8"), "{err}");
    let err = parse_status_z(b"R  docs/new.md\0").unwrap_err();
    assert!(err.contains("no original path"), "{err}");
    let err = parse_status_z(b"M\0").unwrap_err();
    assert!(err.contains("malformed record"), "{err}");

    // Newest commit first; the first has no paths (a merge or an empty
    // commit), and `a/with space.md` was touched twice.
    let log = b"\x012026-11-19T02:32:49+09:00\0\
                \x012026-10-23T09:00:00-05:00\0\na/with space.md\0\
                \x012026-10-22T09:00:00+09:00\0\na/arrow -> x.md\0a/caf\xc3\xa9.md\0a/with space.md\0";
    let times = parse_log_z(log).unwrap();
    let at = |s: &str| parse_rfc3339(s).unwrap();
    assert_eq!(
        times,
        BTreeMap::from([
            (
                "a/with space.md".to_string(),
                at("2026-10-23T09:00:00-05:00")
            ),
            (
                "a/arrow -> x.md".to_string(),
                at("2026-10-22T09:00:00+09:00")
            ),
            ("a/café.md".to_string(), at("2026-10-22T09:00:00+09:00")),
        ])
    );
    let err = parse_log_z(b"\x012026-10-22T09:00:00+09:00\0\nbad\xff.md\0").unwrap_err();
    assert!(err.contains("not valid UTF-8"), "{err}");
    let err = parse_log_z(b"\x012026-10-22 09:00:00 +0900\0\na.md\0").unwrap_err();
    assert!(err.contains("RFC 3339"), "{err}");
}

#[test]
fn drift_queries_read_awkward_paths_from_a_real_worktree() {
    // R0003-0031 end to end: the census's own git arguments, run in a
    // scratch repository whose paths the default line format would quote,
    // split or collapse.
    let repo = tempfile::tempdir().unwrap();
    let dir = repo.path();
    let run = |args: &[&str]| -> Vec<u8> {
        let mut cmd = Command::new("git");
        cmd.args(args).current_dir(dir);
        // Point git at the scratch repository and away from the user's
        // configuration (hooks, signing, templates), whatever this test
        // runs inside.
        for var in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_COMMON_DIR",
        ] {
            cmd.env_remove(var);
        }
        cmd.envs([
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_AUTHOR_NAME", "manual drift test"),
            ("GIT_AUTHOR_EMAIL", "drift@example.invalid"),
            ("GIT_COMMITTER_NAME", "manual drift test"),
            ("GIT_COMMITTER_EMAIL", "drift@example.invalid"),
            ("GIT_AUTHOR_DATE", "2026-10-22T09:00:00+09:00"),
            ("GIT_COMMITTER_DATE", "2026-10-22T09:00:00+09:00"),
        ]);
        let out = cmd
            .output()
            .unwrap_or_else(|e| panic!("could not run git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?} failed in {}: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    run(&["init", "-q", "."]);
    for (path, text) in [
        ("docs/with space.md", "one\n"),
        ("docs/café.md", "one\n"),
        ("docs/plain.md", "one\n"),
    ] {
        fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        fs::write(dir.join(path), text).unwrap();
    }
    run(&["add", "-A"]);
    run(&["commit", "-q", "--no-verify", "-m", "one"]);

    let log = log_args("2026-01-01T00:00:00Z");
    let log: Vec<&str> = log.iter().map(String::as_str).collect();
    let times = parse_log_z(&run(&log)).unwrap();
    let committed = parse_rfc3339("2026-10-22T09:00:00+09:00").unwrap();
    for path in ["docs/with space.md", "docs/café.md", "docs/plain.md"] {
        assert_eq!(times.get(path), Some(&committed), "{path}: {times:?}");
    }

    fs::write(dir.join("docs/café.md"), "two\n").unwrap();
    run(&["mv", "docs/plain.md", "docs/renamed -> y.md"]);
    fs::create_dir_all(dir.join("manual/new dir/sub")).unwrap();
    fs::write(dir.join("manual/new dir/sub/page.md"), "new\n").unwrap();
    let dirty = parse_status_z(&run(STATUS_ARGS)).unwrap();
    for path in [
        "docs/café.md",
        "docs/renamed -> y.md",
        "docs/plain.md",
        "manual/new dir/sub/page.md",
    ] {
        assert!(dirty.contains(path), "{path} missing from {dirty:?}");
    }
    assert!(!dirty.contains("docs/with space.md"), "{dirty:?}");
}

#[test]
fn malformed_sources_are_named_and_never_ok() {
    // R0003-0040: `root.join(resource).exists()` accepted an empty resource
    // (the join is the repository root), a directory, an absolute path and a
    // `../` path, and the census then read such a page as in sync forever.
    let text = "---\nsources:\n\
                \x20 - { id: , resource: Cargo.toml }\n\
                \x20 - { id: no-resource }\n\
                \x20 - { id: absolute, resource: /etc/hosts }\n\
                \x20 - { id: escapes, resource: ../outside.md }\n\
                \x20 - { id: dotted, resource: ./Cargo.toml }\n\
                \x20 - { id: directory, resource: src }\n\
                \x20 - { id: gone, resource: no/such/file.md }\n\
                \x20 - { idd: typo, resourc: Cargo.toml }\n\
                \x20 - { id: fine, resource: Cargo.toml }\n\
                \x20 - id: block\n    resource: build.rs\n---\n";
    let (fm, _) = manual_pages::parse_frontmatter(text).unwrap().unwrap();
    let root = repo_root();
    let problems: Vec<Option<SourceProblem>> = fm
        .sources
        .iter()
        .map(|(id, resource)| source_entry_problem(&root, id, resource))
        .collect();
    assert_eq!(
        problems,
        [
            Some(SourceProblem::EmptyId),
            Some(SourceProblem::EmptyResource),
            Some(SourceProblem::Absolute),
            Some(SourceProblem::LeavesRepository("..".to_string())),
            Some(SourceProblem::LeavesRepository(".".to_string())),
            Some(SourceProblem::NotAFile),
            Some(SourceProblem::Missing),
            Some(SourceProblem::EmptyId),
            None,
            None,
        ]
    );

    // The structure check names the page and the entry for each.
    let page = Page {
        path: root.join("manual/synthetic.md"),
        rel: "manual/synthetic.md".to_string(),
        text: text.to_string(),
        frontmatter: Some(fm),
        canonical_body: String::new(),
        body_offset: text.len(),
    };
    let findings = source_findings(&page, &root);
    assert_eq!(findings.len(), 8, "{findings:#?}");
    for (n, finding) in (1..=8).zip(&findings) {
        assert!(
            finding.starts_with(&format!("manual/synthetic.md: `sources:` entry {n} ")),
            "{finding}"
        );
    }

    // The census never reads an empty, directory, absolute or escaping
    // source as in sync, whatever git says about it.
    let (dirty, commits) = (BTreeSet::new(), BTreeMap::new());
    for resource in ["", "src", "/etc/hosts", "../outside.md", "no/such/file.md"] {
        assert_eq!(
            source_state(&root, resource, Some(0), &dirty, &commits).0,
            SourceState::Orphaned,
            "{resource:?}"
        );
    }
    assert_eq!(
        source_state(&root, "Cargo.toml", Some(i64::MAX), &dirty, &commits).0,
        SourceState::Ok
    );
}

#[test]
fn source_drift_census() {
    require_bundle();
    let c = census();
    let total: usize = c.counts.values().sum();
    eprintln!(
        "manual drift census: {}  (hash mismatches: {})",
        c.counts
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(" "),
        c.hash_mismatches
    );
    for line in &c.lines {
        eprintln!("  {line}");
    }
    // OI-0056-010: `if c.reason.is_none()` used to be the only thing
    // standing between this lane and asserting nothing — outside a git
    // worktree the census is undecidable and every assertion below was
    // skipped. Tests run from the repository, so "not a git worktree" is a
    // broken environment, and the classification assertion is now
    // unconditional.
    assert!(
        c.reason.is_none(),
        "the drift census could not be computed ({}), so it would classify nothing: {}",
        c.reason.as_deref().unwrap_or("unknown reason"),
        c.lines.join("\n  ")
    );
    assert!(
        c.malformed.is_empty(),
        "{} page(s) carry a `generated.at` the census cannot compare as an instant:\n  {}",
        c.malformed.len(),
        c.malformed.join("\n  ")
    );
    assert_eq!(
        total,
        concept_pages().len(),
        "every concept page must be classified exactly once"
    );
    if std::env::var("UA_MANUAL_STRICT").as_deref() == Ok("1") {
        assert_eq!(
            c.stale_or_worse, 0,
            "UA_MANUAL_STRICT=1: {} page(s) are not in sync; run the manual sync",
            c.stale_or_worse
        );
    }
}

/// Strict enforcement of the same census `source_drift_census` reports.
///
/// Kept `#[ignore]`d because it is genuinely red today — the bundle drifted
/// through 0.3.1 and the StreamBound work (see this module's "Why (d) is
/// report-only by default"), and repairing it belongs to the manual sync
/// ritual, not to this suite. OI-0056-010 only added the command, because an
/// `#[ignore]` nobody can run is indistinguishable from a deleted test:
///
/// ```text
/// TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> cargo test --test manual_conformance \
///     --all-features -- --ignored --test-threads=2 strict_bundle_is_in_sync
/// ```
///
/// `UA_MANUAL_STRICT=1` on `source_drift_census` enforces the same
/// `stale_or_worse == 0` half without the per-page hash check.
#[test]
#[ignore = "red until the next write-diataxis-manual sync run (see manual/log.md); run with \
            `TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> cargo test \
            --test manual_conformance --all-features -- --ignored --test-threads=2 \
            strict_bundle_is_in_sync`"]
fn strict_bundle_is_in_sync() {
    require_bundle();
    let c = census();
    let mut problems = Vec::new();
    for page in concept_pages() {
        let stored = page.synced_hash().unwrap_or("<none>").to_string();
        let actual = page.body_hash();
        if stored != actual {
            problems.push(format!(
                "{}: synced_hash {stored} != canonical body hash {actual}",
                page.rel
            ));
        }
    }
    problems.extend(c.malformed.iter().cloned());
    assert!(
        problems.is_empty() && c.stale_or_worse == 0 && c.reason.is_none(),
        "the bundle is not in sync ({} page(s) drifted, {} problem(s)):\n  {}\n{}",
        c.stale_or_worse,
        problems.len(),
        problems.join("\n  "),
        c.lines.join("\n")
    );
}

// ---------------------------------------------------------------------------
// Exemption hygiene
// ---------------------------------------------------------------------------

#[test]
fn exemption_table_hygiene() {
    require_bundle();
    let exemptions = load_exemptions();
    assert!(
        exemptions.len() <= MAX_EXEMPTIONS,
        "{} exemptions is past MAX_EXEMPTIONS ({MAX_EXEMPTIONS}); if the rule needs this \
         many escapes the rule is wrong and should be narrowed, not padded",
        exemptions.len()
    );
    let root = repo_root();
    for e in &exemptions {
        assert!(
            root.join(&e.page).is_file(),
            "{EXEMPT_FILE}: page {} does not exist",
            e.page
        );
        assert!(
            e.why.len() >= MIN_EXEMPT_REASON,
            "{EXEMPT_FILE}: reason for {:?} is {} chars, minimum {MIN_EXEMPT_REASON}",
            e.candidate,
            e.why.len()
        );
    }

    // Self-pruning: run the two checks that consume exemptions and require
    // every entry to have been needed.
    let corpus = source_text();
    for page in concept_pages() {
        let body = stripped(&page);
        for span in inline_spans(&body) {
            // Both consuming checks retire an exemption the same way, so
            // they share one arm; the `||` keeps the original chain's
            // short-circuit order, which matters because `anchor_message`
            // walks the whole source corpus.
            if (is_quoted_literal(&span.text) && !corpus.contains(&span.text))
                || (is_message_candidate(&span.text)
                    && !matches!(anchor_message(&span.text), Anchor::Matched { .. }))
            {
                exempt(&exemptions, &page.rel, &span.text);
            } else if looks_like_repo_path(&span.text) {
                let candidate = root.join(&span.text);
                if candidate.parent().map(|p| p.is_dir()).unwrap_or(false) && !candidate.exists() {
                    exempt(&exemptions, &page.rel, &span.text);
                }
            }
        }
    }
    let stale: Vec<&Exemption> = exemptions.iter().filter(|e| !e.used.get()).collect();
    assert!(
        stale.is_empty(),
        "stale exemptions in {EXEMPT_FILE} — delete them:\n  {}",
        stale
            .iter()
            .map(|e| format!("{} :: {}", e.page, e.candidate))
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}
