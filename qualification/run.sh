#!/usr/bin/env bash
set -euo pipefail
umask 077
export PATH=/usr/bin:/bin
export LC_ALL=C

script=$(realpath -- "${BASH_SOURCE[0]}")
directory=${script%/*}
root=${directory%/*}
# shellcheck source=shell/core/process.sh
source "$root/shell/core/process.sh"
# shellcheck source=qualification/policy.sh
source "$directory/policy.sh"
# shellcheck source=qualification/resources.sh
source "$directory/resources.sh"
# shellcheck source=qualification/report.sh
source "$directory/report.sh"
# shellcheck source=qualification/experiments.sh
source "$directory/experiments.sh"

# shellcheck source=qualification/diagnostics.sh
source "$directory/diagnostics.sh"

load_policy
policy_status=0
validate_policy || policy_status=$?
case $policy_status in
    20) asl_fail 20 InvalidPolicy ;;
    21) asl_fail 21 UnsupportedBackend ;;
esac
[[ $# == 6 ]] || asl_fail 23 'Usage: run.sh NEW_RESULTS_DIR OPERATOR OPERATOR_SHA256 BUILDER BUILDER_SHA256 LOADER_DIR'
[[ $1 == /* && $2 == /* && $4 == /* && $6 == /* && $6 != *:* ]] || asl_fail 23 InvalidPath
[[ $3 =~ ^[a-f0-9]{64}$ && $5 =~ ^[a-f0-9]{64}$ ]] || asl_fail 23 InvalidDigest
results=$1 operator=$2 builder=$4 loader=$6
driver=$root/target/release/examples/qualify_memlock
helper=$root/target/release/asl-memlock-exec
for tool in jq setpriv timeout ldd sha256sum; do command -v "$tool" >/dev/null || asl_fail 23 "MissingTool $tool"; done
for executable in "$operator" "$builder" "$driver" "$helper"; do
    asl_is_executable "$executable" || asl_fail 23 "MissingExecutable $executable"
done
[[ -d $loader && $loader != *[$'\n\r\t ']* ]] || asl_fail 23 InvalidLoaderDirectory
operator_hash=$(sha256sum < "$operator")
builder_hash=$(sha256sum < "$builder")
[[ ${operator_hash%% *} == "$3" && ${builder_hash%% *} == "$5" ]] || asl_fail 23 ExecutableDigestMismatch
observe_resources || asl_fail 24 ObservationUnavailable
observe_memory || asl_fail 24 ObservationUnavailable
authorize_resources || { status=$?; asl_fail "$status" ProvisioningDenied; }
(( memory_kib >= ceiling_kib + 65536 )) || asl_fail 24 InadequateMemoryHeadroom
(( 1024 % page_kib == 0 )) || asl_fail 24 UnsupportedPageAlignment

mkdir -- "$results" || asl_fail 23 ResultsDirectoryUnavailable
work=$(mktemp -d -- "$results/.work.XXXXXXXX")
active=
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp -- "$root/docs/pass-03/qualification/structural-java.upatch" "$work/known.upatch"
printf 'bad upatch\n' > "$work/bad.upatch"
collect_environment || asl_fail 23 LoaderClosureUnavailable
printf 'budget_kib\treason\n' > "$results/unavailable.tsv"
infrastructure_failed=0
unavailable=0
sweep_status=0
sweep_budgets || sweep_status=$?
case $sweep_status in
    24) asl_fail 24 InadequateMemoryHeadroom ;;
    25) asl_fail 25 TrialInfrastructureFailure ;;
esac
run_diagnostics
[[ $(ulimit -Sl) == "$inherited_soft" && $(ulimit -Hl) == "$inherited_hard" ]] || asl_fail 24 ParentLimitsChanged
printf 'results=%s\n' "$results"
if (( unavailable )); then asl_fail 26 HardLimitInsufficient; fi
