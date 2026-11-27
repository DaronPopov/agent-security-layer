"""Run fixed protected workloads and isolated ASL lanes without host policy changes."""

import argparse
from contextlib import ExitStack
import json
from pathlib import Path
import select
import subprocess
import sys
import time
import uuid

import asl
from workload import CAPS, POLICY

DURATION_NS = 4_000_000_000
REPEATS = 3
LANES = ("baseline", "idle", "sequential", "2", "4", "8", "mixed", "oom", "cancel", "collision", "recovery")
DOCKER_LANES = ("idle", "sequential", "2", "4", "8", "mixed", "cancel")


def read_result(process):
    if not select.select([process.stdout], [], [], 20)[0]:
        raise TimeoutError(f"protected process {process.pid} is unresponsive")
    line = process.stdout.readline()
    if not line:
        raise RuntimeError(f"protected owner exited: {process.pid}")
    return json.loads(line)


def close_process(process):
    process.stdin.close()
    try:
        status = process.wait(timeout=10)
    except subprocess.TimeoutExpired:
        process.terminate()
        process.wait(timeout=5)
        raise
    finally:
        process.stdout.close()
    if status != 0:
        raise RuntimeError(f"protected owner process exited with {status}")


def protected(name, key, owners):
    unit = f"asl19-protected-{key}-{name}.scope"
    worker = Path(__file__).with_name("workload.py")
    proc = subprocess.Popen([
        "systemd-run", "--user", "--scope", "--quiet", f"--unit={unit}",
        "--property=CPUQuota=100%", "--property=MemoryMax=96M",
        "--property=MemorySwapMax=0", "--property=TasksMax=16",
        sys.executable, "-B", str(worker), name, unit,
    ], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
    owners.callback(close_process, proc)
    return proc, read_result(proc)


def trial(lane, repeat, image, workers):
    invocation = str(uuid.uuid4())
    name = f"asl19-{invocation}"
    with ExitStack() as resources:
        container = None
        ownership = {}
        if lane in DOCKER_LANES:
            container = asl.launch(image, invocation, name)
            resources.callback(asl.remove, container, invocation)
            group = asl.locate(container)
            for _, initial in workers.values():
                other = Path(initial["scope"])
                if group == other or group in other.parents or other in group.parents:
                    raise RuntimeError("protected scope overlaps ASL scope")
            ownership = {"container": container, "scope": str(group), "before": asl.snapshot(group)}
            expected = {"memory.max": "536870912", "memory.swap.max": "0",
                        "cpu.max": "200000 100000", "pids.max": "128"}
            if any(ownership["before"][key] != value for key, value in expected.items()):
                raise RuntimeError("stock ASL aggregate ceiling mismatch")
        start = time.monotonic_ns() + 150_000_000
        for process, _ in workers.values():
            process.stdin.write(json.dumps([start, DURATION_NS]) + "\n")
            process.stdin.flush()
        time.sleep(max(0, (start-time.monotonic_ns()) / 1e9))
        actions = asl.activity(lane, container, image, invocation, start+DURATION_NS)
        end = time.monotonic_ns()
        if lane not in ("baseline", "idle", "recovery") and end > start+DURATION_NS:
            raise RuntimeError(f"{lane} activity exceeded the protected measurement window")
        results = {}
        for mode, (process, initial) in workers.items():
            data = read_result(process)
            if data["pid_start"] != initial["pid_start"] or data["count"] <= 0:
                raise RuntimeError(f"protected identity or progress lost in {mode}")
            for position in ("before", "after"):
                point = data[position]
                if point["caps"] != CAPS or any(point["memory_events"][key] for key in ("oom", "oom_kill")):
                    raise RuntimeError(f"protected resource violation in {mode}")
            results[mode] = data
        if container:
            ownership["after"] = asl.snapshot(group)
            if any(ownership["after"][key] != ownership["before"][key]
                   for key in (*expected, "pids.current")):
                raise RuntimeError("stock ASL aggregate ceiling or process count changed")
    if container and group.exists():
        raise RuntimeError(f"stock ASL cgroup teardown remains unresolved: {group}")
    return {"lane": lane, "repeat": repeat, "invocation": invocation, "asl": ownership,
            "action_interval_ns": end-start, "actions": actions, "protected": results}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("--control-only", action="store_true", help="exercise worker and oracle plumbing only")
    parser.add_argument("--asl-only", action="store_true", help="repeat stock execution without protected processes")
    args = parser.parse_args()
    if args.control_only and args.asl_only:
        parser.error("select one control lane")
    image = asl.verified_image()
    key = uuid.uuid4().hex
    applicable = ("baseline",) if args.control_only else LANES
    if args.asl_only:
        applicable = ("sequential", "2", "4", "8", "mixed")
    repeats = 1 if args.control_only else REPEATS
    with args.output.open("x") as output, ExitStack() as owners:
        workers = {} if args.asl_only else {mode: protected(mode, key, owners) for mode in POLICY}
        output.write(json.dumps({"image": image, "workers": {k: v[1] for k, v in workers.items()},
                                 "policy": POLICY, "duration_ns": DURATION_NS}) + "\n")
        for repeat in range(repeats):
            for lane in applicable:
                result = trial(lane, repeat, image, workers)
                output.write(json.dumps(result, separators=(",", ":")) + "\n")
                output.flush()
                print(f"repeat {repeat + 1}: {lane}", flush=True)
    leftovers = [name for name, (_, initial) in workers.items() if Path(initial["scope"]).exists()]
    if leftovers:
        raise RuntimeError(f"protected scope teardown unresolved: {leftovers}")


if __name__ == "__main__":
    main()
