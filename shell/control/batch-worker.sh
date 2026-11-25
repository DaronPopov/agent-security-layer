#!/bin/bash
# This helper runs inside the provisioned container.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
worker=$1 memory=$2 job=$3
[[ $worker == /* && -x $worker && $memory =~ ^[0-9]{1,4}m$ ]] || exit 64
# shellcheck source=shell/control/batch-args.sh
source "${BASH_SOURCE[0]%/*}/batch-args.sh"
batch_arguments "$job"
bytes=$(( ${memory%m} * 1048576 ))
if [[ ${ASL_BATCH_CGROUP_MODE-} == 1 ]]; then
    # shellcheck source=shell/control/batch-cgroup.sh
    source "${BASH_SOURCE[0]%/*}/batch-cgroup.sh"
    parent=${ASL_BATCH_CGROUP_ROOT-/sys/fs/cgroup}
    batch_cgroup_available "$parent" || exit 69
    batch_cgroup_run "$parent" "$bytes" "$worker" "${args[@]}"
    exit
fi
exec /usr/bin/timeout -k 1 5 /usr/bin/prlimit --as="$bytes:$bytes" -- "$worker" "${args[@]}"
