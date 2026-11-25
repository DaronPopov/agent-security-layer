#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
root=$(realpath -- "$(dirname -- "$0")/../..")
runner=$root/scripts/qualification/run.sh
driver=$root/target/release/examples/qualify_memlock
helper=$root/target/release/asl-memlock-exec
temp=$(mktemp -d)
job=
trap 'if [[ -n $job ]]; then kill -TERM "$job" 2>/dev/null || :; wait "$job" 2>/dev/null || :; fi; rm -rf -- "$temp"' EXIT
checks=0

expect() {
    local expected=$1 message=$2 actual=0
    shift 2
    "$@" > "$temp/out" 2> "$temp/err" || actual=$?
    [[ $actual == "$expected" ]]
    grep -Fq "$message" "$temp/err"
    ((++checks))
}

expect 20 InvalidPolicy env RUNNER_MEMLOCK_HARD_MIB=999999999999999999999 "$runner"
expect 20 InvalidPolicy env RUNNER_MEMLOCK_HARD_MIB=8 "$runner"
expect 20 InvalidPolicy env RUNNER_MEMLOCK_SOFT_MIB=010 "$runner"
expect 20 InvalidPolicy env MEMLOCK_TEST_BUDGETS_MIB='8 9 8' "$runner"
# shellcheck disable=SC2016
# shellcheck disable=SC2016
expect 20 InvalidPolicy env MEMLOCK_TEST_BUDGETS_MIB='8 $(false)' "$runner"
expect 20 InvalidPolicy env TEST_REPETITIONS=0 "$runner"
expect 20 InvalidPolicy env TEST_TIMEOUT_SECONDS=31 "$runner"
expect 20 InvalidPolicy env ALLOW_UNLIMITED=yes "$runner"
expect 21 UnsupportedBackend env RUNNER_BACKEND=systemd "$runner"
hash=$(printf '%064d' 0)
expect 23 MissingExecutable "$runner" "$temp/missing" /does/not/exist "$hash" /usr/bin/true "$hash" /usr/lib

# Sourced policy and authorization checks use synthetic observations.
(
    # shellcheck source=scripts/qualification/policy.sh
    source "$root/scripts/qualification/policy.sh"
    # shellcheck source=scripts/qualification/resources.sh
    source "$root/scripts/qualification/resources.sh"
    load_policy
    validate_policy
    [[ $hard_kib == 262144 && $soft_kib == 8192 ]]
    inherited_hard=unlimited
    status=0
    authorize_resources || status=$?
    [[ $status == 22 ]]
)
((++checks))

if [[ $EUID == 0 || $(ulimit -Hl) != 8192 ]]; then
    printf '%s policy checks passed. OS fixture requires unprivileged 8192 KiB hard limit.\n' "$checks"
    exit 0
fi
before=$(ulimit -Sl):$(ulimit -Hl)
mkdir "$temp/driver"
(
    ulimit -Sl 8192
    cd "$temp/driver" || exit
    invoke() {
        setpriv --no-new-privs "$driver" "$helper" "$1" version 8388608 "$2" 8388608 1 "$temp/driver"
    }
    [[ $(invoke /usr/bin/true 4096) == EffectiveLimitsMismatch$'\t'* ]]
    [[ $(invoke /not/a/real/executable 8388608) == TargetExec$'\t'* ]]
    [[ $(invoke /usr/bin/yes 8388608) == OutputCap$'\t'* ]]
    [[ $("$driver" "$helper" /usr/bin/true version 8388608 8388608 8388608 1 "$temp/driver") == PrivilegeDenied$'\t'* ]]
)
((checks+=4))

# Test-only ELF. The runner always supplies its fixed command arguments.
printf '#include <unistd.h>\n#include <stdio.h>\nint main(void) { FILE *f = fopen("target.pid", "w"); if (f) { fprintf(f, "%%d", getpid()); fclose(f); } sleep(20); return 0; }\n' | cc -x c - -o "$temp/sleep"
printf '#include <stdio.h>\nint main(void) { puts("shirudo (synthetic)"); puts("version-id: 0000000000000000000000000000000000000000000000000000000000000000"); }\n' |
    cc -x c - -o "$temp/version"
(
    ulimit -Sl 8192
    cd "$temp/driver" || exit
    setpriv --no-new-privs "$driver" "$helper" "$temp/sleep" version         8388608 8388608 8388608 1 "$temp/driver"
) | grep -q '^Timeout'
((++checks))

printf '#include <stdio.h>\nint main(void) { for (;;) puts("flood"); }\n' | cc -x c - -o "$temp/flood"
flood_hash=$(sha256sum < "$temp/flood")
version_hash=$(sha256sum < "$temp/version")
expect 26 HardLimitInsufficient env TEST_DIAGNOSTICS=false TEST_REPETITIONS=1 MEMLOCK_TEST_BUDGETS_MIB='8 16' "$runner"     "$temp/matrix" "$temp/version" "${version_hash%% *}" "$temp/flood" "${flood_hash%% *}" /usr/lib
cut -f3 "$temp/matrix/trials.tsv" | diff -u <(printf 'command\nversion\nbuilder\nknown\nmalformed\n') -
grep -q VersionReported "$temp/matrix/trials.tsv"
grep -q OutputCap "$temp/matrix/trials.tsv"
grep -q HardLimitInsufficient "$temp/matrix/unavailable.tsv"
[[ -z $(find "$temp/matrix" -name '.work.*' -print) ]]
((++checks))

sleep_hash=$(sha256sum < "$temp/sleep")
env TEST_DIAGNOSTICS=false TEST_REPETITIONS=1 MEMLOCK_TEST_BUDGETS_MIB=8 "$runner" "$temp/interrupted"     "$temp/sleep" "${sleep_hash%% *}" "$temp/sleep" "${sleep_hash%% *}" /usr/lib &
job=$!
for ((attempt=0; attempt<100; attempt++)); do
    pidfile=$(find "$temp/interrupted" -name target.pid -type f 2>/dev/null || :)
    [[ -n $pidfile && -s $pidfile ]] && break
    sleep 0.02
done
[[ -n $pidfile && -s $pidfile ]]
target_pid=$(< "$pidfile")
kill -TERM "$job"
status=0
wait "$job" || status=$?
job=
[[ $status == 143 && -z $(find "$temp/interrupted" -name '.work.*' -print) ]]
[[ $(ulimit -Sl):$(ulimit -Hl) == "$before" ]]
[[ ! -e /proc/$target_pid/status ]] || grep -Eq "^State:[[:space:]]+Z" "/proc/$target_pid/status"
((++checks))
printf '%s runner checks passed\n' "$checks"
