"""Drive only the retained stock image and explicitly named fault fixtures."""

import json
from pathlib import Path
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
JOB = '["condition","evaluate","6.8","6.8.12"]'
BAD = '["condition","evaluate"]'
LABEL = "org.asl.pass19.owner"
ID = re.compile(r"[a-f0-9]{64}")
LAUNCH = """
set -euo pipefail
source container/runtime.sh
asl_container_flags 8388608
owner=$1 name=$2 image=$3
shift 3
exec docker run "${docker_flags[@]}" --detach --label "$owner" --name "$name" "$@" \
    --entrypoint /bin/sleep "$image" 120
"""
SERIAL = """
set -euo pipefail
for job; do
    /bin/bash shell/control/batch-worker.sh /opt/asl/target/release/asl-control 32m "$job"
done
"""
CANCEL = """
set -euo pipefail
./shell/asl.sh batch 2 32 "$@" &
child=$!
sleep .04
kill -TERM "$child"
status=0
wait "$child" || status=$?
exit "$status"
"""


def call(argv, timeout=15):
    return subprocess.run(argv, cwd=ROOT, timeout=timeout, capture_output=True, text=True)


def checked(argv):
    result = call(argv)
    if result.returncode:
        raise RuntimeError(f"{argv[0]} failed: {result.stderr}")
    return result.stdout.strip()


def locate(container):
    pid = checked(["docker", "inspect", "--format", "{{.State.Pid}}", container])
    membership = Path(f"/proc/{pid}/cgroup").read_text().strip()
    if not membership.startswith("0::/"):
        raise RuntimeError("unified ASL cgroup unavailable")
    return Path("/sys/fs/cgroup") / membership[4:]


def snapshot(group):
    keys = ("memory.current", "memory.max", "memory.peak", "memory.swap.max",
            "pids.max", "pids.current", "cpu.max", "cpu.stat", "memory.events.local")
    return {key: (group / key).read_text().strip() for key in keys}


def verified_image():
    retained = json.loads((ROOT / "docs/pass-18/production-identity.json").read_text())
    expected = retained["solves"][0]["canonical"]["config"]
    actual = checked(["docker", "image", "inspect", "--format", "{{.Id}}", expected])
    if actual != expected:
        raise RuntimeError("production image identity mismatch")
    return actual


def launch(image, invocation, name, matching_label=False):
    labels = ["--label", f"org.asl.worker={name}"] if matching_label else []
    container = checked(["bash", "-c", LAUNCH, "_", f"{LABEL}={invocation}", name, image, *labels])
    if not ID.fullmatch(container):
        raise RuntimeError(f"unresolved launch identity for {name}")
    return container


def remove(container, invocation):
    identity = checked(["docker", "inspect", "--format",
                        '{{.Id}} {{index .Config.Labels "' + LABEL + '"}}', container])
    if identity != f"{container} {invocation}":
        raise RuntimeError(f"unresolved cleanup for {container}")
    checked(["docker", "rm", "-f", container])
    result = call(["docker", "inspect", "--type", "container", "--format", "{{.Id}}", container])
    absent = {f"Error: No such container: {container}", f"Error response from daemon: No such container: {container}"}
    if result.returncode != 1 or result.stdout.strip() or result.stderr.strip() not in absent:
        raise RuntimeError(f"unresolved post-removal identity for {container}")


def collision(image, invocation, matching_label):
    name = f"asl-{invocation}-{2 if matching_label else 1}"
    protected = launch(image, "protected-" + invocation, name, matching_label)
    try:
        result = call(["bash", "container/batch-worker.sh", image, "32m", JOB, name])
        if result.returncode != 76 or result.stdout:
            raise RuntimeError(f"identity collision did not refuse: {result}")
        owner = checked(["docker", "inspect", "--format",
                         '{{.Id}} {{.State.Running}} {{index .Config.Labels "' + LABEL + '"}}', name])
        if owner != f"{protected} true protected-{invocation}":
            raise RuntimeError("independent container identity changed")
        return {"status": 76, "protected_container": protected, "running_after": True,
                "matching_worker_label": matching_label}
    finally:
        remove(protected, "protected-" + invocation)


def activity(lane, container, image, invocation, end_ns):
    if lane in ("baseline", "idle", "recovery"):
        return []
    if lane == "oom":
        result = call(["bash", "docs/pass-18/cgroup-sibling.sh"])
        if result.returncode or "oom_worker_exit=75" not in result.stdout:
            raise RuntimeError(f"host-scope OOM control failed: {result}")
        return [{"host_scope": result.stdout}]
    if lane == "collision":
        return [collision(image, invocation, match) for match in (False, True)]
    outcomes = []
    prefix = ["docker", "exec", container]
    while time.monotonic_ns() < end_ns - 300_000_000:
        jobs = [JOB] * 12
        expected, count = 0, len(jobs)
        if lane == "sequential":
            cmd = ["/bin/bash", "-c", SERIAL, "_", *jobs]
        elif lane == "cancel":
            cmd = ["/bin/bash", "-c", CANCEL, "_", *([JOB] * 64)]
            expected, count = 143, 0
        else:
            slots = lane if lane != "mixed" else "4"
            if lane == "mixed":
                jobs[1] = BAD
                expected, count = 1, len(jobs) - 1
            cmd = ["./shell/asl.sh", "batch", slots, "32", *jobs]
        before = time.monotonic_ns()
        result = call([*prefix, *cmd])
        elapsed = time.monotonic_ns() - before
        rows = [json.loads(line) for line in result.stdout.splitlines()]
        if (result.returncode != expected or len(rows) != count
                or any(row.get("outcome") != "matched" or row.get("command") != "condition evaluate" for row in rows)):
            raise RuntimeError(f"{lane}: invalid ASL response: {result}")
        outcomes.append({"status": result.returncode, "completed": count, "elapsed_ns": elapsed})
    if not outcomes:
        raise RuntimeError(f"{lane}: no invocation entered the measurement window")
    return outcomes
