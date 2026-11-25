#!/bin/bash
# This helper runs inside the provisioned container.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
worker=$1 memory=$2 job=$3 identity=${4-asl-00000000-0000-0000-0000-000000000000-1}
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
    [[ $# == 4 ]] || exit 64
    exec /bin/bash -euc 'source "$1"; shift; batch_cgroup_run "$@"' _ \
        "${BASH_SOURCE[0]%/*}/batch-cgroup.sh" "$parent" "$bytes" "$identity" "$worker" "${args[@]}"
fi
exec /usr/bin/timeout -k 1 5 /usr/bin/prlimit --as="$bytes:$bytes" -- "$worker" "${args[@]}"
