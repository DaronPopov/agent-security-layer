#!/bin/bash
# Internal worker. Its caller owns the outer monotonic process-group deadline.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
directory=${BASH_SOURCE[0]%/*}
# shellcheck source=shell/core/process.sh
source "$directory/../core/process.sh"
bootstrap_runtime "${directory%/*}"
load_constants
register_tools

initialize_session() {
    if [[ $# != 2 ]] || ! session_limit "$1" "$asl_max_idle" || ! session_limit "$2" "$asl_max_requests"; then
        asl_fail "$asl_usage" 'Invalid ASL session worker limits.'
    fi
    readonly session_idle=$1 session_limit_count=$2
    session_state=CREATED
    if ! jq --raw-output0 -n empty >/dev/null 2>&1 ||
        ! "${asl_session_tool_deadline[@]}" "$asl_backend" session-probe "$asl_schema" </dev/null >/dev/null 2>&1; then
        asl_fail "$asl_unavailable" 'Session requires a matching adapter and jq 1.7 or later.'
    fi
    trap 'shutdown_session; exit 130' INT
    trap 'shutdown_session; exit 143' TERM
    session_count=0
    session_tool_active=0
    session_state=READY
}

respond() {
    local id=$1 kind=$2 payload=$3 record
    if [[ $kind == ok ]]; then
        record=$(jq -cn --argjson id "$id" --argjson result "$payload" \
            '{schema:1,$id,ok:true,$result}') || return 74
    else
        record=$(jq -cn --argjson id "$id" --arg code "$payload" \
            '{schema:1,$id,ok:false,error:{$code}}') || return 74
    fi
    (( ${#record} + 1 <= asl_response_bytes )) || return 74
    printf '%s\n' "$record" 2>/dev/null
}

tool_error() {
    case $1 in
        5|6) printf '%s' invalid_tool_output ;;
        64) printf '%s' invalid_arguments ;;
        75) printf '%s' resource_exhausted ;;
        65) printf '%s' invalid_data ;;
        69) printf '%s' unavailable ;;
        74) printf '%s' io_failure ;;
        124|137) printf '%s' tool_timeout ;;
        *) printf '%s' backend_failure ;;
    esac
}

invoke_request() {
    local request=$1 tool=$2
    if [[ $tool == 'artifact inspect' ]]; then
        jq -r '.args.base64' <<< "$request" | base64 -d |
            (invoke_tool session "$tool")
    else
        jq --raw-output0 '.args[]' <<< "$request" |
            {
                local -a argv=()
                mapfile -d '' -t argv
                invoke_tool session "$tool" "${argv[@]}" </dev/null
            }
    fi
}

send_tool_result() {
    local id=$1 op=$2 request=$3 tool=$4 output status=0
    session_tool_active=1
    output=$(
        exec 2>/dev/null
        {
            if [[ $op == capabilities ]]; then
                (show_capabilities "${asl_session_tool_deadline[@]}") </dev/null
            else
                invoke_request "$request" "$tool"
            fi
        } | "$asl_backend" capture "$asl_schema"
    ) || status=$?
    session_tool_active=0
    if (( status != 0 )); then
        respond "$id" error "$(tool_error "$status")"
    elif ! jq -es --arg op "$op" --arg tool "$tool" '
        length == 1 and (.[0] | type == "object" and .schema == 1 and
          (if $op == "invoke" then .command == $tool else (.tools | type == "array") end))' \
        <<< "$output" >/dev/null 2>&1; then
        respond "$id" error invalid_tool_output
    else
        respond "$id" ok "$output"
    fi
}

reset_session() {
    local id=$1
    # Dispatch is serial. No tool or frame reader is outstanding at this boundary.
    [[ $session_state == READY && $session_tool_active == 0 ]] || return 70
    respond "$id" ok "{\"state\":\"ready\",\"requests_used\":$session_count,\"request_limit\":$session_limit_count}"
}

dispatch_session_request() {
    local frame=$1 request id op tool metadata
    request=$(jq -cs -f "$directory/session-request.jq" <<< "$frame" 2>/dev/null) ||
        { respond null error malformed_json; return; }
    metadata=$(jq -r '[(.id | tojson), (if has("error") then "error" else .op end),
        (.error // (.tool | tojson))] | @tsv' <<< "$request") || return 74
    IFS=$'\t' read -r id op tool <<< "$metadata" || return 74
    case $op in
        error) respond "$id" error "$tool" ;;
        invoke)
            # Use encoded JSON for matching so NUL or trailing LF cannot alter lookup.
            tool=${tool#\"}; tool=${tool%\"}
            if registry_tool "$tool"; then
                send_tool_result "$id" "$op" "$request" "$tool"
            else respond "$id" error unknown_tool; fi
            ;;
        capabilities) send_tool_result "$id" "$op" "$request" '' ;;
        reset) reset_session "$id" ;;
        shutdown)
            session_state=SHUTTING_DOWN
            respond "$id" ok '{"state":"closed"}'
            ;;
    esac
}

receive_frame() {
    /usr/bin/timeout --foreground -k 1 "$session_idle" "$asl_backend" read-frame "$asl_schema" 2>/dev/null
}

serve_requests() {
    local frame status
    while (( session_count < session_limit_count )); do
        status=0
        frame=$(receive_frame) || status=$?
        case $status in
            0) ;;
            3) return 0 ;;
            4) respond null error partial_frame; return 65 ;;
            5) respond null error frame_too_large; return 65 ;;
            6) respond null error invalid_frame_encoding; return 65 ;;
            124|137) respond null error idle_timeout; return 124 ;;
            *) return 74 ;;
        esac
        ((++session_count))
        dispatch_session_request "$frame" || return 74
        unset frame
        if [[ $session_state == SHUTTING_DOWN ]]; then return 0; fi
    done
    return 75
}

shutdown_session() {
    session_state=CLOSED
}

initialize_session "$@"
status=0
serve_requests || status=$?
shutdown_session
exit "$status"
