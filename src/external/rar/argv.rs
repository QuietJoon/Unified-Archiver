//! The argument-vector contract for the external `rar` shell-out.
//!
//! # The contract
//!
//! 1. **No command string is ever built.** Arguments are assembled as a
//!    `Vec<OsString>` and handed to the OS process API one element at a
//!    time ([`std::process::Command::args`]). There is no shell, no
//!    `cmd.exe /C`, no `format!`-ed command line, and therefore no
//!    metacharacter to escape: a path containing a space, `&`, `|`, `^`,
//!    `>` or `"` is one argument because the vector says it is one
//!    argument, not because it was quoted correctly.
//! 2. **`--` terminates switch scanning.** Every path — the archive and
//!    each entry — is emitted after the `--` sentinel, so a path
//!    beginning with `-` cannot be read as a switch.
//! 3. **Leading-dash paths are re-rooted anyway.** `./-x.txt` is
//!    emitted instead of `-x.txt`, so a `rar` build that ignores `--`
//!    still cannot mistake the path for a switch. Belt and suspenders,
//!    because guard 2 depends on the installed binary's cooperation and
//!    guard 3 does not.
//! 4. **Arguments that cannot survive the process boundary are refused
//!    up front** with a typed error rather than being truncated,
//!    mangled, or silently passed to the OS. Concretely: interior NUL
//!    bytes (a Windows/Unix argument terminator), an empty password
//!    (which makes `rar` open an interactive prompt and block forever),
//!    a password carrying CR/LF, and an empty entry list.
//! 5. **Passwords never appear in diagnostics.** [`redact_argv`]
//!    produces the only form of the argument vector this crate is
//!    allowed to log or embed in an error message.
//!
//! # What this contract cannot fix
//!
//! On Windows the vector is serialised by `std` into a single command
//! line using the MSVCRT quoting rules and re-split by the child. That
//! round-trip is exact for `rar.exe`, which is an MSVCRT-parsed
//! executable — but it is *not* exact for a `.bat`/`.cmd` file, which
//! `cmd.exe` re-parses with different rules that no escaping in `std`
//! fully covers. The discovery layer therefore refuses to treat a batch
//! file as the rar binary; see [`super::discovery::vet_program`].
//!
//! Password secrecy against *local process listing* is likewise out of
//! reach here: `-hp<password>` is an argument, so it is visible to
//! anything that can enumerate command lines while the child runs. That
//! limitation is documented on the public setter.
//!
//! This module is deliberately free of any `crate::` reference so it can
//! be compiled and unit-tested on a non-Windows host — see
//! `tests/external_rar_cli_contract.rs`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// The `rar` sentinel that stops switch scanning: everything after it is
/// a path.
pub const END_OF_SWITCHES: &str = "--";

/// Placeholder substituted for the `-hp…` element by [`redact_argv`].
pub const REDACTED_PASSWORD_ARG: &str = "-hp<redacted>";

/// Stand-in for a bare password value found inside child output
/// (R0002-0012). Distinct from [`REDACTED_PASSWORD_ARG`], which replaces a
/// whole `-hp…` switch.
pub const REDACTED_PASSWORD_VALUE: &str = "<redacted>";

/// Which slot of the argument vector a rejected value came from.
///
/// Carried by [`ArgvError`] so a caller can tell "your output path is
/// unusable" from "your password is unusable" without parsing text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArgRole {
    /// The archive being written.
    Output,
    /// One of the files/directories being added.
    Entry,
    /// The `-hp` password payload.
    Password,
    /// The `-mN` compression switch.
    CompressionFlag,
}

impl ArgRole {
    /// Stable label for messages.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Output => "output archive path",
            Self::Entry => "entry path",
            Self::Password => "password",
            Self::CompressionFlag => "compression flag",
        }
    }
}

impl core::fmt::Display for ArgRole {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.label())
    }
}

/// An input that cannot be expressed as a `rar` argument.
///
/// Every variant is a refusal *before* any process is spawned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArgvError {
    /// Nothing to archive. `rar a` with no input would either prompt or
    /// produce an empty/absent archive depending on the build.
    NoEntries,
    /// An argument carried an interior NUL byte, which terminates an
    /// argument at the OS boundary and would silently truncate it.
    ///
    /// `shown` is a lossy rendering of the offending value, and is
    /// suppressed entirely for [`ArgRole::Password`].
    InteriorNul { role: ArgRole, shown: String },
    /// A path slot was empty.
    EmptyPath { role: ArgRole },
    /// A password was set to the empty string. `-hp` with no payload
    /// makes `rar` prompt on the console and wait forever, so it is
    /// refused instead of being sent.
    EmptyPassword,
    /// A password contained CR or LF. Those cannot be delivered through
    /// the `-hp` switch and would be interpreted as input-line
    /// boundaries by anything that echoes the argument vector.
    PasswordControlCharacter,
    /// The compression switch was not one of `-m0` … `-m5`. Guards the
    /// slot against being used to smuggle an arbitrary switch.
    InvalidCompressionFlag { shown: String },
}

