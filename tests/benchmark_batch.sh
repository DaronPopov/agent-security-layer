#!/bin/bash
# Bounded comparison using the same per-worker launcher and shipping envelope.
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
# shellcheck source=container/runtime.sh
source "$root/container/runtime.sh"
image=$1
asl_image_reference "$image"
asl_container_flags 8388608
for lane in sequential 1 2 4 8 mixed; do
    docker run "${docker_flags[@]}" --entrypoint /bin/bash "$image" -s -- "$lane" <<'BENCH'
set -euo pipefail
cd /opt/asl
lane=$1
job='["condition","evaluate","6.8","6.8.12"]'
jobs=()
for ((n=0;n<12;n++)); do jobs+=("$job"); done
if [[ $lane == mixed ]]; then jobs[1]='["condition","evaluate"]'; fi
for ((n=0;n<12;n++)); do
    start=${EPOCHREALTIME/./}
    status=0
    if [[ $lane == sequential ]]; then
        result=$(
            for input in "${jobs[@]}"; do
                record=$(/bin/bash shell/control/batch-worker.sh /opt/asl/target/release/asl-control 32m "$input")
                jq -en --arg raw "$record" --arg job "$input" '
                    ($raw|fromjson) as $r |
                    ($r|type=="object") and $r.schema==1 and
                    $r.command==($job|fromjson|.[0:2]|join(" "))' >/dev/null
                printf '%s\n' "$record"
            done
        )
    else
        parallel=$lane
        if [[ $lane == mixed ]]; then parallel=4; fi
        if [[ $lane == mixed ]]; then
            result=$(./shell/asl.sh batch "$parallel" 32 "${jobs[@]}" 2>/dev/null) || status=$?
        else
            result=$(./shell/asl.sh batch "$parallel" 32 "${jobs[@]}") || status=$?
        fi
    fi
    end=${EPOCHREALTIME/./}
    length=12
    if [[ $lane == mixed ]]; then
        [[ $status == 1 ]]
        length=11
    else
        [[ $status == 0 ]]
    fi
    jq -es --argjson length "$length" 'length==$length and all(.[]; .outcome=="matched")' <<< "$result" >/dev/null
    if (( n>=2 )); then printf '%s\t%d\t%d\n' "$lane" "$length" "$((end-start))"; fi
done
printf '%s.memory_peak\t%s\n' "$lane" "$(cat /sys/fs/cgroup/memory.peak)"
BENCH
done
job='["condition","evaluate","6.8","6.8.12"]'
for ((n=0;n<6;n++)); do
    start=${EPOCHREALTIME/./}
    result=$(docker run "${docker_flags[@]}" "$image" batch 1 32 "$job")
    end=${EPOCHREALTIME/./}
    jq -e '.outcome=="matched"' <<< "$result" >/dev/null
    if (( n>0 )); then printf 'cold\t1\t%d\n' "$((end-start))"; fi
done
