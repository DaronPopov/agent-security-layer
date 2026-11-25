# shellcheck shell=bash
# The operator provisions a writable cgroup v2 subtree with memory enabled.
batch_cgroup_available() {
    local parent=$1 controllers ceiling
    [[ $parent == /* && -w $parent &&
       $(stat -f -c %T -- "$parent" 2>/dev/null) == cgroup2fs ]] || return 1
    read -r controllers < "$parent/cgroup.subtree_control" || return 1
    [[ " $controllers " == *" memory "* ]] || return 1
    read -r ceiling < "$parent/memory.max" || return 1
    [[ $ceiling =~ ^[1-9][0-9]*$ ]] || return 1
    grep -Fxq "$BASHPID" "$parent/supervisor/cgroup.procs"
}

batch_cgroup_run() {
    local parent=$1 limit=$2 identity=$3
    shift 3
    [[ $identity =~ ^asl-[a-f0-9-]{36}-[1-9][0-9]?$ ]] || exit 64
    local leaf=$parent/$identity status=0 phase=planned
    if [[ -e $leaf ]]; then
        printf 'ASL worker identity already exists: %s\n' "$leaf" >&2
        exit 76
    fi
    batch_cgroup_cleanup() {
        local original=$? attempt
        trap - EXIT
        trap '' TERM INT
        if [[ $phase == planned || ! -e $leaf ]]; then exit "$original"; fi
        if rmdir -- "$leaf" 2>/dev/null; then exit "$original"; fi
        if printf '1\n' > "$leaf/cgroup.kill"; then
            for ((attempt=0; attempt<20; attempt++)); do
                if rmdir -- "$leaf" 2>/dev/null; then exit "$original"; fi
                sleep .05
            done
        fi
        printf 'ASL worker cgroup cleanup unresolved: %s (primary status %s)\n' "$leaf" "$original" >&2
        exit 76
    }
    # shellcheck disable=SC2329 # Invoked by the EXIT trap.
    trap batch_cgroup_cleanup EXIT
    trap 'exit 143' TERM
    trap 'exit 130' INT
    phase=acquiring
    if ! mkdir -- "$leaf"; then
        phase=planned
        if [[ -e $leaf ]]; then exit 76; fi
        exit 74
    fi
    phase=owned
    printf '%s\n' "$limit" > "$leaf/memory.max" || exit 74
    printf '0\n' > "$leaf/memory.swap.max" || exit 74
    printf '1\n' > "$leaf/memory.oom.group" || exit 74
    [[ $(< "$leaf/memory.max") == "$limit" && $(< "$leaf/memory.swap.max") == 0 &&
       $(< "$leaf/memory.oom.group") == 1 ]] || exit 74
    phase=executing
    /usr/bin/timeout -k 1 5 /bin/bash -euc '
        leaf=$1
        shift
        printf "%s\n" "$$" > "$leaf/cgroup.procs"
        exec /usr/bin/setpriv --no-new-privs \
            --landlock-access fs:write-file,truncate,remove-dir,remove-file,make-dir,make-reg,make-char,make-block,make-sock,make-fifo,make-sym,refer \
            -- "$@"
    ' _ "$leaf" "$@" || status=$?
    if (( status == 137 )) && awk '$1=="oom_kill" && $2>0 {killed=1} $1=="oom" && $2>0 {oom=1} END {exit !(oom && killed)}' "$leaf/memory.events.local"; then
        printf 'ASL worker was killed after a local cgroup OOM\n' >&2
        exit 75
    fi
    exit "$status"
}
