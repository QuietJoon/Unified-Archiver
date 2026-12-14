#!/usr/bin/env python3
"""Regressions for scripts/measure-creation-memory.py; nothing here starts cargo or a measurement.

Run with an existing absolute scratch directory as TMPDIR:
    TMPDIR=<scratch dir> python3 -I -B scripts/test_measure_creation_memory.py
Children are short Python stubs. The end-to-end cases run the driver in a throwaway git
repository with a stub `cargo` first on PATH and a stub `create_archive` worker.
"""

import errno
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import textwrap
import time
import unittest
from unittest import mock
import warnings
import zipfile


SCRIPT = Path(__file__).resolve().with_name("measure-creation-memory.py")
SPEC = importlib.util.spec_from_file_location("measure_creation_memory", SCRIPT)
probe = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(probe)

SLEEPER = [sys.executable, "-I", "-c", "import time; time.sleep(60)"]
RECORD_KEYS = [
    "argv", "command", "cwd", "pid", "pgid", "started_unix", "native_exit_code",
    "observation_owner", "start_identity", "elapsed_seconds",
]


def setUpModule():
    directory = Path(os.environ.get("TMPDIR", ""))
    if not directory.is_absolute() or not directory.is_dir():
        raise RuntimeError("TMPDIR must name an existing absolute scratch directory")


def scratch():
    return tempfile.TemporaryDirectory(prefix="measure-creation-memory-test-")


def group_alive(pgid):
    try:
        os.killpg(pgid, 0)
    except (ProcessLookupError, PermissionError):  # macOS: EPERM when only zombies remain
        return False
    return True


def wait_for(condition, seconds):
    deadline = time.monotonic() + seconds
    while not condition():
        if time.monotonic() > deadline:
            return False
        time.sleep(0.05)
    return True


def kill_group(pid):
    try:
        os.killpg(pid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):  # already gone, or only zombies remain
        pass


def kill_if_still_running(record):
    """SIGKILL a recorded child's group only while that same process (pid and start) still runs."""
    try:
        now = probe.start_identity(record["pid"])
    except subprocess.CalledProcessError:  # ps exits non-zero once the pid is gone
        return
    if now and now == record["start_identity"]:
        kill_group(record["pid"])


