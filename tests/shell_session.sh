#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "${BASH_SOURCE[0]}")/..")
asl=$root/shell/asl.sh
mode=$1
parent_limits=$(ulimit -Sl):$(ulimit -Hl)
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT

request() {
    printf '{"schema":1,"id":"r","op":"%s"}\n' "$1"
}

session() {
    local expected=$1 actual=0
    shift
    timeout 14 "$@" "$asl" session > "$temp/out" 2> "$temp/err" || actual=$?
    [[ $actual == "$expected" ]]
    [[ ! -s $temp/err ]]
}

check() {
    jq -es "$1" "$temp/out" >/dev/null
}

request capabilities | session 0
expected=$("$asl" capabilities)
jq -e --argjson expected "$expected" '.ok and .id=="r" and .result==$expected' "$temp/out" >/dev/null
artifact=$root/docs/pass-03/qualification/structural-java.upatch
encoded=$(base64 -w 0 "$artifact")
# shellcheck disable=SC2016
condition='["injection \n;$(false)","injection \n;$(false)"]'
selector='["--arch","x86_64","--","--arch","aarch64"]'
invoke() {
    printf '{"schema":1,"id":"%s","op":"invoke","tool":"%s","args":%s}\n' "$1" "$2" "$3"
}
{
    invoke authority 'authority observe' '[]'
    invoke artifact 'artifact inspect' "{\"base64\":\"$encoded\"}"
    invoke condition 'condition evaluate' "$condition"
    invoke selector 'selector compare' "$selector"
    invoke digest 'digest normalize' "[\"sha256:$(printf '%064d' 0)\"]"
    request reset
    request shutdown
    request capabilities
} | session 0
check 'length == 7 and map(.id)==["authority","artifact","condition","selector","digest","r","r"] and
    .[5].result.requests_used==6 and .[6].result.state=="closed"'
if [[ $mode == native-shirudo ]]; then
    expected=$("$asl" authority observe)
    jq -es --argjson expected "$expected" '.[0].result==$expected' "$temp/out" >/dev/null
    nested=$(invoke n 'authority observe' '[]' | /bin/bash -c 'exec "$1" session' _ "$asl")
    jq -e --argjson expected "$expected" '.result==$expected' <<< "$nested" >/dev/null
    [[ $parent_limits == "$(ulimit -Sl):$(ulimit -Hl)" ]]
    for item in artifact condition selector digest; do
        case $item in
            artifact) expected=$("$asl" artifact inspect < "$artifact") ;;
            condition) expected=$("$asl" condition evaluate $'injection \n;$(false)' $'injection \n;$(false)') ;;
            selector) expected=$("$asl" selector compare --arch x86_64 -- --arch aarch64) ;;
            digest) expected=$( /bin/bash -c 'exec "$@"' _ "$asl" digest normalize "sha256:$(printf '%064d' 0)") ;;
        esac
        jq -es --arg id "$item" --argjson expected "$expected"             'any(.[]; .id==$id and .result==$expected)' "$temp/out" >/dev/null
    done
else
    check '.[0:5] | all(.[]; .error.code=="unavailable")'
fi
{
    printf '\n{broken\n{} {}\n'
    printf '%s\n' '{"schema":1,"id":"bad id","op":"reset"}' '{"schema":1,"id":"x","op":"reset","extra":0}'
    printf '%s\n' '{"schema":1,"id":"old","id":"new","op":"bad","op":"reset"}'
    invoke q 'qualify-memlock' '[]'
    invoke nl 'authority observe\n' '[]'
    invoke n 'condition evaluate' '["\u0000"]'
    invoke t 'selector compare' '[1]'
    invoke bad 'artifact inspect' '{"base64":"bad=!!"}'
    request unknown
} | session 0
check 'length==12 and .[0].error.code=="invalid_request" and .[1].error.code=="malformed_json" and
    .[2].error.code=="invalid_request" and .[3].id==null and .[4].id=="x" and
    .[5].id=="new" and .[5].result.requests_used==6 and
    (.[6:8] | all(.[]; .error.code=="unknown_tool"))'
check '.[8:11] | all(.[]; .error.code=="invalid_arguments")'
check '.[11].error.code=="unknown_operation"'
if [[ $mode == native-shirudo ]]; then
    invoke m 'artifact inspect' '{"base64":"AA=="}' | session 0
    check '.[0].error.code=="invalid_data"'
    { invoke d1 'digest normalize' '["\u0000"]'; invoke d2 'digest normalize' '["invalid"]'; } | session 0
    check 'map(.id)==["d1","d2"] and map(.error.code)==["invalid_arguments","invalid_data"]'
