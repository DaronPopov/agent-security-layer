#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
# shellcheck source=container/runtime.sh
source "$root/container/runtime.sh"
image=$1
batch=$root/target/container-batch/debug/asl-batch
out=$(mktemp -d /tmp/asl-batch-test.XXXXXXXX)
probe=asl-batch-memory-probe-${out##*.}
supervisor=
cleanup() {
    if [[ -n $supervisor ]]; then
        kill -TERM "$supervisor" 2>/dev/null || :
        wait "$supervisor" 2>/dev/null || :
    fi
    docker rm -f "$probe" >/dev/null 2>&1 || :
    rm -rf -- "$out"
}
trap cleanup EXIT
job='["condition","evaluate","6.8","6.8.12"]'
jobs=()
for ((n=0; n<12; n++)); do jobs+=("$job"); done
since=$(date -u +%FT%T.%NZ)
"$batch" "$image" 2 128 "${jobs[@]}" >"$out/results"
until=$(date -u +%FT%T.%NZ)
jq -es 'length==12 and all(.[]; .command=="condition evaluate" and .outcome=="matched")' "$out/results" >/dev/null
docker events --since "$since" --until "$until" --filter type=container --format '{{json .}}' >"$out/events"
jq -es '
    map(select(.Actor.Attributes.name // "" | startswith("asl-batch."))) |
    reduce .[] as $event ({live:0,peak:0,created:0,destroyed:0};
        if $event.Action=="create" then .created+=1
        elif $event.Action=="start" then .live+=1 | .peak=([.live,.peak]|max)
        elif $event.Action=="die" then .live-=1
        elif $event.Action=="destroy" then .destroyed+=1
        else . end) |
    .created==12 and .destroyed==12 and .live==0 and .peak==2
' "$out/events" >/dev/null

status=0
"$batch" "$image" 2 128 '["unknown","tool"]' "$job" >"$out/mixed" 2>"$out/errors" || status=$?
[[ $status == 1 ]]
jq -es 'length==1 and .[0].outcome=="matched"' "$out/mixed" >/dev/null
grep -Fq 'ASL job 1 failed' "$out/errors"

status=0
"$batch" "$image" 9 128 "$job" >"$out/invalid" 2>&1 || status=$?
[[ $status == 64 ]]
status=0
"$batch" "$image" 2 31 "$job" >"$out/invalid" 2>&1 || status=$?
[[ $status == 64 ]]
status=0
"$batch" "sha256:$(printf '%064d' 0)" 1 32 "$job" >"$out/missing" 2>"$out/missing-err" || status=$?
[[ $status == 1 && ! -s $out/missing ]]
grep -Fq 'ASL job 1 failed' "$out/missing-err"

"$batch" "$image" 2 32 "$job" '["condition","evaluate","6.8","7.0"]' >"$out/parallel-a" &
supervisor=$!
"$batch" "$image" 2 32 "$job" >"$out/parallel-b"
wait "$supervisor"
supervisor=
jq -es 'length==2 and map(.outcome)==["matched","not_matched"]' "$out/parallel-a" >/dev/null
jq -es 'length==1 and .[0].outcome=="matched"' "$out/parallel-b" >/dev/null


jobs=()
for ((n=0;n<64;n++)); do jobs+=("$job"); done
"$batch" "$image" 2 128 "${jobs[@]}" >"$out/interrupted" &
supervisor=$!
seen=
for ((n=0;n<30;n++)); do
    seen=$(docker ps -a --filter 'name=^/asl-batch\.' --format '{{.Names}}')
    [[ -n $seen ]] && break
    sleep .01
done
[[ -n $seen ]]
kill -TERM "$supervisor"
status=0
wait "$supervisor" || status=$?
supervisor=
[[ $status == 143 && ! -s $out/interrupted ]]
[[ -z $(docker ps -a --filter 'name=^/asl-batch\.' --format '{{.Names}}') ]]

asl_container_flags 8388608 32m
docker create --name "$probe" "${docker_flags[@]:1}" --entrypoint /bin/bash "$image" -euc '
    test "$(cat /sys/fs/cgroup/memory.max)" = 33554432
    test "$(cat /sys/fs/cgroup/memory.swap.max)" = 0
    printf "verified 32 MiB cap and zero swap\n"
    printf -v payload "%*s" 100663296 "x"
' >/dev/null
status=0
docker start -a "$probe" >"$out/oom" || status=$?
[[ $status == 137 && $(docker inspect --format '{{.State.OOMKilled}}' "$probe") == true ]]
grep -Fxq 'verified 32 MiB cap and zero swap' "$out/oom"
printf '%s\n' 'Batch concurrency, failure isolation, signal cleanup and worker memory cap passed.'
