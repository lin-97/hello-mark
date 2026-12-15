"""Release-build GPUI startup, opening latency and process tree RSS measurements."""
import argparse
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def memory(pid):
    if os.name == "nt":
        command = [
            "powershell.exe", "-NoProfile", "-Command",
            "Get-CimInstance Win32_Process | ForEach-Object "
            "{ Write-Output \"$($_.ProcessId) $($_.ParentProcessId) $([long]($_.WorkingSetSize / 1024))\" }",
        ]
    else:
        command = ["ps", "-axo", "pid=,ppid=,rss="]
    rows = subprocess.check_output(command, text=True).splitlines()
    tree = {}
    for line in rows:
        child, parent, rss = map(int, line.split())
        tree.setdefault(parent, []).append((child, rss))
    selected = {pid}
    todo = [pid]
    while todo:
        for child, _ in tree.get(todo.pop(), []):
            if child not in selected:
                selected.add(child)
                todo.append(child)
    values = [rss for group in tree.values() for child, rss in group if child in selected]
    return {"processes": len(values), "rss_mib": round(sum(values) / 1024, 2)}


def measure(binary, mode):
    result = {}
    with tempfile.TemporaryDirectory(prefix="hellomark-perf-") as tmp:
        env = dict(os.environ, HELLOMARK_FIXTURES=str(ROOT / "target/fixtures"),
                   HELLOMARK_VERIFY_DRAFTS=tmp, HELLOMARK_TIMED=mode)
        start = time.perf_counter_ns()
        with subprocess.Popen([binary], env=env, text=True, stdout=subprocess.PIPE,
                              stdin=subprocess.PIPE, encoding="utf-8") as app:
            for line in app.stdout:
                fields = line.strip().split(",")
                if fields[0] == "ready":
                    result["startup_ms"] = round((time.perf_counter_ns() - start) / 1e6, 3)
                    result["version"] = fields[1]
                elif fields[0] == "rss":
                    result[fields[1]] = memory(app.pid)
                    print("ok", file=app.stdin, flush=True)
                elif fields[0] == "us":
                    result[fields[1] + "_ms"] = int(fields[2]) / 1000
                elif fields[0] == "opening_pass":
                    break
            else:
                raise RuntimeError("No completion marker from the verify build")
            if app.wait() != 0:
                raise RuntimeError("Native verification failed")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rounds", type=int, default=10)
    parser.add_argument("--memory", action="store_true", help="add a 30-second idle sample")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--binary", type=Path, help="use a prebuilt verification executable")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("Provide at least one timing round")
    if args.binary is None:
        subprocess.run(["cargo", "build", "--release", "--locked", "--features", "verify"],
                       cwd=ROOT, check=True)
        args.binary = ROOT / "target/release" / (
            "hellomark-preview.exe" if os.name == "nt" else "hellomark-preview")
    subprocess.run([sys.executable, ROOT / "scripts/fixtures.py"], check=True)
    results = {"system": platform.platform(), "machine": platform.machine(), "samples": []}
    for i in range(args.rounds):
        sample = measure(args.binary.resolve(), "opening")
        results["samples"].append(sample)
        print(i + 1, sample, flush=True)
    for key in results["samples"][0]:
        if key.endswith("_ms"):
            values = [r[key] for r in results["samples"]]
            results[key] = {"median": round(statistics.median(values), 3), "max": max(values)}
            print(key, results[key], flush=True)
    if args.memory:
        results["memory_run"] = measure(args.binary.resolve(), "memory")
        print(results["memory_run"])
    args.output.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
