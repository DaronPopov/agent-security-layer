#!/usr/bin/env bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "${BASH_SOURCE[0]}")/..")
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT

# Source real modules with caller state and output redirected independently.
(
    set +u
    trap ':' USR1
    trap -p > "$temp/traps.before"
    set +o > "$temp/options.before"
    original=$PWD
    for module in shell/core/process qualification/{policy,resources,experiments,report,diagnostics}; do
        # shellcheck source=/dev/null
        source "$root/$module.sh"
    done > "$temp/source.stdout" 2> "$temp/source.stderr"
    trap -p > "$temp/traps.after"
    set +o > "$temp/options.after"
    [[ $PWD == "$original" ]]
    cmp "$temp/traps.before" "$temp/traps.after"
    cmp "$temp/options.before" "$temp/options.after"
    [[ ! -s $temp/source.stdout && ! -s $temp/source.stderr ]]
)

"$root/shell/asl.sh" help > "$temp/stdout" 2> "$temp/stderr"
grep -q '^Usage: asl.sh help$' "$temp/stdout"
[[ ! -s $temp/stderr ]]

for arguments in 'exec' 'initialize' 'shutdown' 'reset' 'qualify-memlock'; do
    status=0
    "$root/shell/asl.sh" "$arguments" > "$temp/stdout" 2> "$temp/stderr" || status=$?
    [[ $status == 64 && ! -s $temp/stdout && -s $temp/stderr ]]
done
status=0
"$root/shell/asl.sh" help unexpected > "$temp/stdout" 2> "$temp/stderr" || status=$?
[[ $status == 64 && ! -s $temp/stdout && -s $temp/stderr ]]

# Only the qualification backend is stubbed. Exercise real entrypoints with a
# relocated repository and record each argument without shell interpretation.
fixture="$temp/layout with spaces"
mkdir -p -- "$fixture"/{shell/core,qualification,scripts/qualification}
cp -- "$root/shell/asl.sh" "$fixture/shell/"
cp -- "$root/shell/core/process.sh" "$fixture/shell/core/"
cp -- "$root/scripts/qualification/run.sh" "$fixture/scripts/qualification/"
cat > "$fixture/qualification/run.sh" <<'RUNNER'
#!/usr/bin/env bash
printf '%s\0' "$@"
printf 'fixture diagnostic\n' >&2
exit 26
RUNNER
chmod +x "$fixture/qualification/run.sh"
# shellcheck disable=SC2016
arguments=('/test results' '$HOME' 'a; echo injected' '*?[abc]' '$(false)' $'line\nbreak')
printf '%s\0' "${arguments[@]}" > "$temp/expected"
for entry in shell/asl.sh scripts/qualification/run.sh; do
    prefix=()
    if [[ $entry == shell/asl.sh ]]; then prefix=(qualify-memlock); fi
    status=0
    "$fixture/$entry" "${prefix[@]}" "${arguments[@]}" > "$temp/stdout" 2> "$temp/stderr" || status=$?
    [[ $status == 26 ]]
    cmp "$temp/expected" "$temp/stdout"
    grep -Fxq 'fixture diagnostic' "$temp/stderr"
done
chmod -x "$fixture/qualification/run.sh"
status=0
"$fixture/shell/asl.sh" qualify-memlock "${arguments[@]}" > "$temp/stdout" 2> "$temp/stderr" || status=$?
[[ $status == 69 && ! -s $temp/stdout && -s $temp/stderr ]]
printf 'Shell control regression passed\n'
