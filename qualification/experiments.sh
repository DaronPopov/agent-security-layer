controlled() {
    env -i PATH=/usr/bin:/bin LC_ALL=C HOME="$work" LD_LIBRARY_PATH="$loader" "$@"
}

cleanup() {
    if [[ -n $active ]]; then
        kill -TERM -- "-$active" 2>/dev/null || kill -TERM "$active" 2>/dev/null || :
        sleep 0.1
        kill -KILL -- "-$active" 2>/dev/null || :
        wait "$active" 2>/dev/null || :
    fi
    rm -rf -- "$work"
}

run_trial() {
    local phase=$1 kib=$2 class=$3 rep=$4 target=$operator initial=$soft_kib
    local relative=trials/$phase-$kib-$class-$rep directory started ended status=0
    local outcome=RunnerFailure code=- signal=- startup=- asl_us=- driver_us=- verified=- observed_soft=- observed_hard=-
    dispatch=Unconfirmed
    if [[ $class == builder ]]; then target=$builder; fi
    if (( initial > kib )); then initial=$kib; fi
    directory=$results/$relative
    mkdir -p -- "$directory" || return 25
    started=${EPOCHREALTIME/./}
    (
        provision_trial "$initial" || exit "$?"
        cd -- "$work" || exit 23
        exec /usr/bin/timeout -k 1 "$((seconds + 2))" /usr/bin/setpriv --no-new-privs \
            /usr/bin/env -i PATH=/usr/bin:/bin LC_ALL=C HOME="$work" LD_LIBRARY_PATH="$loader" \
            "$driver" "$helper" "$target" "$class" "$((kib * 1024))" "$((initial * 1024))" \
            "$((ceiling_kib * 1024))" "$seconds" "$directory"
    ) > "$directory/driver.tsv" 2> "$directory/driver.stderr" &
    active=$!
    wait "$active" || status=$?
    active=
    ended=${EPOCHREALTIME/./}
    case $status in
        0)
            IFS=$'\t' read -r outcome code signal startup asl_us driver_us verified observed_soft observed_hard \
                < "$directory/driver.tsv" || { outcome=RunnerFailure; status=25; } ;;
        22) outcome=ProvisioningDenied ;;
        24) outcome=EffectiveLimitsMismatch ;;
        124|137) outcome=OuterTimeout ;;
    esac
    classify_dispatch "$class" "$outcome" "$code" "$startup" "$directory"
    if [[ $dispatch != Unconfirmed ]]; then startup=PassedToDispatch; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$phase" "$kib" "$class" "$rep" "$status" "$outcome" "$code" "$signal" "$startup" \
        "$asl_us" "$driver_us" "$verified" "$observed_soft" "$observed_hard" "$((ended - started))" "$dispatch" "$relative" >> "$results/trials.tsv" || return 25
    case $outcome in
        Completed|TargetExec|Timeout|OutputCap) ;;
        *) infrastructure_failed=1 ;;
    esac
    if [[ $dispatch != Unconfirmed ]]; then ((++dispatch_count)); fi
    if [[ $startup == MemoryLockFailed ]]; then ((++lock_failures)); fi
}

run_batch() {
    local phase=$1 kib=$2 class=$3 trial
    dispatch_count=0 lock_failures=0
    for ((trial=1; trial<=repetitions; trial++)); do
        run_trial "$phase" "$kib" "$class" "$trial" || return 25
        if (( infrastructure_failed )); then return 0; fi
    done
}

sweep_budgets() {
    local mib kib class low high mid step
    local -A failed=() passed=()
    local -a classes=(version help builder known malformed)
    for mib in "${budgets[@]}"; do
        kib=$((mib * 1024))
        if (( kib > ceiling_kib )); then
            printf '%s\tHardLimitInsufficient\n' "$kib" >> "$results/unavailable.tsv"
            unavailable=1
            continue
        fi
        observe_memory && (( memory_kib >= ceiling_kib + 65536 )) || return 24
        for class in "${classes[@]}"; do
            run_batch sweep "$kib" "$class" || return 25
            if (( infrastructure_failed )); then return 25; fi
            if (( lock_failures == repetitions )) && [[ ! ${passed[$class]+set} ]]; then
                failed[$class]=$kib
            elif (( dispatch_count == repetitions )) && [[ ! ${passed[$class]+set} ]]; then
                passed[$class]=$kib
            fi
        done
    done
    printf 'command\tall_lock_fail_kib\tall_dispatch_kib\n' > "$results/brackets.tsv"
    for class in "${classes[@]}"; do
        low=${failed[$class]:-0}
        high=${passed[$class]:-0}
        if (( low > 0 && high > low )); then
            for ((step=0; step<20 && high-low>page_kib; step++)); do
                mid=$((((low + high) / 2 / page_kib) * page_kib))
                run_batch refine "$mid" "$class" || return 25
                if (( infrastructure_failed )); then return 25; fi
                if (( dispatch_count == repetitions )); then high=$mid
                elif (( lock_failures == repetitions )); then low=$mid
                else break
                fi
            done
        fi
        printf '%s\t%s\t%s\n' "$class" "$low" "$high" >> "$results/brackets.tsv"
    done
}
