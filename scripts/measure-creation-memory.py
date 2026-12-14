#!/usr/bin/env python3
"""Opt-in macOS creation RSS measurement. Never called by cargo test.

Run with an existing absolute TMPDIR on a mounted scratch volume:
    TMPDIR=/Volumes/Scratch/Temp/codex/Unified-Archiver python3 scripts/measure-creation-memory.py
Use --quick for a small harness check, not the recorded size-scaling measurement.
Inputs and outputs are retained in a unique directory printed at startup.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile


ROOT = Path(__file__).resolve().parents[1]
# Every input of the measured build, hashed file by file: the crate sources (the vendored
# UnRAR C++ tree is under src/), build script, manifest, lock file and Cargo configuration,
# the measured example and this driver.
BUILD_INPUTS = [
    "Cargo.toml", "Cargo.lock", "build.rs", ".cargo/config.toml", "src",
    "examples/create_archive.rs", "scripts/measure-creation-memory.py",
]
# How long a stopped child's process group has after SIGTERM before it gets SIGKILL.
STOP_GRACE_SECONDS = 10
# Size of every generated file in the "many" input shape; verify() checks each member against it.
MANY_FILE_BYTES = 4096


def save(path, value):
    """Replace the record atomically; a failed write leaves the previous record in place."""
    text = json.dumps(value, indent=2) + "\n"
    descriptor, temporary = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.", suffix=".tmp")
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as stream:
            stream.write(text)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
    except BaseException:
        Path(temporary).unlink(missing_ok=True)
        raise


def sha256_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def raise_walk_error(error):
    raise error


def source_fingerprint(root=ROOT):
    """SHA-256 of every build input file, and one fingerprint over the whole set.

    A named input that does not exist is recorded as None, so its appearance changes the
    fingerprint as well.
    """
    files = {}
    for name in BUILD_INPUTS:
        path = root / name
        if path.is_dir():
            for directory, _, filenames in os.walk(path, onerror=raise_walk_error, followlinks=True):
                for filename in filenames:
                    item = Path(directory, filename)
                    files[item.relative_to(root).as_posix()] = sha256_file(item)
        else:
            files[name] = sha256_file(path) if path.exists() else None
    files = dict(sorted(files.items()))
    return files, hashlib.sha256(json.dumps(files).encode()).hexdigest()


def signal_group(proc, signum):
    """Signal the child's own process group; False when no live member is left to receive it."""
    try:
        os.killpg(proc.pid, signum)
    except ProcessLookupError:
        return False
    except PermissionError:
        # macOS refuses to signal a group whose only member is the exited, unreaped leader.
        if proc.poll() is None:
            raise
        return False
    return True


def stop(proc, metadata):
    """Stop the child's process group and reap the child in bounded time.

    SIGTERM first, then SIGKILL once STOP_GRACE_SECONDS have passed, or at once when another
    interrupt arrives during the wait. The record names the signals sent.
    """
    sent = []
    metadata.update(stop_grace_seconds=STOP_GRACE_SECONDS, stop_signals_sent=sent)
    try:
        if proc.poll() is None and signal_group(proc, signal.SIGTERM):
            sent.append("SIGTERM")
        proc.communicate(timeout=STOP_GRACE_SECONDS)
    except BaseException as error:
        if signal_group(proc, signal.SIGKILL):
            sent.append("SIGKILL")
        proc.wait()  # SIGKILL cannot be refused; output still unread is dropped.
        proc.stdout.close()
        proc.stderr.close()
        if not isinstance(error, subprocess.TimeoutExpired):
            raise
    finally:
        metadata["escalated_to_sigkill"] = "SIGKILL" in sent


def start_identity(pid):
    """The process's start time as `ps -o lstart=` prints it; with the pid, its identity."""
    return subprocess.run(
        ["ps", "-p", str(pid), "-o", "lstart="],
        capture_output=True, text=True, check=True,
    ).stdout.strip()


def command(argv, record, cwd=ROOT):
    """Retain native status and identity; the invoking session owns observation.

    The child leads its own process group. From the moment it exists, any failure or
    interruption before it ends stops that group and reaps the child (see stop), and the
    record says so.
    """
    started = time.time()
    metadata = {
        "argv": [str(arg) for arg in argv], "command": shlex.join(map(str, argv)),
        "cwd": str(cwd), "pid": None, "pgid": None,
        "started_unix": started, "native_exit_code": None,
        "observation_owner": "invoking session; no detached continuation",
        "start_identity": None,
    }
    proc = subprocess.Popen(
        argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        text=True, start_new_session=True,
    )
    try:
        metadata["pid"] = proc.pid
        metadata["pgid"] = os.getpgid(proc.pid)
        metadata["start_identity"] = start_identity(proc.pid)
        save(record, metadata)
        print(f"START {record.stem}: pid={proc.pid} pgid={metadata['pgid']}", flush=True)
        stdout, stderr = proc.communicate()
    except BaseException as error:
        metadata.update(interrupted=True, interruption=repr(error))
        try:
            stop(proc, metadata)
        finally:
            metadata["native_exit_code"] = proc.returncode
            try:
                save(record, metadata)
            except OSError as failure:  # keep the original failure as the one that propagates
                print(f"RECORD NOT SAVED {record}: {failure!r}", file=sys.stderr, flush=True)
        raise
    metadata.update(native_exit_code=proc.returncode, elapsed_seconds=time.time() - started)
    record.with_suffix(".stdout").write_text(stdout)
    record.with_suffix(".stderr").write_text(stderr)
    save(record, metadata)
    print(f"END {record.stem}: exit={proc.returncode} seconds={metadata['elapsed_seconds']:.2f}", flush=True)
    if proc.returncode:
        raise RuntimeError(f"command failed; see {record.with_suffix('.stderr')}")
    return stdout, stderr, metadata


