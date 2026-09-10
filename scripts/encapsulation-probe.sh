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
#   TMPDIR=/Volumes/Temp/claude scripts/encapsulation-probe.sh
#
# Exit 0 = every probe was rejected with the expected error code.
# Exit 1 = a probe COMPILED, which means that field is still reachable.
# Exit 2 = setup failure (cargo missing, scratch dir unusable).

set -u

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCRATCH="${TMPDIR:-/tmp}/unified-archive-encapsulation-probe.$$"
trap 'rm -rf "$SCRATCH"' EXIT

command -v cargo >/dev/null 2>&1 || { echo "cargo not on PATH" >&2; exit 2; }
mkdir -p "$SCRATCH/src" || { echo "cannot create $SCRATCH" >&2; exit 2; }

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
#  \$REPO interpolates, which means backticks would run as commands.)
unified-archive = { path = "$REPO", default-features = false, features = ["read", "zip-read", "modify"] }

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

pass=0; fail=0
for probe in "${PROBES[@]}"; do
  label="${probe%%|*}"; rest="${probe#*|}"
  code="${rest%%|*}"; body="${rest#*|}"
  case "$body" in
    fn\ *) printf '%s\nfn main() {}\n' "$body" > "$SCRATCH/src/main.rs" ;;
    *)     printf 'fn main() { %s }\n' "$body" > "$SCRATCH/src/main.rs" ;;
  esac
  out="$(cd "$SCRATCH" && cargo build --quiet --message-format=short 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    printf 'FAIL  %-40s compiled — the field is still reachable\n' "$label"
    fail=$((fail + 1))
  elif printf '%s' "$out" | grep -q "$code"; then
    printf 'ok    %-40s rejected with %s\n' "$label" "$code"
    pass=$((pass + 1))
  else
    printf 'FAIL  %-40s failed, but not with %s:\n%s\n' "$label" "$code" "$out"
    fail=$((fail + 1))
  fi
done

printf '\n%d probes rejected as expected, %d unexpected\n' "$pass" "$fail"
[ "$fail" -eq 0 ] || exit 1
