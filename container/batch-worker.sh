#!/bin/bash
# Host-side operator wrapper. The named container belongs to this invocation.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
root=$(realpath -- "$(dirname -- "${BASH_SOURCE[0]}")")
# shellcheck source=container/runtime.sh
source "$root/runtime.sh"
image=$1 memory=$2 job=$3
[[ $image =~ ^sha256:[a-f0-9]{64}$ && $memory =~ ^[0-9]{1,4}m$ && ${#job} -le 8192 ]] || exit 64
work=$(mktemp -d /tmp/asl-batch.XXXXXXXXXXXX)
name=${work##*/}
attempted=false
# shellcheck disable=SC2329 # Invoked by the EXIT trap.
cleanup() {
    local status=$? removal
    trap - EXIT
    if [[ $attempted == true ]]; then
        if ! removal=$(timeout -k 1 8 docker rm -f "$name" 2>&1) &&
            [[ $removal != "Error response from daemon: No such container: $name" ]]; then
            printf 'ASL worker cleanup failed for %s\n' "$name" >&2
            status=74
        fi
    fi
    rm -rf -- "$work"
    exit "$status"
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
# shellcheck source=shell/control/batch-args.sh
source "$root/../shell/control/batch-args.sh"
batch_arguments "$job"
asl_container_flags 8388608 "$memory"
# Keep the stopped container until cleanup so the supervisor can inspect its outcome.
flags=("${docker_flags[@]:1}")
attempted=true
timeout -k 1 8 docker create --name "$name" "${flags[@]}" "$image" "${args[@]}" > /dev/null
status=0
timeout -k 1 8 docker start -a "$name" </dev/null || status=$?
if (( status == 137 )); then
    if [[ $(timeout -k 1 4 docker inspect --format '{{.State.OOMKilled}}' "$name") == true ]]; then
        printf 'ASL worker exceeded its memory cap\n' >&2
        exit 75
    fi
fi
exit "$status"
