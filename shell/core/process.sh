# shellcheck shell=bash

asl_fail() {
    printf '%s\n' "$2" >&2
    exit "$1"
}

asl_is_executable() {
    [[ $1 == /* && -f $1 && -x $1 ]]
}
