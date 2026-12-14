#!/usr/bin/env bash
#
# The release gate: every verification lane, run once, recorded.
#
# WHAT THIS IS FOR. AD-0070 defines "CI" for this project as recorded
# per-platform verification rather than a hosted service. This script is the
# committed recipe half of that definition — the thing that makes a run
# repeatable by someone who was not there. The owner runs it on each platform
# they can reach; the record it prints goes under docs/verification/.
#
# A property is CI-covered when all four of these hold, and this script gives
# you three of them:
#   1. committed recipe          <- this file
#   2. a host that can observe   <- YOUR job: run it on the platform in question
#   3. native exit status, last  <- LANE_EXIT written after each stage terminates
#   4. bound to a fingerprint    <- the preamble below
#
# RUN IT IN THE FOREGROUND of a terminal you own. Not from a Claude background
# task, not from a daemon, not detached. A gate whose lifecycle nobody owns
# produces evidence nobody can trust, and this project has already lost one run
# that way. If it must outlive your terminal, use tmux and say so in the record.
#
# NEVER call this from build.rs, from a #[test], or from a cargo alias — same
# rule as scripts/generate-*-fixtures.sh, for the same reason.
#
# CARGO_TARGET_DIR IS NEVER SET OR OVERRIDDEN HERE, and --target-dir is never
# passed. That setting is machine-critical on the owner's host. The script
# records where cargo says the target dir is; it does not choose it.

set -uo pipefail   # deliberately NOT -e: each lane's status is captured, not fatal

usage() {
    cat <<'USAGE'
usage: scripts/release-gate.sh [options]

  --with-windows-check   add the Windows cfg-compile lane (L6). OWNER-INVOKED
                         ONLY: the Windows lane is on hold by the 2026-09-01
                         ruling, and an agent must not enable this to "just
                         check". Off by default.
  --with-cross-check     add the Linux cross-compile check lane (L7). Only
                         meaningful once OI-0080-001 is unparked. Off by default.
  --allow-contention     proceed even when foreign cargo/rustc processes are
                         running. Off by default, because a contended run is
                         slow enough to look hung and this host has stalled a
                         gate for 66 minutes that way.
  --artifacts DIR        where lane logs go. Default:
                         /Volumes/Temp/claude/gate/release-<date>-<sha>
                         DIR must not exist yet, or be an empty directory.
                         The run claims it by creating DIR/SUMMARY.md
                         exclusively before any lane, so only one run ever
                         writes into it; a run that loses the claim stops.
  -h, --help             this text

The script test lanes run test_measure_creation_memory.py,
test_generate_rar_integrity_fixtures.py and test_release_gate_fingerprint.py
with isolated Python. They use TMPDIR when set and the artifacts directory
otherwise.

exit status:
  0  every lane passed, the inputs held still, and all evidence was written
  1  a lane failed, the inputs changed or could not be re-read after the
     lanes, or evidence could not be written
  2  refused before any lane ran: a bad option, an artifacts directory this
     run could not claim, a fingerprint input that could not be collected,
     or a starting fingerprint that could not be written to SUMMARY.md.
     The artifacts, fingerprint and SUMMARY.md refusals name their cause
     on stderr as `release-gate: refused (<cause>)`.
  3  refused before any lane ran: another build is using this project's
     target directory
USAGE
}

# The documented refusal (see "exit status" in usage): prints
# `release-gate: refused (<cause>): <first line>` on stderr, each further
# argument on its own line indented by two spaces, and exits 2.
refuse() {
    local cause="$1" line
    shift
    echo "release-gate: refused (${cause}): $1" >&2
    shift
    for line in "$@"; do
        echo "  ${line}" >&2
    done
    exit 2
}

