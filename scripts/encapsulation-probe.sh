#!/usr/bin/env bash
#
# Prove the OI-0076-005 field demotion is real, not decorative.
#
# The crate's own tests cannot answer this. `tests/*.rs` are separate
# crates and would catch a `pub` -> private slip, but the fields are
# `pub(crate)`, and no target inside this package can tell `pub(crate)`
# from `pub` — `src/**/tests.rs` sees both, `tests/*.rs` sees neither
# differently from "absent". Only a crate that depends on this one can
# distinguish "the field is encapsulated" from "the field was deleted",
# and that is what this script builds.
#
# Deliberately NOT a cargo test target. It compiles a throwaway crate,
# which means a second package, a second resolve, and a build that fails
# on purpose — none of which belongs inside `cargo test`.
#
# Usage:
#   TMPDIR=/Volumes/Temp/<agent>/Unified-Archiver/<task> scripts/encapsulation-probe.sh
#
# Exit 0 = every probe was rejected with the expected error code.
# Exit 1 = a probe lacked the expected rejection; inspect its diagnostics.
# Exit 2 = setup failure (cargo, scratch directory, or dependency build).

set -u

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# `mktemp -d`, like every other script in this directory: `$$` is
# predictable and reused across PIDs, so a run killed before its trap fired
# left a directory the next run's `mkdir -p` would happily reuse — and the
# probe would then compile against leftover state.
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/ua-encapsulation-probe.XXXXXX")" || {
    echo "cannot create a scratch directory" >&2
    exit 2
}
trap 'rm -rf "$SCRATCH"' EXIT

command -v cargo >/dev/null 2>&1 || { echo "cargo not on PATH" >&2; exit 2; }
mkdir -p "$SCRATCH/src/bin" || { echo "cannot create $SCRATCH/src/bin" >&2; exit 2; }

# The manifest names this checkout in a TOML basic string, where `\` and `"`
# are syntax and control characters may not appear raw. Escape exactly those
# and copy every other byte unchanged, so the dependency path is this checkout
# byte for byte, whatever characters its directory names contain.
toml_basic_string() {
    local LC_ALL=C
    local s="$1" out='' c i
    for (( i = 0; i < ${#s}; i++ )); do
        c="${s:i:1}"
        case "$c" in
            \\ | '"') out+="\\$c" ;;
            [[:cntrl:]]) printf -v c '\\u%04X' "'$c"; out+="$c" ;;
            *) out+="$c" ;;
        esac
    done
    printf '"%s"' "$out"
}
REPO_TOML="$(toml_basic_string "$REPO")"

cat > "$SCRATCH/Cargo.toml" <<EOF
[package]
name = "encapsulation-probe"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
# modify is on so that ModificationOptions is nameable: it is one of the
# eight types in scope and its re-export is cfg-gated on that feature.
# That pulls libarchive, which is the price of covering it.
# (No backticks in this comment — the heredoc below is unquoted so that
#  \$REPO_TOML interpolates, which means backticks would run as commands.)
unified-archive = { path = $REPO_TOML, default-features = false, features = ["read", "zip-read", "modify"] }

[workspace]
EOF

# Each probe: <label>|<expected rustc error code>|<body>
#
# E0616 = private field. E0639 = cannot build a non-exhaustive struct
# with a struct literal (that half landed earlier; it is re-checked here
# because a demotion that also dropped the attribute would still pass
# every E0616 probe).
PROBES=(
  'ArchiveEntry::path read|E0616|let e = unified_archive::ArchiveEntry::file("a", 0).build().unwrap(); let _ = e.path;'
  'ArchiveEntry::entry_type write|E0616|let mut e = unified_archive::ArchiveEntry::file("a", 0).build().unwrap(); e.entry_type = unified_archive::entry::EntryType::Directory;'
  'ArchiveEntry::crc32 write|E0616|let mut e = unified_archive::ArchiveEntry::file("a", 0).build().unwrap(); e.crc32 = Some(1);'
  'FileAttributes::windows write|E0616|let mut a = unified_archive::entry::FileAttributes::default(); a.windows = Some(1);'
  'ExtractionOptions::overwrite write|E0616|let mut o = unified_archive::ExtractionOptions::new("."); o.overwrite = true;'
  'ExtractionOptions::destination read|E0616|let o = unified_archive::ExtractionOptions::new("."); let _ = &o.destination;'
  'CompressionOptions::format write|E0616|let mut o = unified_archive::CompressionOptions::for_writable(unified_archive::WritableFormat::ZIP); o.format = unified_archive::ArchiveFormat::Tar;'
  'CompressionOptions::level read|E0616|let o = unified_archive::CompressionOptions::for_writable(unified_archive::WritableFormat::ZIP); let _ = o.level;'
  'ModificationOptions::create_backup write|E0616|let mut o = unified_archive::ModificationOptions::new(); o.create_backup = true;'
  'ResultWithWarnings::value read|E0616|let r = unified_archive::ResultWithWarnings::ok(1u8); let _ = r.value;'
  'ArchiveEntry struct literal|E0639|let _ = unified_archive::ArchiveEntry { path: String::new(), ..Default::default() };'
  # Output-only types have no public constructor, so these probe through a
  # borrow instead of building a value — the visibility error is reported
  # either way, and requiring a constructor would be testing the wrong thing.
  'ValidationReport::failed read|E0616|fn probe(r: &unified_archive::ValidationReport) { let _ = &r.failed; }'
  'ValidationReport::validated read|E0616|fn probe(r: &unified_archive::ValidationReport) { let _ = r.validated; }'
  'StreamChecksum::check_type read|E0616|fn probe(c: &unified_archive::StreamChecksum) { let _ = c.check_type; }'
  'StreamChecksum::crc32 read|E0616|fn probe(c: &unified_archive::StreamChecksum) { let _ = c.crc32; }'
)

