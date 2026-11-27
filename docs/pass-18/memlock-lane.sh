#!/bin/bash
# Operator-side qualification using the existing pinned workload runner.
set -euo pipefail
export LC_ALL=C PATH=/usr/bin:/bin
root=$(realpath -- "${BASH_SOURCE[0]%/*}/../..")
# shellcheck source=container/runtime.sh
source "$root/container/runtime.sh"
[[ $# == 2 || ( $# == 3 && $3 == --trace ) ]] || exit 64
image=$1 budget=$2
[[ $image =~ ^sha256:[0-9a-f]{64}$ ]] || exit 64
case $budget in
    8|16|32|64|128|256) ;;
    *) exit 64 ;;
esac
identity=$(docker image inspect --format '{{.Config.User}} {{json .Config.Entrypoint}}' "$image")
[[ $identity == '10001:10001 ["/opt/asl/container/qualify.sh"]' ]] || exit 64
bytes=$((budget * 1048576))
asl_container_flags "$bytes"
binds=()
if [[ ${3-} == --trace ]]; then
    binds+=(--mount "type=bind,source=/usr/bin/strace,target=/usr/bin/strace,readonly")
    for lib in libunwind-ptrace.so.0 libunwind-x86_64.so.8 libunwind.so.8; do
        path=$(realpath -e "/usr/lib/x86_64-linux-gnu/$lib")
        binds+=(--mount "type=bind,source=$path,target=/usr/lib/x86_64-linux-gnu/$lib,readonly")
    done
fi
docker run "${docker_flags[@]}" "${binds[@]}" \
    --tmpfs /tmp:rw,noexec,nosuid,nodev,size=48m,mode=1777 \
    --entrypoint /bin/bash "$image" -s -- "$budget" "${3-}" <<'CONTAINER'
set -euo pipefail
umask 077
cd /opt/asl
budget=$1
kib=$((budget * 1024))
[[ $(ulimit -Sl) == 8192 && $(ulimit -Hl) == "$kib" ]] || exit 24
dir=$(mktemp -d /tmp/asl.XXXXXXXX)
trap 'rm -rf -- "$dir"' EXIT
{
    id
    cat /proc/self/attr/current /proc/self/cgroup /proc/self/limits
    grep -E '^(Uid|Gid|Cap.*|NoNewPrivs|Seccomp.*):' /proc/self/status
    for field in memory.current memory.peak memory.max memory.swap.max cpu.max pids.max; do
        printf '%s=' "$field"; cat "/sys/fs/cgroup/$field"
    done
    sha256sum --check /usr/share/asl/executables.sha256
    sha256sum --check /usr/share/asl/loader.sha256
} > "$dir/runtime"
budgets="8"
if (( budget > 8 )); then budgets+=" $budget"; fi
diagnostics=false
if [[ $2 == --trace ]]; then
    strace --version > "$dir/strace-version"
    diagnostics=true
fi
status=0
RUNNER_MEMLOCK_HARD_MIB=$budget MEMLOCK_TEST_BUDGETS_MIB=$budgets TEST_DIAGNOSTICS=$diagnostics \
    qualification/run.sh "$dir/results" "$PWD/bin/shirudo" \
    "$(awk '$2 == "bin/shirudo" {print $1}' /usr/share/asl/executables.sha256)" \
    "$PWD/bin/shirudo-build" \
    "$(awk '$2 == "bin/shirudo-build" {print $1}' /usr/share/asl/executables.sha256)" \
    /usr/lib/x86_64-linux-gnu > "$dir/runner.stdout" 2> "$dir/runner.stderr" || status=$?
if (( status == 0 )) && [[ $diagnostics == true ]]; then
    # Reuse the installed diagnostic sampler at the exact inherited ceiling.
    source qualification/resources.sh
    source qualification/diagnostics.sh
    results=$dir/exact-budget
    work=$(mktemp -d "$dir/work.XXXXXXXX")
    cp docs/pass-03/qualification/structural-java.upatch "$work/known.upatch"
    printf 'bad upatch\n' > "$work/bad.upatch"
    operator=$PWD/bin/shirudo builder=$PWD/bin/shirudo-build
    loader=/usr/lib/x86_64-linux-gnu ceiling_kib=$kib seconds=5
    for class in version help builder known malformed; do diagnose "$kib" "$class"; done
    rm -r -- "$work"
fi
printf '%s\n' "$status" > "$dir/status"
cat /sys/fs/cgroup/{memory.current,memory.peak,memory.events.local} > "$dir/memory.after"
tar -C "$dir" -cf - .
exit "$status"
CONTAINER