with_windows=0
with_cross=0
allow_contention=0
artifacts=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        --with-windows-check) with_windows=1; shift ;;
        --with-cross-check)   with_cross=1; shift ;;
        --allow-contention)   allow_contention=1; shift ;;
        # R0002-0042: `shift 2` with only one argument left fails, and this
        # script deliberately runs without `-e`, so the failed shift left "$@"
        # unchanged and the loop re-processed the same `--artifacts` forever.
        # Require the value before shifting.
        --artifacts)
            if [[ $# -lt 2 || -z "${2:-}" || "${2}" == -* ]]; then
                echo "--artifacts requires a directory argument" >&2
                exit 2
            fi
            artifacts="$2"; shift 2 ;;
        -h|--help)            usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# An unchecked `cd` would run every lane against whatever directory the caller
# happened to be in — the same class of silently-continuing failure as
# R0002-0047's unchecked evidence writes, so it is fixed alongside them.
cd "${repo_root}" || { echo "cannot cd to ${repo_root}" >&2; exit 2; }

short_sha="$(git rev-parse --short HEAD 2>/dev/null || echo nogit)"
today="$(date -u +%Y-%m-%d)"
# R0002-0043: every run gets its own directory, and its own identity.
#
# The default used to be `release-<date>-<sha>`, `mkdir -p` accepted it when it
# already existed, and every lane log and the summary were written with
# truncating redirection. Two runs of the same commit on the same day therefore
# overwrote each other's evidence in place, and nothing in the record said which
# run had produced it. A second run that failed could leave a directory whose
# contents were half from a first run that passed.
#
# `mkdir` without `-p` on the leaf fails if the directory already exists, so a
# run cannot silently adopt another's output. An explicitly supplied
# `--artifacts` may also name an empty directory the caller prepared (what
# `mktemp -d` gives a wrapper). "Empty" is only a reading, though, and two runs
# can both read it before either writes, so it is not the claim.
#
# R0003-0014: the claim is the exclusive creation of SUMMARY.md, the first
# thing any run writes into the directory (see "Claim" below). Exactly one
# process can create it; every other run stops before writing anything. This
# holds for the default path and for a directory this run made itself as well.
run_id="$(date -u +%Y%m%dT%H%M%SZ)-$$"
if [[ -n "${artifacts}" ]]; then
    mkdir -p "$(dirname "${artifacts}")"
    if ! mkdir_err="$(mkdir "${artifacts}" 2>&1)"; then
        if [[ ! -d "${artifacts}" ]]; then
            refuse artifacts-uncreatable "cannot create the" "artifacts directory ${artifacts}" "reason: ${mkdir_err}"
        elif ! listing="$(ls -A "${artifacts}" 2>&1)"; then
            # An unlistable directory is not known to be empty.
            refuse artifacts-unlistable "cannot list the" "artifacts directory ${artifacts}" "reason: ${listing}"
        elif [[ -z "${listing}" ]]; then
            : # empty: claimable, by whichever run creates SUMMARY.md first
        else
            refuse artifacts-not-empty "the artifacts directory" "${artifacts}" "already exists and is not empty. Pass a path that does not exist yet," "or an empty directory, so this run's evidence cannot be mixed with" "another run's."
        fi
    fi
else
    artifacts="/Volumes/Temp/claude/gate/release-${today}-${short_sha}-${run_id}"
    mkdir -p "$(dirname "${artifacts}")"
    mkdir "${artifacts}"
fi
summary="${artifacts}/SUMMARY.md"

# Where cargo will actually build. Read, never set — that setting is
# machine-critical here. Used by the contention audit below to tell a build
# that would serialise against this one from a build that merely shares a CPU.
target_dir="$(cargo metadata --format-version 1 --no-deps 2>/dev/null \
    | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"

# --- Preamble: the fingerprint. Condition 4. -------------------------------
# R0002-0044: hash the CONTENT of what will be compiled, not the status text.
#
# The digest was `git status --porcelain` plus `git diff`. `git diff` shows only
# unstaged changes, and `--porcelain` gives status letters and paths for
# untracked files — not their bytes. So editing an already-staged blob, or
# changing the contents of an existing untracked source, left both inputs
# identical and the fingerprint unchanged: two different trees, one digest.
#
# `git diff HEAD` covers staged and unstaged tracked changes together, and the
# untracked files are hashed by content through `git hash-object`. Build
# configuration is included explicitly because it changes what the lanes mean.
#
# R0003-0002: every git input above is relative to HEAD, so moving HEAD from
# one clean commit to another left them all empty and the digest unchanged,
# while later lanes compiled a different tree. The digest therefore starts with
# the commit itself, and the diff is taken against that same id. It is the
# COMMIT id, not the tree id: it is what the preamble records as `commit`, so
# the digest binds the very id the record names. It also moves when only commit
# metadata changes (an amend of the message), which costs a re-run, never a
# wrong attribution.
#
# R0003-0013: for a binary file, plain `git diff` prints "Binary files ...
# differ" under an index line of ABBREVIATED blob ids, so two versions of a
# tracked fixture were told apart only by a prefix of seven hex digits (the
# default abbreviation). `--binary` puts the bytes in the stream as a patch and
# `--full-index` the full ids; a deleted tracked file is a deletion in that
# patch, not an error. `--no-ext-diff` and `--no-textconv` keep a
# contributor's diff drivers out of what is hashed.
#
# R0003-0016: a digest is evidence only if every input was read. Each required
# input either contributes its bytes or makes the function fail, saying which;
# nothing goes to /dev/null. A build file that is absent is skipped, but one
# that exists and cannot be hashed fails. The explicit `return 0` matters: the
# loop's last test is false whenever .cargo/config.toml is absent, and that
# used to be the function's status.
fingerprint_inputs() {
    local commit="$1" status="$2" f
    printf 'commit %s\n' "${commit}" || return 1
    # $2 is the caller's one `git status --porcelain` read. Command
    # substitution dropped only the newline that ends its last line, so this
    # prints the bytes git printed; a clean tree printed nothing, and so does this.
    if [[ -n "${status}" ]]; then
        printf '%s\n' "${status}" || return 1
    fi
    git diff --binary --full-index --no-ext-diff --no-textconv "${commit}" -- \
        || { echo "fingerprint: git diff against ${commit} failed" >&2; return 1; }
    # Untracked, respecting .gitignore: content, not just names.
    git ls-files --others --exclude-standard -z \
        | while IFS= read -r -d '' f; do
            if [[ -L "${f}" ]]; then
                printf 'fingerprint: untracked-symlink: %q; move it outside the checkout or replace it with a regular file\n' "${f}" >&2
                return 1
            fi
            git hash-object -- "${f}" \
                || { printf 'fingerprint: untracked-hash-failed: %q\n' "${f}" >&2; return 1; }
        done \
        || { echo "fingerprint: hashing the untracked files failed" >&2; return 1; }
    # These decide what every lane compiles, tracked or not.
    for f in Cargo.toml Cargo.lock rust-toolchain rust-toolchain.toml .cargo/config.toml; do
        [[ -e "${f}" || -L "${f}" ]] || continue
        { printf '%s ' "${f}" && shasum -a 256 "${f}"; } \
            || { echo "fingerprint: cannot hash ${f}" >&2; return 1; }
    done
    return 0
}

# Prints "<commit> <digest> <clean|DIRTY>", or fails with the reason on stderr.
# The label comes from the same `git status --porcelain` read the digest
# hashes, so the label and the hashed status cannot disagree. `pipefail` is set
# inside the substitution, so a failed input fails the digest whatever the
# options at the top of this file say.
fingerprint() {
    local commit sum status state
    commit="$(git rev-parse --verify HEAD)" \
        || { echo "fingerprint: cannot resolve HEAD to a commit" >&2; return 1; }
    status="$(git status --porcelain)" \
        || { echo "fingerprint: git status failed" >&2; return 1; }
    state=clean
    [[ -n "${status}" ]] && state=DIRTY
    sum="$(set -o pipefail; fingerprint_inputs "${commit}" "${status}" | shasum -a 256)" || return 1
    sum="${sum%% *}"
    if [[ ! "${sum}" =~ ^[0-9a-f]{64}$ ]]; then
        echo "fingerprint: shasum produced no digest" >&2
        return 1
    fi
    printf '%s %s %s\n' "${commit}" "${sum}" "${state}"
}

if ! start_fingerprint="$(fingerprint)"; then
    refuse fingerprint-unavailable "the starting input" "fingerprint could not be collected (reason above). No lane has run:" "a digest of inputs that were not read certifies nothing."
fi
# Parameter expansion, not `read <<<`: bash 3.2 backs a here-string with a
# temp file, and splitting three words needs no I/O.
start_commit="${start_fingerprint%% *}"
worktree_state="${start_fingerprint##* }"
tree_digest="${start_fingerprint#* }"
tree_digest="${tree_digest%% *}"
dirty_digest="${worktree_state} sha256=${tree_digest}"

preamble="$(
    echo "# Release gate — ${today}"
    echo
    echo '## Fingerprint'
    echo
    echo "- commit: \`${start_commit}\`"
    echo "- worktree: ${dirty_digest}"
    echo "- host: \`$(uname -srm)\`$( [[ "$(uname -s)" == Darwin ]] && echo " / macOS $(sw_vers -productVersion 2>/dev/null)" )"
    echo "- rustc: \`$(rustc -V 2>/dev/null)\`"
    echo "- cargo: \`$(cargo -V 2>/dev/null)\`"
    echo "- target dir (as cargo reports it, never set by this script): \`${target_dir:-unknown}\`"
    echo "- TMPDIR: \`${TMPDIR:-<unset>}\`"
    echo "- temp volume free: \`$(df -h "${TMPDIR:-/tmp}" 2>/dev/null | tail -1 | awk '{print $4" of "$2}')\`"
    echo "- started: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
)"

