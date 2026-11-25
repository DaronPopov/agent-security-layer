# shellcheck shell=bash

asl_fail() {
    printf '%s\n' "$2" >&2
    exit "$1"
}

asl_is_executable() {
    [[ $1 == /* && -f $1 && -x $1 ]]
}

bootstrap_runtime() {
    local shell_directory=$1
    readonly asl_root=${shell_directory%/*}
    readonly asl_backend=$asl_root/target/release/asl-control
    # shellcheck source=shell/control/registry.sh
    source "$shell_directory/control/registry.sh"
}

load_constants() {
    readonly asl_schema=1 asl_usage=64 asl_unavailable=69 asl_backend_error=70
    readonly asl_max_seconds=300 asl_max_idle=30 asl_max_requests=256 asl_response_bytes=4096
    readonly -a asl_deadline=(/usr/bin/timeout -k 1 5)
    readonly -a asl_session_tool_deadline=(/usr/bin/timeout --foreground -k 1 5)
}

session_limit() {
    local value=$1 maximum=$2
    [[ $value =~ ^[1-9][0-9]{0,2}$ ]] && (( value <= maximum ))
}

start_session() {
    local duration=${ASL_SESSION_SECONDS-$asl_max_seconds} idle=${ASL_SESSION_IDLE_SECONDS-$asl_max_idle}
    local requests=${ASL_SESSION_REQUESTS-$asl_max_requests}
    if ! session_limit "$duration" "$asl_max_seconds" || ! session_limit "$idle" "$asl_max_idle" ||
        ! session_limit "$requests" "$asl_max_requests"; then
        asl_fail "$asl_usage" 'Invalid ASL session limits.'
    fi
    asl_is_executable "$asl_backend" && asl_is_executable /usr/bin/jq && asl_is_executable /usr/bin/base64 ||
        asl_fail "$asl_unavailable" 'Session requires the ASL adapter, jq and base64.'
    exec /usr/bin/timeout -k 1 "$duration" /bin/bash "$asl_root/shell/control/session.sh" "$idle" "$requests"
}
