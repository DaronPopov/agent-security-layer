# shellcheck shell=bash

register_tools() {
    readonly -a asl_tools=(
        'help|local|-'
        'capabilities|local|-'
        'authority observe|native|-'
        'artifact inspect|native|< ARTIFACT'
        'condition evaluate|native|PREFIX [RELEASE]'
        'selector compare|native|[LEFT_FIELDS] -- [RIGHT_FIELDS]'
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
    if asl_is_executable "$asl_backend"; then
        "${asl_deadline[@]}" "$asl_backend" probe "$asl_schema" </dev/null >/dev/null || status=$?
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
                asl_is_executable "$asl_backend" || asl_fail "$asl_unavailable" 'Build the ASL adapter before invoking a tool.'
                exec "${asl_deadline[@]}" \
                    "$asl_backend" "$first" "${command#* }" "$@"
                ;;
            local)
                [[ $command == "$first" ]] || continue
                (( $# == 0 )) || asl_fail "$asl_usage" 'Command takes no arguments.'
                case $command in
                    help) show_help ;;
                    capabilities) show_capabilities ;;
                esac
                return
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
