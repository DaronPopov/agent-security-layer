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
    readonly -a asl_deadline=(/usr/bin/timeout -k 1 5)
}
