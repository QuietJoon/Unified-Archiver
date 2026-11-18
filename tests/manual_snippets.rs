//! Type-checks the Rust snippets in the manual bundle (ticgit c8d771eb,
//! check (c), expensive half).
//!
//! The cheap, syntactic half of check (c) — "every fence carries a known
//! marker" — lives in `tests/manual_conformance.rs` and runs on every
//! `cargo test`.
//!
//! This target is split the same way, and **not** everything in it is
//! `#[ignore]`d:
//!
//! * Exactly the two tests that shell out to `rustc` are ignored:
//!   [`checked_snippets_type_check`] and
//!   [`broken_snippet_fixture_is_rejected`]. Both first run `cargo build`
//!   for the library (see "The library is the one cargo builds for this run"
//!   below), and a default `cargo test` should not start a second cargo,
//!   which can mean compiling the library again, beside the tests it is
//!   running.
//! * The four snippet-collection checks are **not** ignored and run on every `cargo test`:
//!   [`collection_is_not_vacuous`], [`fragment_blocks_are_not_compiled`],
//!   [`control_fixture_shape_is_intact`] and
//!   [`fragment_allowlist_is_not_stale`]. They parse the bundle and the
//!   control fixture without starting a compiler, so the default run goes red
//!   when the collection collapses, when a fence escapes both the compiled set
//!   and the allowlist, when the allowlist grows far enough to swallow the
//!   lane, or when the positive control's fixture is gutted.
//!   The shared scratch-configuration helper's tests also run by default,
//!   as do the unit tests of this lane's own helpers: the snippet
//!   classifier, the freshness walk, the cargo-report reader and the checks
//!   that bind the library to this checkout and feature set.
//!
//! What the default run deliberately cannot tell you is whether the snippets
//! actually compile. Only the `--ignored` run answers that.
//!
//! `scripts/release-gate.sh` runs the compiled half as its `manual-snippets`
//! lane (ticgit 3783d441), as `cargo build` followed by the command below.
//! The test builds the library itself, so by hand the second command is
//! enough; with default features it checks the crate a reader gets:
//!
//! ```text
//! cargo test --test manual_snippets -- --ignored --test-threads=2
//! ```
//!
//! ## Design notes
//!
//! * **One rustc invocation, not one per snippet.** Every checked block is
//!   emitted into a single generated file as `mod sNNN { ... }`. Measured on
//!   this tree, an individual `rustc --emit=metadata` against the built rlib
//!   costs tens of seconds, so 130 of them would take long enough that nobody
//!   would ever run the lane. The batch's diagnostics are mapped back to the
//!   citing page through the generated file's line numbers, so attribution
//!   stays exact without a second pass.
//! * **`rust` is compiled; `rust,fragment` never is.** A fragment is declared
//!   incomplete by its author. Compiling one would produce noise that trains
//!   people to ignore this lane.
//! * **The library is the one cargo builds for this run** (R0003-0017).
//!   The lane used to type-check against `libunified_archive.rlib` in the
//!   profile directory, trusted if it was newer than every library input.
//!   That file carries no hash in its name, and the target directory is
//!   shared between checkouts and feature selections, so a newer build from
//!   another checkout or with other features passed; on 2026-11-19 the copy
//!   there had been built from another checkout of this crate.
//!   [`build_library`] now runs `cargo build --lib` itself, with exactly this
//!   test binary's features, and reads the metadata file to
//!   compile against from cargo's own JSON report for that build. It then
//!   requires the reported features to equal this binary's, and the metadata
//!   to name this checkout's `src/lib.rs`, which catches another checkout's
//!   build that cargo's mtime-based freshness check reported fresh.
//! * **The mtime rule stays, as a secondary check, and fails closed**
//!   (R0003-0018). The metadata must be no older than any file under `src/`,
//!   `Cargo.toml` and, when present, `build.rs` and `Cargo.lock`; a file or
//!   directory the walk cannot read is an error naming it, never a skip.
//! * **Paths come from cargo, not from the layout.** The test used to derive
//!   the profile directory from `current_exe()` and pass that directory's
//!   `deps/` to rustc. Cargo's newer build-directory layout gives every
//!   unit a directory of its own, so neither holds any more; the metadata
//!   file and every dependency directory now come from cargo's report, and
//!   the profile follows `cfg(debug_assertions)`. `CARGO_TARGET_DIR` is never
//!   read, never set, and never redirected: the nested cargo inherits
//!   whatever the outer one was given.
//! * **The nested build runs one job** unless `CARGO_BUILD_JOBS` says
//!   otherwise. It normally finds the library already built and compiles
//!   nothing; when it does compile, it should not take every core from the
//!   tests running beside it.
//! * **A missing artifact fails, it does not skip.** A snippet lane that
//!   silently no-ops is worse than no lane at all.
//! * **The positive control runs whenever the compiled lane runs.**
//!   [`broken_snippet_fixture_is_rejected`] still exists as its own focused
//!   test, but it is a thin wrapper: the work lives in [`positive_control`],
//!   which [`checked_snippets_type_check`] calls *before* it trusts its own
//!   green. A control that only fires when somebody remembers to name it
//!   does not protect the run that matters, and the two tests are ignored
//!   together, so a filtered `--ignored` run could previously type-check 31
//!   snippets while never proving the compile step can still go red.
//! * **Floors, not non-emptiness.** The compiled lane asserts numeric floors
//!   ([`MIN_CHECKED_SNIPPETS`], [`MIN_RUST_FENCES`]) and a ceiling on how
//!   much [`FRAGMENT_ALLOWLIST`] may absorb ([`MAX_UNMARKED_FRAGMENTS`],
//!   [`MAX_ALLOWLISTED_BLOCKS`]), in the same style as
//!   `tests/manual_conformance.rs`. A `!is_empty()` check passes with one
//!   surviving snippet, so an allowlist that quietly grew to cover the rest
//!   of the bundle would still have reported success.
//! * **Each compiled test gets a unique directory from `common::temp_test_dir`.**
//!   Set `UNIFIED_ARCHIVE_TEMP_DIR` to the project's scratch directory to override
//!   machine-local config, and set `TMPDIR` to the same directory for compiler
//!   temporary files. Generated snippets remain there for inspection.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::SystemTime;

#[allow(dead_code)]
mod common;

#[path = "common/manual_pages.rs"]
mod manual_pages;

use manual_pages::{Page, bundle_root, concept_pages, fences, load_page, repo_root};

/// Assert the manual bundle is present.
///
/// OI-0056-010: four lanes here opened with
/// `if bundle_root().is_none() { eprintln!(…); return; }`, so a checkout
/// without `manual/` reported all four as passed — including
/// [`collection_is_not_vacuous`], whose entire job is to notice that the
/// collection is empty. `manual/` is tracked in this repository, so its
/// absence is a broken checkout, not a supported configuration.
fn require_bundle() {
    assert!(
        bundle_root().is_some(),
        "manual/ is not present in this checkout, so the snippet collection would be empty and \
         every check here vacuous. The bundle is tracked in-repo — restore it \
         (`git checkout -- manual`) before running this suite."
    );
}

struct Snippet {
    page: String,
    body_line: usize,
    code: String,
}

/// Blocks the pages mark ```rust``` that are really fragments.
///
/// The durable fix is a ```rust,fragment``` marker in the page, which
/// `tests/manual_conformance.rs` already accepts. That is a body edit, so it
/// invalidates `synced_hash` and must ride a `write-diataxis-manual` sync
/// run; until then this table keeps the lane honest rather than red, and
/// `fragment_allowlist_is_not_stale` makes sure it can only shrink.
const FRAGMENT_ALLOWLIST: &str = "tests/fixtures/manual/unmarked_fragments.txt";

/// The deliberately broken page that proves the compile step can still fail.
const BROKEN_FIXTURE: &str = "tests/fixtures/manual/broken_snippet.md";