class ChildOwnershipTests(unittest.TestCase):
    """R0003-0019: a failure after the child exists still stops and reaps it."""

    def spawned(self):
        procs = []
        real = subprocess.Popen

        def spy(*args, **kwargs):
            proc = real(*args, **kwargs)
            procs.append(proc)
            return proc

        def cleanup():
            for proc in procs:
                if proc.poll() is None:  # still unreaped, so its pid cannot have been reused
                    if proc is procs[0]:
                        kill_group(proc.pid)
                    proc.kill()
                    proc.wait()
                for stream in (proc.stdout, proc.stderr):
                    if stream:
                        stream.close()

        self.addCleanup(cleanup)
        return procs, mock.patch.object(subprocess, "Popen", spy)

    def assert_reaped(self, child):
        self.assertIsNotNone(child.returncode, "the child was left running and unreaped")
        self.assertFalse(group_alive(child.pid), "the child's process group is still running")

    def assert_stopped_record(self, record, child, error):
        data = json.loads(record.read_text())
        self.assertEqual(data["pid"], child.pid)
        self.assertTrue(data["interrupted"])
        self.assertEqual(data["interruption"], repr(error))
        self.assertEqual(data["native_exit_code"], -signal.SIGTERM)
        self.assertEqual(data["stop_signals_sent"], ["SIGTERM"])
        self.assertFalse(data["escalated_to_sigkill"])
        return data

    def test_process_group_lookup_failure(self):
        with scratch() as tmp:
            record = Path(tmp, "cmd.json")
            procs, spy = self.spawned()
            injected = ProcessLookupError(errno.ESRCH, "injected getpgid failure")
            with spy, mock.patch.object(os, "getpgid", side_effect=injected):
                with self.assertRaises(ProcessLookupError) as caught:
                    probe.command(SLEEPER, record, cwd=tmp)
            self.assertIs(caught.exception, injected)
            self.assert_reaped(procs[0])
            data = self.assert_stopped_record(record, procs[0], injected)
            self.assertIsNone(data["pgid"])
            self.assertIsNone(data["start_identity"])

    def test_start_identity_failure(self):
        for name, script, expected in [
            ("ps unavailable", None, FileNotFoundError),
            ("ps fails", "#!/bin/sh\nexit 1\n", subprocess.CalledProcessError),
        ]:
            with self.subTest(name), scratch() as tmp:
                bin_dir = Path(tmp, "bin")
                bin_dir.mkdir()
                if script:
                    (bin_dir / "ps").write_text(script)
                    (bin_dir / "ps").chmod(0o755)
                record = Path(tmp, "cmd.json")
                procs, spy = self.spawned()
                with spy, mock.patch.dict(os.environ, {"PATH": str(bin_dir)}):
                    with self.assertRaises(expected) as caught:
                        probe.command(SLEEPER, record, cwd=tmp)
                self.assert_reaped(procs[0])
                data = self.assert_stopped_record(record, procs[0], caught.exception)
                self.assertEqual(data["pgid"], procs[0].pid)
                self.assertIsNone(data["start_identity"])

    def test_first_record_write_failure(self):
        with scratch() as tmp:
            record = Path(tmp, "absent-directory", "cmd.json")
            procs, spy = self.spawned()
            stderr = io.StringIO()
            with spy, mock.patch.object(sys, "stderr", stderr):
                with self.assertRaises(FileNotFoundError):
                    probe.command(SLEEPER, record, cwd=tmp)
            self.assert_reaped(procs[0])
            self.assertIn(f"RECORD NOT SAVED {record}", stderr.getvalue())

    def test_terminal_record_failure_keeps_the_original_error(self):
        with scratch() as tmp:
            record = Path(tmp, "cmd.json")
            first = OSError(errno.ENOSPC, "injected first write")
            terminal = OSError(errno.ENOSPC, "injected terminal write")
            procs, spy = self.spawned()
            stderr = io.StringIO()
            with spy, mock.patch.object(probe, "save", side_effect=[first, terminal]), \
                    mock.patch.object(sys, "stderr", stderr):
                with self.assertRaises(OSError) as caught:
                    probe.command(SLEEPER, record, cwd=tmp)
            self.assertIs(caught.exception, first)
            self.assert_reaped(procs[0])
            self.assertIn("injected terminal write", stderr.getvalue())

    def test_normal_path_keeps_its_record_and_status(self):
        child = [sys.executable, "-I", "-c", textwrap.dedent("""
            import sys, time
            time.sleep(0.3)
            print("out")
            print("err", file=sys.stderr)
            sys.exit(int(sys.argv[1]))
        """)]
        with scratch() as tmp:
            record = Path(tmp, "cmd.json")
            stdout, stderr, metadata = probe.command([*child, "0"], record, cwd=tmp)
            self.assertEqual((stdout, stderr), ("out\n", "err\n"))
            data = json.loads(record.read_text())
            self.assertEqual(data, metadata)
            self.assertEqual(list(data), RECORD_KEYS)
            self.assertEqual(data["native_exit_code"], 0)
            self.assertEqual(data["pgid"], data["pid"])
            self.assertTrue(data["start_identity"])
            self.assertEqual(record.with_suffix(".stdout").read_text(), "out\n")
            self.assertEqual(record.with_suffix(".stderr").read_text(), "err\n")

            record = Path(tmp, "failing.json")
            with self.assertRaisesRegex(RuntimeError, "command failed"):
                probe.command([*child, "3"], record, cwd=tmp)
            data = json.loads(record.read_text())
            self.assertEqual(list(data), RECORD_KEYS)
            self.assertEqual(data["native_exit_code"], 3)


