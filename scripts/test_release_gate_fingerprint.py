#!/usr/bin/env python3
"""Check release-gate fingerprint refusals before any build lane starts."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


GATE = Path(__file__).resolve().with_name("release-gate.sh")


class FingerprintTests(unittest.TestCase):
    def test_untracked_directory_and_dangling_symlinks_are_named(self):
        for target in ("../directory", "../missing"):
            with self.subTest(target=target), tempfile.TemporaryDirectory() as scratch:
                root = Path(scratch)
                (root / "directory").mkdir()
                checkout = root / "checkout"
                scripts = checkout / "scripts"
                scripts.mkdir(parents=True)
                shutil.copy2(GATE, scripts / GATE.name)
                subprocess.run(["git", "init", "-q"], cwd=checkout, check=True)
                subprocess.run(
                    [
                        "git", "-c", "user.name=Fingerprint test", "-c",
                        "user.email=fingerprint@example.invalid", "-c", "commit.gpgsign=false",
                        "commit", "-qm", "Initial commit", "--allow-empty",
                    ],
                    cwd=checkout,
                    check=True,
                )
                link = "archive-output"
                (checkout / link).symlink_to(target)
                tools = root / "bin"
                tools.mkdir()
                cargo = tools / "cargo"
                cargo.write_text(
                    '#!/bin/sh\n[ "$1" = metadata ] || exit 99\n'
                    "printf '%s\\n' '{\"target_directory\":\"unused\"}'\n",
                    encoding="utf-8",
                )
                cargo.chmod(0o700)
                artifacts = root / "artifacts"
                result = subprocess.run(
                    ["bash", str(scripts / GATE.name), "--artifacts", str(artifacts)],
                    env={**os.environ, "PATH": str(tools) + os.pathsep + os.environ["PATH"]},
                    capture_output=True,
                    text=True,
                    timeout=10,
                    check=False,
                )
                self.assertEqual(result.returncode, 2, result)
                self.assertIn(f"untracked-symlink: {link}; move it outside", result.stderr)
                self.assertIn("refused (fingerprint-unavailable)", result.stderr)
                self.assertFalse((artifacts / "SUMMARY.md").exists())


if __name__ == "__main__":
    unittest.main()
