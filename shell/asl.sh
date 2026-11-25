#!/bin/bash
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
unset BASH_ENV ENV LD_PRELOAD LD_LIBRARY_PATH LD_AUDIT
entry=$(realpath -- "${BASH_SOURCE[0]}")
# shellcheck source=shell/core/process.sh
source "${entry%/*}/core/process.sh"

bootstrap_runtime "${entry%/*}"
load_constants
register_tools
dispatch_request "$@"
