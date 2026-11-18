#!/usr/bin/env bash
#
# Generate the 7z test fixtures this crate cannot produce itself.
#
# NEVER call this from build.rs, from a #[test], from a cargo alias, or from
# any other part of the compile/build/test pipeline — same rule, and the same
# reason, as scripts/generate-rar-fixtures.sh: it shells out to an external
# archiver that is not a build dependency. Run it by hand when a fixture must
# change, commit the bytes, and let the suite consume the committed bytes.
#
# Usage:
#   scripts/generate-7z-fixtures.sh              # generate anything missing
#   scripts/generate-7z-fixtures.sh --force      # regenerate everything
#   SEVENZ_BIN=/path/to/7zz scripts/generate-7z-fixtures.sh

set -euo pipefail

SEVENZ_BIN="${SEVENZ_BIN:-7zz}"
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixtures="$repo_root/tests/fixtures"

force=0
[[ "${1:-}" == "--force" ]] && force=1

if ! command -v "$SEVENZ_BIN" >/dev/null 2>&1; then
    echo "error: the 7-Zip CLI was not found (looked for: $SEVENZ_BIN)." >&2
    echo "       Install it with: brew install sevenzip" >&2
    exit 2
fi

staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT

want() {
    if [[ $force -eq 0 && -e "$fixtures/$1" ]]; then
        echo "skip  $1 (exists; pass --force to regenerate)"
        return 1
    fi
    return 0
}

# R0002-0049: a multipart fixture and its paired reference are ONE artifact.
#
# `want test_split.7z.001` was the sole condition for producing the whole split
# set plus the single-file reference. With `.001` present but `.002` missing —
# a half-finished earlier run, a partial checkout — nothing was regenerated and
# the script reported "skip", leaving the tests to fail against an incomplete
# set. Ask about every required member instead, and regenerate if any is absent.
want_set() {
    local missing=()
    local name
    for name in "$@"; do
        [[ -e "$fixtures/$name" ]] || missing+=("$name")
    done
    if [[ $force -eq 0 && ${#missing[@]} -eq 0 ]]; then
        echo "skip  $1 … (complete; pass --force to regenerate)"
        return 1
    fi
    if [[ $force -eq 0 ]]; then
        echo "note  regenerating the whole set — missing: ${missing[*]}"
    fi
    return 0
}

made=()

# The split set's parts, and the numeric namespace they live in. The
# single-file reference `test_split_whole.7z` has no numeric suffix, so the
# pattern never matches it.
split_parts=(test_split.7z.001 test_split.7z.002 test_split.7z.003 test_split.7z.004)
split_glob='test_split.7z.[0-9][0-9][0-9]'

# Files in the split set's namespace that the set does not name. A later part
# carries no header to say which archive it belongs to, so the crate reads
# whatever numbered siblings it finds as the continuation of `.001`.
stray_split_parts() {
    local path base name known
    while IFS= read -r path; do
        base="$(basename "$path")"
        known=0
        for name in "${split_parts[@]}"; do
            [[ "$name" == "$base" ]] && known=1
        done
        [[ $known -eq 1 ]] || echo "$base"
    done < <(find "$fixtures" -maxdepth 1 -name "$split_glob" 2>/dev/null | sort)
    return 0
}

# test_split.7z.001 .. — a numerically split volume set (OI-0080-004).
#
# A 7z volume set is a PLAIN BYTE SPLIT of one archive: no part carries a
# header, a footer, or a volume number. Only part 1 begins with the 7z magic;
# every later part is raw payload bytes. That is why the crate reads a set by
# concatenating the members rather than by parsing per-volume metadata, and it
# is why this fixture is generated with a real archiver instead of by hand —
# the property under test is that OUR reassembly matches 7-Zip's.
#
# The payload is random so that -mx0 (store) leaves it incompressible and -v
# actually splits it; a compressible payload would collapse into one volume.
# R0002-0048: the destination is not touched until a complete replacement has
# been generated AND validated in staging. This block used to `rm -f` the
# committed parts first, so a failure anywhere after that — a missing archiver,
# a full disk — left the repository with no fixture at all and nothing to
# recover from. Generation happens in `$staging`, validation happens there too,
# and the install at the end of the script is the only thing that writes into
# `$fixtures`.
#
# R0003-0042: a numbered file the set does not name makes it incomplete as
# surely as a missing one, so it is regenerated, and the retire step after
# publication removes what the new set does not contain.
split_stray="$(stray_split_parts | tr '\n' ' ')"
regenerate_split=0
if [[ $force -eq 0 && -n "$split_stray" ]]; then
    echo "note  regenerating the whole set — not part of it: ${split_stray% }"
    regenerate_split=1
elif want_set "${split_parts[@]}" test_split_whole.7z; then
    regenerate_split=1
fi
if [[ $regenerate_split -eq 1 ]]; then
    head -c 200000 /dev/urandom > "$staging/split_payload.bin"
    printf 'tail entry after the split payload\n' > "$staging/tail_marker.txt"
    ( cd "$staging" && "$SEVENZ_BIN" a -bso0 -bsp0 -mx0 -v64k test_split.7z \
        split_payload.bin tail_marker.txt >/dev/null )
    for part in "$staging"/test_split.7z.0*; do
        made+=("$(basename "$part")")
    done
    # The reference single-file archive of the same content, so a test can
    # assert the two list identically.
    ( cd "$staging" && "$SEVENZ_BIN" a -bso0 -bsp0 -mx0 test_split_whole.7z \
        split_payload.bin tail_marker.txt >/dev/null )
    made+=("test_split_whole.7z")
fi

if [[ ${#made[@]} -eq 0 ]]; then
    echo "nothing to do."
    exit 0
fi

# R0002-0050: verify BEFORE installing, and let verification fail.
#
# The checks used to run after the fixtures had already been copied into place,
# and each was the left side of an `&&` list — so `set -e` did not abort on a
# failed check and the final `echo` returned success. A corrupt fixture was
# published and the script said it had passed. They now run against staging,
# their status is checked explicitly, and a failure aborts before anything is
# installed.
echo
echo "=== verification (staging, before install) ==="
cat "$staging"/test_split.7z.0* > "$staging/rejoined.7z"
if ! "$SEVENZ_BIN" t -bso0 "$staging/rejoined.7z" >/dev/null; then
    echo "error: the rejoined split set does not test clean — refusing to install." >&2
    exit 1
fi
echo "rejoined set tests OK"
if ! "$SEVENZ_BIN" t -bso0 "$staging/test_split_whole.7z" >/dev/null; then
    echo "error: the whole-archive reference does not test clean — refusing to install." >&2
    exit 1
fi
echo "whole archive tests OK"

for name in "${made[@]}"; do
    cp "$staging/$name" "$fixtures/$name"
done

# R0003-0042: retire numbered parts the new set no longer has — after
# publication, so a failure above never removes a committed part (R0002-0048),
# and only for a set this run regenerated: a skipped set has no parts in
# staging, so every committed part would look stale.
if [[ $regenerate_split -eq 1 ]]; then
    while IFS= read -r stale; do
        base="$(basename "$stale")"
        [[ -e "$staging/$base" ]] || { echo "retire $base (no longer part of the set)"; rm -f "$stale"; }
    done < <(find "$fixtures" -maxdepth 1 -name "$split_glob" 2>/dev/null)
fi

echo
echo "=== generated ==="
for name in "${made[@]}"; do
    printf '%s  %s\n' "$(shasum -a 256 "$fixtures/$name" | cut -d' ' -f1)" "$name"
done

echo
echo "Next: update tests/fixtures/README.md in the same commit."