/// Ceiling on *entries* in [`FRAGMENT_ALLOWLIST`].
///
/// 2026-08-17: ratcheted down from 40 to 34 against the 32 entries the file
/// actually holds. At 40 the table had room to grow by a quarter without
/// anybody deciding to let it, and every entry it gains is one more block the
/// compiler never sees. Raising this is a deliberate act and belongs in the
/// same commit as the entries that need the room.
///
/// 2026-10-15: ratcheted again, from 34 to 32, against the 30 entries left
/// after your-first-archive.md's two rows went (ticgit 3783d441). Its opening
/// program is now compiled, and its three continuation blocks are marked
/// `rust,fragment` in the page.
const MAX_UNMARKED_FRAGMENTS: usize = 32;

/// Ceiling on the *blocks* those entries absorb.
///
/// Distinct from [`MAX_UNMARKED_FRAGMENTS`]: one entry matches by first code
/// line, so a single row can silence several identical openings, and bounding
/// only the rows would leave that multiplier unwatched. 2026-10-15: 30 blocks
/// are absorbed by 30 rows, so the cap moves from 36 to 32.
const MAX_ALLOWLISTED_BLOCKS: usize = 32;

/// Floor on blocks that actually reach `rustc`.
///
/// 32 are compiled as of 2026-10-15, so the floor moved from 28 to 30.
/// This is the guarantee the file claims — "the
/// manual's Rust snippets type-check" is worth nothing if the collection can
/// shrink to one block and still pass.
const MIN_CHECKED_SNIPPETS: usize = 30;

/// Floor on ```rust``` fences seen across the bundle, compiled or allowlisted.
///
/// Mirrors `MIN_RUST_FENCES` in `tests/manual_conformance.rs`, which counts
/// the same fences from the other side of the split. 65 are present today; if
/// these two floors ever disagree, the fence parser here has drifted from the
/// one over there.
const MIN_RUST_FENCES: usize = 60;

fn load_allowlist() -> Vec<(String, String)> {
    let path = repo_root().join(FRAGMENT_ALLOWLIST);
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (page, first) = l.split_once(" :: ").unwrap_or_else(|| {
                panic!("{FRAGMENT_ALLOWLIST}: expected `<page> :: <first line>`, got {l:?}")
            });
            (page.trim().to_string(), first.trim().to_string())
        })
        .collect()
}

