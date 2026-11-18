#!/usr/bin/env python3
"""Manually generate integrity fixtures; never called by the build or tests.

Requires the proprietary RARLAB `rar` CLI and `unrar` (`RAR_BIN` and
`UNRAR_BIN` override the names). Run with TMPDIR set to an approved project
scratch directory. Archives contain four regular files in name order; the
damaged variants flip one payload byte in b.txt, leaving headers intact.

R0003-0038: nothing is written into tests/fixtures until the whole set has been
built and checked in staging. The split set's input, the committed
`test_multivol_tail` volumes, must be exactly parts 1 to 3 and test clean;
every healthy archive must test clean; every damaged one must fail `unrar t`
with exactly the checksum errors listed in EXPECTED; and the staged inventory
must be exactly those nine files. Only then are they installed, each through a
temporary name and a rename, with the files they replace kept until the last
rename has succeeded and put back if any step fails. A run killed during
publication leaves those as `.<name>.previous-publish-<pid>` beside the
fixtures; renaming them back restores the old set.

Exit status: 0 published; 1 failed before publication (tests/fixtures
untouched); 2 `rar` or `unrar` not found; 3 publication failed and was rolled
back (tests/fixtures untouched); 4 tests/fixtures needs manual attention (the
message names the files); 5 an unclassified failure (traceback printed; check
`git status tests/fixtures`).
"""

import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import traceback

SPLIT_INPUT = "test_multivol_tail"
SPLIT_OUTPUT = "integrity_split_damaged"
SPLIT_PARTS = 3

# What `unrar t` must report for each archive: its exit status, the files it
# tests OK, and the files it reports a checksum error for. A split set is
# tested through its first part. The solid variant's flipped byte lies in
# b.txt's packed data, but b.txt still decodes intact; the corrupted decoder
# state carries into the next members, so c.txt and d.txt fail
# (tests/fixtures/README.md, tests/integrity_check_test.rs).
HEALTHY = (0, {"a.txt", "b.txt", "c.txt", "d.txt"}, set())
DAMAGED_B = (3, {"a.txt", "c.txt", "d.txt"}, {"b.txt"})
EXPECTED = {
    "integrity_stored.rar": HEALTHY,
    "integrity_stored_damaged.rar": DAMAGED_B,
    "integrity_compressed.rar": HEALTHY,
    "integrity_compressed_damaged.rar": DAMAGED_B,
    "integrity_solid.rar": HEALTHY,
    "integrity_solid_damaged.rar": (3, {"a.txt", "b.txt"}, {"c.txt", "d.txt"}),
    f"{SPLIT_OUTPUT}.part1.rar": (3, {"tail_marker.txt"}, {"volume_payload.bin"}),
}
SPLIT_INPUT_EXPECTED = (0, {"volume_payload.bin", "tail_marker.txt"}, set())
PUBLISHED = sorted(
    [name for name in EXPECTED if not name.startswith(SPLIT_OUTPUT)]
    + [f"{SPLIT_OUTPUT}.part{part}.rar" for part in range(1, SPLIT_PARTS + 1)]
)

TESTED_OK = re.compile(r"^(?:Testing|\.\.\.)\s+(\S+)\s+OK\s*$")
CHECKSUM_ERROR = re.compile(r"^(\S+)\s+[-:]\s.*checksum error")


class FixtureError(Exception):
    """A classified failure: `code` names the cause, `status` is the exit status."""

    def __init__(self, code, message, status=1):
        super().__init__(message)
        self.code = code
        self.status = status


def vint(data, position):
    value = 0
    shift = 0
    while True:
        byte = data[position]
        position += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, position
        shift += 7