impl core::fmt::Display for ArgvError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoEntries => {
                f.write_str("cannot create an empty RAR archive - add at least one entry")
            }
            Self::InteriorNul { role, .. } if *role == ArgRole::Password => {
                write!(f, "{role} contains an interior NUL byte")
            }
            Self::InteriorNul { role, shown } => {
                write!(f, "{role} '{shown}' contains an interior NUL byte")
            }
            Self::EmptyPath { role } => write!(f, "{role} is empty"),
            Self::EmptyPassword => f.write_str(
                "password is empty; '-hp' without a payload makes rar block on an interactive prompt",
            ),
            Self::PasswordControlCharacter => {
                f.write_str("password contains a carriage return or line feed")
            }
            Self::InvalidCompressionFlag { shown } => {
                write!(f, "compression flag '{shown}' is not one of -m0..-m5")
            }
        }
    }
}

impl std::error::Error for ArgvError {}

/// Everything the `rar a` argument vector needs.
///
/// A struct rather than five positional parameters so a future switch
/// cannot be added in the wrong slot at a call site.
///
/// This is also the request type of the invocation sequence:
/// [`super::session::create_archive`] and [`super::session::preview_argv`]
/// take an `&AddArgv` and hand it straight to [`build`]. Until ticgit
/// a5b31f `session` had its own field-for-field identical `CreateRequest`
/// and converted by copying each field, which caught drift in one
/// direction only — a field added *here* broke that conversion loudly,
/// but a field added to `CreateRequest` compiled clean and never reached
/// the vector. With one type there is one place to add a field and one
/// place ([`build`]) that decides what it emits.
///
/// **Not `#[non_exhaustive]`, deliberately.** This is a caller-constructed
/// *input* with no builder, so closing the struct literal would leave an
/// external caller — the audience for [`build`] and
/// [`super::session::preview_argv`] — unable to build one at all. Adding
/// the total constructor the attribute would require means a five-argument
/// `new`, which is the positional call site this type exists to avoid.
/// Adding a field is therefore still a breaking change — but it is now a
/// *loud* one everywhere: every construction site is a struct literal, so
/// each fails with E0063 until the new field is supplied.
#[derive(Clone, Copy)]
pub struct AddArgv<'a> {
    /// The `-mN` compression switch, from the crate-internal
    /// compression-level mapping (`rar_compression_flag`).
    pub compression_flag: &'a str,
    /// Password payload for `-hp`, if the archive is encrypted.
    pub password: Option<&'a str>,
    /// Emit `-r` so named directories are archived recursively.
    pub recurse: bool,
    /// The archive to write.
    pub output: &'a Path,
    /// Files and directories to add. Must be non-empty.
    pub entries: &'a [PathBuf],
}

/// Redacting `Debug` (R0002-0011).
///
/// This type is the module's public request specification, so it is the
/// natural thing for a caller to log when an invocation misbehaves — and a
/// derived `Debug` printed `password: Some("hunter2")` verbatim. Every other
/// diagnostic surface here is redacted ([`redact_argv`],
/// [`super::session::preview_argv`]), so the derive was the one hole in an
/// otherwise closed boundary, and the easiest one to fall into.
///
/// Only the presence of a password is reported, never its length: printing
/// the length would leak into logs a fact an attacker cannot otherwise
/// observe and would meaningfully narrow a brute-force search.
impl std::fmt::Debug for AddArgv<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AddArgv")
            .field("compression_flag", &self.compression_flag)
            .field(
                "password",
                &match self.password {
                    Some(_) => "Some(<redacted>)",
                    None => "None",
                },
            )
            .field("recurse", &self.recurse)
            .field("output", &self.output)
            .field("entries", &self.entries)
            .finish()
    }
}

/// Build the argument vector (everything after the program name) for a
/// `rar a` invocation, or refuse with a typed error.
///
/// The emitted order is: `a`, `-mN`, `-hp…` (optional), `-r`
/// (optional), `--`, output, entries. Guards 2–4 of the module contract
/// are enforced here.
pub fn build(spec: &AddArgv<'_>) -> Result<Vec<OsString>, ArgvError> {
    if spec.entries.is_empty() {
        return Err(ArgvError::NoEntries);
    }
    if !is_known_compression_flag(spec.compression_flag) {
        return Err(ArgvError::InvalidCompressionFlag {
            shown: spec.compression_flag.to_string(),
        });
    }

    let mut args: Vec<OsString> = Vec::with_capacity(spec.entries.len() + 5);

    // `a` — add files to archive.
    args.push("a".into());
    args.push(spec.compression_flag.into());

    if let Some(password) = spec.password {
        if password.is_empty() {
            return Err(ArgvError::EmptyPassword);
        }
        if password.contains('\r') || password.contains('\n') {
            return Err(ArgvError::PasswordControlCharacter);
        }
        if password.as_bytes().contains(&0) {
            return Err(ArgvError::InteriorNul {
                role: ArgRole::Password,
                shown: String::new(),
            });
        }
        args.push(format!("-hp{password}").into());
    }

    if spec.recurse {
        args.push("-r".into());
    }

    // Guard 2: nothing after this point can be scanned as a switch.
    args.push(END_OF_SWITCHES.into());

    args.push(vet_path(spec.output, ArgRole::Output)?);
    for entry in spec.entries {
        args.push(vet_path(entry, ArgRole::Entry)?);
    }

    Ok(args)
}