# ONE compilation unit, ONE `cargo check`, one probe per line.
#
# This started as a loop that rewrote `src/main.rs` and re-invoked cargo per
# probe, and that was not merely slow — it was WRONG. Cargo decides a local
# source is fresh by mtime, and fifteen rewrites inside the same second look
# unchanged to it, so as soon as one probe type-checked its success was
# cached and every later probe reported "compiled" whatever its body said.
# The failure mode is the dangerous direction: a demotion that had silently
# regressed would have been reported as fifteen passes.
#
# Putting every probe on its own line of one file removes the loop, so there
# is nothing to go stale: rustc reports all fifteen diagnostics in a single
# pass, each carrying its own line, and a probe that type-checked is simply
# one with no diagnostic on its line.
# Probe N is written to line N+1 (the file starts at line 1).
BODY_START=1
: > "$SCRATCH/src/main.rs"
line=0
for probe in "${PROBES[@]}"; do
    body="${probe##*|}"
    case "$body" in
        # Already a whole item; the rest are statements needing a wrapper.
        fn\ *) printf '%s\n' "$body" >> "$SCRATCH/src/main.rs" ;;
        *)     printf 'fn probe_%03d() { %s }\n' "$line" "$body" >> "$SCRATCH/src/main.rs" ;;
    esac
    line=$((line + 1))
done
printf 'fn main() {}\n' >> "$SCRATCH/src/main.rs"

# First prove that an ordinary consumer builds. A dependency failure cannot
# establish that any field is public. Use a separate target/file, rather than
# overwriting main.rs and risking the same-second freshness bug described above.
cat > "$SCRATCH/src/bin/setup.rs" <<'EOF'
fn main() {
    let entry = unified_archive::ArchiveEntry::file("a", 0).build().unwrap();
    let _ = entry.path();
}
EOF
if ! setup_out="$(cd "$SCRATCH" && cargo check --bin setup --message-format=short 2>&1)"; then
    printf 'SETUP FAILED: the consumer or its dependencies did not compile. No encapsulation verdict.\n%s\n' "$setup_out" >&2
    exit 2
fi
echo "setup consumer compiled"

out="$(cd "$SCRATCH" && cargo check --bin encapsulation-probe --message-format=short 2>&1)"
checker_status=$?

pass=0; fail=0; idx=0
for probe in "${PROBES[@]}"; do
    label="${probe%%|*}"; rest="${probe#*|}"; code="${rest%%|*}"
    lineno=$((BODY_START + idx))
    idx=$((idx + 1))
    diag="$(printf '%s' "$out" | grep "src/main\.rs:${lineno}:" || true)"
    if [ -z "$diag" ]; then
        printf 'FAIL  %-40s missing expected diagnostic on line %s (checker exit %s)\n' \
            "$label" "$lineno" "$checker_status"
        fail=$((fail + 1))
    elif printf '%s' "$diag" | grep -q "$code"; then
        printf 'ok    %-40s rejected with %s\n' "$label" "$code"
        pass=$((pass + 1))
    else
        printf 'FAIL  %-40s rejected, but not with %s:\n%s\n' "$label" "$code" "$diag"
        fail=$((fail + 1))
    fi
done

printf '\n%d probes rejected as expected, %d unexpected\n' "$pass" "$fail"
if [ "$fail" -ne 0 ]; then
    printf '\nFull checker output:\n%s\n' "$out"
    exit 1
fi