fn first_code_line(code: &str) -> String {
    code.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

struct Collected {
    checked: Vec<Snippet>,
    /// Blocks marked ```rust,fragment``` in the page itself.
    declared_fragments: usize,
    /// Blocks skipped through [`FRAGMENT_ALLOWLIST`].
    allowlisted: usize,
    /// Allowlist entries that matched at least one block.
    used: BTreeSet<usize>,
}

fn collect(pages: &[Page]) -> Collected {
    let allow = load_allowlist();
    let mut out = Collected {
        checked: Vec::new(),
        declared_fragments: 0,
        allowlisted: 0,
        used: BTreeSet::new(),
    };
    for page in pages {
        for f in fences(&page.canonical_body) {
            match f.info.as_str() {
                "rust" => {
                    let first = first_code_line(&f.content);
                    if let Some(i) = allow
                        .iter()
                        .position(|(p, l)| *p == page.rel && *l == first)
                    {
                        out.used.insert(i);
                        out.allowlisted += 1;
                        continue;
                    }
                    out.checked.push(Snippet {
                        page: page.rel.clone(),
                        body_line: f.body_line,
                        code: f.content.clone(),
                    });
                }
                "rust,fragment" => out.declared_fragments += 1,
                _ => {}
            }
        }
    }
    out
}

/// Asserts the lane is carrying real work, not a collection that decayed to
/// something an empty-check would still wave through.
///
/// Called from both the default-run [`collection_is_not_vacuous`] and the
/// compiled [`checked_snippets_type_check`], so the floors hold whether or
/// not anybody passes `--ignored`.
fn assert_collection_floors(c: &Collected) {
    let fences_seen = c.checked.len() + c.allowlisted;
    assert!(
        fences_seen >= MIN_RUST_FENCES,
        "only {fences_seen} ```rust``` fence(s) collected across the bundle (expected \
         >= {MIN_RUST_FENCES}); either the bundle shrank or the fence parser has drifted \
         from the one in tests/manual_conformance.rs"
    );
    assert!(
        c.checked.len() >= MIN_CHECKED_SNIPPETS,
        "only {} block(s) reach rustc (expected >= {MIN_CHECKED_SNIPPETS}); {} were \
         absorbed by {FRAGMENT_ALLOWLIST} and {} are declared fragments. The allowlist is \
         meant to shrink, so a drop here means the lane is checking less than it claims",
        c.checked.len(),
        c.allowlisted,
        c.declared_fragments
    );
    assert!(
        c.allowlisted <= MAX_ALLOWLISTED_BLOCKS,
        "{} block(s) are absorbed by {FRAGMENT_ALLOWLIST}, past MAX_ALLOWLISTED_BLOCKS \
         ({MAX_ALLOWLISTED_BLOCKS}); mark them ```rust,fragment``` in the page instead of \
         widening the exemption",
        c.allowlisted
    );
}

/// Collects the deliberately broken control page.
fn control_fixture() -> Collected {
    let fixture = repo_root().join(BROKEN_FIXTURE);
    assert!(fixture.is_file(), "missing fixture {}", fixture.display());
    let page = load_page(&fixture);
    collect(std::slice::from_ref(&page))
}

/// Asserts the control page still has the shape the control depends on.
///
/// Cheap enough for the default run, and worth running there: if the fixture
/// loses its broken block the compiled control stops proving anything, and
/// that failure would otherwise stay invisible until somebody ran
/// `--ignored`.
fn assert_control_shape(c: &Collected) {
    assert_eq!(
        c.checked.len(),
        1,
        "{BROKEN_FIXTURE} must carry exactly one compilable ```rust``` block"
    );
    assert_eq!(
        c.declared_fragments, 1,
        "{BROKEN_FIXTURE} must carry exactly one declared ```rust,fragment``` block"
    );
    assert_eq!(
        c.allowlisted, 0,
        "{BROKEN_FIXTURE} must not be reachable from {FRAGMENT_ALLOWLIST}; allowlisting the \
         control would disarm it"
    );
}

/// Wraps a snippet so it can be type-checked as a library item.
///
/// A block that declares its own `fn main` is used verbatim; anything else is
/// a body, and is wrapped in a fallible function so `?` works the way the
/// page's reader would use it. Which one a block is comes from its tokens,
/// not its text; see [`declares_main`].
fn wrap(index: usize, s: &Snippet) -> String {
    let has_main = declares_main(&s.code);
    let inner = if has_main {
        s.code.clone()
    } else {
        format!(
            "    #[allow(unused)]\n    fn _snippet() -> Result<(), Box<dyn std::error::Error>> \
             {{\n{}\n        #[allow(unreachable_code)]\n        Ok(())\n    }}\n",
            s.code
                .lines()
                .map(|l| format!("        {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    format!(
        "// {}:{}\n#[allow(unused, dead_code, unused_imports)]\nmod s{index:03} {{\n{inner}\n}}\n",
        s.page, s.body_line
    )
}

/// Whether a snippet declares its own `fn main` as an item (R0003-0081).
///
/// Judged from the code's tokens: comments, string literals (raw, byte and C
/// strings included) and character literals are skipped, and the
/// declaration may be spread over any whitespace. So `fn main ()`, and
/// `fn main` with its `(` on the next line, are programs, while a body whose
/// comment says `// call this from fn main()` or whose string holds
/// `"fn main("` is still a body. The test used to be
/// `code.contains("fn main(")`, which got all four of those wrong. Only a
/// declaration outside any braces counts: a `main` nested in a body is that
/// body's helper, not its entry point.
fn declares_main(code: &str) -> bool {
    rust_tokens(code).windows(3).any(|w| {
        matches!(
            w,
            [
                (0, Token::Ident("fn")),
                (_, Token::Ident("main")),
                (_, Token::Punct('('))
            ]
        )
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Ident(&'a str),
    Punct(char),
    /// A string, character or numeric literal, or a lifetime: anything that
    /// cannot be part of `fn main(`.
    Other,
}

/// A rough Rust tokenizer, just enough to tell code from comments and
/// literals. Each token carries the brace depth it starts at.
fn rust_tokens(code: &str) -> Vec<(usize, Token<'_>)> {
    fn ident_start(c: u8) -> bool {
        c == b'_' || c.is_ascii_alphabetic() || c >= 0x80
    }
    fn ident_continue(c: u8) -> bool {
        c == b'_' || c.is_ascii_alphanumeric() || c >= 0x80
    }
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i..].starts_with(b"/*") {
            // Block comments nest.
            let mut level = 0usize;
            while i < b.len() {
                if b[i..].starts_with(b"/*") {
                    level += 1;
                    i += 2;
                } else if b[i..].starts_with(b"*/") {
                    level -= 1;
                    i += 2;
                    if level == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if let Some(end) = raw_string_end(b, i) {
            out.push((depth, Token::Other));
            i = end;
        } else if c == b'"' || (matches!(c, b'b' | b'c') && b.get(i + 1) == Some(&b'"')) {
            let mut j = if c == b'"' { i + 1 } else { i + 2 };
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            out.push((depth, Token::Other));
            i = (j + 1).min(b.len());
        } else if c == b'\'' || (c == b'b' && b.get(i + 1) == Some(&b'\'')) {
            let quote = if c == b'\'' { i } else { i + 1 };
            i = match char_literal_end(code, quote) {
                Some(end) => end,
                // A lifetime or a label: the quote and its name.
                None => {
                    let mut j = quote + 1;
                    while j < b.len() && ident_continue(b[j]) {
                        j += 1;
                    }
                    j
                }
            };
            out.push((depth, Token::Other));
        } else if c.is_ascii_digit() {
            while i < b.len() && (ident_continue(b[i]) || b[i] == b'.') {
                i += 1;
            }
            out.push((depth, Token::Other));
        } else if ident_start(c) {
            // `r#name` is the raw identifier `name`.
            let start =
                if b[i..].starts_with(b"r#") && b.get(i + 2).is_some_and(|n| ident_start(*n)) {
                    i + 2
                } else {
                    i
                };
            let mut j = start;
            while j < b.len() && ident_continue(b[j]) {
                j += 1;
            }
            out.push((depth, Token::Ident(&code[start..j])));
            i = j;
        } else {
            if c == b'}' {
                depth = depth.saturating_sub(1);
            }
            out.push((depth, Token::Punct(c as char)));
            if c == b'{' {
                depth += 1;
            }
            i += 1;
        }
    }
    out
}

/// The end of a raw string literal (`r"…"`, `r#"…"#`, `br"…"`, `cr"…"`)
/// starting at `i`, or `None` if none starts there.
fn raw_string_end(b: &[u8], i: usize) -> Option<usize> {
    let mut j = i;
    if matches!(b.get(j), Some(b'b' | b'c')) {
        j += 1;
    }
    if b.get(j) != Some(&b'r') {
        return None;
    }
    j += 1;
    let hashes = b[j..].iter().take_while(|c| **c == b'#').count();
    j += hashes;
    if b.get(j) != Some(&b'"') {
        return None;
    }
    let close: Vec<u8> = std::iter::once(b'"')
        .chain(std::iter::repeat_n(b'#', hashes))
        .collect();
    let body = j + 1;
    Some(
        b[body..]
            .windows(close.len())
            .position(|w| w == close.as_slice())
            .map_or(b.len(), |p| body + p + close.len()),
    )
}

/// The end of a character literal whose opening quote is at `quote`, or
/// `None` when the quote opens a lifetime or a label instead.
fn char_literal_end(code: &str, quote: usize) -> Option<usize> {
    let rest = &code[quote + 1..];
    let first = rest.chars().next()?;
    if first == '\\' {
        // An escape: skip the escaped character, then find the closing quote
        // (`'\''`, `'\\'`, `'\n'`, `'\u{1F600}'`).
        let escaped = rest[1..].chars().next()?;
        let after = 1 + escaped.len_utf8();
        let close = rest[after..].find('\'')?;
        return Some(quote + 1 + after + close + 1);
    }
    let after = first.len_utf8();
    rest[after..]
        .starts_with('\'')
        .then_some(quote + 1 + after + 1)
}

fn rustc() -> String {
    std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string())
}

fn compile(source: &Path, lib: &LibraryBuild) -> (bool, String) {
    let mut cmd = Command::new(rustc());
    cmd.arg("--edition")
        .arg("2024")
        .arg("--emit=metadata")
        .arg("--crate-type")
        .arg("lib")
        .arg("--extern")
        .arg(format!("unified_archive={}", lib.metadata.display()));
    for dir in &lib.dependency_dirs {
        cmd.arg("-L").arg(format!("dependency={}", dir.display()));
    }
    let out = cmd
        .arg("-o")
        .arg(source.with_extension("meta"))
        .arg(source)
        .output();
    match out {
        Ok(o) => (
            o.status.success(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (false, format!("could not run {}: {e}", rustc())),
    }
}

/// Every feature `Cargo.toml` declares, with whether this test binary was
/// compiled with it.
///
/// Cargo compiles a package's integration tests with the package's own
/// features as `cfg(feature = "...")`, so the enabled entries are the
/// feature set of the library under test in this run. [`build_library`]
/// builds the library with exactly that set, and
/// [`feature_table_matches_cargo_toml`] keeps the table complete.
const FEATURES: &[(&str, bool)] = &[
    ("default", cfg!(feature = "default")),
    ("read", cfg!(feature = "read")),
    ("integrity", cfg!(feature = "integrity")),
    ("create", cfg!(feature = "create")),
    ("modify", cfg!(feature = "modify")),
    ("full", cfg!(feature = "full")),
    ("zip-read", cfg!(feature = "zip-read")),
    ("zip-write", cfg!(feature = "zip-write")),
    ("rar-support", cfg!(feature = "rar-support")),
    ("sevenzip", cfg!(feature = "sevenzip")),
    ("zip-crypto", cfg!(feature = "zip-crypto")),
    ("libarchive", cfg!(feature = "libarchive")),
    ("sfx", cfg!(feature = "sfx")),
    ("external-rar-create", cfg!(feature = "external-rar-create")),
    ("v2-api", cfg!(feature = "v2-api")),
];

fn enabled_features() -> BTreeSet<String> {
    FEATURES
        .iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name.to_string())
        .collect()
}

/// The library build the snippets are type-checked against.
#[derive(Debug, Clone)]
struct LibraryBuild {
    /// `libunified_archive-<hash>.rmeta`: the metadata cargo reported for
    /// this build, hash-named per feature set and profile.
    metadata: PathBuf,
    /// Where the library's dependencies were built, from the same report:
    /// one `deps/` directory in cargo's older layout, one directory per
    /// dependency in the newer one.
    dependency_dirs: BTreeSet<PathBuf>,
    /// The features cargo reported building it with.
    features: BTreeSet<String>,
}

/// The library build for this process, built once and shared by both
/// compiled tests. Panics with the reason if it could not be established.
fn library_build() -> &'static LibraryBuild {
    static BUILD: OnceLock<Result<LibraryBuild, String>> = OnceLock::new();
    BUILD
        .get_or_init(build_library)
        .as_ref()
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Builds the library with this test binary's features, and returns the
/// artifact cargo reports for that build (R0003-0017).
///
/// The profile follows `cfg(debug_assertions)`, the one profile setting that
/// can change what the library exposes: the dev profile when this binary has
/// debug assertions, the release profile when it does not.
///
/// Three checks bind the artifact to the code under test:
///
/// * the features cargo reports must equal this binary's ([`check_features`]);
/// * the metadata must name this checkout's `src/lib.rs` ([`check_origin`]).
///   Cargo keys its freshness on modification times, and two checkouts of
///   this crate share artifact names in one target directory, so cargo can
///   report another checkout's build of the library as fresh here;
/// * as before, the metadata must be no older than any library input
///   ([`newest_library_input`]).
fn build_library() -> Result<LibraryBuild, String> {
    let root = repo_root();
    let manifest = root.join("Cargo.toml");
    let expected = enabled_features();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(&cargo);
    cmd.current_dir(&root)
        .args([
            "build",
            "--lib",
            "--message-format=json-render-diagnostics",
            "--no-default-features",
        ])
        .arg("--manifest-path")
        .arg(&manifest);
    if !expected.is_empty() {
        let list: Vec<&str> = expected.iter().map(String::as_str).collect();
        cmd.arg("--features").arg(list.join(","));
    }
    if !cfg!(debug_assertions) {
        cmd.arg("--release");
    }
    if std::env::var_os("CARGO_BUILD_JOBS").is_none() {
        cmd.arg("--jobs").arg("1");
    }
    let out = cmd
        .output()
        .map_err(|e| format!("could not run {}: {e}", cargo.to_string_lossy()))?;
    if !out.status.success() {
        return Err(format!(
            "`cargo build --lib` for the snippet lane failed ({}):\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let stdout = String::from_utf8(out.stdout)
        .map_err(|e| format!("`cargo build` wrote a report that is not UTF-8: {e}"))?;
    let artifact = library_artifact(&stdout, &manifest)?;
    check_features(&artifact.features, &expected)?;
    let metadata = artifact.metadata()?;
    let bytes = fs::read(&metadata).map_err(|e| {
        format!(
            "cannot read the library metadata {}: {e}",
            metadata.display()
        )
    })?;
    check_origin(&bytes, &root.join("src").join("lib.rs"))?;
    let built = fs::metadata(&metadata)
        .and_then(|m| m.modified())
        .map_err(|e| {
            format!(
                "cannot read the modification time of {}: {e}",
                metadata.display()
            )
        })?;
    if let Some((changed, path)) = newest_library_input()?
        && changed > built
    {
        return Err(format!(
            "{} is older than {}, which is not something cargo should have reported fresh; \
             the lane will not type-check the manual against it",
            metadata.display(),
            path.display()
        ));
    }
    let mut dependency_dirs = artifact.dependency_dirs;
    if let Some(dir) = metadata.parent() {
        dependency_dirs.insert(dir.to_path_buf());
    }
    Ok(LibraryBuild {
        metadata,
        dependency_dirs,
        features: artifact.features,
    })
}

/// The library's entry in a `cargo build --message-format=json` report,
/// with the directories the report names for its dependencies.
#[derive(Debug)]
struct Artifact {
    features: BTreeSet<String>,
    filenames: Vec<PathBuf>,
    /// The directory of every other library artifact in the report.
    dependency_dirs: BTreeSet<PathBuf>,
}

impl Artifact {
    /// The `.rmeta` file cargo named. It carries the build's hash in its
    /// name, where the `.rlib` cargo names is the plain-named copy in the
    /// profile directory that every feature set and checkout overwrites.
    fn metadata(&self) -> Result<PathBuf, String> {
        self.filenames
            .iter()
            .find(|f| f.extension().is_some_and(|x| x == "rmeta"))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "cargo named no .rmeta file for the library: {:?}",
                    self.filenames
                )
            })
    }
}

/// Finds the one `compiler-artifact` report for this package's library, and
/// the directories of the library artifacts it was built against.
fn library_artifact(report: &str, manifest: &Path) -> Result<Artifact, String> {
    let mut found = Vec::new();
    let mut dependency_dirs = BTreeSet::new();
    for (n, line) in report.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let msg =
            parse_json(line).map_err(|e| format!("cargo report line {}: {e}: {line}", n + 1))?;
        if msg.get("reason").and_then(Json::as_str) != Some("compiler-artifact") {
            continue;
        }
        let at = n + 1;
        let target = msg
            .get("target")
            .ok_or_else(|| format!("cargo report line {at}: an artifact with no `target`"))?;
        let name = target
            .get("name")
            .and_then(Json::as_str)
            .ok_or_else(|| format!("cargo report line {at}: an artifact with no `target.name`"))?;
        let kinds = target
            .get("kind")
            .and_then(Json::as_array)
            .ok_or_else(|| format!("cargo report line {at}: an artifact with no `target.kind`"))?;
        let is_lib = |accepted: &[&str]| {
            kinds
                .iter()
                .any(|k| k.as_str().is_some_and(|k| accepted.contains(&k)))
        };
        if name == "unified_archive" && is_lib(&["lib", "rlib"]) {
            found.push((at, msg));
        } else if is_lib(&["lib", "rlib", "dylib", "proc-macro"]) {
            let files = msg
                .get("filenames")
                .and_then(Json::as_array)
                .ok_or_else(|| {
                    format!("cargo report line {at}: an artifact with no `filenames`")
                })?;
            for file in files {
                let file = file.as_str().ok_or_else(|| {
                    format!("cargo report line {at}: `filenames` holds a non-string")
                })?;
                if let Some(dir) = Path::new(file).parent() {
                    dependency_dirs.insert(dir.to_path_buf());
                }
            }
        }
    }
    let [(line, msg)] = found.as_slice() else {
        return Err(format!(
            "cargo reported {} artifact(s) for the unified_archive library, expected exactly \
             one",
            found.len()
        ));
    };
    let strings = |key: &str| -> Result<Vec<String>, String> {
        msg.get(key)
            .and_then(Json::as_array)
            .ok_or_else(|| format!("cargo report line {line}: no `{key}` array"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("cargo report line {line}: `{key}` holds a non-string"))
            })
            .collect()
    };
    let reported = msg
        .get("manifest_path")
        .and_then(Json::as_str)
        .ok_or_else(|| format!("cargo report line {line}: no `manifest_path`"))?;
    let same = Path::new(reported) == manifest
        || matches!(
            (fs::canonicalize(reported), fs::canonicalize(manifest)),
            (Ok(a), Ok(b)) if a == b
        );
    if !same {
        return Err(format!(
            "cargo built unified_archive from {reported}, not from {}",
            manifest.display()
        ));
    }
    Ok(Artifact {
        features: strings("features")?.into_iter().collect(),
        filenames: strings("filenames")?
            .into_iter()
            .map(PathBuf::from)
            .collect(),
        dependency_dirs,
    })
}

/// The library must be built with exactly the features this binary has.
fn check_features(built: &BTreeSet<String>, expected: &BTreeSet<String>) -> Result<(), String> {
    if built == expected {
        return Ok(());
    }
    Err(format!(
        "cargo built the library with features {built:?}, but this test binary has {expected:?} \
         (missing {:?}, extra {:?}); the manual would be type-checked against a different crate \
         from the one under test",
        expected.difference(built).collect::<Vec<_>>(),
        built.difference(expected).collect::<Vec<_>>()
    ))
}

/// The library's metadata must have been compiled from this checkout.
///
/// rustc records the absolute path of each source file it compiled in the
/// crate metadata, for the diagnostics of crates that use it, so a build of
/// this crate from another checkout names that checkout's `src/lib.rs`.
fn check_origin(metadata: &[u8], lib_rs: &Path) -> Result<(), String> {
    let ours = lib_rs.to_string_lossy();
    if names_whole_path(metadata, ours.as_bytes()) {
        return Ok(());
    }
    let named = lib_rs_paths(metadata);
    Err(format!(
        "the library metadata was not compiled from this checkout: it does not name {ours}{}. \
         Another checkout of this crate shares the target directory, and cargo decides \
         freshness from modification times, so it can report that checkout's build fresh here. \
         Touch a file under src/ and run the lane again.",
        if named.is_empty() {
            String::new()
        } else {
            format!(" (it names {})", named.join(", "))
        }
    ))
}

/// Whether `path` occurs in `metadata` as a whole string, not as the tail of
/// a longer path.
///
/// rustc stores a string as its LEB128 length and then its bytes, so a whole
/// occurrence is preceded by its own length, or at least not by a byte that
/// could continue a path. Anything else is the tail of a longer path: a
/// checkout whose directory merely ends with this one's.
fn names_whole_path(metadata: &[u8], path: &[u8]) -> bool {
    let mut length = Vec::new();
    let mut n = path.len();
    loop {
        let byte = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            length.push(byte);
            break;
        }
        length.push(byte | 0x80);
    }
    occurrences(metadata, path).any(|at| {
        let before = &metadata[..at];
        before.ends_with(&length) || before.last().is_none_or(|b| !path_byte(*b))
    })
}

/// A byte that can appear inside a path: printable ASCII, or part of a UTF-8
/// sequence.
fn path_byte(b: u8) -> bool {
    b == b' ' || b.is_ascii_graphic() || ((0x80..=0xF4).contains(&b) && b != 0xC0 && b != 0xC1)
}

fn occurrences<'a>(haystack: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    let last = haystack.len().saturating_sub(needle.len());
    (0..=last).filter(move |&at| !needle.is_empty() && haystack[at..].starts_with(needle))
}

/// The `…/src/lib.rs` paths named in `metadata`, for the error message.
fn lib_rs_paths(metadata: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for suffix in [&b"/src/lib.rs"[..], &b"\\src\\lib.rs"[..]] {
        for at in occurrences(metadata, suffix) {
            let start = metadata[..at]
                .iter()
                .rposition(|b| !path_byte(*b))
                .map_or(0, |p| p + 1);
            let run = &metadata[start..at + suffix.len()];
            // Skip the length byte(s) in front of the path.
            let path_start = (0..run.len())
                .find(|&i| {
                    run[i] == b'/'
                        || (run[i].is_ascii_alphabetic() && run.get(i + 1) == Some(&b':'))
                })
                .unwrap_or(0);
            let path = String::from_utf8_lossy(&run[path_start..]).into_owned();
            if !out.contains(&path) && out.len() < 3 {
                out.push(path);
            }
        }
    }
    out
}

/// The most recently modified file among the library's own build inputs:
/// everything under `src/`, plus `Cargo.toml` and, when present, `build.rs`
/// and `Cargo.lock`.
///
/// Fails closed (R0003-0018): a directory that cannot be listed, an entry
/// that cannot be read, and metadata that cannot be read (a dangling symlink
/// included) are errors naming the path and the OS error. The walk used to
/// skip all three, so an input it could not read could never be the newest,
/// and when `src/` itself could not be listed the freshness check was
/// skipped outright. `Ok(None)` now means the walk completed and found
/// nothing.
fn newest_library_input() -> Result<Option<(SystemTime, PathBuf)>, String> {
    let root = repo_root();
    newest_input(
        &[root.join("src")],
        &[
            (root.join("Cargo.toml"), true),
            // A crate need not have a build script, and a library crate need
            // not track a lockfile. An absent file has no time to compare;
            // any other failure to read one is an error.
            (root.join("build.rs"), false),
            (root.join("Cargo.lock"), false),
        ],
    )
}

/// The newest file under `dirs` and among `files`, each given with whether it
/// must exist. Symlinks are followed, as cargo and rustc follow them, and a
/// directory reached twice is walked once.
fn newest_input(
    dirs: &[PathBuf],
    files: &[(PathBuf, bool)],
) -> Result<Option<(SystemTime, PathBuf)>, String> {
    type Newest = Option<(SystemTime, PathBuf)>;
    fn consider(newest: &mut Newest, path: &Path, meta: &fs::Metadata) -> Result<(), String> {
        let modified = meta.modified().map_err(|e| {
            format!(
                "cannot read the modification time of {}: {e}",
                path.display()
            )
        })?;
        if newest.as_ref().is_none_or(|(t, _)| modified > *t) {
            *newest = Some((modified, path.to_path_buf()));
        }
        Ok(())
    }
    fn walk(dir: &Path, newest: &mut Newest, seen: &mut BTreeSet<PathBuf>) -> Result<(), String> {
        let canonical =
            fs::canonicalize(dir).map_err(|e| format!("cannot resolve {}: {e}", dir.display()))?;
        if !seen.insert(canonical) {
            return Ok(());
        }
        let entries =
            fs::read_dir(dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|e| format!("cannot read an entry of {}: {e}", dir.display()))?;
            let path = entry.path();
            let meta = fs::metadata(&path)
                .map_err(|e| format!("cannot read the metadata of {}: {e}", path.display()))?;
            if meta.is_dir() {
                walk(&path, newest, seen)?;
            } else {
                consider(newest, &path, &meta)?;
            }
        }
        Ok(())
    }
    let mut newest = None;
    let mut seen = BTreeSet::new();
    for dir in dirs {
        walk(dir, &mut newest, &mut seen)?;
    }
    for (path, required) in files {
        match fs::metadata(path) {
            Ok(meta) => consider(&mut newest, path, &meta)?,
            Err(e) if !required && e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!(
                    "cannot read the metadata of {}: {e}",
                    path.display()
                ));
            }
        }
    }
    Ok(newest)
}

fn prepare() -> (&'static LibraryBuild, PathBuf) {
    let lib = library_build();
    let dir = common::temp_test_dir().join("manual-snippets");
    fs::create_dir_all(&dir)
        .unwrap_or_else(|e| panic!("cannot create the scratch directory {}: {e}", dir.display()));
    (lib, dir)
}

// ---------------------------------------------------------------------------
// A small JSON reader for cargo's `--message-format=json` report. The crate
// carries no JSON dependency, and the report is one object per line.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    /// Kept as written; nothing here does arithmetic on a number.
    Number(String),
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }
}

