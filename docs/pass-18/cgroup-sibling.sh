#!/bin/bash
# Host-only test in a disposable user scope.
set -euo pipefail
root=$(realpath -- "${BASH_SOURCE[0]%/*}/../..")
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
read -r uuid < /proc/sys/kernel/random/uuid
first=asl-$uuid-1 second=asl-$uuid-2
leaf=$parent/$first
printf 'parent_before\n'
cat "$parent/memory.events.local"
(batch_cgroup_run "$parent" 33554432 "$first" /bin/sleep 3) &
worker=$!
# Let the owner finish its bounded path even if an assertion fails.
trap 'wait "$worker" || :' EXIT
for ((attempt=0; attempt<100; attempt++)); do
    if grep -qsFx 'populated 1' "$leaf/cgroup.events"; then break; fi
    sleep .01
done
grep -Fx 'populated 1' "$leaf/cgroup.events"
printf 'sibling_pids='
cat "$leaf/cgroup.procs"
status=0
(batch_cgroup_run "$parent" 33554432 "$second" /bin/bash -euc 'printf -v held "%*s" 100663296 x') || status=$?
printf 'oom_worker_exit=%s\n' "$status"
[[ $status == 75 && ! -e $parent/$second ]]
grep -Fx 'populated 1' "$leaf/cgroup.events"
printf 'sibling_local_events\n'
cat "$leaf/memory.events.local"
wait "$worker"
trap - EXIT
[[ ! -e $leaf ]]
printf 'sibling_exit=0\nowned_leaves_remaining=0\nparent_after\n'
cat "$parent/memory.events.local"
