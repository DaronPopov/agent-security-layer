#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
if [[ ${1-} != --scope ]]; then
    exec systemd-run --user --scope --quiet --property=Delegate=memory /bin/bash "$0" --scope
fi
# shellcheck source=shell/control/batch-cgroup.sh
source "$root/shell/control/batch-cgroup.sh"
read -r membership < /proc/self/cgroup
parent=/sys/fs/cgroup${membership#0::}
[[ $parent == /sys/fs/cgroup/*/run-*.scope ]]
mkdir "$parent/supervisor"
printf '%s\n' "$$" > "$parent/supervisor/cgroup.procs"
printf '+memory\n' > "$parent/cgroup.subtree_control"
printf '134217728\n' > "$parent/memory.max"
printf '0\n' > "$parent/memory.swap.max"
batch=$root/target/container-batch/debug/asl-batch
status=0
ASL_BATCH_CGROUP_MODE=1 ASL_BATCH_CGROUP_ROOT=$parent "$batch" inside 4 32 \
    '["authority","observe"]' >/dev/null 2>/dev/null || status=$?
[[ $status == 69 ]]
read -r uuid < /proc/sys/kernel/random/uuid
id=asl-$uuid-1
leaf=$parent/$id

status=0
(
    # Deliver the signal after creation, before the helper records ownership.
    mkdir() {
        command mkdir "$@"
        kill -TERM "$BASHPID"
    }
    batch_cgroup_run "$parent" 33554432 "$id" /bin/false
) || status=$?
[[ $status == 143 && ! -e $leaf ]]

status=0
(
    # shellcheck disable=SC2329 # Invoked by the sourced helper.
    printf() {
        # shellcheck disable=SC2059 # Preserve the helper call in this fixture.
        builtin printf "$@"
        if [[ ${2-} == 33554432 ]]; then kill -TERM "$BASHPID"; fi
    }
    batch_cgroup_run "$parent" 33554432 "$id" /bin/false
) || status=$?
[[ $status == 143 && ! -e $leaf ]]

(
    # Cleanup ignores further signals after it assumes responsibility.
    # shellcheck disable=SC2329 # Invoked by the sourced cleanup trap.
    rmdir() {
        kill -TERM "$BASHPID"
        command rmdir "$@"
    }
    batch_cgroup_run "$parent" 33554432 "$id" /bin/true
)
[[ ! -e $leaf ]]


status=0
(
    mkdir() {
        command mkdir "$@"
        kill -KILL "$BASHPID"
    }
    batch_cgroup_run "$parent" 33554432 "$id" /bin/false
) 2>/dev/null || status=$?
[[ $status == 137 && -d $leaf ]]
grep -Fxq 'populated 0' "$leaf/cgroup.events"
rmdir "$leaf"

mkdir "$leaf"
status=0
(batch_cgroup_run "$parent" 33554432 "$id" /bin/false) 2>/dev/null || status=$?
[[ $status == 76 && -d $leaf ]]
rmdir "$leaf"

status=0
(
    # shellcheck disable=SC2329 # Invoked by the sourced cleanup trap.
    rmdir() { return 1; }
    batch_cgroup_run "$parent" 33554432 "$id" /bin/false
) 2>/dev/null || status=$?
[[ $status == 76 && -d $leaf ]]
grep -Fxq 'populated 0' "$leaf/cgroup.events"
rmdir "$leaf"

coproc WRAPPER {
    batch_cgroup_run "$parent" 33554432 "$id" /bin/bash -c 'printf "ready\n"; exec sleep 20'
}
pid=$WRAPPER_PID
IFS= read -r -t 4 -u "${WRAPPER[0]}" ready
[[ $ready == ready ]]
kill -KILL "$pid"
status=0
wait "$pid" 2>/dev/null || status=$?
[[ $status == 137 && -d $leaf ]]
grep -Fxq 'populated 1' "$leaf/cgroup.events"
printf '1\n' > "$leaf/cgroup.kill"
for ((attempt=0;attempt<20;attempt++)); do
    if grep -Fxq 'populated 0' "$leaf/cgroup.events"; then break; fi
    sleep .05
done
grep -Fxq 'populated 0' "$leaf/cgroup.events"
rmdir "$leaf"
[[ ! -e $leaf ]]
printf '%s\n' 'Cgroup acquisition barriers, collision, unresolved cleanup and exact SIGKILL recovery passed.'
