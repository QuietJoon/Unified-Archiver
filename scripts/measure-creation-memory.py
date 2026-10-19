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
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile


ROOT = Path(__file__).resolve().parents[1]


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


def command(argv, record, cwd=ROOT):
    """Retain native status and identity; the invoking session owns observation."""
    started = time.time()
    proc = subprocess.Popen(
        argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        text=True, start_new_session=True,
    )
    metadata = {
        "argv": [str(arg) for arg in argv], "command": shlex.join(map(str, argv)),
        "cwd": str(cwd), "pid": proc.pid, "pgid": os.getpgid(proc.pid),
        "started_unix": started, "native_exit_code": None,
        "observation_owner": "invoking session; no detached continuation",
        "start_identity": subprocess.run(
            ["ps", "-p", str(proc.pid), "-o", "lstart="],
            capture_output=True, text=True, check=True,
        ).stdout.strip(),
    }
    save(record, metadata)
    print(f"START {record.stem}: pid={proc.pid} pgid={metadata['pgid']}", flush=True)
    try:
        stdout, stderr = proc.communicate()
    except BaseException:
        # This is our still-live child and dedicated process group. Reap it before leaving.
        if proc.poll() is None:
            import signal
            os.killpg(proc.pid, signal.SIGTERM)
        stdout, stderr = proc.communicate()
        metadata.update(native_exit_code=proc.returncode, interrupted=True)
        save(record, metadata)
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


def verify(path, shape, byte_count, file_count):
    """Independent Python readers check every payload, outside the measured process."""
    expected = {"large.bin"} if shape == "single" else {
        f"file-{i:06}.bin" for i in range(file_count)
    }
    if shape == "empty":
        expected = set()
    seen = set()
    actual_bytes = 0
    opener = zipfile.ZipFile if path.suffix == ".zip" else tarfile.open
    with opener(path, "r") as archive:
        members = archive.infolist() if path.suffix == ".zip" else archive.getmembers()
        for member in members:
            is_dir = member.is_dir() if path.suffix == ".zip" else member.isdir()
            if is_dir:
                continue
            name = member.filename if path.suffix == ".zip" else member.name
            leaf = Path(name).name
            if leaf not in expected or leaf in seen:
                raise AssertionError(f"unexpected or repeated member {name}")
            seen.add(leaf)
            stream = archive.open(member) if path.suffix == ".zip" else archive.extractfile(member)
            size = 0
            with stream:
                while block := stream.read(1024 * 1024):
                    if block.strip(b"\0"):
                        raise AssertionError(f"payload differs from generated zero bytes: {name}")
                    size += len(block)
            expected_size = byte_count if shape == "single" else 4096
            if size != expected_size:
                raise AssertionError(f"wrong payload size for {name}: {size}")
            actual_bytes += size
    if seen != expected or actual_bytes != byte_count:
        raise AssertionError("archive member inventory or total bytes differ")
    return {"files": len(seen), "payload_bytes": actual_bytes, "all_payloads_checked": True}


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
    required = 2 * (sum(single_sizes) + sum(counts) * 4096) * (args.repeats + 1)
    if shutil.disk_usage(scratch).free < required:
        parser.error(f"need at least {required} free bytes in TMPDIR")
    run = Path(tempfile.mkdtemp(prefix="creation-memory-", dir=scratch))
    print(f"ARTIFACTS {run}", flush=True)
    report = {
        "schema": 1, "run_directory": str(run), "quick": args.quick,
        "repeats": args.repeats, "host": platform.platform(),
        "uname": list(platform.uname()), "load_before": os.getloadavg(),
        "profile": "release (Cargo default features)", "measurement": "macOS /usr/bin/time -l max RSS in bytes",
        "input": "zero-filled sparse source files; ZIP normal/default Deflate; TAR uncompressed",
        "cache_policy": "no cache flush; sequential runs; record each sample, no aggregate threshold",
        "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "git_status": subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True),
        "recipe_argv": sys.argv, "controls": [], "cases": [], "complete": False,
        "source_sha256": {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in
                          ["Cargo.toml", "Cargo.lock", "examples/create_archive.rs", "scripts/measure-creation-memory.py"]},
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
    binary = artifact["executable"]
    report.update(build=build, binary=binary, binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest())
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
                    (source / f"file-{index:06}.bin").write_bytes(bytes(4096))
                total, count = amount * 4096, amount
            inputs.append((shape, source, total, count))
    for shape, source, total, count in [("empty", run, 0, 0), *inputs]:
        for fmt in ["zip", "tar"]:
            for repeat in range(args.repeats):
                name = f"{shape}-{fmt}-{total}-{repeat}"
                output = run / f"{name}.{fmt}"
                stdout, result = measured(
                    [binary, "--memory-case", fmt, shape, str(source), str(output)],
                    run / f"{name}.json",
                )
                progress = re.fullmatch(r"processed_bytes=(\d+) callback_count=(\d+)\n", stdout)
                if not progress or int(progress[1]) != total or (total and not int(progress[2])):
                    raise AssertionError(f"unexpected progress result: {stdout!r}")
                result.update(shape=shape, format=fmt, input_bytes=total, input_files=count,
                              repeat=repeat, callback_count=int(progress[2]), output=str(output))
                result["verification"] = verify(output, shape, total, count)
                report["cases"].append(result)
                save(run / "report.json", report)
                print(f"VERIFIED {name}: peak_rss_bytes={result['peak_rss_bytes']}", flush=True)
    report.update(complete=True, load_after=os.getloadavg())
    save(run / "report.json", report)
    print(f"COMPLETE {run / 'report.json'}", flush=True)


if __name__ == "__main__":
    main()