/// Validate one path slot and apply guard 3 (leading-dash re-rooting).
fn vet_path(path: &Path, role: ArgRole) -> Result<OsString, ArgvError> {
    let raw = path.as_os_str();
    if raw.is_empty() {
        return Err(ArgvError::EmptyPath { role });
    }
    if raw.as_encoded_bytes().contains(&0) {
        return Err(ArgvError::InteriorNul {
            role,
            shown: raw.to_string_lossy().replace('\0', "\\0"),
        });
    }
    Ok(reroot_leading_dash(raw))
}

/// Prefix `./` to a path that begins with `-`.
///
/// Applied to the archive path as well as to entries: a build that
/// ignores `--` would misread either one.
fn reroot_leading_dash(raw: &OsStr) -> OsString {
    if raw.as_encoded_bytes().first() == Some(&b'-') {
        Path::new(".").join(raw).into_os_string()
    } else {
        raw.to_os_string()
    }
}

/// The six switches the level mapping is allowed to produce.
fn is_known_compression_flag(flag: &str) -> bool {
    matches!(flag, "-m0" | "-m1" | "-m2" | "-m3" | "-m4" | "-m5")
}

/// Remove an invocation's password from text captured from the child
/// process, before that text is stored in an error (R0002-0012).
///
/// [`redact_argv`] protects the argument vector we build. It does nothing for
/// what `rar` writes back: a CLI that echoes its own command line, or a
/// diagnostic that quotes the offending switch, puts the plaintext straight
/// into an error value that the caller is expected to log. That is the same
/// credential, on the same boundary, arriving from the other direction.
///
/// Two passes, in this order:
///
/// 1. Every occurrence of the password as passed, overlapping occurrences
///    included, is replaced by [`REDACTED_PASSWORD_VALUE`]; a run of
///    occurrences that overlap one another becomes one marker. It runs
///    first, on the text as given, so it matches the whole password, spaces
///    included, with or without the switch in front of it. Counting the
///    overlapping occurrences removes every character of the password even
///    where it also matches at an earlier position, as a password that
///    repeats the switch letters in front of it does. A run also takes in
///    the rest of its line in two cases, both judged on the text as given.
///    When it starts or ends inside the `-hp` of an echoed switch, or ends
///    right after it,
///    the switch letters are gone before pass 2 looks for them, and what
///    follows them on the line is that switch's payload, in whatever form
///    it was echoed. When the run covers the start of an echoed switch and
///    another echoed switch follows the run on its line, the text between
///    the run and that later switch belongs to the same echo. Otherwise the
///    text after a run stays, so a password with a switch-shaped word
///    inside it, named on a line that has no switch after it, leaves the
///    rest of that line readable.
/// 2. Every echoed `-hp` switch is replaced by [`REDACTED_PASSWORD_ARG`]
///    together with the rest of its line. This covers an echo whose payload
///    is not the password as passed — re-quoted, escaped, or from a call
///    with no password to match. [`build`] refuses CR and LF in a password,
///    so the payload ends at the line break at the latest. What follows the
///    switch on its line is normally the rest of the command line, which the
///    error already carries in redacted form. A `-hp` counts as a switch
///    unless a letter or digit precedes it, so a quoted or bracketed echo is
///    covered while a word such as `my-hpfile.txt` is left alone.
///
/// Give it the complete captured text and cut any excerpt from the result,
/// never the reverse, so both passes see every occurrence whole (see
/// [`super::session::create_archive`]).
///
/// A very short password degrades the message — a one-character password
/// replaces that character everywhere. That is the acceptable direction: the
/// result is a less useful diagnostic, never a leaked one.
pub fn redact_password_text(text: &str, password: Option<&str>) -> String {
    let text = match password {
        Some(password) if !password.is_empty() => replace_every_occurrence(text, password),
        _ => text.to_owned(),
    };

    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(start) = find_echoed_switch(rest) {
        out.push_str(&rest[..start]);
        out.push_str(REDACTED_PASSWORD_ARG);
        rest = &rest[line_end(rest, start)..];
    }
    out.push_str(rest);
    out
}

