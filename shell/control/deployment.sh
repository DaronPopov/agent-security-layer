# shellcheck shell=bash
# Local checks for the v1 OCI delegated batch envelope. Host ancestors and
# operator ownership of the namespace and subtree require external verification.
deployment_unsatisfied() {
    printf 'deployment-v1\tunsatisfied\t%s\n' "$1" >&2
    return 1
}

deployment_unavailable() {
    printf 'deployment-v1\tunavailable\t%s\n' "$1" >&2
    return 1
}

deployment_delegated_v1() {
    local parent=$1 field value mount_options profile membership entry
    [[ $parent == /sys/fs/cgroup ]] || { deployment_unsatisfied cgroup-path; return; }
    [[ $(stat -f -c %T -- "$parent" 2>/dev/null) == cgroup2fs && -w $parent ]] ||
        { deployment_unavailable delegation; return; }

    [[ $EUID == 10001 && $(id -g) == 10001 && $(id -G) == 10001 ]] ||
        { deployment_unsatisfied identity; return; }
    for field in CapInh CapEff CapPrm CapAmb CapBnd NoNewPrivs Seccomp; do
        value=$(awk -v key="$field:" '$1 == key {print $2}' /proc/self/status)
        [[ -n $value ]] || { deployment_unavailable "$field"; return; }
        case $field:$value in
            Cap*:0000000000000000|NoNewPrivs:1|Seccomp:2) ;;
            *) deployment_unsatisfied "$field"; return ;;
        esac
    done
    IFS= read -r profile < /proc/self/attr/current ||
        { deployment_unavailable apparmor; return; }
    [[ $profile == 'docker-default (enforce)' ]] ||
        { deployment_unsatisfied apparmor; return; }
    mount_options=$(awk '$5 == "/" {print $6}' /proc/self/mountinfo)
    [[ ,$mount_options, == *,ro,* ]] || { deployment_unsatisfied rootfs; return; }
    [[ $(awk -F: 'NR > 2 {gsub(/ /, "", $1); print $1}' /proc/net/dev) == lo ]] ||
        { deployment_unsatisfied network; return; }
    [[ ! -e /var/run/docker.sock && ! -e /run/docker.sock ]] ||
        { deployment_unsatisfied docker-socket; return; }
    [[ $(ulimit -Sl) == 8192 && $(ulimit -Hl) == 8192 ]] ||
        { deployment_unsatisfied memlock; return; }

    IFS= read -r membership < /proc/self/cgroup ||
        { deployment_unavailable membership; return; }
    [[ $membership == 0::/supervisor ]] || { deployment_unsatisfied membership; return; }
    IFS= read -r value < "$parent/cgroup.subtree_control" ||
        { deployment_unavailable controllers; return; }
    for field in memory cpu pids; do
        [[ " $value " == *" $field "* ]] || { deployment_unsatisfied "$field-controller"; return; }
    done
    [[ -w $parent/cgroup.procs && -w $parent/supervisor/cgroup.procs ]] ||
        { deployment_unavailable migration; return; }
    # With an empty invocation, there must be no workers and only this process
    # in the supervisor leaf. Read with Bash so the check creates no child.
    value=$(< "$parent/supervisor/cgroup.procs") ||
        { deployment_unavailable supervisor; return; }
    [[ $value == "$BASHPID" ]] || { deployment_unsatisfied supervisor; return; }
    for entry in "$parent"/*; do
        if [[ -d $entry ]]; then
            [[ $entry == "$parent/supervisor" ]] ||
                { deployment_unsatisfied populated-subtree; return; }
        elif [[ -w $entry ]]; then
            case ${entry##*/} in
                cgroup.procs|cgroup.threads|cgroup.subtree_control) ;;
                *) deployment_unsatisfied writable-parent-control; return ;;
            esac
        fi
    done
    deployment_limit "$parent" memory.max 536870912 &&
        deployment_limit "$parent" memory.swap.max 0 &&
        deployment_limit "$parent" cpu.max '200000 100000' &&
        deployment_limit "$parent" pids.max 128
}

deployment_limit() {
    local parent=$1 field=$2 expected=$3 value
    IFS= read -r value < "$parent/$field" ||
        { deployment_unavailable "$field"; return; }
    [[ $value == "$expected" && ! -w $parent/$field ]] ||
        { deployment_unsatisfied "$field"; return; }
}