fi
printf '{"schema":1,"id":"crlf","op":"shutdown"}\r\n' | session 0
check '.[0].id=="crlf" and .[0].ok'
session 0 </dev/null
[[ ! -s $temp/out ]]
printf '{"schema":1' | session 65
check '.[0].error.code=="partial_frame" and .[0].id==null'
printf 'a\0b\n' | session 65
check '.[0].error.code=="invalid_frame_encoding"'
printf '\377\n' | session 65
check '.[0].error.code=="invalid_frame_encoding"'
{ head -c 65536 /dev/zero | tr '\0' ' '; printf '\n'; } | session 0
check '.[0].error.code=="invalid_request"'
{ head -c 65537 /dev/zero | tr '\0' ' '; printf '\n'; } | session 65
check 'length==1 and .[0].error.code=="frame_too_large"'
{ request reset; request reset; request shutdown; } | session 75 env ASL_SESSION_REQUESTS=2
check 'length==2 and .[1].result.requests_used==2 and .[1].result.request_limit==2'
mkfifo "$temp/slow"
exec {stall}<>"$temp/slow"
printf '{"schema":' >&"$stall"
session 124 env ASL_SESSION_IDLE_SECONDS=1 <&"$stall"
check '.[0].error.code=="idle_timeout"'
printf '{"schema":1,"id":"reset-deadline","op":"reset"}\n' >&"$stall"
session 124 env ASL_SESSION_SECONDS=1 <&"$stall"
check 'length==1 and .[0].result.requests_used==1'
exec {stall}>&-
mkfifo "$temp/blocked"
exec {reader}<>"$temp/blocked"
dd if=/dev/zero of="$temp/blocked" bs=4096 count=128 oflag=nonblock status=none 2>/dev/null || :
status=0
request reset | env ASL_SESSION_SECONDS=1 timeout 4 "$asl" session > "$temp/blocked" || status=$?
[[ $status == 124 ]]
exec {reader}>&-
status=0
request reset | timeout 4 "$asl" session | head -c 0 >/dev/null || status=$?
[[ $status == 141 || $status == 74 ]]
status=0
ASL_SESSION_SECONDS=301 "$asl" session </dev/null > "$temp/out" 2> "$temp/err" || status=$?
[[ $status == 64 && ! -s $temp/out && -s $temp/err ]]

# Compare worker descriptors at the same idle boundary on one connection.
coproc LIVE { ASL_SESSION_SECONDS=10 exec "$asl" session; }
supervised_pid=$LIVE_PID
live_in=${LIVE[1]} live_out=${LIVE[0]}
request reset >&"$live_in"
IFS= read -r -t 3 -u "$live_out" _
worker=
read -r worker _ < "/proc/$supervised_pid/task/$supervised_pid/children" || :
[[ $worker =~ ^[0-9]+$ && -d /proc/$worker/fd ]]
sleep 0.05
before_fds=(/proc/"$worker"/fd/*)
for ((round=0; round<4; round++)); do
    request reset >&"$live_in"
    IFS= read -r -t 3 -u "$live_out" _
done
sleep 0.05
after_fds=(/proc/"$worker"/fd/*)
[[ ${#before_fds[@]} == "${#after_fds[@]}" ]]
request shutdown >&"$live_in"
IFS= read -r -t 3 -u "$live_out" _
wait "$supervised_pid"
[[ ! -e /proc/$worker/status ]]

# Trusted backend double delegates framing to the real adapter.
fixture="$temp/layout"
mkdir -p -- "$fixture/target/release"
cp -r -- "$root/shell" "$fixture/"
export real_backend=$root/target/release/asl-control
cat > "$fixture/target/release/asl-control" <<'BACKEND'
#!/bin/bash
case $1 in
    authority) head -c 4096 /dev/zero ;;
    artifact) printf 'backend diagnostic\n' >&2; exit 70 ;;
    condition) printf '%s\n' "$$" > "${0%/*}/pid"; exec /usr/bin/sleep 20 ;;
    *) exec "$real_backend" "$@" ;;
esac
BACKEND
chmod +x "$fixture/target/release/asl-control"
asl=$fixture/shell/asl.sh
{
    invoke large 'authority observe' '[]'
    invoke fail 'artifact inspect' '{"base64":"AA=="}'
    invoke slow 'condition evaluate' '["prefix"]'
    request shutdown
} | session 0
check 'map(.error.code) == ["invalid_tool_output","backend_failure","tool_timeout",null] and .[3].ok'
pid=$(< "$fixture/target/release/pid")
[[ ! -e /proc/$pid/status ]]
rm -- "$fixture/target/release/pid"
invoke signal 'condition evaluate' '["prefix"]' > "$temp/term-input"
ASL_SESSION_SECONDS=10 "$asl" session < "$temp/term-input" > "$temp/term-output" &
supervisor=$!
for ((attempt=0; attempt<100; attempt++)); do
    [[ -s $fixture/target/release/pid ]] && break
    sleep 0.02
done
kill -TERM "$supervisor"
status=0
wait "$supervisor" || status=$?
pid=$(< "$fixture/target/release/pid")
[[ $status == 124 || $status == 143 ]]
[[ ! -r /proc/$pid/status ]] || grep -Eq '^State:[[:space:]]+Z' "/proc/$pid/status"
rm -- "$fixture/target/release/pid"
status=0
timeout --foreground -s INT -k 2 1 "$asl" session < "$temp/term-input" > "$temp/int-output" || status=$?
pid=$(< "$fixture/target/release/pid")
[[ $status == 124 || $status == 130 ]]
[[ ! -r /proc/$pid/status ]] || grep -Eq '^State:[[:space:]]+Z' "/proc/$pid/status"
[[ $(ulimit -Sl):$(ulimit -Hl) == "$parent_limits" ]]
printf 'ASL session regression passed (%s)\n' "$mode"
