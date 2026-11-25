#!/bin/bash
set -euo pipefail
root=$(realpath -- "$(dirname -- "$0")/..")
# shellcheck source=container/runtime.sh
source "$root/container/runtime.sh"
image=$1
asl_image_reference "$image"
asl_container_flags 8388608
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT

docker run "${docker_flags[@]}" "$image" batch 2 128 \
    '["guard","compare-name","shirudo_bpffs_s","shirudo_bpffs_sb"]' \
    '["condition","evaluate","6.8","6.8.12"]' \
    '["authority","observe"]' > "$out/results"
jq -es 'length==3 and .[0].command=="guard compare-name" and .[0].outcome=="matched" and
    .[1].command=="condition evaluate" and .[1].outcome=="matched" and
    .[2].command=="authority observe" and .[2].hard_bytes==8388608' "$out/results" >/dev/null

rc=0
docker run "${docker_flags[@]}" "$image" batch 2 128 \
    '["session"]' '["condition","evaluate","6.8","6.8.12"]' >"$out/mixed" 2>"$out/errors" || rc=$?
[[ $rc == 1 ]]
jq -es 'length==1 and .[0].outcome=="matched"' "$out/mixed" >/dev/null
grep -Fq 'ASL job 1 failed' "$out/errors"

# The trusted operator probe substitutes Bash for the adapter in this invocation.
# The production supervisor always supplies the fixed ASL adapter path.
docker run "${docker_flags[@]}" --tmpfs /tmp:rw,noexec,nosuid,nodev,size=1m,mode=1777 \
    --entrypoint /bin/bash "$image" -euc '
    cd /tmp
    printf "%s\n" '\''test "$(ulimit -Sv):$(ulimit -Hv)" = 32768:32768 || exit 91'\'' \
        '\''printf "verified 32 MiB address-space limit\n"'\'' \
        '\''printf -v payload "%*s" 100663296 x'\'' > condition
    rc=0
    /bin/bash /opt/asl/shell/control/batch-worker.sh /bin/bash 32m \
        '\''["condition","evaluate"]'\'' || rc=$?
    test "$rc" != 0 && test "$rc" != 91
    test -x /opt/asl/target/release/asl-batch
    test ! -S /run/docker.sock
    test -n "$(find /usr/share/asl/batch-licenses -name "LICENSE*" -type f -print -quit)"
    cd /opt/asl
    sha256sum --check /usr/share/asl/executables.sha256
' >"$out/probe" 2>"$out/probe-errors"
grep -Fxq 'verified 32 MiB address-space limit' "$out/probe"
grep -Fq 'cannot allocate' "$out/probe-errors"
printf '%s\n' 'Packaged batch, per-worker address-space limit and failure isolation passed.'
