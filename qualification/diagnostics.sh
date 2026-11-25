# Separate trials. strace delays syscall entry and exit to sample both phases.
diagnose() {
    local kib=$1 class=$2 target=$operator
    local -a args
    case $class in
        version) args=(version) ;;
        help) args=(help) ;;
        builder) target=$builder; args=(--help) ;;
        known) args=(upatch info --json known.upatch) ;;
        malformed) args=(upatch info --json bad.upatch) ;;
    esac
    local path=$results/diagnostics/$kib-$class
    local tracer tracee _ignored status=0 sequence
    mkdir -p -- "$path"
    printf 'budget_kib\t%s\nhard_kib\t%s\n' "$kib" "$ceiling_kib" > "$path/limits"
    (
        provision_trial "$kib" || exit "$?"
        cd -- "$work" || exit 23
        exec /usr/bin/timeout -k 1 "$((seconds + 2))" setpriv --no-new-privs \
            env -i PATH=/usr/bin:/bin LC_ALL=C HOME="$work" LD_LIBRARY_PATH="$loader" \
            strace -e trace=mlockall -e inject=mlockall:delay_enter=180ms:delay_exit=180ms \
            -o "$path/mlockall" "$target" "${args[@]}"
    ) >/dev/null 2>/dev/null &
    active=$!
    for ((sequence=0; sequence<1000; sequence++)); do
        kill -0 "$active" 2>/dev/null || break
        tracer='' tracee=''
        { read -r tracer _ignored < "/proc/$active/task/$active/children"; } 2>/dev/null || :
        if [[ -n $tracer ]]; then
            { read -r tracee _ignored < "/proc/$tracer/task/$tracer/children"; } 2>/dev/null || :
        fi
        if [[ -n $tracee && -r /proc/$tracee/status ]]; then
            awk -v stamp="$EPOCHREALTIME" '/^Vm(Size|RSS|Lck):/ {printf "%s\t%s\n", stamp, $0}' \
                "/proc/$tracee/status" 2>/dev/null >> "$path/samples.tsv" || :
        fi
        sleep 0.02
    done
    wait "$active" || status=$?
    active=
    printf '%s\n' "$status" > "$path/status"
}

run_diagnostics() {
    if [[ $diagnostics == false ]]; then
        printf "%s\n" DiagnosticsDisabled > "$results/diagnostics-status"
        return
    fi
    if ! command -v strace >/dev/null; then
        printf '%s\n' StraceUnavailable > "$results/diagnostics-status"
        return
    fi
    if (( ceiling_kib >= 8192 )); then
        local class low high
        while IFS=$'\t' read -r class _low high; do
            [[ $class != command ]] || continue
            diagnose 8192 "$class"
            if (( high > 8192 )); then diagnose "$high" "$class"; fi
        done < "$results/brackets.tsv"
    fi
}
