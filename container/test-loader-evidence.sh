#!/bin/bash
set -euo pipefail
# shellcheck source=container/loader-evidence.sh
source "$(dirname -- "$0")/loader-evidence.sh"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
printf '%s\n' '	linux-vdso.so.1 (0xaaaa)' '	libc.so.6 => /lib/libc.so.6 (0x00bb)' \
    '	/lib64/ld-linux-x86-64.so.2 (0xcc)' 'path (0xabc) in filename => /path (0xabc) in filename' > "$scratch/raw"
printf '%s\n' '	linux-vdso.so.1' '	libc.so.6 => /lib/libc.so.6' \
    '	/lib64/ld-linux-x86-64.so.2' 'path (0xabc) in filename => /path (0xabc) in filename' > "$scratch/expected"
canonical_ldd "$scratch/raw" > "$scratch/actual"
cmp "$scratch/expected" "$scratch/actual"
printf '%s\n' '	libmissing.so => not found' >> "$scratch/raw"
if canonical_ldd "$scratch/raw" > "$scratch/actual" 2> "$scratch/error"; then exit 1; fi
[[ ! -s $scratch/actual ]]
cmp "$scratch/raw" "$scratch/error"
