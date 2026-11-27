"""A protected workload process owned by its own disposable systemd scope."""

import json
import math
import os
from pathlib import Path
import resource
import sys
import time

MIB = 1024 * 1024
POLICY = {
    "cpu": {"deadline_ms": 25, "throughput_fraction": 0.75},
    "resident": {"deadline_ms": 25, "throughput_fraction": 0.75},
    "numerical": {"deadline_ms": 25, "throughput_fraction": 0.75},
    "state": {"deadline_ms": 25, "throughput_fraction": 0.75},
    "allocation": {"deadline_ms": 25, "throughput_fraction": 0.75},
}
CAPS = {"memory.max": "100663296", "memory.swap.max": "0",
        "cpu.max": "100000 100000", "pids.max": "16"}


def scalar_fields(text):
    return {name: int(value) for name, value in (line.split() for line in text.splitlines())}


def observe(group):
    counts = resource.getrusage(resource.RUSAGE_SELF)
    return {
        "caps": {key: (group / key).read_text().strip() for key in CAPS},
        "cpu": scalar_fields((group / "cpu.stat").read_text()),
        "memory_events": scalar_fields((group / "memory.events.local").read_text()),
        "pressure": {key: (group / f"{key}.pressure").read_text() for key in ("cpu", "memory")},
        "memory_current": int((group / "memory.current").read_text()),
        "memory_peak": int((group / "memory.peak").read_text()),
        "minor_faults": counts.ru_minflt, "major_faults": counts.ru_majflt,
        "voluntary_switches": counts.ru_nvcsw, "involuntary_switches": counts.ru_nivcsw,
    }


def percentile(ordered, proportion):
    return ordered[math.ceil(len(ordered) * proportion) - 1]


def compute_cpu(index):
    start = index % 1024
    stop = start + 8192
    result = sum(i * i for i in range(start, stop))
    return result, ((stop-1)*stop*(2*stop-1) - (start-1)*start*(2*start-1)) // 6


def compute_numerical(index):
    scale = 2.0 ** (index % 17 - 8)
    result = math.fsum((j / 2) * scale for j in range(8192))
    return result, scale * (8191 * 8192 / 4)


def resident_operation():
    memory = bytearray(24 * MIB)
    memory[::4096] = bytes([1]) * (len(memory) // 4096)
    pages = len(memory) // 4096

    def step(index):
        value = index % 251
        # The buffer remains resident between trials. Two passes touch every page.
        memory[::4096] = bytes([value]) * pages
        return sum(memory[::4096]), pages * value

    return step


def state_operation():
    state = {}

    def request(index):
        for request_id in range(index * 32, index * 32 + 32):
            key, delta = request_id % 31, (request_id % 31) + 1
            state[key] = state.get(key, 0) + delta
            expected = (request_id // 31 + 1) * (key + 1)
            if state[key] != expected:
                return state[key], expected
        return state[key], expected

    return request


def allocate(index):
    value = index % 251
    total = 0
    for _ in range(4):
        block = bytearray([value]) * (512 * 1024)
        total += sum(block[::256])
    return total, value * 8192


def identity():
    stat = Path("/proc/self/stat").read_text().rsplit(")", 1)[1].split()
    return [os.getpid(), int(stat[19])]


def worker(name, unit):
    scope = Path("/sys/fs/cgroup") / Path("/proc/self/cgroup").read_text().strip().removeprefix("0::/")
    if scope.name != unit or not unit.startswith("asl19-protected-"):
        raise RuntimeError(f"unexpected protected scope {scope}")
    operations = {"cpu": compute_cpu, "resident": resident_operation,
                  "numerical": compute_numerical, "state": state_operation, "allocation": allocate}
    step = operations[name]() if name in ("resident", "state") else operations[name]
    index = 0
    initial = observe(scope)
    if initial["caps"] != CAPS:
        raise RuntimeError(f"unexpected ceilings {initial['caps']}")
    ident = identity()
    print(json.dumps({"pid_start": ident, "scope": str(scope), "observation": initial}), flush=True)
    for line in sys.stdin:
        start, duration = json.loads(line)
        before = observe(scope)
        sleep = (start - time.monotonic_ns()) / 1e9
        if sleep > 0:
            time.sleep(sleep)
        begin = time.monotonic_ns()
        end = start + duration
        latencies = []
        deadline = POLICY[name]["deadline_ms"] * 1_000_000
        while time.monotonic_ns() < end:
            tick = time.monotonic_ns()
            actual, expected = step(index)
            if actual != expected:
                raise RuntimeError(f"oracle mismatch in {name} at {index}: {actual} != {expected}")
            latencies.append(time.monotonic_ns() - tick)
            index += 1
        elapsed = time.monotonic_ns() - begin
        latencies.sort()
        after = observe(scope)
        if before["caps"] != CAPS or after["caps"] != CAPS or ident != identity():
            raise RuntimeError("protected identity or limits changed")
        print(json.dumps({
            "pid_start": ident, "range": [index-len(latencies), index],
            "elapsed_ns": elapsed, "count": len(latencies),
            "median_ns": percentile(latencies, 0.50), "p95_ns": percentile(latencies, 0.95),
            "p99_ns": percentile(latencies, 0.99),
            "deadline_misses": sum(sample > deadline for sample in latencies),
            "before": before, "after": after,
        }), flush=True)


if __name__ == "__main__":
    worker(*sys.argv[1:])
