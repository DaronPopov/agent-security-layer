# shellcheck shell=bash

register_tools() {
    readonly -a asl_tools=(
        'help|local|-'
        'capabilities|local|-'
        'session|local|-'
        'batch|packaged|PARALLELISM ADDRESS_SPACE_MIB JSON_ARGV ...'
        'batch-cgroup|packaged|PARALLELISM MEMORY_MIB JSON_ARGV ...'
        'authority observe|native|-'
        'artifact inspect|native|< ARTIFACT'
        'condition evaluate|native|PREFIX [RELEASE]'
        'selector compare|native|[LEFT_FIELDS] -- [RIGHT_FIELDS]'
        'digest normalize|native|OCI_SHA256_DIGEST'
        'guard compare-name|native|NAME EXPECTED_NAME'
        'qualify-memlock|operator|NEW_RESULTS_DIR OPERATOR OPERATOR_SHA256 BUILDER BUILDER_SHA256 LOADER_DIR'
    )
}

show_help() {
    local entry command scope grammar
    printf 'Usage: asl.sh help\n'
    for entry in "${asl_tools[@]:1}"; do
        IFS='|' read -r command scope grammar <<< "$entry"
        printf '       asl.sh %s' "$command"
        if [[ $grammar != - ]]; then printf ' %s' "$grammar"; fi
        printf '\n'
    done
}

show_capabilities() {
    local status=0 backend=missing available=false
    local entry command scope grammar separator=
    local -a deadline=("$@")
    if asl_is_executable "$asl_backend"; then
        "${deadline[@]}" "$asl_backend" probe "$asl_schema" </dev/null >/dev/null || status=$?
        case $status in
            0) backend=native-shirudo; available=true ;;
            "$asl_unavailable") backend=default ;;
            *) asl_fail "$asl_backend_error" 'ASL adapter probe failed.' ;;
        esac
    fi
    printf '{"schema":%s,"backend":"%s","tools":[' "$asl_schema" "$backend"
    for entry in "${asl_tools[@]}"; do
        IFS='|' read -r command scope grammar <<< "$entry"
        [[ $scope == native ]] || continue
        printf '%s{"command":"%s","implemented":true,"required_feature":"native-shirudo","available":%s}' \
            "$separator" "$command" "$available"
        separator=,
    done
    printf ']}\n'
}

registry_tool() {
    local expected=$1 entry command scope grammar
    for entry in "${asl_tools[@]}"; do
        IFS='|' read -r command scope grammar <<< "$entry"
        if [[ $scope == native && $command == "$expected" ]]; then return 0; fi
    done
    return 1
}

invoke_tool() {
    local mode=$1 command=$2
    shift 2
    asl_is_executable "$asl_backend" || asl_fail "$asl_unavailable" 'Build the ASL adapter before invoking a tool.'
    if [[ $mode == session ]]; then
        exec "${asl_session_tool_deadline[@]}" "$asl_backend" "${command%% *}" "${command#* }" "$@"
    fi
    exec "${asl_deadline[@]}" "$asl_backend" "${command%% *}" "${command#* }" "$@"
}

dispatch_request() {
    local first=${1-help} entry command scope grammar
    case $first in -h|--help) first=help ;; esac
    if (( $# )); then shift; fi
    for entry in "${asl_tools[@]}"; do
        IFS='|' read -r command scope grammar <<< "$entry"
        case $scope in
            native)
                [[ $command == "$first ${1-}" ]] || continue
                shift
                invoke_tool one-shot "$command" "$@"
                ;;
            local)
                [[ $command == "$first" ]] || continue
                (( $# == 0 )) || asl_fail "$asl_usage" 'Command takes no arguments.'
                case $command in
                    help) show_help ;;
                    capabilities) show_capabilities "${asl_deadline[@]}" ;;
                    session) start_session ;;
                esac
                return
                ;;
            packaged)
                [[ $command == "$first" ]] || continue
                local batch=$asl_root/target/release/asl-batch
                asl_is_executable "$batch" || asl_fail "$asl_unavailable" 'Use the ASL image for the packaged batch runner.'
                if [[ $first == batch-cgroup ]]; then
                    # shellcheck source=shell/control/batch-cgroup.sh
                    source "$asl_root/shell/control/batch-cgroup.sh"
                    batch_cgroup_available "${ASL_BATCH_CGROUP_ROOT-/sys/fs/cgroup}" ||
                        asl_fail "$asl_unavailable" 'Batch requires a writable delegated cgroup v2 parent with a finite memory cap and supervisor leaf.'
                    exec /usr/bin/env ASL_BATCH_CGROUP_MODE=1 "$batch" inside "$@"
                fi
                exec /usr/bin/env -u ASL_BATCH_CGROUP_MODE "$batch" inside "$@"
                ;;
            operator)
                [[ $command == "$first" ]] || continue
                (( $# == 6 )) || asl_fail "$asl_usage" 'qualify-memlock requires six arguments. See asl.sh help.'
                local runner=$asl_root/qualification/run.sh
                asl_is_executable "$runner" || asl_fail "$asl_unavailable" 'Memlock qualification runner is unavailable.'
                exec "$runner" "$@"
                ;;
        esac
    done
    asl_fail "$asl_usage" 'Unsupported command. See asl.sh help.'
}