# --- Claim, then the first write. ------------------------------------------
# R0003-0014: with `noclobber`, bash creates SUMMARY.md exclusively (O_EXCL),
# so of any number of runs given the same empty directory exactly one gets
# it. Every other run stops here, having written nothing.
#
# R0003-0003: the write of the fingerprint is checked as well. The script runs
# without `-e`, and the lanes append to SUMMARY.md with `>>`, which creates it,
# so a failed first write used to leave lane results with no attribution under
# GATE_EXIT=0. A run that cannot record what it is about to test stops before
# it tests anything. The preamble is built above and written in one checked
# write, because a group of echoes reports only the status of its last one.
if ! claim_err="$( (set -o noclobber; : > "${summary}") 2>&1 )"; then
    if [[ -e "${summary}" || -L "${summary}" ]]; then
        refuse artifacts-claimed "another run already created" "${summary}" "so that directory is its evidence. Pass a path that does not exist yet."
    else
        refuse summary-uncreatable "cannot create ${summary}" "reason: ${claim_err}"
    fi
fi
if ! write_err="$(printf '%s\n\n' "${preamble}" 2>&1 >> "${summary}")"; then
    # This run created the file a moment ago, so it is this run's to remove: a
    # summary with no complete fingerprint must not outlive the refusal.
    rm_note=""
    if ! rm -f -- "${summary}"; then
        rm_note="and the incomplete ${summary} could not be removed."
    fi
    refuse summary-unwritable "cannot write the starting" "fingerprint to ${summary}" "reason: ${write_err}" ${rm_note:+"${rm_note}"}