/// `text` with every character that lies inside an occurrence of `password`
/// replaced, overlapping occurrences included: one
/// [`REDACTED_PASSWORD_VALUE`] per run of occurrences that overlap one
/// another, so adjacent occurrences keep a marker each, as with
/// [`str::replace`]. A run that starts or ends inside the letters of an
/// echoed switch, ends right after them, or covers the start of a switch and is
/// followed by another on its line, reaches on to the end of that line (see
/// [`redact_password_text`]). `password` must not be empty.
fn replace_every_occurrence(text: &str, password: &str) -> String {
    // Offset of the password's second character: the next search starts
    // there, so an occurrence overlapping the previous one is still found.
    let step = password
        .char_indices()
        .nth(1)
        .map_or(password.len(), |(at, _)| at);
    let mut out = String::with_capacity(text.len());
    let mut run_start = 0;
    let mut run_end = 0;
    let mut from = 0;
    while let Some(found) = text[from..].find(password) {
        let start = from + found;
        if start >= run_end {
            // The run before this occurrence is complete.
            run_end = run_end_through_switch(text, run_start, run_end);
            if start >= run_end {
                out.push_str(&text[run_end..start]);
                out.push_str(REDACTED_PASSWORD_VALUE);
                run_start = start;
            }
        }
        run_end = run_end.max(start + password.len());
        from = start + step;
    }
    out.push_str(&text[run_end_through_switch(text, run_start, run_end)..]);
    out
}

/// Where a run of password occurrences over the byte range `start..end` of
/// `text` ends once the switch rules are applied: at the end of its line
/// when `start` or `end` falls inside the letters of an echoed switch,
/// `end` falls right after them, or the run covers the start of one switch and another
/// one follows the run on its line; otherwise at `end`.
fn run_end_through_switch(text: &str, start: usize, end: usize) -> usize {
    let has_switch = |from: usize, to: usize| (from..to).any(|at| is_echoed_switch_at(text, at));
    if has_switch(start.saturating_sub(2), start)
        || has_switch(end.saturating_sub(3), end)
        || (has_switch(start, end) && has_switch(end, line_end(text, end)))
    {
        line_end(text, end)
    } else {
        end
    }
}

/// Byte offset in `text` of the first CR or LF at or after `from`, or
/// `text.len()` when the line runs to the end of the text. Both redaction
/// passes end an echoed switch's payload here; [`build`] refuses CR and LF
/// in a password, so a payload cannot reach past it.
fn line_end(text: &str, from: usize) -> usize {
    text[from..]
        .find(['\r', '\n'])
        .map_or(text.len(), |at| from + at)
}

/// Byte offset of the first `-hp` in `text` that no letter or digit
/// precedes — the start of an echoed password switch.
fn find_echoed_switch(text: &str) -> Option<usize> {
    text.match_indices("-hp")
        .map(|(at, _)| at)
        .find(|&at| is_echoed_switch_at(text, at))
}

/// Whether an echoed password switch starts at byte offset `at` of `text`:
/// `-hp` is there and no letter or digit precedes it.
fn is_echoed_switch_at(text: &str, at: usize) -> bool {
    text.get(at..).is_some_and(|rest| rest.starts_with("-hp"))
        && text[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric())
}

/// Render an argument vector for logging or for embedding in an error,
/// with any `-hp…` element replaced by [`REDACTED_PASSWORD_ARG`].
///
/// This is the **only** sanctioned way to turn the vector into text.
/// Formatting the raw `Vec<OsString>` with `{:?}` would write the
/// password into logs and error strings.
pub fn redact_argv(args: &[OsString]) -> Vec<String> {
    args.iter()
        .map(|arg| {
            let text = arg.to_string_lossy();
            if text.starts_with("-hp") {
                REDACTED_PASSWORD_ARG.to_string()
            } else {
                text.into_owned()
            }
        })
        .collect()
}

#[cfg(test)]
mod redaction_tests {
    use super::*;

    /// R0002-0011: the request specification must not print its own password.
    ///
    /// `AddArgv` is what a caller logs to show what it asked for, and the
    /// derived `Debug` printed the credential verbatim. The assertion is on
    /// the absence of the secret, not on the exact rendering, so reformatting
    /// the struct output does not make this test lie.
    #[test]
    fn debug_does_not_print_the_password() {
        let output = PathBuf::from("/tmp/out.rar");
        let entries = vec![PathBuf::from("a.txt")];
        let spec = AddArgv {
            compression_flag: "-m3",
            password: Some("correct horse battery staple"),
            recurse: true,
            output: &output,
            entries: &entries,
        };

        let shown = format!("{spec:?}");
        assert!(
            !shown.contains("correct horse battery staple"),
            "AddArgv's Debug leaked the password: {shown}"
        );
        assert!(
            shown.contains("<redacted>"),
            "the password field should still be visible as redacted: {shown}"
        );
        // The rest of the request must survive, or the redaction has made the
        // type useless for the diagnostics it exists to serve.
        assert!(shown.contains("-m3") && shown.contains("out.rar"));
    }

    /// The absence of a password must stay distinguishable from its presence.
    #[test]
    fn debug_still_distinguishes_no_password() {
        let output = PathBuf::from("/tmp/out.rar");
        let entries = vec![PathBuf::from("a.txt")];
        let spec = AddArgv {
            compression_flag: "-m3",
            password: None,
            recurse: false,
            output: &output,
            entries: &entries,
        };
        let shown = format!("{spec:?}");
        assert!(
            shown.contains("None"),
            "expected an unencrypted request: {shown}"
        );
        assert!(
            !shown.contains("<redacted>"),
            "nothing to redact here: {shown}"
        );
    }

