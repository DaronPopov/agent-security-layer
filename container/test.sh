#!/bin/bash
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
root=$(realpath -- "$(dirname -- "$0")/..")
# shellcheck source=container/runtime.sh
source "$root/container/runtime.sh"
temp=$(mktemp -d)
container=''
cleanup() {
    if [[ -n $container ]]; then docker rm -f "$container" >/dev/null 2>&1 || :; fi
    rm -rf -- "$temp"
}
trap cleanup EXIT
image=${1-asl:pass13-production}
[[ $# -le 1 ]] && asl_image_reference "$image" || exit 64
asl_container_flags 8388608
run_production() {
    docker run "${docker_flags[@]}" "$image" "$@"
}
artifact=$root/docs/pass-03/qualification/structural-java.upatch

run_production help | grep -F 'asl.sh session' >/dev/null
run_production capabilities | jq -e '.backend=="native-shirudo" and
    (.tools|length)==6 and all(.tools[]; .available)' >/dev/null
for operation in 'authority observe' 'artifact inspect' 'condition evaluate' 'selector compare' 'digest normalize' 'guard compare-name'; do
    read -r -a args <<< "$operation"
    case $operation in
        'condition evaluate') args+=(6.8 6.8.12) ;;
        'selector compare') args+=(--arch x86_64 -- --arch aarch64) ;;
        'guard compare-name') args+=(shirudo_bpffs_s shirudo_bpffs_sb) ;;
        'digest normalize') args+=("sha256:$(printf '%064d' 0)") ;;
    esac
    run_production "${args[@]}" < "$artifact" > "$temp/container.result"
    "$root/shell/asl.sh" "${args[@]}" < "$artifact" > "$temp/host.result"
    if [[ $operation == 'authority observe' ]]; then
        jq -e '.soft_bytes==8388608 and .hard_bytes==8388608' "$temp/container.result" >/dev/null
    else
        cmp "$temp/container.result" "$temp/host.result"
    fi
done
status=0
printf 'bad artifact' | run_production artifact inspect > "$temp/out" 2> "$temp/err" || status=$?
[[ $status == 65 && ! -s $temp/out && -s $temp/err ]]

{
    printf 'not JSON\n'
    printf '%s\n' '{"schema":1,"id":"r","op":"invoke","tool":"authority observe","args":[]}' \
        "{\"schema\":1,\"id\":\"digest\",\"op\":\"invoke\",\"tool\":\"digest normalize\",\"args\":[\"sha256:$(printf '%064d' 0)\"]}" \
        '{"schema":1,"id":"guard","op":"invoke","tool":"guard compare-name","args":["shirudo_bpffs_s","shirudo_bpffs_sb"]}' \
        '{"schema":1,"id":"reset","op":"reset"}' '{"schema":1,"id":"bye","op":"shutdown"}'
} | run_production session > "$temp/session" 2> "$temp/stderr"
test ! -s "$temp/stderr"
jq -es 'length==6 and .[0].error.code=="malformed_json" and
    .[1].result.hard_bytes==8388608 and .[2].result.digest==("sha256:" + ("0"*64)) and
    .[3].id=="guard" and .[3].result.outcome=="matched" and
    .[4].result.requests_used==5 and .[5].result.state=="closed"' \
    "$temp/session" >/dev/null
run_production session </dev/null > "$temp/empty"
test ! -s "$temp/empty"
status=0
{ head -c 65537 /dev/zero | tr '\0' ' '; printf '\n'; } > "$temp/large"
run_production session < "$temp/large" > "$temp/oversized" || status=$?
test "$status" = 65
jq -e '.error.code=="frame_too_large"' "$temp/oversized" >/dev/null

# Administrative inspection is outside the shipping command registry.
docker run "${docker_flags[@]}" --entrypoint /bin/bash "$image" -euc '
    [[ $(id -u):$(id -g) == 10001:10001 ]]
    [[ $(ulimit -Sl):$(ulimit -Hl) == 8192:8192 ]]
    [[ $(cat /sys/fs/cgroup/memory.max) == 536870912 ]]
    [[ $(cat /sys/fs/cgroup/cpu.max) == "200000 100000" ]]
    [[ $(cat /sys/fs/cgroup/pids.max) == 128 ]]
    grep -Eq "^NoNewPrivs:[[:space:]]+1$" /proc/self/status
    grep -Eq "^Seccomp:[[:space:]]+2$" /proc/self/status
    for field in CapEff CapPrm CapBnd CapAmb; do
        grep -Eq "^$field:[[:space:]]+0000000000000000$" /proc/self/status
    done
    [[ $(ls /sys/class/net) == lo ]]
    [[ $(stat -c %u:%g /opt/asl/bin/shirudo) == 0:0 ]]
    [[ ! -w /opt/asl/bin/shirudo && ! -w /opt/asl/target/release/asl-control ]]
    [[ ! -e /opt/asl/qualification && ! -e /opt/asl/src && ! -e /run/docker.sock ]]
    [[ ! -e /usr/bin/gcc && ! -e /usr/bin/clang ]]
    if (ulimit -Hl 8193) 2>/dev/null; then exit 1; fi
    [[ $(ulimit -Hl) == 8192 ]]
    direct=$(/opt/asl/shell/asl.sh authority observe)
    nested=$(/bin/bash -c "exec /opt/asl/shell/asl.sh authority observe")
    [[ $direct == "$nested" ]]
    cat /proc/self/attr/current /sys/fs/cgroup/memory.current /sys/fs/cgroup/memory.peak
' > "$temp/restrictions"

mkfifo "$temp/stalled"
exec {stalled}<>"$temp/stalled"
status=0
run_production artifact inspect <&"$stalled" > "$temp/out" 2> "$temp/err" || status=$?
[[ $status == 124 && ! -s $temp/out ]]
printf '%s\n' '{"schema":1,"id":"r","op":"reset"}' >&"$stalled"
status=0
docker run "${docker_flags[@]}" --env ASL_SESSION_SECONDS=1 "$image" session     <&"$stalled" > "$temp/reset" || status=$?
[[ $status == 124 ]]
jq -es 'length==1 and .[0].result.requests_used==1' "$temp/reset" >/dev/null
exec {stalled}>&-

# The session receives a partial frame while its stdin remains open.
mkfifo "$temp/input"
exec {held}<>"$temp/input"
docker create "${docker_flags[@]}" --env ASL_SESSION_SECONDS=15 "$image" session > "$temp/cid"
container=$(< "$temp/cid")
docker start -ai "$container" < "$temp/input" > "$temp/signal.out" 2> "$temp/signal.err" &
client=$!
printf '%s\n' '{"schema":1,"id":"r","op":"reset"}' >&"$held"
for ((attempt=0;attempt<100;attempt++)); do
    [[ -s $temp/signal.out ]] && break
    sleep .02
done
jq -e '.result.requests_used==1' "$temp/signal.out" >/dev/null
printf '%s' '{"schema":1' >&"$held"
docker kill --signal=TERM "$container" >/dev/null
status=0
wait "$client" || status=$?
[[ $status == 124 || $status == 143 ]]
if docker inspect "$container" >/dev/null 2>&1; then
    [[ $(docker inspect --format '{{.State.Running}}' "$container") == false ]]
fi
exec {held}>&-
cat "$temp/restrictions"
printf '%s\n' 'Shipping container regression passed.'
