#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
base=$1
batch=$root/target/container-batch/debug/asl-batch
out=$(mktemp -d)
fixture=
source_container=
supervisor=
cleanup() {
    if [[ -n $supervisor ]]; then
        kill -TERM "$supervisor" 2>/dev/null || :
        wait "$supervisor" 2>/dev/null || :
    fi
    if [[ -n $source_container ]]; then docker rm "$source_container" >/dev/null; fi
    if [[ -n $fixture ]]; then docker image rm "$fixture" >/dev/null; fi
    rm -rf -- "$out"
}
trap cleanup EXIT
# A task-owned image supplies deterministic broken workers. It uses the normal
# supervisor, Docker wrapper, caps, pipes and exit handling.
entry=$(jq -cn --arg script '
case ${3-} in
    malformed) printf "{broken}\n" ;;
    extra) printf "{\"schema\":1,\"command\":\"condition evaluate\"}\n{}\n" ;;
    wrong) printf "{\"schema\":1,\"command\":\"guard compare-name\"}\n" ;;
    stdout) head -c 8192 /dev/zero ;;
    stderr) head -c 8192 /dev/zero >&2 ;;
    crash) kill -SEGV "$$" ;;
    slow) exec sleep 30 ;;
    *) printf "{\"schema\":1,\"command\":\"condition evaluate\",\"outcome\":\"matched\"}\n" ;;
esac' '["/bin/bash","-c",$script,"_"]')
source_container=$(docker create "$base")
fixture=$(docker commit --change "ENTRYPOINT $entry" "$source_container")
docker rm "$source_container" >/dev/null
source_container=
jobs=()
for mode in malformed extra wrong stdout stderr crash slow valid; do
    jobs+=("[\"condition\",\"evaluate\",\"$mode\"]")
done
status=0
"$batch" "$fixture" 2 128 "${jobs[@]}" >"$out/result" 2>"$out/err" || status=$?
[[ $status == 1 ]]
jq -es 'length==1 and .[0].outcome=="matched"' "$out/result" >/dev/null
[[ $(grep -ac 'invalid schema-1 worker output' "$out/err") == 3 ]]
grep -aFq 'stdout exceeded its capture limit' "$out/err"
grep -aFq 'stderr exceeded its capture limit' "$out/err"
grep -aFq 'ASL job 6 failed: exit status: 139' "$out/err"
grep -aFq 'ASL job 7 failed: exit status: 124' "$out/err"
# Use the fixture identity to avoid attributing unrelated batches to this test.
[[ -z $(docker ps -a --filter "ancestor=$fixture" -q) ]]

status=0
"$batch" "$fixture" 1 128 '["condition","evaluate","valid"]' 2>"$out/broken" | head -c 0 || status=$?
[[ $status == 74 ]]
[[ -z $(docker ps -a --filter "ancestor=$fixture" -q) ]]
jobs=('["condition","evaluate","slow"]' '["condition","evaluate","valid"]')
"$batch" "$fixture" 1 32 "${jobs[@]}" >"$out/interrupted" 2>"$out/interrupt-errors" &
supervisor=$!
running=
for ((n=0;n<50;n++)); do
    running=$(docker ps --filter "ancestor=$fixture" -q)
    [[ -n $running ]] && break
    sleep .02
done
[[ -n $running ]]
kill -INT "$supervisor"
status=0
wait "$supervisor" || status=$?
supervisor=
[[ $status == 130 && ! -s $out/interrupted ]]
[[ -z $(docker ps -a --filter "ancestor=$fixture" -q) ]]
printf '%s\n' 'Batch malformed output, capture limits, crash, timeout, broken pipe and SIGINT passed.'