    /// R0002-0012: a password echoed by the child must not survive into an
    /// error value.
    #[test]
    fn child_output_loses_an_echoed_switch_and_a_bare_password() {
        let scrubbed = redact_password_text(
            "rar: cannot open a.txt\nargv was: rar a -m3 -hps3cret -- out.rar a.txt\n",
            Some("s3cret"),
        );
        assert!(
            !scrubbed.contains("s3cret"),
            "the echoed switch still carries the password: {scrubbed}"
        );
        assert!(scrubbed.contains(REDACTED_PASSWORD_ARG));
        // The diagnostic itself has to survive, or scrubbing has traded a
        // leak for a useless error.
        assert!(scrubbed.contains("cannot open a.txt"));

        // Named without the switch — the case `redact_argv` cannot see.
        let bare = redact_password_text("password 's3cret' was rejected", Some("s3cret"));
        assert!(!bare.contains("s3cret"), "bare password survived: {bare}");
        assert!(bare.contains(REDACTED_PASSWORD_VALUE));
    }

    /// An unencrypted invocation must still get a readable diagnostic, and a
    /// `-hp` switch is redacted even when we cannot match its value.
    #[test]
    fn child_output_without_a_password_is_left_readable() {
        let text = "rar: cannot open a.txt\nrar: no files to add";
        assert_eq!(redact_password_text(text, None), text);

        // A switch we did not supply the value for is still redacted whole.
        let echoed = redact_password_text("used -hpsomethingelse here", None);
        assert!(!echoed.contains("somethingelse"), "got: {echoed}");
    }

    /// `build` accepts spaces in a password, so every word of it has to go,
    /// whether it is echoed inside the switch or named on its own.
    #[test]
    fn child_output_loses_every_word_of_a_spaced_password() {
        let scrubbed = redact_password_text(
            "rar: cannot open a.txt\nargv was: rar a -m3 -hpcorrect horse -- out.rar a.txt\n",
            Some("correct horse"),
        );
        for word in ["correct", "horse"] {
            assert!(
                !scrubbed.contains(word),
                "'{word}' survived the scrub: {scrubbed}"
            );
        }
        assert!(scrubbed.contains(REDACTED_PASSWORD_ARG), "{scrubbed}");
        assert!(scrubbed.contains("cannot open a.txt"), "{scrubbed}");

        let bare = redact_password_text(
            "password 'correct horse battery staple' was rejected",
            Some("correct horse battery staple"),
        );
        for word in ["correct", "horse", "battery", "staple"] {
            assert!(!bare.contains(word), "'{word}' survived the scrub: {bare}");
        }
        assert!(bare.contains("was rejected"), "{bare}");
    }

    /// The whole password is matched before any switch is: a password with a
    /// switch-shaped word inside it is still removed from its first word on.
    #[test]
    fn child_output_loses_a_password_that_contains_a_switch() {
        let scrubbed = redact_password_text(
            "password 'open -hpsesame' was rejected\nrar: done",
            Some("open -hpsesame"),
        );
        assert_eq!(scrubbed, "password '<redacted>' was rejected\nrar: done");
    }

    /// A password may repeat the characters in front of it, so it can also
    /// match at an earlier, overlapping position. Every character covered by
    /// any match goes, so nothing of the echoed payload is left behind.
    #[test]
    fn child_output_loses_a_password_made_of_the_switch_letters() {
        for (password, expected) in [
            ("pp", "rar a -m3 -h<redacted>"),
            ("ppp", "rar a -m3 -h<redacted>"),
            ("hph", "rar a -m3 -<redacted>"),
            ("hphp", "rar a -m3 -<redacted>"),
            ("-hp-", "rar a -m3 <redacted> -r -- out.rar a.txt"),
            (" -hp -", "rar a -m3<redacted> -r -- out.rar a.txt"),
        ] {
            let echoed = format!("rar a -m3 -hp{password} -r -- out.rar a.txt");
            assert_eq!(
                redact_password_text(&echoed, Some(password)),
                expected,
                "password {password:?}"
            );
        }

        // The same holds for a bare mention that follows its own prefix.
        assert_eq!(
            redact_password_text("password 'xyxyxy' was rejected", Some("xyxy")),
            "password '<redacted>' was rejected"
        );
    }

