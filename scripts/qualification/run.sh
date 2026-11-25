#!/usr/bin/env bash
set -euo pipefail
umask 077
export PATH=/usr/bin:/bin
export LC_ALL=C

fail() {
    printf '%s\n' "$2" >&2
    exit "$1"
}

script=$(realpath -- "${BASH_SOURCE[0]}")
directory=${script%/*}
root=$(realpath -- "$directory/../..")
# shellcheck source=scripts/qualification/policy.sh
source "$directory/policy.sh"
# shellcheck source=scripts/qualification/resources.sh
source "$directory/resources.sh"
# shellcheck source=scripts/qualification/report.sh
source "$directory/report.sh"
# shellcheck source=scripts/qualification/experiments.sh
source "$directory/experiments.sh"

# shellcheck source=scripts/qualification/diagnostics.sh
source "$directory/diagnostics.sh"

load_policy
policy_status=0
validate_policy || policy_status=$?
case $policy_status in
    20) fail 20 InvalidPolicy ;;
    21) fail 21 UnsupportedBackend ;;
esac
[[ $# == 6 ]] || fail 23 'Usage: run.sh NEW_RESULTS_DIR OPERATOR OPERATOR_SHA256 BUILDER BUILDER_SHA256 LOADER_DIR'
[[ $1 == /* && $2 == /* && $4 == /* && $6 == /* && $6 != *:* ]] || fail 23 InvalidPath
[[ $3 =~ ^[a-f0-9]{64}$ && $5 =~ ^[a-f0-9]{64}$ ]] || fail 23 InvalidDigest
results=$1 operator=$2 builder=$4 loader=$6
driver=$root/target/release/examples/qualify_memlock
helper=$root/target/release/asl-memlock-exec
for tool in jq setpriv timeout ldd sha256sum; do command -v "$tool" >/dev/null || fail 23 "MissingTool $tool"; done
for executable in "$operator" "$builder" "$driver" "$helper"; do
    [[ -f $executable && -x $executable ]] || fail 23 "MissingExecutable $executable"
done
[[ -d $loader && $loader != *[$'\n\r\t ']* ]] || fail 23 InvalidLoaderDirectory
operator_hash=$(sha256sum < "$operator")
builder_hash=$(sha256sum < "$builder")
[[ ${operator_hash%% *} == "$3" && ${builder_hash%% *} == "$5" ]] || fail 23 ExecutableDigestMismatch
observe_resources || fail 24 ObservationUnavailable
observe_memory || fail 24 ObservationUnavailable
authorize_resources || { status=$?; fail "$status" ProvisioningDenied; }
(( memory_kib >= ceiling_kib + 65536 )) || fail 24 InadequateMemoryHeadroom
(( 1024 % page_kib == 0 )) || fail 24 UnsupportedPageAlignment

mkdir -- "$results" || fail 23 ResultsDirectoryUnavailable
work=$(mktemp -d -- "$results/.work.XXXXXXXX")
active=
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp -- "$root/docs/pass-03/qualification/structural-java.upatch" "$work/known.upatch"
printf 'bad upatch\n' > "$work/bad.upatch"
collect_environment || fail 23 LoaderClosureUnavailable
printf 'budget_kib\treason\n' > "$results/unavailable.tsv"
infrastructure_failed=0
unavailable=0
sweep_status=0
sweep_budgets || sweep_status=$?
case $sweep_status in
    24) fail 24 InadequateMemoryHeadroom ;;
    25) fail 25 TrialInfrastructureFailure ;;
esac
run_diagnostics
[[ $(ulimit -Sl) == "$inherited_soft" && $(ulimit -Hl) == "$inherited_hard" ]] || fail 24 ParentLimitsChanged
printf 'results=%s\n' "$results"
if (( unavailable )); then fail 26 HardLimitInsufficient; fi
