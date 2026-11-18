#!/usr/bin/env python3
"""Input regressions for doc-hygiene.sh; run with python3 -B scripts/test_doc_hygiene_inputs.py.

A rule whose input is gone or unreadable has examined nothing, so the gate must
exit 2 (environment error) and name the input, never print "doc-hygiene: clean".
Each case copies the gate into a throwaway tree holding a minimal valid set of
inputs, then removes or locks exactly one of them.
"""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent

# The copied gate runs its self-tests by name. Empty stand-ins keep it from
# re-running this file inside every case.
SELF_TESTS = ("test_doc_hygiene.py", "test_doc_hygiene_inputs.py")

RECORD = "docs/records/AD-9999-example.md"
BACKLOG = "docs/backlog.md"
OPEN_ISSUES = "docs/project/open-issues.md"


class GateInputTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(prefix="doc-hygiene-inputs.")
        self.root = Path(self._tmp.name)
        self.locked = []
        scripts = self.root / "scripts"
        scripts.mkdir()
        for name in ("doc-hygiene.sh", "doc_hygiene_r1.py"):
            shutil.copy2(SCRIPTS / name, scripts / name)
        for name in SELF_TESTS:
            (scripts / name).write_text("", encoding="utf-8")
        self.write(RECORD, "# AD-9999: Example\n\nBody.\n")
        self.write(BACKLOG, "# Backlog\n\n## Live entry\n")
        self.write(OPEN_ISSUES, "# Open issues\n\n## OI-9999-001: Example\n\n- **Status:** OPEN\n")

    def tearDown(self):
        for path, mode in reversed(self.locked):
            path.chmod(mode)
        self._tmp.cleanup()

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def lock(self, relative):
        path = self.root / relative
        self.locked.append((path, path.stat().st_mode))
        path.chmod(0)
        if os.access(path, os.R_OK):
            self.skipTest("permission bits are not enforced here (root, or the filesystem)")

    def run_gate(self):
        return subprocess.run(
            [str(self.root / "scripts" / "doc-hygiene.sh")],
            capture_output=True,
            text=True,
            check=False,
        )

    def assert_environment_error(self, relative):
        result = self.run_gate()
        self.assertEqual(result.returncode, 2, result)
        self.assertIn(relative, result.stderr)
        self.assertNotIn("doc-hygiene: clean", result.stdout)

    def test_minimal_inputs_are_clean(self):
        result = self.run_gate()
        self.assertEqual(result.returncode, 0, result)
        self.assertIn("doc-hygiene: clean", result.stdout)

    def test_missing_records_directory(self):
        shutil.rmtree(self.root / "docs/records")
        self.assert_environment_error("docs/records")

    def test_records_path_that_is_not_a_directory(self):
        shutil.rmtree(self.root / "docs/records")
        self.write("docs/records", "")
        self.assert_environment_error("docs/records")

    def test_records_directory_without_records(self):
        (self.root / RECORD).unlink()
        self.assert_environment_error("docs/records")

    def test_missing_backlog(self):
        (self.root / BACKLOG).unlink()
        self.assert_environment_error(BACKLOG)

    def test_missing_open_issues(self):
        (self.root / OPEN_ISSUES).unlink()
        self.assert_environment_error(OPEN_ISSUES)

    def test_unreadable_records_directory(self):
        self.lock("docs/records")
        self.assert_environment_error("docs/records")

    def test_unreadable_record(self):
        self.lock(RECORD)
        self.assert_environment_error(RECORD)

    def test_unreadable_backlog(self):
        self.lock(BACKLOG)
        self.assert_environment_error(BACKLOG)

    def test_unreadable_open_issues(self):
        self.lock(OPEN_ISSUES)
        self.assert_environment_error(OPEN_ISSUES)

    def test_injected_violations_still_fail_with_a_finding(self):
        violations = {
            "R2 amendment cap": (
                RECORD, "# AD-9999: Example\n" + "## Amendment (2026-01-01)\n" * 5
            ),
            "R1 regrown backlog section": (
                BACKLOG, "# Backlog\n\n## Closed since the previous run\n"
            ),
            "R1 discharged open issue": (
                OPEN_ISSUES,
                "## OI-9999-001: Example\n\n- **Status:** RESOLVED\n"
                "- **Outstanding:** none\n",
            ),
        }
        for rule, (relative, text) in violations.items():
            with self.subTest(rule=rule):
                original = (self.root / relative).read_text(encoding="utf-8")
                self.write(relative, text)
                try:
                    result = self.run_gate()
                finally:
                    self.write(relative, original)
                self.assertEqual(result.returncode, 1, result)
                self.assertIn("FINDING:", result.stdout)
                self.assertIn("doc-hygiene: 1 finding(s)", result.stdout)


if __name__ == "__main__":
    unittest.main()