    /// An echoed switch whose payload is not the password as passed — here
    /// re-quoted the way the Windows command line carries
    /// `-hptiger lily"moon` — is removed up to the end of its line, while the
    /// lines around it stay readable.
    #[test]
    fn child_output_loses_a_requoted_switch_to_the_end_of_its_line() {
        let text = "rar: cannot open a.txt\r\n\
                    command line: rar a -m3 \"-hptiger lily\\\"moon\" -r -- out.rar a.txt\r\n\
                    rar: no files to add\r\n";
        for password in [Some("tiger lily\"moon"), None] {
            let scrubbed = redact_password_text(text, password);
            for word in ["tiger", "lily", "moon"] {
                assert!(
                    !scrubbed.contains(word),
                    "'{word}' survived the scrub with password {password:?}: {scrubbed}"
                );
            }
            assert!(scrubbed.contains(REDACTED_PASSWORD_ARG), "{scrubbed}");
            assert_eq!(
                scrubbed,
                "rar: cannot open a.txt\r\n\
                 command line: rar a -m3 \"-hp<redacted>\r\n\
                 rar: no files to add\r\n",
                "only the switch and the rest of its own line may go"
            );
        }

        // Single-quoted in a diagnostic, with no password to match.
        let quoted = redact_password_text("switch '-hpwrong guess' was rejected\nnext", None);
        assert_eq!(quoted, "switch '-hp<redacted>\nnext");
    }

    /// A `-hp` that follows a letter or digit is part of a word, not a switch,
    /// so a path that merely contains those characters stays readable.
    #[test]
    fn child_output_keeps_a_word_that_only_contains_the_switch_letters() {
        let text = "rar: cannot open my-hpfile.txt\nrar: cannot open c:\\x-hp\\y.txt";
        assert_eq!(redact_password_text(text, None), text);
    }

    /// Every echoed switch goes, not only the first: each line that carries
    /// one loses it to the end of that line, a second switch on the same line
    /// goes with the first, and the lines in between stay readable.
    #[test]
    fn child_output_loses_every_echoed_switch_on_every_line() {
        let text = "x \"-hpa \\\"b\" -r\r\n\
                    rar: cannot open a.txt\n\
                    y \"-hpa \\\"b\" -r\n\
                    z -hpone -hptwo -r\n\
                    rar: done";
        for password in [Some("a \"b"), None] {
            assert_eq!(
                redact_password_text(text, password),
                "x \"-hp<redacted>\r\n\
                 rar: cannot open a.txt\n\
                 y \"-hp<redacted>\n\
                 z -hp<redacted>\n\
                 rar: done",
                "password {password:?}"
            );
        }
    }

    /// A password can begin with the text in front of its own echoed switch —
    /// here the blank and the opening quote of the Windows command line — so
    /// a match can start before the `-hp` and end inside it or right after
    /// it. The rest of that line goes with the match, so nothing of the
    /// switch's payload stays, in the escaped form it was echoed in or any
    /// other, while the lines around it stay readable. The same command line
    /// echoed twice loses it both times, and a later match on the same line
    /// goes with the rest of that line.
    #[test]
    fn child_output_loses_the_line_after_a_match_that_ends_in_a_switch() {
        for (password, kept) in [
            (" \"-", "rar a -m3"),
            (" \"-h", "rar a -m3"),
            (" \"-hp", "rar a -m3"),
            ("3 \"-", "rar a -m"),
            ("3 \"-h", "rar a -m"),
            ("3 \"-hp", "rar a -m"),
        ] {
            // Quoted for the blank, with the inner quote escaped.
            let echoed = password.replace('"', "\\\"");
            let echo_line =
                format!("command line: rar a -m3 \"-hp{echoed}\" -r -- out.rar a.txt\r\n");
            let text =
                format!("rar: cannot open a.txt\r\n{echo_line}{echo_line}rar: no files to add\r\n");
            let kept_line = format!("command line: {kept}<redacted>\r\n");
            assert_eq!(
                redact_password_text(&text, Some(password)),
                format!("rar: cannot open a.txt\r\n{kept_line}{kept_line}rar: no files to add\r\n"),
                "password {password:?}"
            );
        }

        // The file name after the switch holds the password again; the line
        // is cut at the first match all the same.
        assert_eq!(
            redact_password_text(
                "command line: rar a -m3 \"-hp \\\"-\" -r -- out.rar \"-a b.txt\"\r\nrar: done",
                Some(" \"-"),
            ),
            "command line: rar a -m3<redacted>\r\nrar: done"
        );
    }

