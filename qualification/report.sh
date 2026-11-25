collect_environment() {
    {
        printf 'backend=%s\nrequested_hard_kib=%s\nrequested_initial_soft_kib=%s\ninherited_soft_kib=%s\ninherited_hard_kib=%s\ntrial_ceiling_kib=%s\n' \
            "$backend" "$hard_kib" "$soft_kib" "$inherited_soft" "$inherited_hard" "$ceiling_kib"
        printf 'budget_mib=%s\nrepetitions=%s\ntimeout_seconds=%s\nallow_inherited_unlimited=%s\npage_bytes=%s\nhost_available_kib=%s\nminimum_cgroup_host_headroom_kib=%s\ncgroup=%s\n' \
            "$budget_list" "$repetitions" "$seconds" "$allow_unlimited" "$page_bytes" "$host_kib" "$memory_kib" "$group_path"
        printf "cgroup_memory_path_max_current=%s\n" "${cgroup_memory[@]}"
        printf "diagnostics=%s\n" "$diagnostics"
        uname -srmo
        id
        grep -E '^(Uid|Gid|Cap(Inh|Eff|Prm|Amb|Bnd)|NoNewPrivs|Seccomp):' /proc/self/status
        for ns in user mnt pid cgroup; do printf '%s=%s\n' "$ns" "$(readlink "/proc/self/ns/$ns")"; done
    } > "$results/environment"
    sha256sum -- "$operator" "$builder" "$driver" "$helper" "$work/known.upatch" "$work/bad.upatch" > "$results/inputs.sha256"
    controlled timeout 5 ldd "$operator" > "$results/operator.ldd" || return 23
    controlled timeout 5 ldd "$builder" > "$results/builder.ldd" || return 23
    local library
    while IFS= read -r library; do
        sha256sum -- "$library" || return 23
    done < <(awk '$3 ~ /^\// {print $3} $1 ~ /^\// {print $1}' "$results/"*.ldd | sort -u) > "$results/loader.sha256"
    if grep -q 'not found' "$results/"*.ldd; then return 23; fi
    printf 'phase\tbudget_kib\tcommand\trepetition\tdriver_status\toutcome\texit_code\tsignal\tstartup\tasl_us\tdriver_us\tverified_soft_bytes\tinitial_soft_bytes\thard_bytes\twall_us\tdispatch\trecord_path\n' > "$results/trials.tsv"
}

classify_dispatch() {
    local class=$1 outcome=$2 code=$3 startup=$4 directory=$5
    [[ $outcome == Completed && $startup == Unconfirmed ]] || return 0
    case $class in
        version)
            if [[ $code == 0 ]] &&
                grep -q '^shirudo (' "$directory/stdout" &&
                grep -Eq '^version-id: [0-9a-f]{64}$' "$directory/stdout"; then dispatch=VersionReported; fi ;;
        help)
            if [[ $code == 0 ]] && grep -Fq "usage: shirudo <command>" "$directory/stderr"; then dispatch=OperatorHelpReported; fi ;;
        builder)
            if [[ $code == 0 ]] &&
                grep -qiE '^usage:[[:space:]]+shirudo build ' "$directory/stdout" "$directory/stderr"; then dispatch=BuilderHelpReported; fi ;;
        known)
            if [[ $code == 0 ]] && jq -e -s 'length == 1 and (.[0] |
                .schema == 1 and .path == "known.upatch" and .type == "load" and
                .payload_type == "java" and .file_size == 704)' "$directory/stdout" >/dev/null 2>&1; then dispatch=KnownArtifactReported; fi ;;
        malformed)
            if [[ $code == 1 ]] && grep -Fxq 'upatch info: bad.upatch: Invalid argument' "$directory/stderr"; then dispatch=MalformedRejected; fi ;;
    esac
}