def measured(argv, record):
    stdout, stderr, metadata = command(["/usr/bin/time", "-l", *argv], record)
    match = re.search(r"^\s*(\d+)\s+maximum resident set size\s*$", stderr, re.MULTILINE)
    if not match:
        raise RuntimeError(f"missing native peak RSS in {record}")
    metadata["peak_rss_bytes"] = int(match[1])  # Darwin time -l reports bytes.
    save(record, metadata)
    return stdout, metadata


class VerificationError(AssertionError):
    """A produced archive that does not match its generated input; `code` names the cause."""

    def __init__(self, code, detail):
        super().__init__(f"{code}: {detail}")
        self.code = code


def expected_members(shape, source, file_count):
    """(files, directories) the crate's documented entry naming gives the generated input.

    add_file_from_path stores a file under its own name. add_directory_recursive emits the
    source directory itself and roots every entry beneath it at that directory's name.
    """
    if shape == "single":
        return {source.name}, set()
    if shape == "many":
        return {f"{source.name}/file-{i:06}.bin" for i in range(file_count)}, {source.name}
    return set(), set()


def member_path(name):
    """A member's relative path, without "./" prefixes or a directory's trailing "/".

    Only "/" separates components: the inputs come from a POSIX tree, so a name spelled any
    other way cannot match an expected path. Absolute, empty, "." and ".." components fail.
    """
    path = name
    while path.startswith("./"):
        path = path[2:]
    path = path.removesuffix("/")
    if path.startswith("/") or any(part in ("", ".", "..") for part in path.split("/")):
        raise VerificationError("unnormalized-path", repr(name))
    return path