DRIVER = textwrap.dedent("""
    import importlib.util, pathlib, signal, sys
    signal.signal(signal.SIGINT, signal.default_int_handler)
    spec = importlib.util.spec_from_file_location("probe", sys.argv[1])
    probe = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(probe)
    probe.STOP_GRACE_SECONDS = float(sys.argv[2])
    child = [sys.executable, "-I", "-c", sys.argv[3], sys.argv[4]]
    probe.command(child, pathlib.Path(sys.argv[5]), cwd=sys.argv[6])
""")
SIGTERM_IGNORING_CHILD = textwrap.dedent("""
    import pathlib, signal, sys, time
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    pathlib.Path(sys.argv[1]).write_text("ready")
    while True:
        time.sleep(1)
""")


class BoundedStopTests(unittest.TestCase):
    """R0003-0020: cancelling a child that ignores SIGTERM ends in bounded time."""

    def interrupt(self, grace, second_interrupt_after=None):
        # Removed last: the cleanup below reads the record kept in this directory.
        tmp = tempfile.mkdtemp(prefix="measure-creation-memory-test-")
        self.addCleanup(shutil.rmtree, tmp)
        marker, record = Path(tmp, "ready"), Path(tmp, "trap.json")
        driver = subprocess.Popen(
            [sys.executable, "-I", "-B", "-c", DRIVER, str(SCRIPT), str(grace),
             SIGTERM_IGNORING_CHILD, str(marker), str(record), tmp],
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        )

        def cleanup():
            if driver.poll() is None:
                driver.kill()
            driver.communicate()
            if record.exists():  # a driver that failed to stop its child leaves it running
                kill_if_still_running(json.loads(record.read_text()))

        self.addCleanup(cleanup)
        self.assertTrue(wait_for(marker.exists, 20), "the child never became ready")
        started = time.monotonic()
        driver.send_signal(signal.SIGINT)
        if second_interrupt_after is not None:
            time.sleep(second_interrupt_after)
            driver.send_signal(signal.SIGINT)
        try:
            _, stderr = driver.communicate(timeout=grace + 20)
        except subprocess.TimeoutExpired:
            self.fail("the interrupted driver did not return")
        elapsed = time.monotonic() - started
        self.assertNotEqual(driver.returncode, 0)
        self.assertIn("KeyboardInterrupt", stderr)
        data = json.loads(record.read_text())
        self.assertTrue(data["interrupted"])
        self.assertEqual(data["interruption"], "KeyboardInterrupt()")
        self.assertEqual(data["stop_grace_seconds"], grace)
        self.assertEqual(data["stop_signals_sent"], ["SIGTERM", "SIGKILL"])
        self.assertTrue(data["escalated_to_sigkill"])
        self.assertEqual(data["native_exit_code"], -signal.SIGKILL)
        self.assertFalse(group_alive(data["pid"]), "the child's process group is still running")
        return elapsed

    def test_sigterm_is_escalated_to_sigkill_after_the_grace_period(self):
        self.assertGreaterEqual(self.interrupt(grace=1.0), 1.0)

    def test_a_second_interrupt_escalates_at_once(self):
        self.assertLess(self.interrupt(grace=60.0, second_interrupt_after=1.0), 30.0)


SAVE_UNDER_FILE_SIZE_LIMIT = textwrap.dedent("""
    import importlib.util, pathlib, resource, signal, sys
    spec = importlib.util.spec_from_file_location("probe", sys.argv[1])
    probe = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(probe)
    signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    resource.setrlimit(resource.RLIMIT_FSIZE, (4096, resource.RLIM_INFINITY))
    probe.save(pathlib.Path(sys.argv[2]), {"samples": ["x" * 100] * 1000})
""")