fi

if [[ "${worktree_state}" == DIRTY ]]; then
    echo "WARNING: worktree is dirty. The record will say so; a dirty record is" >&2
    echo "         evidence for nothing but the moment it was taken." >&2
fi

# --- Contention audit. Never kills anything. -------------------------------
#
# What actually serialises against this gate is another build using the SAME
# target directory: cargo takes a lock on it, so such a build does not slow
# this one down, it blocks it. A build in a different project uses a different
# target directory (this machine gives each project its own) and can only
# compete for CPU.
#
# This audit used to refuse on ANY cargo or rustc process anywhere on the
# host. On a machine that builds several projects at once that is almost
# always true, so the gate was refusing on evidence of nothing — measured
# 2026-09-03, it refused while the only other cargo was in an unrelated
# project and this project's target directory was untouched.
#
# The signal used instead: does the process hold any file under our target
# directory? Verified to separate the two cases cleanly.
same_target=()
other_builds=0
probe_failures=0
for pid in $(pgrep -x cargo 2>/dev/null; pgrep -x rustc 2>/dev/null); do
    if [[ -z "${target_dir}" ]]; then
        other_builds=$((other_builds + 1))
        continue
    fi
    # R0002-0046: capture, then match. With `pipefail` set, `grep -q` exits as
    # soon as it finds the path while `lsof` is still writing, `lsof` dies of
    # SIGPIPE, and the pipeline's status is the failure — so a POSITIVE match
    # read as "no contention" and the gate started against a live build. The
    # whole listing is now read into a variable first, which also lets a probe
    # that genuinely could not run be told apart from a definite non-match.
    open_files="$(lsof -p "${pid}" 2>/dev/null)"
    probe_rc=$?
    if [[ ${probe_rc} -ne 0 && -z "${open_files}" ]]; then
        probe_failures=$((probe_failures + 1))
        continue
    fi
    # R0003-0015: matching through `printf ... | grep -q` had the same fault
    # with `printf` as the writer: on a listing larger than the pipe buffer,
    # `grep -q` exits at an early match and `printf` dies of SIGPIPE, so the
    # pipeline failed and the match read as "unrelated". Dropping only `-q`
    # does not cure it portably: GNU grep treats output to /dev/null like
    # `-q` and stops at the first match. The match is made in the shell, on the
    # whole listing, with no pipe and no second process. The quoted expansion
    # is a literal substring, as `grep -F` would take it.
    if [[ "${open_files}" == *"${target_dir}"* ]]; then
        same_target+=("${pid}")
    else
        other_builds=$((other_builds + 1))
    fi