fn parse_json(text: &str) -> Result<Json, String> {
    let mut p = JsonReader { text, at: 0 };
    let value = p.value()?;
    p.skip_space();
    if p.at != text.len() {
        return Err(format!("unexpected text after the value at byte {}", p.at));
    }
    Ok(value)
}

struct JsonReader<'a> {
    text: &'a str,
    at: usize,
}

impl JsonReader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }
    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        self.skip_space();
        if self.peek() == Some(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected `{}` at byte {}", c as char, self.at))
        }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.skip_space();
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => self.string().map(Json::Str),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                while matches!(
                    self.peek(),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                Ok(Json::Number(self.text[start..self.at].to_string()))
            }
            Some(c) => Err(format!("unexpected `{}` at byte {}", c as char, self.at)),
            None => Err("unexpected end of input".to_string()),
        }
    }
    fn word(&mut self, word: &str, value: Json) -> Result<Json, String> {
        if self.text[self.at..].starts_with(word) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(format!("unexpected text at byte {}", self.at))
        }
    }
    fn object(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut fields = Vec::new();
        self.skip_space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Json::Object(fields));
        }
        loop {
            self.skip_space();
            if self.peek() != Some(b'"') {
                return Err(format!("expected a key at byte {}", self.at));
            }
            let key = self.string()?;
            self.expect(b':')?;
            fields.push((key, self.value()?));
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Json::Object(fields));
                }
                _ => return Err(format!("expected `,` or `}}` at byte {}", self.at)),
            }
        }
    }
    fn array(&mut self) -> Result<Json, String> {
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(format!("expected `,` or `]` at byte {}", self.at)),
            }
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self
            .text
            .get(self.at..self.at + 4)
            .ok_or_else(|| format!("a short \\u escape at byte {}", self.at))?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("a bad \\u escape at byte {}", self.at));
        }
        let value = u32::from_str_radix(digits, 16)
            .map_err(|e| format!("a bad \\u escape at byte {}: {e}", self.at))?;
        self.at += 4;
        Ok(value)
    }
    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        loop {
            let start = self.at;
            while let Some(c) = self.peek() {
                if c == b'"' || c == b'\\' {
                    break;
                }
                if c < 0x20 {
                    return Err(format!(
                        "a control character in a string at byte {}",
                        self.at
                    ));
                }
                self.at += 1;
            }
            // `"` and `\` are ASCII, so `start..at` falls on char boundaries.
            out.push_str(&self.text[start..self.at]);
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    let escape = self.text.as_bytes().get(self.at + 1).copied();
                    self.at += 2;
                    match escape {
                        Some(b'"') => out.push('"'),
                        Some(b'\\') => out.push('\\'),
                        Some(b'/') => out.push('/'),
                        Some(b'b') => out.push('\u{8}'),
                        Some(b'f') => out.push('\u{c}'),
                        Some(b'n') => out.push('\n'),
                        Some(b'r') => out.push('\r'),
                        Some(b't') => out.push('\t'),
                        Some(b'u') => {
                            let high = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&high) {
                                if !self.text[self.at..].starts_with("\\u") {
                                    return Err(format!(
                                        "an unpaired surrogate at byte {}",
                                        self.at
                                    ));
                                }
                                self.at += 2;
                                let low = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&low) {
                                    return Err(format!(
                                        "an unpaired surrogate at byte {}",
                                        self.at
                                    ));
                                }
                                0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
                            } else {
                                high
                            };
                            out.push(char::from_u32(code).ok_or_else(|| {
                                format!("an invalid \\u escape before byte {}", self.at)
                            })?);
                        }
                        _ => return Err(format!("a bad escape at byte {}", self.at - 1)),
                    }
                }
                _ => return Err("an unterminated string".to_string()),
            }
        }
    }
}

