# Shell limits use KiB. Policy takes MiB; trial records use bytes and KiB.
load_policy() {
    backend=${RUNNER_BACKEND-inherited}
    hard_mib=${RUNNER_MEMLOCK_HARD_MIB-256}
    soft_mib=${RUNNER_MEMLOCK_SOFT_MIB-8}
    budget_list=${MEMLOCK_TEST_BUDGETS_MIB-'8 16 24 28 29 30 32 48 64 128 256'}
    repetitions=${TEST_REPETITIONS-10}
    seconds=${TEST_TIMEOUT_SECONDS-5}
    diagnostics=${TEST_DIAGNOSTICS-true}
    allow_unlimited=${ALLOW_UNLIMITED-false}
}

integer() {
    local value=$1 min=$2 max=$3
    [[ $value =~ ^(0|[1-9][0-9]{0,8})$ ]] && (( value >= min && value <= max ))
}

validate_policy() {
    [[ $backend == inherited ]] || return 21
    integer "$hard_mib" 8 1024 && integer "$soft_mib" 1 "$hard_mib" &&
        integer "$repetitions" 1 20 && integer "$seconds" 1 30 || return 20
    [[ $diagnostics == false || $diagnostics == true ]] || return 20
    [[ $allow_unlimited == false || $allow_unlimited == true ]] || return 20
    [[ $budget_list =~ ^[0-9]+([\ ][0-9]+)*$ && ${#budget_list} -le 128 ]] || return 20
    read -r -a budgets <<< "$budget_list"
    [[ ${budgets[0]} == 8 && ${#budgets[@]} -le 24 ]] || return 20
    local budget previous=0
    for budget in "${budgets[@]}"; do
        integer "$budget" "$((previous + 1))" "$hard_mib" || return 20
        previous=$budget
    done
    hard_kib=$((hard_mib * 1024))
    soft_kib=$((soft_mib * 1024))
    readonly backend hard_mib soft_mib budget_list repetitions seconds allow_unlimited diagnostics
    readonly hard_kib soft_kib
    readonly -a budgets
}
