#!/usr/bin/env bash
# PASS 09 command path retained for existing operator invocations.
set -euo pipefail
export PATH=/usr/bin:/bin
script=$(realpath -- "${BASH_SOURCE[0]}")
exec "${script%/scripts/qualification/run.sh}/qualification/run.sh" "$@"
