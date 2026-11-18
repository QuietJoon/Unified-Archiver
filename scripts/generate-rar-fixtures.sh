#!/usr/bin/env bash
#
# Generate the RAR test fixtures that this crate cannot produce itself.
#
# NEVER call this from build.rs, from a #[test], from a cargo alias, or from
# any other part of the compile/build/test pipeline. It shells out to the
# proprietary RARLAB `rar` CLI, which is not a build dependency, is not
# present on most machines, and on macOS is stalled by syspolicyd for roughly
# a minute per invocation. Run it by hand when a fixture must change, commit
# the bytes, and let the test suite consume the committed bytes.
#
# The crate can only *read* RAR; the external creation lane is gated on
# cfg(all(target_os = "windows", feature = "external-rar-create")). So the
# recovery-record and multi-volume fixtures have to come from `rar` — see
# ticgit 8c29f8 (fixture gap) and d3cfce (missing-volume behaviour).
#
# Usage:
#   scripts/generate-rar-fixtures.sh              # generate anything missing
#   scripts/generate-rar-fixtures.sh --force      # regenerate everything
#   RAR_BIN=/path/to/rar scripts/generate-rar-fixtures.sh
#
# After running, update the FIXTURE_RECOVERY table in
# tests/recovery_percentage_edge_cases.rs and the entries in
# tests/fixtures/README.md in the same commit.

set -euo pipefail

RAR_BIN="${RAR_BIN:-rar}"
UNRAR_BIN="${UNRAR_BIN:-unrar}"
PASSWORD="test123"

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixtures="$repo_root/tests/fixtures"

force=0
[[ "${1:-}" == "--force" ]] && force=1

if ! command -v "$RAR_BIN" >/dev/null 2>&1; then
    cat >&2 <<MSG
