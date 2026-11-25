# shellcheck shell=bash
# This contract is applied by the operator's Docker CLI, never by ASL.
asl_container_flags() {
    local hard=$1 memory=${2-512m}
    docker_flags=(
        --rm --init --interactive --pull never --platform linux/amd64
        --user 10001:10001 --network none --cgroupns private
        --cap-drop ALL --security-opt no-new-privileges=true
        --cpus 2 --pids-limit 128
        --read-only --log-driver none --stop-timeout 8
        --ulimit "memlock=8388608:$hard"
    )
    if [[ -n $memory ]]; then docker_flags+=(--memory "$memory" --memory-swap "$memory"); fi
}

asl_image_reference() {
    [[ $1 =~ ^[a-zA-Z0-9][a-zA-Z0-9._/:@-]{0,255}$ ]]
}