done

if [[ "${probe_failures}" -gt 0 ]]; then
    # Not a non-match: an unknown. Say so rather than counting it as clear.
    echo "note: could not inspect ${probe_failures} cargo/rustc process(es) —" >&2
    echo "      contention cannot be ruled out for them (lsof needs privileges" >&2
    echo "      for processes owned by another user)." >&2
fi

if [[ "${#same_target[@]}" -gt 0 ]]; then
    echo "contention: ${#same_target[@]} process(es) are building into ${target_dir}" >&2
    echo "  pids: ${same_target[*]}" >&2
    if [[ "${allow_contention}" -ne 1 ]]; then
        echo "Refusing to start: cargo locks the target directory, so this gate would" >&2
        echo "block rather than run. These may belong to someone else — DO NOT kill them." >&2
        echo "Wait for them, or re-run with --allow-contention." >&2
        exit 3
    fi
    echo "proceeding anyway (--allow-contention)." >&2
elif [[ "${other_builds}" -gt 0 ]]; then
    # Worth saying, not worth refusing over: these cost wall-clock, not
    # correctness, and a slow gate is still a valid gate.
    echo "note: ${other_builds} unrelated cargo/rustc process(es) running in other" >&2
    echo "      target directories. They compete for CPU only; proceeding." >&2
fi

# --- Lane runner. Condition 3: native status, written last. ----------------
lane_names=()
lane_cmds=()
lane_exits=()

# R0002-0047: a lane's evidence is part of its result.
#
# The native exit code was captured correctly, but the status of the `printf`
# that appends the LANE_EXIT marker was discarded — as was the final summary
# append. A disk filling up or a permission change partway through therefore
# produced a gate that reported success over records that were never written,
# and the missing marker is exactly the signal that means `lost` rather than
# green. Losing the ability to tell them apart is worse than a failed lane.
evidence_failures=0
record_evidence_failure() {
    evidence_failures=$((evidence_failures + 1))
    echo "EVIDENCE FAILURE: could not write $1" >&2
}

run_lane() {
    local name="$1"; shift
    local log="${artifacts}/${name}.txt"
    echo "==> ${name}: $*"
    "$@" > "${log}" 2>&1
    local rc=$?
    # The marker goes in AFTER the command terminates. If it is missing, the
    # run was interrupted and the lane is `lost`, not green.
    printf 'LANE_EXIT=%s\n' "${rc}" >> "${log}" || record_evidence_failure "${log}"
    lane_names+=("${name}")
    lane_cmds+=("$*")
    lane_exits+=("${rc}")
    echo "    exit=${rc}  log=${log}"
    return 0
}

# L0: documentation hygiene. Milliseconds, no build, so it runs before anything
# that compiles. Added 2026-09-13 with the register compaction: the registers had
# reached 3,934 and 3,811 lines because every write path appended and none
# discharged, and a rule that lives only in prose is a rule the next agent skims.
# This is the only gate in the repository that runs automatically over docs — the
# pre-commit hook is fmt and clippy only — so if it is not here it is nowhere.
run_lane doc-hygiene ./scripts/doc-hygiene.sh

# L0 script regressions use stubs and fixtures and do not compile the crate.
run_lane script-creation-memory env TMPDIR="${TMPDIR:-${artifacts}}" \
    python3 -I -B scripts/test_measure_creation_memory.py
run_lane script-rar-fixtures env TMPDIR="${TMPDIR:-${artifacts}}" \
    python3 -I -B scripts/test_generate_rar_integrity_fixtures.py