/// Compiles the control fixture and asserts `rustc` rejects it for the
/// expected reason.
///
/// A free function rather than a test body so [`checked_snippets_type_check`]
/// can run it too. Both callers are `#[ignore]`d, so a control that lived only
/// in its own test could be filtered out of the very run it is meant to guard.
fn positive_control(lib: &LibraryBuild, scratch: &Path) {
    let c = control_fixture();
    assert_control_shape(&c);

    let path = scratch.join("control.rs");
    fs::write(&path, wrap(0, &c.checked[0])).expect("cannot write the control snippet");
    let (ok, err) = compile(&path, lib);
    assert!(
        !ok,
        "the deliberately broken fixture compiled cleanly, so this lane is a no-op"
    );
    assert!(
        err.contains("E0282") || err.contains("type annotations"),
        "the control failed for the wrong reason:\n{err}"
    );
}

#[test]
#[ignore = "starts `cargo build` for the library and then `rustc`; the release gate's \
            `manual-snippets` lane runs it as `cargo build && cargo test --test manual_snippets \
            -- --ignored --test-threads=2`"]
fn checked_snippets_type_check() {
    let (lib, scratch) = prepare();
    // Prove the compile step can still go red before believing anything it
    // says below. The control reads a repo fixture, not the bundle, so it
    // runs even in a checkout that has no `manual/`.
    positive_control(lib, &scratch);

    require_bundle();
    let pages = concept_pages();
    let c = collect(&pages);
    assert_collection_floors(&c);
    let snippets = &c.checked;
    eprintln!(
        "snippet lane: {} checked block(s), {} declared fragment(s), {} allowlisted \
         unmarked fragment(s)",
        snippets.len(),
        c.declared_fragments,
        c.allowlisted
    );

    let mut batch = String::from(
        "// Generated by tests/manual_snippets.rs. Do not edit.\n\
         #![allow(unused, dead_code, unused_imports, unused_variables)]\n",
    );
    // Remember which batch line each snippet occupies, so a failure reported
    // against the generated file can be attributed back to its page.
    let mut spans: Vec<(usize, usize, usize)> = Vec::new(); // (start, end, index)
    for (i, s) in snippets.iter().enumerate() {
        let start = batch.lines().count() + 1;
        batch.push_str(&wrap(i, s));
        spans.push((start, batch.lines().count(), i));
    }
    let batch_path = scratch.join("batch.rs");
    fs::write(&batch_path, &batch).expect("cannot write the batched snippet crate");

    let (ok, err) = compile(&batch_path, lib);
    if ok {
        return;
    }

    // Attribute the batch's diagnostics back to pages by mapping the
    // generated file's line numbers through `spans`.
    //
    // Deliberately *not* a per-snippet re-run: one `rustc --emit=metadata`
    // over the batch takes seconds, while 130 individual invocations against
    // the same `-L dependency` directory take tens of minutes on this tree,
    // which is long enough that nobody would ever run the lane.
    let needle = format!("{}:", batch_path.display());
    let mut hits: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut unattributed: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    for line in err.lines() {
        if line.starts_with("error") || line.starts_with("warning") {
            current = Some(line.to_string());
            continue;
        }
        let Some(pos) = line.find(&needle) else {
            continue;
        };
        let rest = &line[pos + needle.len()..];
        let lineno: usize = rest
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let msg = current.clone().unwrap_or_else(|| line.trim().to_string());
        match spans.iter().find(|(a, b, _)| lineno >= *a && lineno <= *b) {
            Some((_, _, idx)) => hits.entry(*idx).or_default().push(msg),
            None => unattributed.push(msg),
        }
    }

    let mut failures = Vec::new();
    for (idx, msgs) in &hits {
        let s = &snippets[*idx];
        let mut seen = BTreeSet::new();
        let mut lines = Vec::new();
        for m in msgs {
            if seen.insert(m.clone()) {
                lines.push(format!("  {m}"));
            }
        }
        failures.push(format!(
            "\n{}  (body line {})\n{}",
            s.page,
            s.body_line,
            lines.join("\n")
        ));
    }
    if failures.is_empty() {
        // Could not map anything; hand back the raw diagnostics rather than
        // claiming success.
        failures.push(format!(
            "\nunattributed rustc output (generated crate: {}):\n{}",
            batch_path.display(),
            err.lines()
                .take(60)
                .map(|l| format!("  {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    panic!(
        "{n} manual snippet(s) do not type-check against the built crate.\n\
         Enabled features matter: the library was built with {p:?}, this test binary's \
         features, so a snippet needing a feature outside that set will fail here.\n\
         Mark a block `rust,fragment` if it is deliberately incomplete.\n\
         Unattributed diagnostics: {u}\n{b}",
        n = failures.len(),
        p = lib.features,
        u = unattributed.len(),
        b = failures.join("")
    );
}

#[test]
#[ignore = "starts `cargo build` for the library and then `rustc`; the release gate's \
            `manual-snippets` lane runs it as `cargo build && cargo test --test manual_snippets \
            -- --ignored --test-threads=2`"]
fn broken_snippet_fixture_is_rejected() {
    // The positive control, as its own named test so a failure here reads as
    // "the control is broken" rather than "a manual snippet is broken".
    // [`checked_snippets_type_check`] runs the same body, so the guarantee
    // does not depend on anyone selecting this test.
    let (lib, scratch) = prepare();
    positive_control(lib, &scratch);
}

/// Never `#[ignore]`d: it only parses fences and never starts a compiler, so
/// the reason the other three are ignored does not apply to it. It is also the
/// invariant that makes [`FRAGMENT_ALLOWLIST`] accountable — every fence is
/// either compiled or named in the allowlist, with no third bucket to hide in.
#[test]
fn fragment_blocks_are_not_compiled() {
    require_bundle();
    let pages = concept_pages();
    let c = collect(&pages);
    let snippets = &c.checked;
    let rust_fences = pages
        .iter()
        .flat_map(|p| fences(&p.canonical_body))
        .filter(|f| f.info == "rust")
        .count();
    assert_eq!(
        snippets.len() + c.allowlisted,
        rust_fences,
        "every `rust` fence must be either compiled or explicitly allowlisted"
    );
    assert_eq!(
        pages
            .iter()
            .flat_map(|p| fences(&p.canonical_body))
            .filter(|f| f.info == "rust,fragment")
            .count(),
        c.declared_fragments,
        "no declared fragment may reach the compiler"
    );
    for s in snippets {
        assert!(
            !s.code.is_empty(),
            "{}:{} produced an empty block",
            s.page,
            s.body_line
        );
    }
}

#[test]
fn fragment_allowlist_is_not_stale() {
    require_bundle();
    let allow = load_allowlist();
    assert!(
        allow.len() <= MAX_UNMARKED_FRAGMENTS,
        "{} allowlisted fragments is past MAX_UNMARKED_FRAGMENTS ({MAX_UNMARKED_FRAGMENTS})",
        allow.len()
    );
    let root = repo_root();
    for (page, _) in &allow {
        assert!(
            root.join(page).is_file(),
            "{FRAGMENT_ALLOWLIST}: page {page} does not exist"
        );
    }
    let c = collect(&concept_pages());
    let stale: Vec<String> = allow
        .iter()
        .enumerate()
        .filter(|(i, _)| !c.used.contains(i))
        .map(|(_, (p, l))| format!("{p} :: {l}"))
        .collect();
    assert!(
        stale.is_empty(),
        "stale entries in {FRAGMENT_ALLOWLIST} — the block was marked `rust,fragment` in \
         the page (good) or its first line changed; delete them:\n  {}",
        stale.join("\n  ")
    );
}

/// The default run's vacuity guard.
///
/// Not `#[ignore]`d, and it starts no compiler: it answers "is there still a
/// lane here at all?", which is the question a `!is_empty()` check only
/// pretended to answer. The compiled lane asserts the same floors, so the two
/// runs cannot disagree about how much work the bundle is carrying.
#[test]
fn collection_is_not_vacuous() {
    require_bundle();
    assert_collection_floors(&collect(&concept_pages()));
}

/// Keeps the positive control armed without paying for a compiler.
///
/// [`positive_control`] is `#[ignore]`d along with everything else that shells
/// out to `rustc`, so in a default run nothing would otherwise notice that
/// `BROKEN_FIXTURE` had lost its broken block, been emptied, or been
/// allowlisted away — and the next `--ignored` run would then be checking a
/// control that could no longer fail.
#[test]
fn control_fixture_shape_is_intact() {
    assert_control_shape(&control_fixture());
}

#[test]
fn declares_main_reads_tokens_not_text() {
    // R0003-0081: `contains("fn main(")` decided the wrapping, so a comment
    // or a string decided it too, and legal spacing escaped it.
    let bodies = [
        "// call this from inside fn main()\nlet archive = open()?;",
        "/// Docs that mention fn main(\nlet x = 1;",
        "/* outer /* fn main() */ still a comment: fn main() */\nlet x = 1;",
        "let s = \"fn main() {}\";",
        "let s = \"escaped \\\" fn main()\";",
        "let s = r#\"fn main() { \"quoted\" }\"#;",
        "let b = br\"fn main()\";",
        "let c = '\"'; let s = \"fn main(\";",
        "fn main_loop() {}\nmain_loop();",
        "fn helper() {\n    fn main() {}\n}\nhelper();",
        "let f = |x: &str| x.len();",
    ];
    for code in bodies {
        assert!(!declares_main(code), "a body, not a program: {code:?}");
    }
    let programs = [
        "fn main() {}",
        "fn main () {}",
        "fn  main() {}",
        "fn main\n() {}",
        "fn /* odd */ main() {}",
        "use std::error::Error;\n\nfn main() -> Result<(), Box<dyn Error>> {\n    Ok(())\n}",
        "#[tokio::main]\nasync fn main() {}",
        "pub fn main() {}",
        "fn helper<'a>(s: &'a str) -> &'a str { s }\nfn main() { let c = '\\''; }",
        "// a comment first\nfn main() { let s = \"}\"; }",
        "let c = 'x';\nfn main() {}",
    ];
    for code in programs {
        assert!(declares_main(code), "a program: {code:?}");
    }
    // The wrapper follows the classification.
    let wrapped = wrap(
        0,
        &Snippet {
            page: "manual/x.md".to_string(),
            body_line: 1,
            code: bodies[0].to_string(),
        },
    );
    assert!(wrapped.contains("fn _snippet()"), "{wrapped}");
    let wrapped = wrap(
        0,
        &Snippet {
            page: "manual/x.md".to_string(),
            body_line: 1,
            code: programs[3].to_string(),
        },
    );
    assert!(!wrapped.contains("fn _snippet()"), "{wrapped}");
}

/// Restores a path's permission bits when dropped, so a fixture made
/// unreadable can still be cleaned up when an assertion fails.
#[cfg(unix)]
struct ModeGuard {
    path: PathBuf,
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
fn freshness_walk_fails_on_unreadable_inputs() {
    // R0003-0018: the walk skipped a directory it could not list, an entry
    // it could not read and metadata it could not read, so an unreadable
    // input could never be the newest one.
    let scratch = common::temp_test_dir();
    let src = scratch.join("src");
    fs::create_dir_all(src.join("nested")).unwrap();
    fs::write(src.join("lib.rs"), "").unwrap();
    fs::write(src.join("nested/inner.rs"), "").unwrap();
    let manifest = scratch.join("Cargo.toml");
    fs::write(&manifest, "").unwrap();
    let files = [(manifest.clone(), true), (scratch.join("build.rs"), false)];

    // A complete walk names one of the files it saw, and an absent optional
    // file is not an input.
    let (_, newest) = newest_input(std::slice::from_ref(&src), &files)
        .unwrap()
        .expect("the walk saw three files");
    assert!(
        [
            src.join("lib.rs"),
            src.join("nested/inner.rs"),
            manifest.clone()
        ]
        .contains(&newest),
        "{}",
        newest.display()
    );
    // `None` only after a complete walk that found nothing.
    let empty = scratch.join("empty");
    fs::create_dir_all(&empty).unwrap();
    assert_eq!(newest_input(&[empty], &[]), Ok(None));
    // A required file that is missing is an error naming it.
    let missing = scratch.join("Missing.toml");
    let err = newest_input(std::slice::from_ref(&src), &[(missing.clone(), true)]).unwrap_err();
    assert!(
        err.contains(&missing.display().to_string()) && err.contains("os error"),
        "{err}"
    );
    // So is a directory to walk that is not there.
    let err = newest_input(&[scratch.join("no-such-src")], &[]).unwrap_err();
    assert!(
        err.contains("no-such-src") && err.contains("os error"),
        "{err}"
    );

    #[cfg(unix)]
    {
        // A dangling symlink.
        let link = src.join("dangling.rs");
        std::os::unix::fs::symlink(scratch.join("nowhere.rs"), &link).unwrap();
        let err = newest_input(std::slice::from_ref(&src), &files).unwrap_err();
        assert!(
            err.contains(&link.display().to_string()) && err.contains("os error"),
            "{err}"
        );
        fs::remove_file(&link).unwrap();

        // A directory that cannot be listed.
        let locked = src.join("locked");
        fs::create_dir_all(&locked).unwrap();
        fs::write(locked.join("hidden.rs"), "").unwrap();
        {
            let _restore = ModeGuard::set(&locked, 0o000);
            if fs::read_dir(&locked).is_ok() {
                eprintln!(
                    "skipped the unreadable-directory case: this user can list a mode-000 \
                     directory (running as root?)"
                );
            } else {
                let err = newest_input(std::slice::from_ref(&src), &files).unwrap_err();
                assert!(
                    err.contains(&locked.display().to_string()) && err.contains("os error"),
                    "{err}"
                );
            }
        }
    }
    common::cleanup(&scratch);
}

#[test]
fn foreign_library_builds_are_refused() {
    // R0003-0017. Metadata compiled from this checkout names its
    // `src/lib.rs` as a whole string: rustc writes the LEB128 length, then
    // the path, then a terminator.
    let lib_rs = repo_root().join("src").join("lib.rs");
    let ours = lib_rs.to_string_lossy().into_owned();
    let entry = |path: &str| -> Vec<u8> {
        let mut v = b"rmeta\x00prev-string\xc1".to_vec();
        // The length as rustc writes it: unsigned LEB128.
        let mut n = path.len();
        loop {
            let byte = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                v.push(byte);
                break;
            }
            v.push(byte | 0x80);
        }
        v.extend_from_slice(path.as_bytes());
        v.extend_from_slice(b"\xc1\x00tail");
        v
    };
    assert_eq!(check_origin(&entry(&ours), &lib_rs), Ok(()));

    // Another checkout of the same crate.
    let elsewhere = "/Volumes/Scratch/elsewhere/Unified-Archiver/src/lib.rs";
    let err = check_origin(&entry(elsewhere), &lib_rs).unwrap_err();
    assert!(
        err.contains(&ours) && err.contains(&format!("(it names {elsewhere})")),
        "{err}"
    );
    // A checkout whose directory merely ends with this one's: the path occurs
    // only as the tail of a longer string.
    let nested = format!("/mirror{ours}");
    let err = check_origin(&entry(&nested), &lib_rs).unwrap_err();
    assert!(err.contains(&nested), "{err}");
    // Metadata with no source path at all.
    assert!(check_origin(b"no paths here", &lib_rs).is_err());

    // The feature set must be exactly this binary's.
    let expected = enabled_features();
    assert_eq!(check_features(&expected, &expected), Ok(()));
    let mut more = expected.clone();
    more.insert("an-extra-feature".to_string());
    let err = check_features(&more, &expected).unwrap_err();
    assert!(err.contains("extra [\"an-extra-feature\"]"), "{err}");
    if let Some(first) = expected.iter().next() {
        let mut fewer = expected.clone();
        fewer.remove(first);
        let err = check_features(&fewer, &expected).unwrap_err();
        assert!(err.contains(&format!("missing [{first:?}]")), "{err}");
    }
}

#[test]
fn cargo_artifact_report_is_read_exactly() {
    // R0003-0017: the metadata to compile against comes from cargo's own
    // report for the build, not from a guessed path.
    let manifest = repo_root().join("Cargo.toml");
    let escaped = manifest.display().to_string().replace('\\', "\\\\");
    let ours = format!(
        r#"{{"reason":"compiler-artifact","package_id":"path+file:///x#unified-archive@0.4.0","manifest_path":"{escaped}","target":{{"kind":["lib"],"crate_types":["lib"],"name":"unified_archive","src_path":"/x/src/lib.rs","edition":"2024","doc":true,"doctest":true,"test":true}},"profile":{{"opt_level":"0","debuginfo":2,"test":false}},"features":["default","read"],"filenames":["/t/debug/libunified_archive.rlib","/t/debug/deps/libunified_archive-0123abcd.rmeta"],"executable":null,"fresh":true}}"#
    );
    let dependency = r#"{"reason":"compiler-artifact","package_id":"registry+https://github.com/rust-lang/crates.io-index#zip@2.4.2","manifest_path":"/registry/zip-2.4.2/Cargo.toml","target":{"kind":["lib"],"name":"zip"},"features":["deflate"],"filenames":["/t/debug/deps/libzip-1.rmeta"],"fresh":true}"#;
    let script = r#"{"reason":"build-script-executed","package_id":"path+file:///x#unified-archive@0.4.0","linked_libs":[],"linked_paths":[],"cfgs":[],"env":[],"out_dir":"/t/debug/build/x/out"}"#;
    let finished = r#"{"reason":"build-finished","success":true}"#;

    let report = [dependency, script, &ours, finished].join("\n");
    let artifact = library_artifact(&report, &manifest).unwrap();
    assert_eq!(
        artifact.features,
        BTreeSet::from(["default".to_string(), "read".to_string()])
    );
    assert_eq!(
        artifact.metadata(),
        Ok(PathBuf::from(
            "/t/debug/deps/libunified_archive-0123abcd.rmeta"
        ))
    );
    // The dependency's directory is a search path for rustc; the build
    // script's and the library's own uplifted copy are not.
    assert_eq!(
        artifact.dependency_dirs,
        BTreeSet::from([PathBuf::from("/t/debug/deps")])
    );

    let none = [dependency, finished].join("\n");
    let err = library_artifact(&none, &manifest).unwrap_err();
    assert!(err.contains("reported 0 artifact(s)"), "{err}");
    let twice = [ours.as_str(), &ours].join("\n");
    let err = library_artifact(&twice, &manifest).unwrap_err();
    assert!(err.contains("reported 2 artifact(s)"), "{err}");
    let foreign = ours.replace(&escaped, "/elsewhere/Cargo.toml");
    let err = library_artifact(&foreign, &manifest).unwrap_err();
    assert!(err.contains("/elsewhere/Cargo.toml"), "{err}");
    let err = library_artifact("   Compiling unified-archive v0.4.0\n", &manifest).unwrap_err();
    assert!(err.contains("cargo report line 1"), "{err}");
    let no_rmeta = ours.replace("0123abcd.rmeta", "0123abcd.rlib");
    let err = library_artifact(&no_rmeta, &manifest)
        .unwrap()
        .metadata()
        .unwrap_err();
    assert!(err.contains("no .rmeta"), "{err}");
}

#[test]
fn json_reader_handles_cargo_messages() {
    let value = parse_json(
        r#" {"a": [1, -2.5e3, true, false, null], "s": "q\"\\\/\b\f\n\r\t\u00e9\ud83d\ude00", "o": {}, "e": []} "#,
    )
    .unwrap();
    assert_eq!(
        value.get("a"),
        Some(&Json::Array(vec![
            Json::Number("1".to_string()),
            Json::Number("-2.5e3".to_string()),
            Json::Bool(true),
            Json::Bool(false),
            Json::Null,
        ]))
    );
    assert_eq!(
        value.get("s").and_then(Json::as_str),
        Some("q\"\\/\u{8}\u{c}\n\r\t\u{e9}\u{1F600}")
    );
    assert_eq!(value.get("o"), Some(&Json::Object(Vec::new())));
    assert_eq!(value.get("e").and_then(Json::as_array), Some(&[][..]));
    assert_eq!(value.get("missing"), None);
    for bad in [
        "",
        "{",
        "{\"a\" 1}",
        "{\"a\": 1,}",
        "[1,]",
        "\"unterminated",
        "{\"a\": 1} trailing",
        "\"\\ud83d\"",
        "\"\\x\"",
        "tru",
        "\"\u{1}\"",
    ] {
        assert!(parse_json(bad).is_err(), "{bad:?} must not parse");
    }
}

#[test]
fn feature_table_matches_cargo_toml() {
    // `FEATURES` decides which features the library is built with; a feature
    // missing from it would be left out of that build silently.
    let path = repo_root().join("Cargo.toml");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut declared = BTreeSet::new();
    let mut in_features = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && !line.starts_with(' ') && !line.starts_with('\t') {
            in_features = trimmed == "[features]";
            continue;
        }
        if !in_features || line.starts_with([' ', '\t', '#', ']', '"']) {
            continue;
        }
        if let Some((key, _)) = line.split_once('=') {
            declared.insert(key.trim().to_string());
        }
    }
    let table: BTreeSet<String> = FEATURES.iter().map(|(f, _)| f.to_string()).collect();
    assert!(
        declared.len() >= 10,
        "read only {} feature(s) from Cargo.toml",
        declared.len()
    );
    assert_eq!(
        table, declared,
        "FEATURES in tests/manual_snippets.rs must list exactly the features Cargo.toml declares"
    );
}
