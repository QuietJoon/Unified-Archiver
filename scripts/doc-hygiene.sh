#!/usr/bin/env bash
# Documentation hygiene gate.
#
# Two rules, both about growth rather than size. Neither is a line budget: every
# failure this script can emit has a legal remedy that does not involve raising a
# constant.
#
#   R1  The live registers hold live work. An entry in docs/project/open-issues.md
#       that is fully discharged — RESOLVED/CLOSED/WONTFIX/DUPLICATE, every
#       ### Verification box ticked, no pending prose — belongs in
#       docs/project/open-issues-archive.md. docs/backlog.md must not regrow a
#       retained "closed" section; /reopen's contract has no such thing.
#
#   R2  A record that already carries 5 or more `## Amendment` sections, or already
#       exceeds 400 lines, takes no further amendment. Its next correction is a new
#       focused record registered in docs/records/index.yaml.
#
#       This is NOT a relaxation of content-immutability, and it needs no new
#       licence: ~/.claude/commands/indy-review-gate.md's pairing rule already says
#       every DCR pairs with "either (a) an update to the affected ADR(s) ... or
#       (b) a new ADR". R2 only fixes which of the two already-legal branches
#       applies above a threshold. No record body is ever edited.
#
# The six records already over the cap on 2026-09-13 are pinned below with their
# counts at that date. The pin is a ratchet, not a budget — a pinned record may
# shrink, and may not grow. Growing one is the exact event R2 exists to prevent, so
# the remedy is to write the successor record, never to bump the pin.
#
# Exit 0 clean, 1 on a finding, 2 on a usage or environment error.

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}" || { echo "cannot cd to ${repo_root}" >&2; exit 2; }

MAX_AMENDMENTS=5
MAX_LINES=400

# name<TAB>amendments<TAB>lines, as of 2026-09-13. Shrink-only.
read -r -d '' PINNED <<'EOF' || true
AD-0053-r0068-group-d-architectural-pass-design-baseline.md	4	512
AD-0058-feature-first-footprint-split-and-facade-crates.md	14	1262
AD-0062-r0069-group-a-v0.3-api-shaping.md	3	468
DCR-006-bounded-streaming-hard-cap.md	5	379
DCR-012-content-digest-drops-per-path-occurrence-ordinal.md	4	685
DCR-015-in-place-offset-opens-for-rar-and-sevenz.md	4	487
EOF

findings=0
note() { echo "  $*"; }
fail() { findings=$((findings + 1)); echo "FINDING: $*"; }

pin_for() { awk -F'\t' -v k="$1" '$1==k {print $2"\t"$3; found=1} END{if(!found) print ""}' <<<"${PINNED}"; }

echo "== R2: record amendment cap =="
while IFS= read -r f; do
    base="$(basename "${f}")"
    n="$(grep -c '^## Amendment' "${f}" || true)"
    l="$(wc -l < "${f}" | tr -d ' ')"
    pin="$(pin_for "${base}")"
    if [[ -n "${pin}" ]]; then
        pn="$(cut -f1 <<<"${pin}")"; pl="$(cut -f2 <<<"${pin}")"
        if (( n > pn )); then
            fail "${base} gained an amendment while over the cap (${pn} -> ${n})."
            note "It is pinned because it was already over the cap on 2026-09-13."
            note "Remedy: write a focused successor record and register it in"
            note "docs/records/index.yaml with a mentions: link back. Do not raise the pin,"
            note "and do not edit this record's body — appending was never the only legal"
            note "channel, see the pairing rule quoted at the top of this script."
        elif (( l > pl )); then
            fail "${base} grew while over the cap (${pl} -> ${l} lines)."
            note "Remedy: as above. If the growth is a shrink-then-regrow, re-pin downward only."
        fi
        continue
    fi
    if (( n >= MAX_AMENDMENTS )); then
        fail "${base} has reached ${n} amendments (cap ${MAX_AMENDMENTS})."
        note "Its next correction must be a focused successor record, not amendment $((n + 1))."
    elif (( l > MAX_LINES )); then
        fail "${base} is ${l} lines (cap ${MAX_LINES})."
        note "Its next correction must be a focused successor record."
    fi
done < <(find docs/records -maxdepth 1 -name '*.md' ! -name '*.ko.md' | sort)

echo "== R1: live registers hold live work =="
if grep -q '^## Closed since the previous run' docs/backlog.md 2>/dev/null; then
    fail "docs/backlog.md has regrown a 'Closed since the previous run' section."
    note "/reopen's contract specifies upsert and remove only; this section is not in it."
    note "Remedy: move the discharged entries to docs/backlog-archive.md. Check first that"
    note "none is owned by an open TicGit ticket — at the 2026-09-13 pass, 16 open tickets"
    note "had no live entry because theirs had been filed as closed."
fi

if [[ -f docs/project/open-issues.md ]]; then
    stranded="$(python3 - <<'PY'
import re
L = open('docs/project/open-issues.md').read().split('\n')
idx = [i for i, l in enumerate(L) if l.startswith('## OI-')] + [len(L)]
PEND = re.compile(r'\b(pending|TBD|to be decided|decide later|open question|not yet|still needs|remains open|follow-up)\b', re.I)
out = []
for a, b in zip(idx, idx[1:]):
    blk = '\n'.join(L[a:b])
    m = re.search(r'^\s*-?\s*\*\*Status:?\*\*:?\s*([A-Z]+)', blk, re.M)
    s = m.group(1).upper() if m else '?'
    if not s.startswith(('RESOLVED', 'CLOSED', 'WONTFIX', 'DUPLICATE')):
        continue
    if re.search(r'^\s*-\s*\[ \]', blk, re.M) or PEND.search(blk):
        continue
    out.append(L[a][3:].split()[0].rstrip(':'))
print(' '.join(out))
PY
)"
    if [[ -n "${stranded}" ]]; then
        fail "docs/project/open-issues.md holds fully discharged entries: ${stranded}"
        note "Each has a terminal status, every verification box ticked, and no pending prose."
        note "Remedy: move them verbatim to docs/project/open-issues-archive.md and add them"
        note "to the '## Archived entries' index. Do not condense them — the per-box HTML"
        note "evidence comments are the only record of what was read to tick each box."
    fi
fi

echo
if (( findings == 0 )); then
    echo "doc-hygiene: clean"
    exit 0
fi
echo "doc-hygiene: ${findings} finding(s)"
exit 1