run_lane script-release-fingerprint env TMPDIR="${TMPDIR:-${artifacts}}" \
    python3 -I -B scripts/test_release_gate_fingerprint.py

# L1-L2: cheap and fast, so they run first and fail early.
run_lane fmt    cargo fmt --all -- --check
run_lane clippy cargo clippy --all-targets --all-features -- -D warnings

# L2b: clippy on the minimal profile. Added 2026-09-03: this lane was being run
# by hand at every gate but was never in the recipe, so the recipe did not
# reproduce the gate — AD-0070 condition 1. The minimal profile is exactly where
# dangling items hide, because nothing else builds it.
run_lane clippy-read-minimal \
    cargo clippy --all-targets --no-default-features --features read,zip-read -- -D warnings

# L3: the full profile. This is the lane the project has historically run.
run_lane test-all-features cargo test --all-features -- --test-threads=4

# L4: THE SIX AD-0058 PROFILES. These replace the old
# `test-no-default-features` lane, which is no longer a valid configuration:
# every backend is feature-gated now, so selecting none leaves the crate with
# no backend at all and `lib.rs` refuses it with a `compile_error!`. The floor
# was never the empty set — AD-0058's table has always said `read-minimal` is
# `read` + `zip-read`, and that is what the footprint claim is measured
# against.
#
# These are the configurations a consumer actually selects, which is the whole
# point: an isolation lane earns its keep by being real (proved twice on
# 2026-09-07, when the `rar-support` and `sevenzip` lanes each found a defect
# on their first run).
run_lane profile-read-minimal \
    cargo test --no-default-features --features read,zip-read -- --test-threads=4
run_lane profile-read-zip \
    cargo test --no-default-features --features read,zip-read,zip-crypto,sfx -- --test-threads=4
run_lane profile-read-all-formats \
    cargo test --no-default-features \
        --features read,zip-read,zip-crypto,sevenzip,rar-support,libarchive,sfx \
        -- --test-threads=4
# The `create` profile as AD-0058 defines it is `create, zip-write, sevenzip,
# libarchive` — no reader. That is a legitimate CONSUMER configuration (a
# program that only writes archives) but it cannot be a useful TEST lane: every
# creation test verifies its work by reading the archive back, so running the
# suite there produced 236 failures that all say "wrote it, cannot read it",
# which is the profile behaving correctly.
#
# Split accordingly, and do not conflate the two:
#   * a compile-only lane for the profile exactly as the record defines it,
#     which is what catches the feature being wired to nothing;
#   * a test lane with a reader added, which is the only way to assert that
#     what `create` writes is correct.
run_lane check-profile-create-pure \
    cargo check --all-targets --no-default-features --features create,zip-write,sevenzip,libarchive
run_lane profile-create \
    cargo test --no-default-features \
        --features create,read,zip-read,zip-write,sevenzip,libarchive -- --test-threads=4
run_lane profile-modify \
    cargo test --no-default-features --features modify,zip-read,zip-write,sevenzip,libarchive -- --test-threads=4
run_lane profile-full \
    cargo test --no-default-features --features full -- --test-threads=4

# L4b: one AD 0058 format feature on its own. L3 and L4 cover only the two
# extremes — everything on, everything off — and a feature can be wired to
# nothing and still pass both: with it on, the always-compiled code carries the
# tests; with it off, the tests are cfg'd away. This lane is the one that fails
# if `sevenzip` stops actually selecting the backend.
run_lane test-sevenzip-only \
    cargo test --no-default-features --features read,zip-read,sevenzip -- --test-threads=4
run_lane test-zip-crypto-only \
    cargo test --no-default-features --features read,zip-read,zip-crypto -- --test-threads=4
# `libarchive` is the odd one of the three: it adds no Cargo dependency at all,
# so a dependency-tree diff cannot see it. What it gates is the build-script
# probe for the system C library — the thing that makes this crate unbuildable
# on a host without libarchive installed. This lane is what fails if the
# `libarchive` feature stops selecting the backend, since L4 (everything off)
# would still be green with the backend wired to nothing.
run_lane test-libarchive-only \
    cargo test --no-default-features --features read,zip-read,libarchive -- --test-threads=4
