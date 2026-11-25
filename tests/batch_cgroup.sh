#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
# Run only in a new operator-delegated scope. Leave the user's other cgroups alone.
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
if batch_cgroup_available "$parent"; then exit 90; fi
printf '134217728\n' > "$parent/memory.max"
batch_cgroup_available "$parent"
run_cgroup() (
    local root=$1 limit=$2
    shift 2
    local uuid
    read -r uuid < /proc/sys/kernel/random/uuid
    batch_cgroup_run "$root" "$limit" "asl-$uuid-1" "$@"
)
# shellcheck disable=SC2016 # Expanded by the protected worker shell.
run_cgroup "$parent" 33554432 /bin/bash -euc '
    read -r membership < /proc/self/cgroup
    group=/sys/fs/cgroup${membership#0::}
    test "$(cat "$group/memory.max")" = 33554432
    test "$(cat "$group/memory.swap.max")" = 0
    if (printf "max\n" > "$group/memory.max"); then exit 93; fi
    if (printf "%s\n" "$$" > "$1/supervisor/cgroup.procs"); then exit 94; fi
    test "$(cat "$group/memory.max")" = 33554432
    read -r after < /proc/self/cgroup
    test "$after" = "$membership"
    for fd in /proc/"$$"/fd/*; do
        target=$(readlink "$fd") || continue
        [[ $target != /sys/fs/cgroup/* ]]
    done
    printf "Worker memory.peak=%s\n" "$(cat "$group/memory.peak")"
' _ "$parent" 2>/dev/null
status=0
run_cgroup "$parent" 33554432 /bin/bash -euc 'printf -v held "%*s" 100663296 x' 2>/dev/null || status=$?
[[ $status == 75 ]]
status=0
run_cgroup "$parent" 33554432 /bin/bash -euc 'kill -KILL "$$"' 2>/dev/null || status=$?
[[ $status == 137 ]]
status=0
run_cgroup "$parent" 33554432 /bin/bash -euc 'sleep 20' 2>/dev/null || status=$?
[[ $status == 124 ]]
status=0
run_cgroup "$parent" invalid /bin/echo "unexpected dispatch" 2>/dev/null || status=$?
[[ $status == 74 ]]
status=0
run_cgroup "$parent/missing" 33554432 /bin/echo "unexpected dispatch" 2>/dev/null || status=$?
[[ $status == 74 ]]
run_cgroup "$parent" 33554432 /bin/bash -c 'sleep 20 & exit 0' 2>/dev/null
[[ -z $(find "$parent" -mindepth 1 -maxdepth 1 -type d -name 'asl-*' -print -quit) ]]
printf 'Parent memory.max=%s memory.peak=%s\n' "$(cat "$parent/memory.max")" "$(cat "$parent/memory.peak")"
ancestor=$parent
while [[ $ancestor != /sys/fs/cgroup ]]; do
    if [[ -r $ancestor/memory.max ]]; then
        printf 'Ancestor %s memory.max=%s\n' "${ancestor##*/}" "$(< "$ancestor/memory.max")"
    fi
    ancestor=${ancestor%/*}
done
awk '$1=="oom" || $1=="oom_kill" {print "Parent event", $0}' "$parent/memory.events"
printf '%s\n' 'Delegated cap, denied worker writes, cgroup OOM and cleanup passed.'
