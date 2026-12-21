"""Time complete, checked Atlas replays on Linux or macOS. No downloads."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import signal
import subprocess
import sys
import tempfile
import time


def run(binary, cache, output, dataset):
    command = [binary, "benchmark", dataset, "--check-snapshot",
               "--data-dir", cache, "--out-dir", output]
    env = dict(os.environ, RAYON_NUM_THREADS="1")
    actions = [(os.POSIX_SPAWN_OPEN, 1, os.devnull, os.O_WRONLY, 0)]
    start = time.perf_counter_ns()
    pid = os.posix_spawn(binary, command, env, file_actions=actions)
    try:
        signal.alarm(300)
        _, status, usage = os.wait4(pid, 0)
    except BaseException:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
        raise
    finally:
        signal.alarm(0)
    elapsed = time.perf_counter_ns() - start
    if status:
        raise RuntimeError(f"{dataset} failed: {os.waitstatus_to_exitcode(status)}")
    # wait4 returns this child's high-water mark, not that of previous children.
    rss = usage.ru_maxrss * (1024 if sys.platform == "linux" else 1)
    return {"id": dataset, "wall_ns": elapsed, "peak_bytes": rss}


def timeout(*_):
    raise TimeoutError("Atlas replay exceeded 300 seconds")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/release/atlas")
    parser.add_argument("--cache", default="data")
    parser.add_argument("--cpu", required=True, help="Processor model")
    parser.add_argument("--ram-gib", type=int, required=True)
    args = parser.parse_args()
    if sys.platform not in ("darwin", "linux"):
        parser.error("wait4 units are defined here only for Linux and macOS")
    signal.signal(signal.SIGALRM, timeout)
    datasets = sorted(d["id"] for d in json.loads(Path("docs/rust-results.json").read_text()))
    record = {
        "date_utc": time.strftime("%Y-%m-%d", time.gmtime()),
        "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "binary_sha256": hashlib.sha256(Path(args.binary).read_bytes()).hexdigest(),
        "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
        "host": platform.platform(), "cpu": args.cpu, "ram_gib": args.ram_gib,
        "python": platform.python_version(), "rayon_threads": 1, "warmups": 1,
        "rounds": [],
    }
    with tempfile.TemporaryDirectory() as output:
        for dataset in datasets:
            run(args.binary, args.cache, output, dataset)
        for start in range(5):
            order = datasets[start:] + datasets[:start]
            record["rounds"].append([run(args.binary, args.cache, output, d) for d in order])
    # Only publish complete rounds. Any failed snapshot check aborts the run.
    print(json.dumps(record, indent=2))


if __name__ == "__main__":
    main()
