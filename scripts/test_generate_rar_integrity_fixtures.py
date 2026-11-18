#!/usr/bin/env python3
"""Checks for generate-rar-integrity-fixtures.py that need neither `rar` nor `unrar`.

Run with TMPDIR set to an approved project scratch directory:
TMPDIR=<scratch> python3 -B scripts/test_generate_rar_integrity_fixtures.py
"""

import importlib.util
import os
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock

SCRIPTS = Path(__file__).resolve().parent
FIXTURES = SCRIPTS.parent / "tests" / "fixtures"
_spec = importlib.util.spec_from_file_location("generator", SCRIPTS / "generate-rar-integrity-fixtures.py")
generator = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(generator)

# `unrar t -idcdp` output captured from UnRAR 7.23 on the committed fixtures.
STORED_DAMAGED = """
Testing archive integrity_stored_damaged.rar

Testing     a.txt                                                     OK
Testing     b.txt
b.txt                - checksum error
Testing     c.txt                                                     OK
Testing     d.txt                                                     OK
"""
SPLIT_DAMAGED = """
Testing archive integrity_split_damaged.part1.rar

Testing     volume_payload.bin
volume_payload.bin   : packed data checksum error in volume integrity_split_damaged.part1.rar

Testing archive integrity_split_damaged.part2.rar

...         volume_payload.bin

Testing archive integrity_split_damaged.part3.rar

...         volume_payload.bin
volume_payload.bin   - checksum error
Testing     tail_marker.txt                                           OK
"""
SPLIT_HEALTHY = """
Testing archive test_multivol_tail.part1.rar

Testing     volume_payload.bin

Testing archive test_multivol_tail.part2.rar

...         volume_payload.bin

Testing archive test_multivol_tail.part3.rar

...         volume_payload.bin                                        OK
Testing     tail_marker.txt                                           OK
"""


def snapshot(directory):
    return {path.name: path.read_bytes() for path in sorted(directory.iterdir())}


class JudgeTests(unittest.TestCase):
    def test_reports_matching_their_expectation_pass(self):
        generator.judge("x", 3, STORED_DAMAGED, generator.DAMAGED_B)
        generator.judge("x", 3, SPLIT_DAMAGED, generator.EXPECTED["integrity_split_damaged.part1.rar"])
        generator.judge("x", 0, SPLIT_HEALTHY, generator.SPLIT_INPUT_EXPECTED)

    def test_damage_in_the_wrong_member_is_rejected(self):
        solid = generator.EXPECTED["integrity_solid_damaged.rar"]
        with self.assertRaises(generator.FixtureError) as caught:
            generator.judge("integrity_solid_damaged.rar", 3, STORED_DAMAGED, solid)
        self.assertEqual(caught.exception.code, "verify")

    def test_a_damaged_archive_that_tests_clean_is_rejected(self):
        with self.assertRaises(generator.FixtureError) as caught:
            generator.judge("x", 0, STORED_DAMAGED.replace("b.txt                - checksum error", ""), generator.DAMAGED_B)
        self.assertEqual(caught.exception.code, "verify")

    def test_a_missing_volume_is_not_a_checksum_failure(self):
        # Same members reported, but unrar's exit status says the set could not be opened.
        with self.assertRaises(generator.FixtureError) as caught:
            generator.judge("x", 6, SPLIT_DAMAGED, generator.EXPECTED["integrity_split_damaged.part1.rar"])
        self.assertEqual(caught.exception.code, "verify")


class DamageTests(unittest.TestCase):
    def test_derivation_reproduces_the_committed_damaged_fixtures(self):
        for mode in ["stored", "compressed", "solid"]:
            healthy = (FIXTURES / f"integrity_{mode}.rar").read_bytes()
            expected = (FIXTURES / f"integrity_{mode}_damaged.rar").read_bytes()
            self.assertEqual(generator.damaged_copy(mode, healthy, file_number=2), expected, mode)
        part1 = (FIXTURES / "test_multivol_tail.part1.rar").read_bytes()
        expected = (FIXTURES / "integrity_split_damaged.part1.rar").read_bytes()
        self.assertEqual(generator.damaged_copy("part1", part1, file_number=1), expected)

    def test_unparseable_input_is_classified(self):
        one_entry = (FIXTURES / "test.rar").read_bytes()
        for data in [b"not a rar archive", one_entry, one_entry[:20]]:
            with self.assertRaises(generator.FixtureError) as caught:
                generator.damaged_copy("x", data, file_number=2)
            self.assertEqual(caught.exception.code, "damage")


class SplitInputTests(unittest.TestCase):
    def test_a_gap_in_the_input_set_is_refused_before_anything_is_read(self):
        with tempfile.TemporaryDirectory() as tmp:
            fixtures = Path(tmp) / "fixtures"
            staging = Path(tmp) / "staging"
            fixtures.mkdir()
            staging.mkdir()
            for part in (1, 3):
                (fixtures / f"test_multivol_tail.part{part}.rar").write_bytes(b"x")
            with self.assertRaises(generator.FixtureError) as caught:
                generator.stage_split_input(fixtures, "unrar-is-not-run", staging)
            self.assertEqual(caught.exception.code, "input-inventory")
            self.assertEqual(list(staging.iterdir()), [])


