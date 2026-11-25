observe_resources() {
    inherited_soft=$(ulimit -Sl)
    inherited_hard=$(ulimit -Hl)
    page_bytes=$(getconf PAGESIZE)
    integer "$page_bytes" 1024 1048576 && (( page_bytes % 1024 == 0 )) || return 24
    page_kib=$((page_bytes / 1024))
}

observe_memory() {
    host_kib=$(awk '$1 == "MemAvailable:" { print $2 }' /proc/meminfo)
    group_path=$(sed -n 's/^0:://p' /proc/self/cgroup)
    [[ $group_path == /* && $group_path != *'/../'* ]] || return 24
    [[ $(stat -fc %T /sys/fs/cgroup) == cgroup2fs && -d /sys/fs/cgroup$group_path ]] || return 24
    [[ $host_kib =~ ^[0-9]{1,15}$ ]] || return 24
    memory_kib=$host_kib
    cgroup_memory=()
    local group=/sys/fs/cgroup${group_path%/} limit current
    while :; do
        if [[ -e $group/memory.max ]]; then
            read -r limit < "$group/memory.max" || return 24
            read -r current < "$group/memory.current" || return 24
            cgroup_memory+=("$group $limit $current")
            [[ $current =~ ^[0-9]{1,18}$ ]] || return 24
            if [[ $limit != max ]]; then
                [[ $limit =~ ^[0-9]{1,18}$ ]] || return 24
                local free_kib=$(((limit - current) / 1024))
                if (( free_kib < memory_kib )); then memory_kib=$free_kib; fi
            fi
        fi
        [[ $group != /sys/fs/cgroup ]] || break
        group=${group%/*}
    done
}

authorize_resources() {
    local field
    [[ $EUID != 0 && $(id -g) != 0 ]] || return 22
    for field in CapEff CapPrm CapAmb; do
        [[ $(awk -v key="$field:" '$1 == key { print $2 }' /proc/self/status) == 0000000000000000 ]] ||
            return 22
    done
    ceiling_kib=$hard_kib
    if [[ $inherited_hard == unlimited ]]; then
        [[ $allow_unlimited == true ]] || return 22
    else
        integer "$inherited_hard" 0 999999999 || return 24
        if (( inherited_hard < ceiling_kib )); then ceiling_kib=$inherited_hard; fi
    fi
    readonly inherited_hard inherited_soft ceiling_kib page_kib page_bytes
}

provision_trial() {
    local trial_soft=$1
    ulimit -Sl "$trial_soft" && ulimit -Hl "$ceiling_kib" || return 22
    [[ $(ulimit -Sl) == "$trial_soft" && $(ulimit -Hl) == "$ceiling_kib" ]] || return 24
}
