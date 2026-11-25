# shellcheck shell=bash
# The operator provisions a writable cgroup v2 subtree with memory enabled.
batch_cgroup_available() {
    local parent=$1 controllers
    [[ $parent == /* && -w $parent &&
       $(stat -f -c %T -- "$parent" 2>/dev/null) == cgroup2fs ]] || return 1
    read -r controllers < "$parent/cgroup.subtree_control" || return 1
    [[ " $controllers " == *" memory "* ]]
}

batch_cgroup_run() (
    local parent=$1 limit=$2
    shift 2
    local leaf status=0
    leaf=$(mktemp -d -- "$parent/asl.XXXXXXXXXXXX") || exit 74
    batch_cgroup_cleanup() {
        local original=$? attempt
        trap - EXIT
        if rmdir -- "$leaf" 2>/dev/null; then exit "$original"; fi
        if printf '1\n' > "$leaf/cgroup.kill"; then
            for ((attempt=0; attempt<20; attempt++)); do
                if rmdir -- "$leaf" 2>/dev/null; then exit "$original"; fi
                sleep .05
            done
        fi
        printf 'ASL worker cgroup cleanup failed: %s\n' "$leaf" >&2
        exit 74
    }
    # shellcheck disable=SC2329 # Invoked by the EXIT trap.
    trap batch_cgroup_cleanup EXIT
    printf '%s\n' "$limit" > "$leaf/memory.max" || exit 74
    printf '0\n' > "$leaf/memory.swap.max" || exit 74
    [[ $(< "$leaf/memory.max") == "$limit" && $(< "$leaf/memory.swap.max") == 0 ]] || exit 74
    /usr/bin/timeout -k 1 5 /bin/bash -euc '
        leaf=$1
        shift
        printf "%s\n" "$$" > "$leaf/cgroup.procs"
        exec /usr/bin/setpriv --no-new-privs \
            --landlock-access fs:write-file,truncate,remove-dir,remove-file,make-dir,make-reg,make-char,make-block,make-sock,make-fifo,make-sym,refer \
            -- "$@"
    ' _ "$leaf" "$@" || status=$?
    if (( status == 137 )) && awk '$1=="oom_kill" && $2>0 {oom=1} END {exit !oom}' "$leaf/memory.events"; then
        printf 'ASL worker exceeded its cgroup memory cap\n' >&2
        exit 75
    fi
    exit "$status"
)