def verify(path, shape, source, byte_count, file_count):
    """Independent Python readers check every member path and payload, outside the measured process."""
    expected_files, expected_dirs = expected_members(shape, source, file_count)
    files, directories = set(), set()
    actual_bytes = 0
    is_zip = path.suffix == ".zip"
    opener = zipfile.ZipFile if is_zip else tarfile.open
    with opener(path, "r") as archive:
        members = archive.infolist() if is_zip else archive.getmembers()
        for member in members:
            name = member.filename if is_zip else member.name
            relative = member_path(name)
            is_dir = member.is_dir() if is_zip else member.isdir()
            if not is_dir and not is_zip and not member.isfile():
                raise VerificationError("member-type", f"{name} is neither a file nor a directory")
            seen, expected = (directories, expected_dirs) if is_dir else (files, expected_files)
            if relative in seen:
                raise VerificationError("repeated-member", name)
            if relative not in expected:
                raise VerificationError("unexpected-member", name)
            seen.add(relative)
            if is_dir:
                continue
            stream = archive.open(member) if is_zip else archive.extractfile(member)
            size = 0
            with stream:
                while block := stream.read(1024 * 1024):
                    if block.strip(b"\0"):
                        raise VerificationError("payload-bytes", f"payload differs from generated zero bytes: {name}")
                    size += len(block)
            expected_size = byte_count if shape == "single" else MANY_FILE_BYTES
            if size != expected_size:
                raise VerificationError("payload-size", f"wrong payload size for {name}: {size}")
            actual_bytes += size
    missing = sorted((expected_files - files) | (expected_dirs - directories))
    if missing:
        raise VerificationError("missing-member", f"{len(missing)} absent, starting with {missing[:3]}")
    if actual_bytes != byte_count:
        raise VerificationError("total-bytes", f"{actual_bytes} payload bytes, expected {byte_count}")
    return {"files": len(files), "directories": len(directories), "payload_bytes": actual_bytes,
            "all_payloads_checked": True}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--quick", action="store_true")
    parser.add_argument("--repeats", type=int, default=3)
    args = parser.parse_args()
    if platform.system() != "Darwin":
        parser.error("this recipe measures macOS time -l; other platforms remain unverified")
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    scratch = Path(os.environ.get("TMPDIR", ""))
    if not scratch.is_absolute() or not scratch.is_dir():
        parser.error("TMPDIR must name an existing absolute project scratch directory")
    # Inputs are sparse zero files; reserve conservatively for full TAR output and all repeats.
    single_sizes = [4 << 20, 16 << 20] if args.quick else [1 << 30, 4 << 30]
    counts = [64, 256] if args.quick else [16_384, 65_536]
    required = 2 * (sum(single_sizes) + sum(counts) * MANY_FILE_BYTES) * (args.repeats + 1)
    if shutil.disk_usage(scratch).free < required:
        parser.error(f"need at least {required} free bytes in TMPDIR")
    run = Path(tempfile.mkdtemp(prefix="creation-memory-", dir=scratch))
    print(f"ARTIFACTS {run}", flush=True)
    source_sha256, source_fingerprint_before = source_fingerprint()
    report = {
        "schema": 2, "run_directory": str(run), "quick": args.quick,
        "repeats": args.repeats, "host": platform.platform(),
        "uname": list(platform.uname()), "load_before": os.getloadavg(),
        "profile": "release (Cargo default features)", "measurement": "macOS /usr/bin/time -l max RSS in bytes",
        "input": "zero-filled sparse source files; ZIP normal/default Deflate; TAR uncompressed",
        "cache_policy": "no cache flush; sequential runs; record each sample, no aggregate threshold",
        "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "git_status": subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True),
        "recipe_argv": sys.argv, "controls": [], "cases": [], "complete": False,
        "source_inputs": BUILD_INPUTS, "source_sha256": source_sha256,
        "source_fingerprint": source_fingerprint_before,
    }
    save(run / "report.json", report)
    stdout, _, build = command(
        ["cargo", "build", "--locked", "--release", "--example", "create_archive", "--message-format=json"],
        run / "build.json",
    )
    artifacts = [json.loads(line) for line in stdout.splitlines() if line.startswith("{")]
    artifact = next(item for item in artifacts if item.get("reason") == "compiler-artifact"
                    and item["target"]["name"] == "create_archive" and item.get("executable"))
    if artifact["profile"]["opt_level"] != "3" or artifact["profile"]["debug_assertions"]:
        raise RuntimeError("expected release opt-level 3 without debug assertions")
    # Samples launch a private copy that no later build of the shared target can replace.
    # Only the executable is frozen: the copy still loads the dynamic libraries it names.
    built_binary = artifact["executable"]
    binary = str(run / "create_archive")
    shutil.copy2(built_binary, binary)
    report.update(build=build, built_binary=built_binary, binary=binary, binary_sha256=sha256_file(binary))
    save(run / "report.json", report)
    # Positive and baseline controls establish that the external probe sees resident allocations.
    for amount in [0, 128 << 20]:
        _, result = measured(
            [sys.executable, "-c", f"data = bytearray({amount}); print(len(data))"],
            run / f"control-{amount}.json",
        )
        report["controls"].append(result)
        save(run / "report.json", report)
    if report["controls"][1]["peak_rss_bytes"] - report["controls"][0]["peak_rss_bytes"] < 96 << 20:
        raise RuntimeError("RSS probe did not detect the 128 MiB allocation control")
    inputs = []
    for shape, sizes in [("single", single_sizes), ("many", counts)]:
        for amount in sizes:
            source = run / f"input-{shape}-{amount}"
            source.mkdir()
            if shape == "single":
                source = source / "large.bin"
                with source.open("xb") as stream:
                    stream.truncate(amount)
                total, count = amount, 1
            else:
                for index in range(amount):
                    (source / f"file-{index:06}.bin").write_bytes(bytes(MANY_FILE_BYTES))
                total, count = amount * MANY_FILE_BYTES, amount
            inputs.append((shape, source, total, count))
    for shape, source, total, count in [("empty", run, 0, 0), *inputs]:
        for fmt in ["zip", "tar"]:
            for repeat in range(args.repeats):
                name = f"{shape}-{fmt}-{total}-{repeat}"
                output = run / f"{name}.{fmt}"
                if sha256_file(binary) != report["binary_sha256"]:
                    raise RuntimeError(f"the measured executable copy changed: {binary}")
                stdout, result = measured(
                    [binary, "--memory-case", fmt, shape, str(source), str(output)],
                    run / f"{name}.json",
                )
                progress = re.fullmatch(r"processed_bytes=(\d+) callback_count=(\d+)\n", stdout)
                if not progress or int(progress[1]) != total or (total and not int(progress[2])):
                    raise AssertionError(f"unexpected progress result: {stdout!r}")
                result.update(shape=shape, format=fmt, input_bytes=total, input_files=count,
                              repeat=repeat, callback_count=int(progress[2]), output=str(output))
                result["verification"] = verify(output, shape, source, total, count)
                report["cases"].append(result)
                save(run / "report.json", report)
                print(f"VERIFIED {name}: peak_rss_bytes={result['peak_rss_bytes']}", flush=True)
    source_after, source_fingerprint_after = source_fingerprint()
    report.update(load_after=os.getloadavg(), source_fingerprint_after=source_fingerprint_after)
    if source_fingerprint_after != source_fingerprint_before:
        report["source_changed"] = sorted(
            path for path in source_sha256.keys() | source_after.keys()
            if source_sha256.get(path) != source_after.get(path)
        )
        save(run / "report.json", report)
        raise RuntimeError(f"build inputs changed during the run: {report['source_changed']}")
    report["complete"] = True
    save(run / "report.json", report)
    print(f"COMPLETE {run / 'report.json'}", flush=True)


if __name__ == "__main__":
    main()