class AtomicRecordTests(unittest.TestCase):
    """R0003-0079: a failed record update leaves the previous record and no temporary file."""

    def test_save_replaces_the_record(self):
        with scratch() as tmp:
            record = Path(tmp, "report.json")
            probe.save(record, {"sample": 1})
            probe.save(record, {"sample": 2})
            self.assertEqual(record.read_text(), json.dumps({"sample": 2}, indent=2) + "\n")
            self.assertEqual([path.name for path in Path(tmp).iterdir()], ["report.json"])

    def test_a_write_that_runs_out_of_space_keeps_the_previous_record(self):
        with scratch() as tmp:
            record = Path(tmp, "report.json")
            probe.save(record, {"sample": 1})
            before = record.read_bytes()
            result = subprocess.run(
                [sys.executable, "-I", "-B", "-c", SAVE_UNDER_FILE_SIZE_LIMIT, str(SCRIPT), str(record)],
                capture_output=True, text=True, timeout=60,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("File too large", result.stderr)
            self.assertEqual(record.read_bytes(), before)
            self.assertEqual([path.name for path in Path(tmp).iterdir()], ["report.json"])

    def test_a_failed_flush_or_replace_keeps_the_previous_record(self):
        for target in ["fsync", "replace"]:
            with self.subTest(target), scratch() as tmp:
                record = Path(tmp, "report.json")
                probe.save(record, {"sample": 1})
                before = record.read_bytes()
                injected = OSError(errno.EIO, f"injected {target} failure")
                with mock.patch.object(os, target, side_effect=injected):
                    with self.assertRaises(OSError) as caught:
                        probe.save(record, {"sample": 2})
                self.assertIs(caught.exception, injected)
                self.assertEqual(record.read_bytes(), before)
                self.assertEqual([path.name for path in Path(tmp).iterdir()], ["report.json"])


class SourceFingerprintTests(unittest.TestCase):
    """R0003-0022: every build input is hashed, and any change moves the fingerprint."""

    def test_every_input_file_is_hashed(self):
        with scratch() as tmp:
            root = Path(tmp)
            for name in ["Cargo.toml", "Cargo.lock", "build.rs", "src/lib.rs",
                         "src/ffi/native/unrar/rar.cpp", "examples/create_archive.rs",
                         "examples/other.rs", "tests/ignored.rs"]:
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text(name)
            files, fingerprint = probe.source_fingerprint(root)
            self.assertEqual(files, {
                ".cargo/config.toml": None,
                "Cargo.lock": hashlib.sha256(b"Cargo.lock").hexdigest(),
                "Cargo.toml": hashlib.sha256(b"Cargo.toml").hexdigest(),
                "build.rs": hashlib.sha256(b"build.rs").hexdigest(),
                "examples/create_archive.rs": hashlib.sha256(b"examples/create_archive.rs").hexdigest(),
                "scripts/measure-creation-memory.py": None,
                "src/ffi/native/unrar/rar.cpp": hashlib.sha256(b"src/ffi/native/unrar/rar.cpp").hexdigest(),
                "src/lib.rs": hashlib.sha256(b"src/lib.rs").hexdigest(),
            })
            changes = [
                lambda: (root / "src/lib.rs").write_text("edited"),
                lambda: (root / "src/new.rs").write_text("added"),
                lambda: (root / "src/ffi/native/unrar/rar.cpp").unlink(),
                lambda: (root / ".cargo").mkdir() or (root / ".cargo/config.toml").write_text("added"),
            ]
            for change in changes:
                change()
                _, changed = probe.source_fingerprint(root)
                self.assertNotEqual(changed, fingerprint)
                fingerprint = changed
            self.assertEqual(probe.source_fingerprint(root)[1], fingerprint)


def zip_archive(path, members):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")  # duplicate names are built on purpose
        with zipfile.ZipFile(path, "w") as archive:
            for name, payload in members:
                archive.writestr(zipfile.ZipInfo(name) if payload is None else name, payload or b"")


def tar_archive(path, members):
    with tarfile.open(path, "w") as archive:
        for name, payload in members:
            info = tarfile.TarInfo(name)
            if payload is None:
                info.type = tarfile.DIRTYPE
                archive.addfile(info)
            elif payload == "symlink":
                info.type, info.linkname = tarfile.SYMTYPE, "elsewhere"
                archive.addfile(info)
            else:
                info.size = len(payload)
                archive.addfile(info, io.BytesIO(payload))


BLOCK = bytes(probe.MANY_FILE_BYTES)
MANY = [("input-many-3/", None)] + [(f"input-many-3/file-{i:06}.bin", BLOCK) for i in range(3)]


class MemberPathTests(unittest.TestCase):
    """R0003-0045: full member paths and directories are checked, not leaf names."""

    def check(self, fmt, members, shape="many", byte_count=3 * probe.MANY_FILE_BYTES, file_count=3):
        source = Path("/generated", "input-many-3" if shape == "many" else "input-single-5/large.bin")
        with scratch() as tmp:
            path = Path(tmp, f"case.{fmt}")
            (zip_archive if fmt == "zip" else tar_archive)(path, members)
            return probe.verify(path, shape, source, byte_count, file_count)

    def assert_code(self, code, members, formats=("zip", "tar"), **kwargs):
        for fmt in formats:
            with self.subTest(fmt=fmt, code=code):
                with self.assertRaises(probe.VerificationError) as caught:
                    self.check(fmt, members, **kwargs)
                self.assertEqual(caught.exception.code, code)

    def test_the_documented_layouts_pass(self):
        for fmt in ["zip", "tar"]:
            with self.subTest(fmt=fmt):
                self.assertEqual(self.check(fmt, MANY), {
                    "files": 3, "directories": 1, "payload_bytes": 3 * probe.MANY_FILE_BYTES, "all_payloads_checked": True})
                dotted = [(f"./{name}", payload) for name, payload in MANY]
                self.assertEqual(self.check(fmt, dotted)["files"], 3)
                self.assertEqual(self.check(fmt, [("large.bin", bytes(5))], "single", 5, 1)["files"], 1)
                self.assertEqual(self.check(fmt, [], "empty", 0, 0)["files"], 0)

    def test_leaf_names_without_the_source_root_fail(self):
        self.assert_code("unexpected-member", [(f"file-{i:06}.bin", BLOCK) for i in range(3)])

    def test_a_wrong_root_fails(self):
        self.assert_code("unexpected-member", [("other/", None)] + [
            (f"other/file-{i:06}.bin", BLOCK) for i in range(3)])
        self.assert_code("unexpected-member", [("nested/large.bin", bytes(5))],
                         shape="single", byte_count=5, file_count=1)

    def test_an_extra_parent_component_fails(self):
        self.assert_code("unexpected-member", MANY[:1] + [
            (f"extra/input-many-3/file-{i:06}.bin", BLOCK) for i in range(3)])

    def test_unexpected_files_and_directories_fail(self):
        self.assert_code("unexpected-member", MANY + [("input-many-3/file-000003.bin", BLOCK)])
        self.assert_code("unexpected-member", MANY + [("input-many-3/sub/", None)])
        self.assert_code("unexpected-member", [("stray.bin", BLOCK)], shape="empty", byte_count=0, file_count=0)

    def test_repeated_members_fail(self):
        self.assert_code("repeated-member", MANY + [MANY[1]])
        self.assert_code("repeated-member", MANY + [MANY[0]])

    def test_missing_files_and_directories_fail(self):
        self.assert_code("missing-member", MANY[:-1])
        self.assert_code("missing-member", MANY[1:])

    def test_names_that_are_not_normalized_relative_paths_fail(self):
        self.assert_code("unnormalized-path", MANY[:1] + [("/input-many-3/file-000000.bin", BLOCK)])
        self.assert_code("unnormalized-path", MANY[:1] + [("input-many-3/../input-many-3/file-000000.bin", BLOCK)])
        self.assert_code("unnormalized-path", MANY[:1] + [("input-many-3//file-000000.bin", BLOCK)])

    def test_a_link_member_fails(self):
        self.assert_code("member-type", MANY + [("input-many-3/link", "symlink")], formats=("tar",))

    def test_payload_checks_remain(self):
        self.assert_code("payload-bytes", MANY[:3] + [("input-many-3/file-000002.bin", b"\1" + BLOCK[1:])])
        self.assert_code("payload-size", MANY[:3] + [("input-many-3/file-000002.bin", BLOCK + b"\0")])


STUB_CARGO = """#!{python} -I
import json, os, pathlib, sys
if sys.argv[1:] != ["build", "--locked", "--release", "--example", "create_archive", "--message-format=json"]:
    sys.exit(f"unexpected cargo arguments: {{sys.argv[1:]}}")
edit = os.environ.get("STUB_EDIT_DURING_BUILD")
if edit:
    with open(edit, "a") as stream:
        stream.write("// edited while the build ran\\n")
print(json.dumps({{"reason": "compiler-artifact", "target": {{"name": "create_archive"}},
                  "profile": {{"opt_level": "3", "debug_assertions": False}},
                  "executable": os.environ["STUB_SHARED"]}}))
print(json.dumps({{"reason": "build-finished", "success": True}}))
"""

STUB_WORKER = """#!{python} -I
BUILD = "{build}"
import os, pathlib, sys, tarfile, zipfile
with open(os.environ["STUB_LOG"], "a") as log:
    log.write(f"{{BUILD}} {{sys.argv[0]}}\\n")
replacement = os.environ.get("STUB_REPLACEMENT")
if replacement:
    # Another build of the shared target lands while the run is in progress.
    pathlib.Path(os.environ["STUB_SHARED"]).write_bytes(pathlib.Path(replacement).read_bytes())
if sys.argv[1] != "--memory-case" or len(sys.argv) != 6:
    sys.exit("usage: --memory-case FORMAT SHAPE SOURCE OUTPUT")
fmt, shape, source, output = sys.argv[2], sys.argv[3], pathlib.Path(sys.argv[4]), sys.argv[5]
files = [] if shape == "empty" else [source] if shape == "single" else sorted(source.iterdir())
if fmt == "zip":
    with zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as archive:
        if shape == "many":
            archive.write(source, source.name)
        for item in files:
            archive.write(item, item.name if shape == "single" else f"{{source.name}}/{{item.name}}")
else:
    with tarfile.open(output, "x") as archive:
        if shape != "empty":
            archive.add(source, source.name)
print(f"processed_bytes={{sum(item.stat().st_size for item in files)}} callback_count={{len(files)}}")
"""


@unittest.skipUnless(platform.system() == "Darwin", "the driver measures with macOS /usr/bin/time -l")
class DriverRunTests(unittest.TestCase):
    """R0003-0021 and R0003-0022: a --quick driver run against stubs, in a throwaway repository."""

    GIT = ["git", "-c", "user.name=probe", "-c", "user.email=probe@example.invalid",
           "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"]

    def run_driver(self, tmp, edit_during_build=None):
        base = Path(tmp)
        root, bin_dir, scratch_dir = base / "root", base / "bin", base / "scratch"
        for directory in [root / "scripts", root / "src/ffi/native/unrar", root / "examples",
                          bin_dir, scratch_dir]:
            directory.mkdir(parents=True)
        for name in ["Cargo.toml", "Cargo.lock", "build.rs", "src/lib.rs",
                     "src/ffi/native/unrar/rar.cpp", "examples/create_archive.rs"]:
            (root / name).write_text(f"// {name}\n")
        shutil.copy2(SCRIPT, root / "scripts/measure-creation-memory.py")
        env = {**os.environ, "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}
        for argv in [["init", "-q"], ["add", "-A"], ["commit", "-q", "--no-verify", "-m", "fixture"]]:
            subprocess.run([*self.GIT, *argv], cwd=root, env=env, check=True, capture_output=True)
        # A dirty tree: one modified tracked input and one untracked input.
        (root / "src/lib.rs").write_text("// uncommitted edit\n")
        (root / "src/extra.rs").write_text("// untracked input\n")

        shared = base / "shared-target/release/examples/create_archive"
        shared.parent.mkdir(parents=True)
        cargo = bin_dir / "cargo"
        cargo.write_text(STUB_CARGO.format(python=sys.executable))
        second = base / "second-build"
        second.write_text(STUB_WORKER.format(python=sys.executable, build="second"))
        shared.write_text(STUB_WORKER.format(python=sys.executable, build="first"))
        for path in [cargo, second, shared]:
            path.chmod(0o755)
        log = base / "worker.log"
        env.update(
            PATH=f"{bin_dir}{os.pathsep}{os.environ['PATH']}", TMPDIR=str(scratch_dir),
            STUB_SHARED=str(shared), STUB_LOG=str(log), STUB_REPLACEMENT=str(second),
        )
        if edit_during_build:
            env["STUB_EDIT_DURING_BUILD"] = str(root / edit_during_build)
        result = subprocess.run(
            [sys.executable, "-I", "-B", str(root / "scripts/measure-creation-memory.py"),
             "--quick", "--repeats", "1"],
            cwd=root, env=env, capture_output=True, text=True, timeout=600,
        )
        self.assertIn("ARTIFACTS ", result.stdout, result.stderr)
        run = Path(result.stdout.split("ARTIFACTS ", 1)[1].splitlines()[0])
        report = json.loads((run / "report.json").read_text())
        return result, run, report, shared, second, log, root

    def test_samples_run_a_private_copy_of_the_built_executable(self):
        with scratch() as tmp:
            result, run, report, shared, second, log, root = self.run_driver(tmp)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue(report["complete"])
            self.assertEqual(report["built_binary"], str(shared))
            self.assertEqual(report["binary"], str(run / "create_archive"))
            copy = Path(report["binary"])
            self.assertEqual(report["binary_sha256"], hashlib.sha256(copy.read_bytes()).hexdigest())
            self.assertEqual(len(report["cases"]), 10)
            for case in report["cases"]:
                self.assertEqual(case["argv"][2], report["binary"])
            # The shared artifact really was replaced during the run, and never measured.
            self.assertEqual(shared.read_bytes(), second.read_bytes())
            self.assertEqual(log.read_text().splitlines(), [f"first {copy}"] * 10)

    def test_the_report_records_every_build_input_of_a_dirty_tree(self):
        with scratch() as tmp:
            result, run, report, *_, root = self.run_driver(tmp)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(report["schema"], 2)
            self.assertEqual(report["source_inputs"], probe.BUILD_INPUTS)
            self.assertIn(" M src/lib.rs", report["git_status"])
            self.assertIn("?? src/extra.rs", report["git_status"])
            expected, fingerprint = probe.source_fingerprint(root)
            self.assertEqual(report["source_sha256"], expected)
            self.assertEqual(report["source_sha256"]["src/lib.rs"],
                             hashlib.sha256(b"// uncommitted edit\n").hexdigest())
            self.assertIn("src/extra.rs", report["source_sha256"])
            self.assertIsNone(report["source_sha256"][".cargo/config.toml"])
            self.assertEqual(report["source_fingerprint"], fingerprint)
            self.assertEqual(report["source_fingerprint_after"], fingerprint)
            self.assertNotIn("source_changed", report)

    def test_an_input_changed_during_the_run_fails_it(self):
        with scratch() as tmp:
            result, run, report, *_ = self.run_driver(tmp, edit_during_build="src/lib.rs")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("build inputs changed during the run: ['src/lib.rs']", result.stderr)
            self.assertFalse(report["complete"])
            self.assertNotEqual(report["source_fingerprint_after"], report["source_fingerprint"])
            self.assertEqual(report["source_changed"], ["src/lib.rs"])
            self.assertEqual(len(report["cases"]), 10)


if __name__ == "__main__":
    unittest.main()
