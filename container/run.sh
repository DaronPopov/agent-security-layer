#!/bin/bash
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
directory=$(realpath -- "$(dirname -- "$0")")
# shellcheck source=container/runtime.sh
source "$directory/runtime.sh"

case ${1-} in
    production)
        shift
        asl_container_flags 8388608
        image=${ASL_PRODUCTION_IMAGE-asl:pass13-production}
        asl_image_reference "$image" || exit 64
        exec docker run "${docker_flags[@]}" "$image" "$@"
        ;;
    delegated-batch)
        shift
        runtime=${ASL_DELEGATED_RUNTIME-}
        parent=${ASL_BATCH_CGROUP_ROOT-/sys/fs/cgroup}
        [[ $runtime =~ ^[a-zA-Z0-9._-]+$ && $parent == /* ]] || {
            printf '%s\n' 'Delegated batch requires an operator-configured ASL_DELEGATED_RUNTIME.' >&2
            exit 64
        }
        image=${ASL_PRODUCTION_IMAGE-asl:pass13-production}
        asl_image_reference "$image" || exit 64
        asl_container_flags 8388608 ""
        exec docker run "${docker_flags[@]}" --runtime "$runtime" \
            --env "ASL_BATCH_CGROUP_ROOT=$parent" "$image" batch-cgroup "$@"
        ;;
    baseline|authorized-sweep)
        (( $# == 1 )) || exit 64
        hard=8388608
        if [[ $1 == authorized-sweep ]]; then hard=268435456; fi
        asl_container_flags "$hard"
        image=${ASL_QUALIFICATION_IMAGE-asl:pass13-qualification}
        asl_image_reference "$image" || exit 64
        exec docker run "${docker_flags[@]}" \
            --tmpfs /tmp:rw,noexec,nosuid,nodev,size=48m,mode=1777 \
            --env "ASL_EXPECTED_HARD_KIB=$((hard / 1024))" "$image"
        ;;
    *)
        printf 'Usage: %s {production [ASL_ARGS...]|delegated-batch BATCH_ARGS...|baseline|authorized-sweep}\n' "$0" >&2
        exit 64
        ;;
esac