class PublishTests(unittest.TestCase):
    NAMES = ["a.rar", "b.rar", "c.rar"]

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        root = Path(self._tmp.name)
        self.out = root / "out"
        self.fixtures = root / "fixtures"
        self.out.mkdir()
        self.fixtures.mkdir()
        for name in self.NAMES:
            (self.out / name).write_bytes(b"new " + name.encode())
        # b.rar is new to the directory; unrelated.txt must never be touched.
        for name in ["a.rar", "c.rar", "unrelated.txt"]:
            (self.fixtures / name).write_bytes(b"old " + name.encode())
        self.before = snapshot(self.fixtures)

    def tearDown(self):
        self._tmp.cleanup()

    def failing_on(self, call, real):
        count = [0]

        def wrapper(*args):
            count[0] += 1
            if count[0] == call:
                raise OSError(28, "No space left on device (injected)")
            return real(*args)

        return wrapper

    def test_success_replaces_every_name_and_leaves_nothing_else(self):
        generator.publish(self.out, self.fixtures, self.NAMES)
        after = snapshot(self.fixtures)
        self.assertEqual(sorted(after), sorted(self.NAMES + ["unrelated.txt"]))
        for name in self.NAMES:
            self.assertEqual(after[name], b"new " + name.encode())
        self.assertEqual(after["unrelated.txt"], self.before["unrelated.txt"])

    def test_a_failed_rename_at_any_point_restores_the_directory(self):
        # Two existing targets need two renames each, the new one needs one.
        for call in range(1, 6):
            with self.subTest(call=call):
                with mock.patch.object(generator.os, "replace", self.failing_on(call, os.replace)):
                    with self.assertRaises(generator.FixtureError) as caught:
                        generator.publish(self.out, self.fixtures, self.NAMES)
                self.assertEqual((caught.exception.code, caught.exception.status), ("publish", 3))
                self.assertEqual(snapshot(self.fixtures), self.before)

    def test_a_failed_copy_at_any_point_restores_the_directory(self):
        for call in range(1, 4):
            with self.subTest(call=call):
                with mock.patch.object(generator.shutil, "copyfile", self.failing_on(call, shutil.copyfile)):
                    with self.assertRaises(generator.FixtureError) as caught:
                        generator.publish(self.out, self.fixtures, self.NAMES)
                self.assertEqual((caught.exception.code, caught.exception.status), ("publish", 3))
                self.assertEqual(snapshot(self.fixtures), self.before)

    def test_a_symlinked_target_is_refused_before_anything_is_written(self):
        (self.fixtures / "c.rar").unlink()
        (self.fixtures / "c.rar").symlink_to(self.fixtures / "unrelated.txt")
        before = {path.name: os.readlink(path) if path.is_symlink() else path.read_bytes() for path in self.fixtures.iterdir()}
        with self.assertRaises(generator.FixtureError) as caught:
            generator.publish(self.out, self.fixtures, self.NAMES)
        self.assertEqual((caught.exception.code, caught.exception.status), ("symlink-target", 1))
        after = {path.name: os.readlink(path) if path.is_symlink() else path.read_bytes() for path in self.fixtures.iterdir()}
        self.assertEqual(after, before)

    def test_an_incomplete_rollback_names_what_is_left(self):
        real = os.replace
        calls = [0]

        def replace(src, dst):
            calls[0] += 1
            # 1-2 install a.rar, 3 installs b.rar, 4 fails c.rar's backup; 5 is a.rar's restore.
            if calls[0] in (4, 5):
                raise OSError(5, "Input/output error (injected)")
            return real(src, dst)

        with mock.patch.object(generator.os, "replace", replace):
            with self.assertRaises(generator.FixtureError) as caught:
                generator.publish(self.out, self.fixtures, self.NAMES)
        self.assertEqual((caught.exception.code, caught.exception.status), ("rollback", 4))
        self.assertIn(".a.rar.previous-", str(caught.exception))

    def test_a_backup_that_cannot_be_removed_is_reported(self):
        real = Path.unlink

        def unlink(path, *args, **kwargs):
            if ".previous-" in path.name:
                raise OSError(13, "Permission denied (injected)")
            return real(path, *args, **kwargs)

        with mock.patch.object(Path, "unlink", unlink):
            with self.assertRaises(generator.FixtureError) as caught:
                generator.publish(self.out, self.fixtures, self.NAMES)
        self.assertEqual((caught.exception.code, caught.exception.status), ("cleanup", 4))
        self.assertEqual((self.fixtures / "a.rar").read_bytes(), b"new a.rar")


class ExitStatusTests(unittest.TestCase):
    def status_for(self, failure):
        with mock.patch.object(generator, "run", side_effect=failure):
            with mock.patch("sys.stderr"), mock.patch("traceback.print_exc"):
                return generator.main()

    def test_each_class_of_failure_keeps_its_own_status(self):
        self.assertEqual(self.status_for(generator.FixtureError("verify", "x")), 1)
        self.assertEqual(self.status_for(generator.FixtureError("tool-missing", "x", status=2)), 2)
        self.assertEqual(self.status_for(generator.FixtureError("publish", "x", status=3)), 3)
        self.assertEqual(self.status_for(generator.FixtureError("rollback", "x", status=4)), 4)
        self.assertEqual(self.status_for(KeyError("TMPDIR")), 5)


if __name__ == "__main__":
    unittest.main()