# `sfx` and `rar-support` complete the per-feature set, and the reason every
# format feature needs its OWN lane is not symmetry — it is that one feature's
# code can reference another feature's module. `Archive::first_rar_signature_before`
# is gated on `rar-support` and calls `crate::sfx::signatures`, so a build with
# rar on and sfx off did not compile. Neither extreme lane sees that: with
# everything on it compiles, and with everything off both sides are gone. It was
# found by sweeping combinations, and a `rar-support`-only lane is what keeps it
# found (AD 0058).
run_lane test-sfx-only \
    cargo test --no-default-features --features read,zip-read,sfx -- --test-threads=4
run_lane test-rar-support-only \
    cargo test --no-default-features --features read,zip-read,rar-support -- --test-threads=4
# `v2-api` earns a lane for the reason the others did, demonstrated the hard way
# on 2026-09-08: it declared `[]` while `mode_split.rs` made 56 calls into the
# create/modify/integrity surface, so `--features v2-api` without those failed to
# compile — and NO profile caught it, because every profile either carries the
# write operations or omits `v2-api`. The feature now declares its dependencies;
# this lane is what keeps that honest.
run_lane test-v2-api-only \
    cargo test --no-default-features --features read,zip-read,rar-support,v2-api -- --test-threads=4

# L5: default features as a consumer gets them, compile-only. Links no test
# binaries, so it cannot hit the first-exec admission stall.
run_lane check-default cargo check --all-targets

# L5b: the manual's Rust snippets, type-checked against the crate a consumer
# gets (ticgit 3783d441). `tests/manual_snippets.rs` has carried this check
# since ticgit c8d771eb, `#[ignore]`d, and no committed command ran it: from
# 2026-09-10 to 2026-10-14 eleven documented snippets did not compile and
# nothing said so.
#
# The test builds the library itself (`cargo build --lib`, with the test
# binary's own features and profile) and type-checks the snippets against the
# metadata and dependency directories cargo's JSON report names for that
# build. It refuses metadata that names another checkout's src/lib.rs, a
# feature set other than its own, or inputs newer than the build, so a stale or
# foreign library turns this lane red, not silently green (R0003-0017).
#
# Default features, not --all-features: the user manual is written for the
# crate `cargo add` gives a reader, and --all-features adds only
# `external-rar-create`. A snippet that needs it should say so, and this lane
# is what notices when one does not.
#
# Cost, measured 2026-10-15 on macOS with the library already built: about 4 s
# wall, about 1.4 s of it the single batched rustc. When the default-feature
# library is not yet built, the lane also pays for that compile.
# Two test threads rather than the four the lanes above use: there are only two
# tests here, and the count for everything else is ticgit cb344fde's question.
run_lane manual-snippets cargo test --test manual_snippets -- --ignored --test-threads=2

# L6: Windows cfg-compile. OWNER-INVOKED ONLY — see --with-windows-check.
if [[ "${with_windows}" -eq 1 ]]; then
    run_lane check-windows-cfg \
        cargo check --target x86_64-pc-windows-msvc --no-default-features \
            --features read,zip-read,create,zip-write,external-rar-create
fi

# L7: Linux cross-compile check. Only once OI-0080-001 is unparked.
if [[ "${with_cross}" -eq 1 ]]; then
    run_lane check-linux-musl \
        cargo check --target x86_64-unknown-linux-musl --no-default-features --features read,zip-read
fi

