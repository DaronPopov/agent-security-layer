#!/usr/bin/env bash
set -euo pipefail
export PATH=/usr/bin:/bin
script=$(realpath -- "${BASH_SOURCE[0]}")
directory=${script%/*}
# shellcheck source=shell/core/process.sh
source "$directory/core/process.sh"

usage() {
    printf '%s\n' \
        'Usage: asl.sh help' \
        '       asl.sh qualify-memlock NEW_RESULTS_DIR OPERATOR OPERATOR_SHA256 BUILDER BUILDER_SHA256 LOADER_DIR'
}

case ${1-help} in
    help|-h|--help)
        (( $# <= 1 )) || asl_fail 64 'Help takes no arguments.'
        usage
        ;;
    qualify-memlock)
        shift
        (( $# == 6 )) || asl_fail 64 'qualify-memlock requires six arguments. See asl.sh help.'
        runner=${directory%/*}/qualification/run.sh
        asl_is_executable "$runner" || asl_fail 69 'Memlock qualification runner is unavailable.'
        exec "$runner" "$@"
        ;;
    *) asl_fail 64 'Unsupported command. See asl.sh help.' ;;
esac
