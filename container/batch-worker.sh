#!/bin/bash
# Own exactly one invocation-labelled Docker container.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
root=$(realpath -- "$(dirname -- "${BASH_SOURCE[0]}")")
# shellcheck source=container/runtime.sh
source "$root/runtime.sh"
image=$1 memory=$2 job=$3 name=$4
[[ $image =~ ^sha256:[a-f0-9]{64}$ && $memory =~ ^[0-9]{1,4}m$ &&
   $name =~ ^asl-[a-f0-9-]{36}-[1-9][0-9]?$ && ${#job} -le 8192 ]] || exit 64
label=org.asl.worker
phase=planned
id=
# Inspect the immutable ID and label before acting on a name obtained at acquisition.
# shellcheck disable=SC2329 # Used by the EXIT trap.
lookup() {
    timeout -k 1 4 docker inspect --type container         --format '{{.Id}} {{index .Config.Labels "org.asl.worker"}}' "$name" 2>&1
}
# shellcheck disable=SC2329 # Invoked by the EXIT trap.
cleanup() {
    local original=$? owned='' verification
    trap - EXIT
    trap '' TERM INT
    if [[ $phase == planned ]]; then exit "$original"; fi
    if owned=$(lookup) && [[ $owned == *" $name" && ${owned%% *} =~ ^[a-f0-9]{64}$ ]]; then
        # A matching label cannot prove acquisition after a failed or interrupted create.
        if [[ $phase == owned && ${owned%% *} == "$id" ]]; then
            if timeout -k 1 8 docker rm -f "${owned%% *}" >/dev/null; then
                if ! verification=$(lookup) &&
                    [[ ${verification#$'\n'} == "Error: No such container: $name" ||
                       ${verification#$'\n'} == "Error response from daemon: No such container: $name" ]]; then
                    exit "$original"
                fi
            fi
        fi
    elif [[ $phase == acquiring && $original != 124 && $original != 137 &&
            $original != 130 && $original != 143 &&
            ( ${owned#$'\n'} == "Error: No such container: $name" ||
              ${owned#$'\n'} == "Error response from daemon: No such container: $name" ) ]]; then
        exit "$original"
    fi
    printf 'ASL Docker cleanup unresolved for %s (primary status %s)\n' "$name" "$original" >&2
    exit 76
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT
# shellcheck source=shell/control/batch-args.sh
source "$root/../shell/control/batch-args.sh"
batch_arguments "$job"
asl_container_flags 8388608 "$memory"
flags=("${docker_flags[@]:1}")
phase=acquiring
status=0
id=$(timeout -k 1 8 docker create --name "$name" --label "$label=$name" "${flags[@]}" "$image" "${args[@]}") || status=$?
case $status in
    124|137|130|143) phase=ambiguous; exit "$status" ;;
    0) [[ $id =~ ^[a-f0-9]{64}$ ]] || { phase=ambiguous; exit 74; } ;;
    *) exit "$status" ;;
esac
phase=owned
status=0
timeout -k 1 8 docker start -a "$id" </dev/null || status=$?
if (( status == 137 )); then
    if [[ $(timeout -k 1 4 docker inspect --format '{{.State.OOMKilled}}' "$id") == true ]]; then
        printf 'ASL worker exceeded its memory cap\n' >&2
        exit 75
    fi
fi
exit "$status"
