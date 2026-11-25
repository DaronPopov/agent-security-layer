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
batch_cgroup_available "$parent"
# shellcheck disable=SC2016 # Expanded by the protected worker shell.
batch_cgroup_run "$parent" 33554432 /bin/bash -euc '
    read -r membership < /proc/self/cgroup
    group=/sys/fs/cgroup${membership#0::}
    test "$(cat "$group/memory.max")" = 33554432
    test "$(cat "$group/memory.swap.max")" = 0
    if (printf "max\n" > "$group/memory.max"); then exit 93; fi
    if (printf "%s\n" "$$" > "$1/supervisor/cgroup.procs"); then exit 94; fi
    test "$(cat "$group/memory.max")" = 33554432
    read -r after < /proc/self/cgroup
    test "$after" = "$membership"
' _ "$parent" 2>/dev/null
status=0
batch_cgroup_run "$parent" 33554432 /bin/bash -euc 'printf -v held "%*s" 100663296 x' 2>/dev/null || status=$?
[[ $status == 75 ]]
[[ -z $(find "$parent" -mindepth 1 -maxdepth 1 -type d -name 'asl.*' -print -quit) ]]
printf '%s\n' 'Delegated cap, denied worker writes, cgroup OOM and cleanup passed.'
