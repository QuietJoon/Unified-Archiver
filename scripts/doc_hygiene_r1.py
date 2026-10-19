#!/usr/bin/env python3
"""Print R1 findings, one per line; the shell gate owns the finding exit status.

Exit 0 after a scan, 2 on usage/read errors. No natural-language completion
inference: authors declare residual work after verifying the entry themselves.
The 2026-10-19 R1 baseline has zero exempt entries; there is no exemption list
to grow. The separate R2 shrink-only pins remain in doc-hygiene.sh.
"""

import re
import sys
from pathlib import Path


def visible_lines(text):
    """Exclude evidence comments and fenced examples before parsing structure."""
    fence = None
    comment = False
    for raw_line in text.splitlines():
        if fence is not None:
            char, length = fence
            closing = r" {0,3}" + re.escape(char) + "{" + str(length) + r",}\s*"
            if re.fullmatch(closing, raw_line):
                fence = None
            continue
        # Comment markers inside fenced code are literal examples. Process the
        # fence state first so such a marker cannot hide later real entries.
        remainder = raw_line
        line = ""
        while remainder:
            if comment:
                end = remainder.find("-->")
                if end < 0:
                    break
                comment = False
                remainder = remainder[end + 3:]
            else:
                start = remainder.find("<!--")
                if start < 0:
                    line += remainder
                    break
                line += remainder[:start]
                comment = True
                remainder = remainder[start + 4:]
        opening = re.match(r" {0,3}(`{3,}|~{3,})", line)
        if opening:
            marker = opening.group(1)
            fence = (marker[0], len(marker))
            continue
        yield line
    if comment or fence is not None:
        raise ValueError("unterminated HTML comment or code fence; completion scan is incomplete")


def issue_blocks(text):
    """End an issue at any level-two heading, including the archive index."""
    block = None
    for line in visible_lines(text):
        if re.match(r"^##\s+", line):
            if block is not None:
                yield block
            match = re.match(r"^## (OI-\d{4}-\d{3}):", line)
            block = (match.group(1), []) if match else None
        elif block is not None:
            block[1].append(line)
    if block is not None:
        yield block


def findings(text):
    result = []
    try:
        blocks = list(issue_blocks(text))
    except ValueError as error:
        return [f"open-issues.md: {error}"]
    for issue_id, lines in blocks:
        # Current fields precede the first subheading. A historical update or
        # quoted example elsewhere in the entry cannot supply a declaration.
        header = []
        for line in lines:
            if re.match(r"^#{3,}\s+", line):
                break
            header.append(line)
        fields = "\n".join(header)
        status = re.search(
            r"^ {0,3}-\s+\*\*Status:?\*\*:?\s*([A-Z]+)", fields, re.M | re.I
        )
        if status is None or status.group(1).upper() not in {
            "RESOLVED", "CLOSED", "WONTFIX", "DUPLICATE"
        }:
            continue
        unchecked = any(re.match(r"^\s*-\s*\[ \]", line) for line in lines)
        declarations = re.findall(
            r"^ {0,3}-\s+\*\*Outstanding:?\*\*:?[^\S\n]*([^\n]*)$",
            fields,
            re.M | re.I,
        )
        if not declarations:
            if not unchecked:
                result.append(
                    f"{issue_id}: terminal status with no unchecked boxes needs a header "
                    "'- **Outstanding:** none' or '- **Outstanding:** work: <obligation>'; "
                    "review residual work before deciding whether to archive."
                )
            continue
        if len(declarations) != 1:
            result.append(
                f"{issue_id}: use exactly one Outstanding declaration in the header."
            )
            continue
        declaration = declarations[0].strip()
        if declaration.lower() == "none":
            if unchecked:
                result.append(f"{issue_id}: Outstanding: none conflicts with an unchecked box.")
            else:
                result.append(
                    f"{issue_id}: fully discharged entry remains in the live register; "
                    "move it verbatim to open-issues-archive.md and update the archive index."
                )
        elif not re.fullmatch(r"work:\s+\S.*", declaration, re.I):
            result.append(
                f"{issue_id}: Outstanding must be 'none' or 'work: <nonempty obligation>'."
            )
    return result


def main(argv):
    if len(argv) != 1:
        print("usage: doc_hygiene_r1.py OPEN_ISSUES.md", file=sys.stderr)
        return 2
    try:
        text = Path(argv[0]).read_text(encoding="utf-8")
    except (OSError, UnicodeError) as error:
        print(f"cannot read {argv[0]}: {error}", file=sys.stderr)
        return 2
    for finding in findings(text):
        print(finding)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
