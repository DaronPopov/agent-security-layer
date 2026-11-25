#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "${BASH_SOURCE[0]}")/..")
asl=$root/shell/asl.sh
mode=$1
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
cd -- "$temp" || exit

run() {
    local expected=$1 status=0
    shift
    "$asl" "$@" > "$temp/stdout" 2> "$temp/stderr" || status=$?
    [[ $status == "$expected" ]]
    if (( expected == 0 )); then
        [[ ! -s $temp/stderr && $(wc -l < "$temp/stdout") == 1 ]]
    else
        [[ ! -s $temp/stdout ]]
    fi
}

"$asl" help > "$temp/help"
run 0 capabilities
[[ $(< "$temp/stdout") == *'"schema":1'* ]]
[[ $(< "$temp/stdout") == *"\"backend\":\"$mode\""* ]]
for command in 'authority observe' 'artifact inspect' 'condition evaluate' 'selector compare' 'digest normalize' 'guard compare-name'; do
    grep -Fq "asl.sh $command" "$temp/help"
    grep -Fq "\"command\":\"$command\",\"implemented\":true,\"required_feature\":\"native-shirudo\"" "$temp/stdout"
done
[[ $(< "$temp/stdout") != *'qualify-memlock'* ]]
run 64 capabilities extra
run 64 authority grant
run 64 artifact inspect "$temp/path"
if [[ $mode == default ]]; then
    run 0 capabilities
    [[ $(< "$temp/stdout") != *'"available":true'* ]]
    run 69 authority observe
    run 69 artifact inspect </dev/null
    run 69 condition evaluate ''
    run 69 selector compare --
    run 69 digest normalize invalid
    run 69 guard compare-name short full
    printf 'Default shell tools passed\n'
    exit 0
fi

run 0 capabilities
[[ $(grep -oF '"available":true' "$temp/stdout" | wc -l) == 6 ]]
run 0 authority observe
expected_observation=$(< "$temp/stdout")
parent_limits=$(ulimit -Sl):$(ulimit -Hl)
actual_observation=$(/bin/bash -c 'exec "$1" authority observe' _ "$asl")
[[ $actual_observation == "$expected_observation" && $(ulimit -Sl):$(ulimit -Hl) == "$parent_limits" ]]
run 0 artifact inspect < "$root/docs/pass-03/qualification/structural-java.upatch"
grep -Fq '"backend":"java"' "$temp/stdout"
run 65 artifact inspect </dev/null
run 74 artifact inspect < "$temp"
run 0 condition evaluate $'prefix with whitespace\n;$(false)' $'prefix with whitespace\n;$(false)'
grep -Fq '"outcome":"matched"' "$temp/stdout"
run 0 condition evaluate ''
grep -Fq '"outcome":"missing_release"' "$temp/stdout"
run 0 selector compare --label os linux -- --label os other
grep -Fq '"relationship":"proven_disjoint"' "$temp/stdout"
run 64 selector compare -- --arch
digest=sha256:$(printf '%064d' 0)
run 0 digest normalize "$digest"
[[ $(jq -r .digest "$temp/stdout") == "$digest" ]]
# shellcheck disable=SC2016
run 65 digest normalize '$(touch injected)'
[[ ! -e injected ]]
run 0 guard compare-name shirudo_bpffs_s shirudo_bpffs_sb
jq -e '.outcome=="matched"' "$temp/stdout" >/dev/null
# shellcheck disable=SC2016
run 0 guard compare-name ';$(false)' ';$(false)'
jq -e '.outcome=="matched"' "$temp/stdout" >/dev/null
run 65 guard compare-name abcdefghijklmnop abcdefghijklmnop
mkfifo "$temp/stalled"
exec {input_fd}<>"$temp/stalled"
run 124 artifact inspect <&"$input_fd"
exec {input_fd}>&-
printf 'Native shell tools and nested authority observation passed\n'