error: the RARLAB \`rar\` CLI was not found (looked for: $RAR_BIN).

This script is the only way these fixtures can be produced; the crate itself
cannot create RAR archives outside the Windows-only external-rar-create lane.
Install the proprietary CLI (macOS: \`brew install --cask rar\`) or set RAR_BIN.
MSG
    exit 2
fi

# macOS: the first exec of an unnotarised binary is serialised behind
# syspolicyd and takes about a minute. Later execs in the same run are
# usually faster, but do not count on it — never put this on a timeout
# shorter than a couple of minutes, and never inside a test.
echo "note: each \`rar\` invocation may stall ~1 minute on macOS (syspolicyd)."

# An explicit template, so TMPDIR is honoured: macOS `mktemp -d` with no
# template ignores it and always uses the per-user /var/folders directory.
staging="$(mktemp -d "${TMPDIR:-/tmp}/ua-rar-fixtures.XXXXXX")"
trap 'rm -rf "$staging"' EXIT

# Small payload: byte-identical to the one behind test.rar, so the recovery
# fixtures differ from it only by the recovery record.
printf 'Hello, RAR World!\n' > "$staging/test_file.txt"

# Large, incompressible-by-store payload for volume splitting. Deterministic
# so a regeneration produces the same content (not the same bytes — rar
# stamps timestamps into headers).
: > "$staging/volume_payload.bin"
for i in $(seq 0 1023); do
    printf 'unified-archive multi-volume fixture block %04d ' "$i" >> "$staging/volume_payload.bin"
done

# A second, tiny file to sit AFTER the split one. The three-volume fixture
# above holds a single logical entry, so every extraction walk reaches its
# target before any continuation header can be mis-counted. Index alignment
# only breaks when a split entry is SKIPPED and the walk carries on, which
# needs something after it to walk to (ticgit 3b4d15 remainder).
printf 'tail marker after the split file\n' > "$staging/tail_marker.txt"

# Two 2900-byte files for the volume-boundary set (6. below). The names are
# part of the fixture: header sizes depend on them, and the volume size there
# is tuned to them.
: > "$staging/first.bin"
: > "$staging/second.bin"
for i in $(seq 0 99); do
    printf 'boundary fixture first  %04d\n' "$i" >> "$staging/first.bin"
    printf 'boundary fixture second %04d\n' "$i" >> "$staging/second.bin"
done
# Whole-second mtimes. A sub-second mtime makes rar add a high-precision time
# record to each file header, 13 bytes that would move the volume boundary
# the set depends on — and whether the filesystem keeps sub-second times
# (APFS does, HFS+ does not) must not decide the fixture's shape.
touch -t 202601010000.00 "$staging/first.bin" "$staging/second.bin"

want() {
    local target="$1"
    if [[ $force -eq 0 && -e "$fixtures/$target" ]]; then
        echo "skip  $target (exists; pass --force to regenerate)"
        return 1
    fi
    return 0
}

# Read one RAR5 volume's own account of where it sits in its set: prints
# "<volume index> <more>", where the index is 0 for the first volume (whose
# main header stores no number) and `more` is the end-of-archive header's
# "another volume follows" flag (1) or 0 for the volume that ends the set.
# Returns 1, printing nothing, for anything that is not a whole RAR5 volume —
# a truncated file never reaches its end-of-archive header.
#
# Every RAR5 block starts with a CRC32, a vint header size, a vint type and
# vint flags; flag 0x0001 adds a vint extra-area size and 0x0002 a vint
# data size, and the next block starts after the header and its data. A
# non-final volume is padded with zeros after its end-of-archive header, so
# the header has to be walked to, not read from the file's tail.
rar5_volume_info() {
    local file="$1" size off=8 body hsize htype hflags dsize aflags volume=-1 p v
    local -a bytes
    [[ "$(head -c 8 "$file" | od -An -tx1 | tr -d ' \n')" == "526172211a070100" ]] || return 1
    size=$(wc -c < "$file" | tr -d ' ')
    while (( off + 4 < size )); do
        read -r -a bytes <<< "$(od -An -v -tu1 -j "$off" -N 64 "$file" | tr '\n' ' ')"
        p=4
        read_vint || return 1; hsize=$v
        body=$((off + p))
        read_vint || return 1; htype=$v
        read_vint || return 1; hflags=$v
        if (( hflags & 1 )); then read_vint || return 1; fi
        dsize=0
        if (( hflags & 2 )); then read_vint || return 1; dsize=$v; fi
        case "$htype" in
            1)  # main archive header: 0x0001 volume, 0x0002 volume number follows
                read_vint || return 1; aflags=$v
                (( aflags & 1 )) || return 1
                volume=0
                if (( aflags & 2 )); then read_vint || return 1; volume=$v; fi ;;
            5)  # end of archive: 0x0001 "not the last volume"
                (( volume >= 0 )) || return 1
                read_vint || return 1
                echo "$volume $(( v & 1 ))"
                return 0 ;;
        esac
        (( hsize > 0 )) || return 1
        off=$((body + hsize + dsize))
    done
    return 1
}

# One RAR5 vint from the caller's ${bytes[@]} at index $p: value in $v, $p
# advanced. Returns 1 if the bytes run out first.
read_vint() {
    local b s=0
    v=0
    while (( p < ${#bytes[@]} && s < 64 )); do
        b=${bytes[p]}
        p=$((p + 1))
        v=$(( v | ((b & 127) << s) ))
        (( b < 128 )) && return 0
        s=$((s + 7))
    done
    return 1
}

# Why the volume set whose parts are `<stem>1.rar`, `<stem>2.rar`, … is not a
# complete set on disk, or nothing when it is. Complete means: the parts are
# numbered 1..N with no gap and nothing past N, each part's main header names
# its own slot, every part before N says another volume follows, and part N
# says it is the last one.
volume_set_problem() {
    local stem="$1" count i info
    count=$(find "$fixtures" -maxdepth 1 -name "$stem*.rar" 2>/dev/null | wc -l | tr -d ' ')
    if [[ "$count" -eq 0 ]]; then
        echo "no parts present"
        return 0
    fi
    for (( i = 1; i <= count; i++ )); do
        if [[ ! -e "$fixtures/$stem$i.rar" ]]; then
            echo "part $i is missing ($count file(s) match ${stem}*.rar)"
            return 0
        fi
        if ! info=$(rar5_volume_info "$fixtures/$stem$i.rar"); then
            echo "$stem$i.rar is not a whole RAR5 volume"
            return 0
        fi
        if [[ "${info% *}" -ne $((i - 1)) ]]; then
            echo "$stem$i.rar holds volume $(( ${info% *} + 1 )) of its set"
            return 0
        fi
        if [[ $i -lt $count && "${info#* }" -ne 1 ]]; then
            echo "$stem$i.rar ends its set, but $((count - i)) more part(s) follow it"
            return 0
        fi
        if [[ $i -eq $count && "${info#* }" -ne 0 ]]; then
            echo "$stem$i.rar says another volume follows, but it is the last part present"
            return 0
        fi
    done
    return 0
}

# R0002-0049: a multi-volume set is ONE artifact.
#
# The two multipart groups keyed only on `part1`, so with part1 present and a
# later part missing — a half-finished earlier run, a partial checkout —
# nothing was regenerated and the script said "skip", leaving the tests to run
# against an incomplete set. Regenerate unless the set is complete.
#
# The part COUNT is decided by the archiver (`-v20k` against a payload of a
# given size) and is not hard-coded here. Counting matching names cannot
# prove a set complete — parts 1 and 2 of three, or 1 and 3, pass any lower
# bound (R0003-0037) — so the volumes themselves are read: the set must be
# contiguous and its last part must be the one that ends it.
want_volume_set() {
    local first="$1" glob="$2"
    local problem
    [[ $force -eq 0 ]] || return 0
    problem=$(volume_set_problem "${first%1.rar}")
    if [[ -z "$problem" ]]; then
        echo "skip  $glob (complete set; pass --force to regenerate)"
        return 1
    fi
    echo "note  regenerating $glob — $problem"
    return 0
}

# rar `a` updates an existing archive rather than replacing it, so clear the
# target first or a regeneration silently keeps stale entries.
run_rar() {
    echo "rar   $*"
    ( cd "$staging" && "$RAR_BIN" "$@" )
}

made=()

# 1. test_recovery.rar — a real 5% recovery record, so MHFL_RECOVERY (0x0008)
#    is set in the RAR5 main header. Before this script existed the committed
#    file was byte-identical to test.rar and carried no recovery record at
#    all, which left the positive branch of the recovery-percentage contract
#    with no fixture anywhere in the repository (R0001-0088).
# 0. test_blake2.rar — RAR5 with a BLAKE2 file hash (`-htb`) instead of the
#    default CRC32. The UnRAR SDK stores both in one union
#    (`hash.hpp`: `union { uint CRC32; byte Digest[SHA256_DIGEST_SIZE]; }`)
#    and `dll.cpp` assigns `D->FileCRC = hd->FileHash.CRC32` before it
#    switches on the hash type — so for a BLAKE2 entry that field aliases the
#    first four digest bytes. Without this fixture nothing in the tree
#    exercises a non-CRC32 RAR hash: every other .rar here is CRC32, so the
#    bug (R0002-0003) was invisible to the whole suite. Measured on this
#    fixture: before the fix the entry reported crc32 = Some(776225897); it
#    now reports None.
if want "test_blake2.rar"; then
    rm -f "$staging/test_blake2.rar"
    run_rar a -htb -ep -idq test_blake2.rar test_file.txt
    made+=("test_blake2.rar")
fi

# 0b. test_longname.rar — a RAR5 entry whose archive-internal path is 1464
#    characters long, built with `-ap` so no such path has to exist on disk
#    (macOS PATH_MAX is 1024, so it could not). `dll.cpp` copies names into the
#    fixed 1024-wide-char `FileNameW` field with the truncating `wcsncpyz`, so
#    before R0002-0025 this entry was listed under a shortened path — able to
#    collide with a real sibling, or be addressed by a name the archive does
#    not contain. Nothing else in the tree has a name near that limit.
if want "test_longname.rar"; then
    rm -f "$staging/test_longname.rar"
    long_prefix=""
    for i in 1 2 3 4 5 6 7 8; do
        seg=$(printf 'd%.0s' $(seq 1 180))
        long_prefix="${long_prefix}${seg}${i}/"
    done
    run_rar a -ep -idq -ap"${long_prefix%/}" test_longname.rar test_file.txt
    made+=("test_longname.rar")
fi

# 0c. test_mode000.rar — a RAR5 entry archived with Unix mode 000.
#
#    `rar` has to READ a file to archive it, and mode 000 denies the owner, so
#    the mode bits are cleared while an ACL grants this user read access: the
#    bits `rar` records are 000, but the open still succeeds. That is
#    macOS/Linux-specific and the whole fixture is skipped where neither ACL
#    tool exists — the committed archive is what the tests use.
#
#    R0002-0026: the RAR memory-extraction path staged the entry, restored the
#    archived mode onto its own private staging file, and then failed to reopen
#    it — a decompression that had already succeeded reported
#    "Permission denied" to a non-root caller.
if want "test_mode000.rar"; then
    rm -f "$staging/test_mode000.rar"
    printf 'nobody may read me\n' > "$staging/mode000.txt"
    chmod 000 "$staging/mode000.txt"
    acl_ok=0
    if chmod +a "$(id -un) allow read" "$staging/mode000.txt" 2>/dev/null; then
        acl_ok=1                        # macOS
    elif setfacl -m "u:$(id -un):r" "$staging/mode000.txt" 2>/dev/null; then
        acl_ok=1                        # Linux (acl package)
    fi
    if [ "$acl_ok" -eq 1 ]; then
        run_rar a -ep -idq test_mode000.rar mode000.txt
        made+=("test_mode000.rar")
    else
        echo "skip  test_mode000.rar (no usable ACL tool; mode 000 cannot be read to archive it)"
    fi
    chmod 600 "$staging/mode000.txt" 2>/dev/null || true
fi

if want "test_recovery.rar"; then
    rm -f "$staging/test_recovery.rar"
    run_rar a -rr5p -ep -idq test_recovery.rar test_file.txt
    made+=("test_recovery.rar")
fi

# 1b. RAR 6.10 and newer store recovery percentages above 255 as a vint.
#     Keep an encoder-produced fixture alongside the synthetic parser cases
#     so the public Option<u16> accessor is checked against real bytes.
if want "test_recovery_300.rar"; then
    run_rar a -rr300p -ep -idq test_recovery_300.rar test_file.txt
    made+=("test_recovery_300.rar")
fi

# 2. test_encrypted_recovery.rar — header encryption (-hp) *and* a recovery
#    record, the combination that exercises parse_recovery_percentage's
#    second file open against an encrypted archive (R0001-0089). -hp, not -p:
#    the whole header is encrypted, so the archive cannot even be listed
#    without the password.
if want "test_encrypted_recovery.rar"; then
    rm -f "$staging/test_encrypted_recovery.rar"
    run_rar a "-hp$PASSWORD" -rr5p -ep -idq test_encrypted_recovery.rar test_file.txt
    made+=("test_encrypted_recovery.rar")
fi

# 3. test_encrypted_data_recovery.rar — data encryption (-p) *plus* a
#    recovery record. Unlike -hp the headers stay readable, so this is the
#    fixture that actually exercises parse_recovery_percentage's second file
#    open against an encrypted archive and gets an answer out of it
#    (R0001-0089 item 2). The -hp fixture above covers the case where the
#    header cannot be read at all.
if want "test_encrypted_data_recovery.rar"; then
    rm -f "$staging/test_encrypted_data_recovery.rar"
    run_rar a "-p$PASSWORD" -rr5p -ep -idq test_encrypted_data_recovery.rar test_file.txt
    made+=("test_encrypted_data_recovery.rar")
fi

# 4. test_multivol.part1.rar .. — a genuine multi-volume set. -m0 (store)
#    keeps the payload incompressible so -v20k actually splits it, which a
#    compressed 48 KiB of repeating text would not. Needed for the
#    missing-volume test: the UnRAR volume-change callback must fail with a
#    bounded typed error instead of retrying forever (ticgit d3cfce).
# R0002-0048: the committed parts are NOT removed here. This block used to
# `rm -f "$fixtures"/…` before invoking `rar`, so a failure anywhere after that
# — a missing archiver, a full disk, a quarantined binary — left the repository
# with no fixture and nothing to recover from. Staging is cleared instead, and
# the install at the end of the script is the only writer into `$fixtures`.
# Obsolete parts from a set that shrank are retired there, after publication.
if want_volume_set "test_multivol.part1.rar" "test_multivol.part*.rar"; then
    rm -f "$staging"/test_multivol.part*.rar
    run_rar a -m0 -v20k -ep -idq test_multivol.rar volume_payload.bin
    for part in "$staging"/test_multivol.part*.rar; do
        made+=("$(basename "$part")")
    done
fi

# 5. test_multivol_tail.part1.rar .. — a volume set whose FIRST entry is
#    split across volumes and whose SECOND entry follows it. This is the
#    shape that catches index drift in the extraction walks: UnRAR collapses
#    continuation headers only under RAR_OM_LIST, and this crate opens with
#    RAR_OM_EXTRACT, so a walk that skips the split entry (a selective
#    extract_by_ids, or extract_file seeking a later id) is handed the
#    part-2 header with RHDF_SPLITBEFORE set and counts it as another entry.
#    test_multivol.part1.rar cannot show this because it holds one entry.
#    Argument order is storage order, so volume_payload.bin splits and
#    tail_marker.txt lands after it (ticgit 3b4d15 remainder).
if want_volume_set "test_multivol_tail.part1.rar" "test_multivol_tail.part*.rar"; then
    rm -f "$staging"/test_multivol_tail.part*.rar
    run_rar a -m0 -v20k -ep -idq test_multivol_tail.rar volume_payload.bin tail_marker.txt
    for part in "$staging"/test_multivol_tail.part*.rar; do
        made+=("$(basename "$part")")
    done
fi

# 6. test_multivol_boundary.part1.rar / .part2.rar — two whole files, the
#    first exactly filling volume 1 (`-v3044b`, tuned to these names and
#    sizes: 2900 data bytes plus volume 1's headers). rar 7 still ends volume 1
#    with a zero-length, split-after header for second.bin, and volume 2 holds
#    all of second.bin under a split-before header. That stub is what makes
#    UnRAR change volume while skipping a split entry; with it removed, volume
#    1 ends in an end-of-archive header carrying the next-volume flag, and the
#    change happens in RARReadHeaderEx's HEAD_ENDARC branch instead — the
#    other of the SDK's two volume-change sites. rar 7 cannot write that shape
#    (and has dropped RAR4 output), so `tests/consumed_volumes_test.rs` derives
#    it from these bytes at test time: delete the stub block from volume 1,
#    clear split-before on volume 2's header and refresh its CRC (ticgit
#    f8a4c499).
if want_volume_set "test_multivol_boundary.part1.rar" "test_multivol_boundary.part*.rar"; then
    rm -f "$staging"/test_multivol_boundary.part*.rar
    run_rar a -m0 -ma5 -v3044b -ep -idq test_multivol_boundary.rar first.bin second.bin
    for part in "$staging"/test_multivol_boundary.part*.rar; do
        made+=("$(basename "$part")")
    done
fi

# 7. test_multivol_gap.part1.rar .. — a whole entry in volume 1 BEFORE the
#    split one, and the tail entry after it. A member-fingerprint scan only
#    meets a missing volume between members if it decodes a member and then
#    walks across a volume to the next selected one, and no set above has
#    that shape: test_multivol and test_multivol_tail start with their split
#    entry, so nothing is decoded before the first volume change, and in the
#    boundary set the entry after the first file is the last one, so a scan
#    that reaches it decodes it rather than walking past it. Here entry 0
#    (test_file.txt) lies wholly in volume 1, volume_payload.bin spans all
#    three, and tail_marker.txt sits in volume 3.
#    tests/unrar_callback_context_test.rs removes a later volume once entry 0
#    has been decoded and checks that the missing volume is named (ticgit
#    e14287ce). Argument order is storage order.
if want_volume_set "test_multivol_gap.part1.rar" "test_multivol_gap.part*.rar"; then
    rm -f "$staging"/test_multivol_gap.part*.rar
    run_rar a -m0 -ma5 -v20k -ep -idq test_multivol_gap.rar test_file.txt volume_payload.bin tail_marker.txt
    for part in "$staging"/test_multivol_gap.part*.rar; do
        made+=("$(basename "$part")")
    done
fi

if [[ ${#made[@]} -eq 0 ]]; then
    echo "nothing to do."
    exit 0
fi

# R0002-0050: verify BEFORE installing, and let a failure fail the script.
#
# These checks used to run *after* the fixtures had been copied into place, and
# every failure was turned into `echo "WARN: …"` — which succeeds. A corrupt
# fixture was therefore published and the script exited 0 having printed a
# warning nobody had to act on. They now run against staging, a failure aborts
# before anything is installed, and "the verifier is not installed" is reported
# as its own outcome rather than folded into success.
verify_failures=0
if command -v "$UNRAR_BIN" >/dev/null 2>&1; then
    echo
    echo "=== unrar verification (staging, before install) ==="
    for name in "${made[@]}"; do
        case "$name" in
            test_multivol.part1.rar)
                "$UNRAR_BIN" t "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
            test_multivol.part*)
                : ;;  # covered by part1
            test_multivol_tail.part1.rar)
                "$UNRAR_BIN" t "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
            test_multivol_tail.part*)
                : ;;  # covered by part1
            test_multivol_boundary.part1.rar)
                "$UNRAR_BIN" t "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
            test_multivol_boundary.part*)
                : ;;  # covered by part1
            test_multivol_gap.part1.rar)
                "$UNRAR_BIN" t "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
            test_multivol_gap.part*)
                : ;;  # covered by part1
            test_encrypted_recovery.rar|test_encrypted_data_recovery.rar)
                "$UNRAR_BIN" t "-p$PASSWORD" "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
            *)
                "$UNRAR_BIN" t "$staging/$name" || verify_failures=$((verify_failures + 1)) ;;
        esac
    done
    if [[ "$verify_failures" -gt 0 ]]; then
        echo "error: $verify_failures fixture(s) failed \`unrar t\` — refusing to install." >&2
        echo "       the committed fixtures are untouched." >&2
        exit 1
    fi
    echo "all generated fixtures test clean"
else
    # Distinct from "verified": nothing was checked, and the caller should know
    # that before committing the result.
    echo
    echo "WARNING: $UNRAR_BIN is not installed, so NOTHING WAS VERIFIED." >&2
    echo "         Install unrar and re-run before committing these fixtures." >&2
fi

# Publication. The only writer into $fixtures, and it runs only after every
# available verifier has passed (R0002-0048 / R0002-0050).
for name in "${made[@]}"; do
    cp "$staging/$name" "$fixtures/$name"
done

# Retire parts left over from a set that shrank — after publication, so a
# failure above never removes a committed part (R0002-0048). Only a set this
# run regenerated can have shrunk: a set that was skipped has no parts in
# staging at all, and without this check every one of its committed parts
# looked "no longer part of the set" and was deleted (found adding the
# boundary set, ticgit f8a4c499).
for glob in "test_multivol.part*.rar" "test_multivol_tail.part*.rar" "test_multivol_boundary.part*.rar" \
    "test_multivol_gap.part*.rar"; do
    regenerated=0
    for name in "${made[@]}"; do
        # shellcheck disable=SC2053 # $glob is a pattern on purpose
        if [[ "$name" == $glob ]]; then
            regenerated=1
            break
        fi
    done
    [[ $regenerated -eq 1 ]] || continue
    while IFS= read -r stale; do
        base="$(basename "$stale")"
        [[ -e "$staging/$base" ]] || { echo "retire $base (no longer part of the set)"; rm -f "$stale"; }
    done < <(find "$fixtures" -maxdepth 1 -name "$glob" 2>/dev/null)
done

echo
echo "=== generated ==="
for name in "${made[@]}"; do
    printf '%s  %s\n' "$(shasum -a 256 "$fixtures/$name" | cut -d' ' -f1)" "$name"
done

echo
echo "Next: update FIXTURE_RECOVERY in tests/recovery_percentage_edge_cases.rs"
echo "      and the entries in tests/fixtures/README.md, in the same commit."
