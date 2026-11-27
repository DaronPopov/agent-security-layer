"""Summarize matched coexistence lanes and evaluate the preregistered rules."""

import argparse
import json
from pathlib import Path
from statistics import median

from run import LANES, REPEATS
from workload import POLICY, percentile


def records(path):
    with path.open() as stream:
        identity = json.loads(next(stream))
        rows = [json.loads(line) for line in stream]
    return identity, rows


def delta(row, path, field):
    return row["after"][path][field] - row["before"][path][field]


def stalls(row, resource):
    def total(where):
        some = row[where]["pressure"][resource].splitlines()[0]
        fields = dict(field.split("=") for field in some.split()[1:])
        return int(fields["total"])

    return total("after") - total("before")


def workload_metrics(rows):
    return {
        "median_actions_per_sec": median(r["count"] * 1e9 / r["elapsed_ns"] for r in rows),
        "median_latency_ms": median(r["median_ns"] for r in rows) / 1e6,
        "p95_latency_ms": median(r["p95_ns"] for r in rows) / 1e6,
        "p99_latency_ms": median(r["p99_ns"] for r in rows) / 1e6,
        "miss_rate": median(r["deadline_misses"] / r["count"] for r in rows),
        "actions": sum(r["count"] for r in rows),
        "deadline_misses": sum(r["deadline_misses"] for r in rows),
        "cpu_usage_usec": sum(delta(r, "cpu", "usage_usec") for r in rows),
        "cpu_throttled_usec": sum(delta(r, "cpu", "throttled_usec") for r in rows),
        "memory_psi_some_usec": sum(stalls(r, "memory") for r in rows),
        "cpu_psi_some_usec": sum(stalls(r, "cpu") for r in rows),
        "memory_peak_bytes": max(r["after"]["memory_peak"] for r in rows),
        "memory_current_max_sample_bytes": max(r["after"]["memory_current"] for r in rows),
        "faults_and_switches": {
            name: sum(r["after"][name] - r["before"][name] for r in rows)
            for name in ("minor_faults", "major_faults", "voluntary_switches", "involuntary_switches")
        },
    }


def accept(metrics, baseline, mode):
    fraction = metrics["median_actions_per_sec"] / baseline["median_actions_per_sec"]
    limit = max(2 * baseline["p99_latency_ms"], baseline["p99_latency_ms"] + 3)
    misses = metrics["miss_rate"] - baseline["miss_rate"]
    return {
        "throughput_fraction": fraction, "p99_ceiling_ms": limit, "miss_rate_increase": misses,
        "passed": (fraction >= POLICY[mode]["throughput_fraction"]
                   and metrics["p99_latency_ms"] <= limit and misses <= 0.02),
    }


def asl_metrics(rows):
    actions = [action for row in rows for action in row["actions"] if "elapsed_ns" in action]
    if not actions:
        return {}
    times = sorted(action["elapsed_ns"] / 1e6 for action in actions)
    good = sum(action["completed"] for action in actions)
    return {
        "invocations": len(actions), "good_jobs": good,
        "jobs_per_second_while_invoking": good * 1e3 / sum(times),
        "median_ms": median(times), "p95_ms": percentile(times, 0.95),
        "p99_ms": percentile(times, 0.99), "max_ms": times[-1],
        "max_cgroup_bytes": max(int(row["asl"]["after"]["memory.peak"]) for row in rows),
    }


def by_lane(rows, lanes):
    grouped = {}
    for lane in lanes:
        group = [row for row in rows if row["lane"] == lane]
        if sorted(row["repeat"] for row in group) != list(range(REPEATS)):
            raise ValueError(f"incomplete measurements for {lane}")
        grouped[lane] = group
    return grouped


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("coexistence", type=Path)
    parser.add_argument("asl_only", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    identity, rows = records(args.coexistence)
    standalone_identity, standalone = records(args.asl_only)
    if identity["image"] != standalone_identity["image"] or identity["policy"] != POLICY:
        raise ValueError("incompatible measurements or policy")
    lanes = by_lane(rows, LANES)
    standalone_lanes = by_lane(standalone, ("sequential", "2", "4", "8", "mixed"))
    protected = {
        lane: {mode: workload_metrics([row["protected"][mode] for row in group]) for mode in POLICY}
        for lane, group in lanes.items()
    }
    for lane in LANES:
        for mode in POLICY:
            measurements = protected[lane][mode]
            measurements["acceptance"] = accept(measurements, protected["baseline"][mode], mode)
    output = {
        "protected": protected,
        "asl_with_protected": {lane: asl_metrics(group) for lane, group in lanes.items()},
        "asl_standalone": {lane: asl_metrics(group) for lane, group in standalone_lanes.items()},
    }
    with args.output.open("x") as stream:
        json.dump(output, stream, indent=2)
        stream.write("\n")


if __name__ == "__main__":
    main()