# --- Record. --------------------------------------------------------------
gate_exit=0
{
    echo '## Lanes'
    echo
    echo '| lane | command | exit | result |'
    echo '|---|---|---|---|'
    for i in "${!lane_names[@]}"; do
        rc="${lane_exits[$i]}"
        [[ "${rc}" -ne 0 ]] && gate_exit=1
        totals="$(grep -h '^test result' "${artifacts}/${lane_names[$i]}.txt" 2>/dev/null \
            | awk '{p+=$4; f+=$6; ig+=$8; n++} END {if (n) printf "%d suites, %d passed, %d failed, %d ignored", n, p, f, ig; else print "—"}')"
        printf '| `%s` | `%s` | %s | %s |\n' "${lane_names[$i]}" "${lane_cmds[$i]}" "${rc}" "${totals}"
    done
    echo
    echo '## Not run'
    echo
    [[ "${with_windows}" -ne 1 ]] && echo '- `check-windows-cfg` — not run (owner-invoked only; 2026-09-01 hold).'
    [[ "${with_cross}" -ne 1 ]]   && echo '- `check-linux-musl` — not run (OI-0080-001 parked pre-v2).'
    # R0002-0064: say what is true of THIS host.
    #
    # Both lines were emitted unconditionally, so on Windows the summary
    # claimed a Windows test run was not runnable immediately after running
    # the suite on Windows — and the same on Linux. A gate that contradicts
    # the lanes above it is worse than one that says less, because the
    # contradiction is what a reader has to resolve before trusting anything.
    case "$(uname -s)" in
        Darwin)  host_kind="macOS" ;;
        Linux)   host_kind="Linux" ;;
        MINGW*|MSYS*|CYGWIN*) host_kind="Windows" ;;
        *)       host_kind="$(uname -s)" ;;
    esac
    echo "- Host: **${host_kind}** — the lanes above ran here."
    for other in Windows Linux macOS; do
        if [[ "${other}" != "${host_kind}" ]]; then
            echo "- ${other} test run — **not runnable on this host.** Needs a ${other} machine (AD-0070)."
        fi
    done
    echo
    echo "- finished: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "- artifacts: \`${artifacts}\`"
    echo "- run id: \`${run_id}\`"
} >> "${summary}" || record_evidence_failure "${summary}"

# --- R0002-0045: did the inputs hold still? --------------------------------
#
# The preamble fingerprints the tree before any lane runs and nothing checked
# it again. This script is long by design and accepts a dirty worktree, so an
# editor save between lanes could change what later lanes compiled while the
# recorded fingerprint still described the tree as it was at launch. The result
# would then be attributed to a tree that no longer existed — and the lanes
# would disagree with each other about what they had tested.
#
# Freezing the inputs is not this script's call to make: it does not own the
# worktree. What it can do is refuse to certify a run whose inputs moved.
#
# R0003-0016: an ending fingerprint that could not be collected is not a match.
# Two failures alike would compare equal, which is the defect, so the run is
# not certified and the record says why.
if ! end_fingerprint="$(fingerprint)"; then
    {
        echo
        echo '## Attribution'
        echo
        echo "- **INPUTS COULD NOT BE RE-READ AFTER THE RUN.** Before: \`${tree_digest}\`"
        echo "  at commit \`${start_commit}\`; after: not collected. Nothing shows that the"
        echo "  lanes above all compiled the tree recorded at the start, so this gate"
        echo "  certifies nothing and exits non-zero regardless of the lane results."
    } >> "${summary}" || record_evidence_failure "${summary}"
    echo "attribution: the input fingerprint could not be collected after the lanes" >&2
    echo "  (reason above). The lane results cannot be attributed to a single tree." >&2
    gate_exit=1
else
    end_commit="${end_fingerprint%% *}"
    tree_digest_after="${end_fingerprint#* }"
    tree_digest_after="${tree_digest_after%% *}"
    if [[ "${tree_digest_after}" != "${tree_digest}" ]]; then
        {
            echo
            echo '## Attribution'
            echo
            echo "- **INPUTS CHANGED DURING THE RUN.** Before: \`${tree_digest}\`;"
            echo "  after: \`${tree_digest_after}\`. The lanes above did not all compile the"
            echo "  same tree, so this gate certifies nothing and exits non-zero regardless"
            echo "  of the individual lane results."
            echo "- commit before: \`${start_commit}\`; after: \`${end_commit}\`."
        } >> "${summary}" || record_evidence_failure "${summary}"
        echo "attribution: the tree changed while the gate was running." >&2
        echo "  before: ${tree_digest} (commit ${start_commit})" >&2
        echo "  after:  ${tree_digest_after} (commit ${end_commit})" >&2
        echo "  The lane results cannot be attributed to a single tree. Re-run on a" >&2
        echo "  quiescent worktree." >&2
        gate_exit=1
    fi
fi

# R0002-0047: evidence that could not be written is an infrastructure failure,
# not a detail. A green gate over records that do not exist is the one outcome
# this script must never produce.
if [[ "${evidence_failures}" -gt 0 ]]; then
    echo "gate: ${evidence_failures} evidence write(s) failed — results are not durable." >&2
    gate_exit=1
fi

echo
echo "summary: ${summary}"
echo "RUN_ID=${run_id}"
echo "GATE_EXIT=${gate_exit}"
exit "${gate_exit}"
