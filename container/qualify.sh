#!/bin/bash
set -euo pipefail
umask 077
export PATH=/usr/bin:/bin LC_ALL=C
cd /opt/asl
(( $# == 0 )) || exit 64
report=$(mktemp -d /tmp/asl.XXXXXXXX)
trap 'rm -rf -- "$report"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
# Values are observed inside the container. The launcher owns authorization.
{
    uname -srmo
    id
    cat /proc/self/limits /proc/self/cgroup
    grep -E '^(Uid|Gid|Cap(Inh|Eff|Prm|Amb|Bnd)|NoNewPrivs|Seccomp):' /proc/self/status
    for field in memory.current memory.max memory.peak cpu.max pids.max; do
        printf '%s=' "$field"
        cat "/sys/fs/cgroup/$field"
    done
    sha256sum --check /usr/share/asl/executables.sha256
    sha256sum --check /usr/share/asl/loader.sha256
    sha256sum target/release/examples/qualify_memlock
} > "$report/runtime"
read -r operator_hash _ < <(grep '  bin/shirudo$' /usr/share/asl/executables.sha256)
read -r builder_hash _ < <(grep '  bin/shirudo-build$' /usr/share/asl/executables.sha256)
status=0
expected_hard=${ASL_EXPECTED_HARD_KIB-}
if [[ $expected_hard != 8192 && $expected_hard != 262144 ]] ||
    [[ $(ulimit -Sl) != 8192 || $(ulimit -Hl) != "$expected_hard" ]]; then
    status=24
    printf '%s\n' EffectiveLimitsMismatch > "$report/runner.stderr"
else
    TEST_DIAGNOSTICS=false ./qualification/run.sh "$report/results" "$PWD/bin/shirudo" "$operator_hash" \
    "$PWD/bin/shirudo-build" "$builder_hash" /usr/lib/x86_64-linux-gnu \
        > "$report/runner.stdout" 2> "$report/runner.stderr" || status=$?
fi
printf '%s\n' "$status" > "$report/status"
cat /sys/fs/cgroup/{memory.current,memory.peak} > "$report/memory.after"
tar -C "$report" -cf - .
exit "$status"