def damage_file(data, file_number=2):
    assert data[:8] == b"Rar!\x1a\x07\x01\x00"
    offset = 8
    files = 0
    while offset < len(data):
        header_size, start = vint(data, offset + 4)
        kind, pos = vint(data, start)
        flags, pos = vint(data, pos)
        if flags & 1:
            _, pos = vint(data, pos)
        size = 0
        if flags & 2:
            size, pos = vint(data, pos)
        payload = start + header_size
        if kind == 2:
            files += 1
            if files == file_number:
                assert size > 0
                data[payload + size // 2] ^= 1
                return data
        offset = payload + size
    raise ValueError(f"file {file_number} not found")


def damaged_copy(name, data, file_number):
    """`damage_file` on a copy of `data`, with its failures classified."""
    try:
        return bytes(damage_file(bytearray(data), file_number=file_number))
    except (AssertionError, ValueError, IndexError) as err:
        raise FixtureError("damage", f"cannot derive the damaged copy of {name}: {err!r}") from err


def judge(name, status, output, expected):
    """Raise unless one `unrar t` run reported exactly `expected`."""
    tested_ok = {m.group(1) for m in map(TESTED_OK.match, output.splitlines()) if m}
    failed = {m.group(1) for m in map(CHECKSUM_ERROR.match, output.splitlines()) if m}
    want_status, want_ok, want_failed = expected
    if (status, tested_ok, failed) != (want_status, want_ok, want_failed):
        raise FixtureError(
            "verify",
            f"`unrar t {name}` exited {status}, tested OK {sorted(tested_ok)}, "
            f"checksum errors {sorted(failed)}; expected exit {want_status}, "
            f"OK {sorted(want_ok)}, checksum errors {sorted(want_failed)}\n{output}",
        )


def unrar_test(unrar, path, expected):
    result = subprocess.run(
        [unrar, "t", "-idcdp", str(path)],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
        check=False,
    )
    judge(path.name, result.returncode, result.stdout, expected)


def stage_split_input(fixtures, unrar, staging):
    """Copy the committed healthy split set into staging and prove it whole."""
    present = sorted(path.name for path in fixtures.glob(f"{SPLIT_INPUT}.part*.rar"))
    wanted = [f"{SPLIT_INPUT}.part{part}.rar" for part in range(1, SPLIT_PARTS + 1)]
    if present != wanted:
        raise FixtureError(
            "input-inventory",
            f"the split input must be exactly {wanted} in {fixtures}, found {present}; "
            "regenerate it with scripts/generate-rar-fixtures.sh first",
        )
    directory = staging / "split-input"
    directory.mkdir()
    for name in wanted:
        shutil.copyfile(fixtures / name, directory / name)
    try:
        unrar_test(unrar, directory / wanted[0], SPLIT_INPUT_EXPECTED)
    except FixtureError as err:
        raise FixtureError("input-verify", f"the split input does not test clean: {err}") from err
    return [directory / name for name in wanted]


def build(staging, rar, split_input):
    """Build all nine fixtures into `staging/out` and return that directory."""
    out = staging / "out"
    out.mkdir()
    names = [f"{letter}.txt" for letter in "abcd"]
    for name in names:
        path = staging / name
        path.write_bytes((f"integrity payload for {name}\n" * 128).encode())
        os.utime(path, (1767225600, 1767225600))
    for mode, switches in [("stored", ["-m0", "-s-"]), ("compressed", ["-m3", "-s-"]), ("solid", ["-m3", "-s"])]:
        archive = staging / f"integrity_{mode}.rar"
        try:
            subprocess.run([rar, "a", "-ma5", "-idq", "-ep", "-tsm-", *switches, str(archive), *names], cwd=staging, check=True)
        except subprocess.CalledProcessError as err:
            raise FixtureError("rar-failed", f"`rar` could not build {archive.name}: {err}") from err
        healthy = archive.read_bytes()
        (out / archive.name).write_bytes(healthy)
        damaged = damaged_copy(archive.name, healthy, file_number=2)
        (out / f"integrity_{mode}_damaged.rar").write_bytes(damaged)
        print(f"built {archive.name} and its damaged variant in staging")
    # The split set reuses the healthy three-volume set generated by
    # generate-rar-fixtures.sh and changes payload in its first volume only.
    for part, source in enumerate(split_input, start=1):
        data = source.read_bytes()
        if part == 1:
            data = damaged_copy(source.name, data, file_number=1)
        (out / f"{SPLIT_OUTPUT}.part{part}.rar").write_bytes(data)
    print(f"built {SPLIT_OUTPUT}.part1..{SPLIT_PARTS}.rar in staging")
    return out


def verify(out, unrar):
    present = sorted(path.name for path in out.iterdir())
    if present != PUBLISHED:
        raise FixtureError("inventory", f"staging holds {present}, expected exactly {PUBLISHED}")
    for name, expected in EXPECTED.items():
        unrar_test(unrar, out / name, expected)
        print(f"verified {name}")


def rollback(fixtures, incoming, previous, installed):
    """Undo a partial publication; return what could not be restored or removed."""
    problems = []
    for name in installed:
        if name not in previous:
            try:
                (fixtures / name).unlink()
            except OSError as err:
                problems.append(f"remove {fixtures / name}: {err}")
    for name, backup in previous.items():
        try:
            os.replace(backup, fixtures / name)
        except OSError as err:
            problems.append(f"restore {fixtures / name} from {backup}: {err}")
    for temp in incoming.values():
        try:
            temp.unlink(missing_ok=True)
        except OSError as err:
            problems.append(f"remove {temp}: {err}")
    return problems


def publish(out, fixtures, names):
    """Install `names` from `out` into `fixtures`: all of them, or none."""
    # A rename would replace a symlink itself rather than write through it.
    linked = [name for name in names if (fixtures / name).is_symlink()]
    if linked:
        raise FixtureError("symlink-target", f"refusing to replace symlinks in {fixtures}: {linked}")
    tag = f"publish-{os.getpid()}"
    incoming = {}
    previous = {}
    installed = []
    try:
        for name in names:
            incoming[name] = fixtures / f".{name}.incoming-{tag}"
            shutil.copyfile(out / name, incoming[name])
        for name in names:
            target = fixtures / name
            if target.exists():
                backup = fixtures / f".{name}.previous-{tag}"
                os.replace(target, backup)
                previous[name] = backup
            os.replace(incoming[name], target)
            installed.append(name)
    except BaseException as err:
        problems = rollback(fixtures, incoming, previous, installed)
        if problems:
            raise FixtureError(
                "rollback",
                f"publication failed ({err!r}) and could not be fully undone:\n  " + "\n  ".join(problems),
                status=4,
            ) from err
        raise FixtureError("publish", f"publication failed and was undone: {err!r}", status=3) from err
    problems = []
    for backup in previous.values():
        try:
            backup.unlink()
        except OSError as err:
            problems.append(f"remove {backup}: {err}")
    if problems:
        raise FixtureError("cleanup", "published, but left behind:\n  " + "\n  ".join(problems), status=4)


def run():
    fixtures = Path(__file__).resolve().parent.parent / "tests" / "fixtures"
    rar = os.environ.get("RAR_BIN", "rar")
    unrar = os.environ.get("UNRAR_BIN", "unrar")
    for tool in (rar, unrar):
        if shutil.which(tool) is None:
            raise FixtureError("tool-missing", f"{tool} was not found; both `rar` and `unrar` are required", status=2)
    with tempfile.TemporaryDirectory(prefix="rar-integrity-", dir=os.environ["TMPDIR"]) as tmp:
        staging = Path(tmp)
        split_input = stage_split_input(fixtures, unrar, staging)
        out = build(staging, rar, split_input)
        verify(out, unrar)
        publish(out, fixtures, PUBLISHED)
    for name in PUBLISHED:
        print(f"published {name}")


def main():
    try:
        run()
    except FixtureError as err:
        sys.stdout.flush()
        print(f"error[{err.code}]: {err}", file=sys.stderr)
        if err.__cause__ is not None and not isinstance(err.__cause__, FixtureError):
            print(f"  caused by {type(err.__cause__).__name__}: {err.__cause__}", file=sys.stderr)
        if err.status in (1, 2, 3):
            print("  tests/fixtures is unchanged.", file=sys.stderr)
        return err.status
    except Exception as err:
        sys.stdout.flush()
        traceback.print_exc()
        print(f"error[unclassified]: {type(err).__name__}: {err}; check `git status tests/fixtures`", file=sys.stderr)
        return 5
    return 0


if __name__ == "__main__":
    sys.exit(main())