    /// A match can also start in front of an echoed switch and reach past
    /// its letters. When another echoed switch follows it on the same line,
    /// the text between the two goes as well, so nothing of the switch's
    /// payload stays in the escaped form it was echoed in, also when the same
    /// command line is echoed twice. Named on a line with no switch after
    /// it, the same password leaves the rest of that line readable.
    #[test]
    fn child_output_loses_the_line_after_a_match_that_covers_a_switch() {
        for (password, echoed, kept) in [
            (" \"-hp ", r#"rar a -m3 "-hp \"-hp " -r"#, "rar a -m3"),
            (" \"-hp \\", r#"rar a -m3 "-hp \"-hp \\" -r"#, "rar a -m3"),
            ("3 \"-hp3", r#"rar a -m3 "-hp3 \"-hp3" -r"#, "rar a -m"),
        ] {
            let echo_line = format!("command line: {echoed} -- out.rar a.txt\r\n");
            let text =
                format!("rar: cannot open a.txt\r\n{echo_line}{echo_line}rar: no files to add\r\n");
            let kept_line = format!("command line: {kept}<redacted>\r\n");
            assert_eq!(
                redact_password_text(&text, Some(password)),
                format!("rar: cannot open a.txt\r\n{kept_line}{kept_line}rar: no files to add\r\n"),
                "password {password:?}"
            );

            let named = format!("password '{password}' was rejected\nrar: done");
            assert_eq!(
                redact_password_text(&named, Some(password)),
                "password '<redacted>' was rejected\nrar: done",
                "password {password:?}"
            );
        }

        // Each match is judged on its own range: one that covers no switch
        // keeps the text up to a later switch on its line, though a switch
        // stands earlier in the text.
        assert_eq!(
            redact_password_text(
                "x \"-hpa b\" -r\npassword 'a b' named in -hpa b\n",
                Some("a b"),
            ),
            "x \"-hp<redacted>\npassword '<redacted>' named in -hp<redacted>\n"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec<'a>(output: &'a Path, entries: &'a [PathBuf]) -> AddArgv<'a> {
        AddArgv {
            compression_flag: "-m3",
            password: None,
            recurse: true,
            output,
            entries,
        }
    }

    fn as_text(args: &[OsString]) -> Vec<String> {
        args.iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    /// Guard 1: the builder returns a vector. There is no code path that
    /// produces a command *string*, so this test pins the shape callers
    /// depend on: one logical argument per element, never joined.
    #[test]
    fn shell_metacharacters_stay_inside_one_argument() {
        let entries = vec![PathBuf::from("a b & c | d > e \"quoted\" ^caret.txt")];
        let output = PathBuf::from("out dir/ar&chive.rar");
        let args = build(&spec(&output, &entries)).expect("argv builds");
        let text = as_text(&args);

        assert!(
            text.contains(&"a b & c | d > e \"quoted\" ^caret.txt".to_string()),
            "the entry must survive verbatim as a single element: {text:?}"
        );
        assert!(
            text.contains(&"out dir/ar&chive.rar".to_string()),
            "the output must survive verbatim as a single element: {text:?}"
        );
        // Nothing was concatenated: the element count is exactly
        // a, -m3, -r, --, output, entry.
        assert_eq!(args.len(), 6, "unexpected argv shape: {text:?}");
    }

    /// Guard 2 + guard 3 together.
    #[test]
    fn sentinel_precedes_paths_and_dash_paths_are_rerooted() {
        let entries = vec![
            PathBuf::from("-sw.txt"),
            PathBuf::from("normal.txt"),
            PathBuf::from("--recursive"),
        ];
        let output = PathBuf::from("-out.rar");
        let args = build(&spec(&output, &entries)).expect("argv builds");

        let sentinel = args
            .iter()
            .position(|a| a.as_os_str() == OsStr::new(END_OF_SWITCHES))
            .expect("sentinel present");

        // Guard 2: every path is after the sentinel.
        assert_eq!(sentinel, 3, "sentinel must sit right before the paths");
        // Guard 3: no post-sentinel element may begin with '-'.
        for arg in args.iter().skip(sentinel + 1) {
            let text = arg.to_string_lossy();
            assert!(
                !text.starts_with('-'),
                "post-sentinel argument {text:?} could be read as a switch"
            );
        }
        for original in ["-out.rar", "-sw.txt", "--recursive"] {
            let expected: OsString = Path::new(".").join(original).into();
            assert!(
                args.contains(&expected),
                "{original} must be re-rooted, got {:?}",
                as_text(&args)
            );
        }
        assert!(args.contains(&OsString::from("normal.txt")));
    }

    #[test]
    fn switch_order_is_command_level_password_recurse_sentinel() {
        let entries = vec![PathBuf::from("f.txt")];
        let mut s = spec(Path::new("o.rar"), &entries);
        s.password = Some("hunter2");
        s.compression_flag = "-m5";
        let args = as_text(&build(&s).expect("argv builds"));
        assert_eq!(
            args,
            vec!["a", "-m5", "-hphunter2", "-r", "--", "o.rar", "f.txt"]
        );
    }

    #[test]
    fn recurse_flag_is_optional() {
        let entries = vec![PathBuf::from("f.txt")];
        let mut s = spec(Path::new("o.rar"), &entries);
        s.recurse = false;
        let args = as_text(&build(&s).expect("argv builds"));
        assert_eq!(args, vec!["a", "-m3", "--", "o.rar", "f.txt"]);
    }

    /// A password whose text looks like a switch must still land in the
    /// `-hp` payload and never become an argument of its own.
    #[test]
    fn switch_shaped_password_stays_a_payload() {
        let entries = vec![PathBuf::from("f.txt")];
        let mut s = spec(Path::new("o.rar"), &entries);
        s.password = Some("-r -x*.txt");
        let args = as_text(&build(&s).expect("argv builds"));
        assert!(args.contains(&"-hp-r -x*.txt".to_string()), "{args:?}");
        assert_eq!(
            args.iter().filter(|a| a.as_str() == "-r").count(),
            1,
            "the password must not add a second -r: {args:?}"
        );
    }

    #[test]
    fn empty_entry_list_is_refused() {
        let empty: Vec<PathBuf> = Vec::new();
        assert_eq!(
            build(&spec(Path::new("o.rar"), &empty)),
            Err(ArgvError::NoEntries)
        );
    }

    /// `-hp` with no payload makes rar block on a console prompt.
    #[test]
    fn empty_password_is_refused() {
        let entries = vec![PathBuf::from("f.txt")];
        let mut s = spec(Path::new("o.rar"), &entries);
        s.password = Some("");
        assert_eq!(build(&s), Err(ArgvError::EmptyPassword));
    }

    #[test]
    fn newline_in_password_is_refused() {
        let entries = vec![PathBuf::from("f.txt")];
        for bad in ["pw\n", "pw\r", "a\r\nb"] {
            let mut s = spec(Path::new("o.rar"), &entries);
            s.password = Some(bad);
            assert_eq!(build(&s), Err(ArgvError::PasswordControlCharacter));
        }
    }

    #[test]
    fn nul_bytes_are_refused_per_role() {
        let entries = vec![PathBuf::from("f.txt")];

        let bad_entry = vec![PathBuf::from("ok.txt"), PathBuf::from("ba\0d.txt")];
        match build(&spec(Path::new("o.rar"), &bad_entry)) {
            Err(ArgvError::InteriorNul { role, .. }) => assert_eq!(role, ArgRole::Entry),
            other => panic!("expected an entry NUL rejection, got {other:?}"),
        }

        match build(&spec(Path::new("o\0.rar"), &entries)) {
            Err(ArgvError::InteriorNul { role, .. }) => assert_eq!(role, ArgRole::Output),
            other => panic!("expected an output NUL rejection, got {other:?}"),
        }

        let mut s = spec(Path::new("o.rar"), &entries);
        s.password = Some("pw\0");
        match build(&s) {
            Err(ArgvError::InteriorNul { role, shown }) => {
                assert_eq!(role, ArgRole::Password);
                assert!(shown.is_empty(), "the password must not be echoed back");
            }
            other => panic!("expected a password NUL rejection, got {other:?}"),
        }
    }

    #[test]
    fn empty_paths_are_refused() {
        let entries = vec![PathBuf::from("")];
        assert_eq!(
            build(&spec(Path::new("o.rar"), &entries)),
            Err(ArgvError::EmptyPath {
                role: ArgRole::Entry
            })
        );
        let ok = vec![PathBuf::from("f.txt")];
        assert_eq!(
            build(&spec(Path::new(""), &ok)),
            Err(ArgvError::EmptyPath {
                role: ArgRole::Output
            })
        );
    }

    /// The compression slot is validated so it cannot be used to inject
    /// an arbitrary switch ahead of the sentinel.
    #[test]
    fn compression_slot_only_accepts_the_known_table() {
        let entries = vec![PathBuf::from("f.txt")];
        for good in ["-m0", "-m1", "-m2", "-m3", "-m4", "-m5"] {
            let mut s = spec(Path::new("o.rar"), &entries);
            s.compression_flag = good;
            assert!(build(&s).is_ok(), "{good} must be accepted");
        }
        for bad in ["-m6", "-m", "m3", "", "-r", "-hpsecret", "-m3 -r"] {
            let mut s = spec(Path::new("o.rar"), &entries);
            s.compression_flag = bad;
            assert_eq!(
                build(&s),
                Err(ArgvError::InvalidCompressionFlag {
                    shown: bad.to_string()
                }),
                "{bad} must be refused"
            );
        }
    }

    /// Guard 5: diagnostics must never carry the password.
    #[test]
    fn redaction_hides_the_password_and_keeps_everything_else() {
        let entries = vec![PathBuf::from("f.txt")];
        let mut s = spec(Path::new("o.rar"), &entries);
        s.password = Some("hunter2");
        let args = build(&s).expect("argv builds");

        let redacted = redact_argv(&args);
        assert_eq!(
            redacted,
            vec![
                "a",
                "-m3",
                REDACTED_PASSWORD_ARG,
                "-r",
                "--",
                "o.rar",
                "f.txt"
            ]
        );
        assert!(
            !redacted.join(" ").contains("hunter2"),
            "redacted argv leaked the password: {redacted:?}"
        );
    }

    #[test]
    fn redaction_is_a_no_op_without_a_password() {
        let entries = vec![PathBuf::from("f.txt")];
        let args = build(&spec(Path::new("o.rar"), &entries)).expect("argv builds");
        assert_eq!(redact_argv(&args), as_text(&args));
    }

    /// Error text for a rejected password must not quote the value.
    #[test]
    fn error_display_never_echoes_a_password() {
        let err = ArgvError::InteriorNul {
            role: ArgRole::Password,
            shown: "hunter2".to_string(),
        };
        let text = err.to_string();
        assert!(!text.contains("hunter2"), "leaked password in {text:?}");
        assert!(text.contains("password"));
    }
}
