# shellcheck shell=bash
# A resolver failure is reported before removing terminal ASLR addresses.
canonical_ldd() {
    if grep -Eq '=>[[:blank:]]+not found([[:blank:]]|$)' "$1"; then
        cat "$1" >&2
        return 1
    fi
    sed -E 's/[[:blank:]]+\(0x[[:xdigit:]]+\)$//' "$1"
}
