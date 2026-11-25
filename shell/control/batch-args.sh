# shellcheck shell=bash
batch_arguments() {
    local job=$1 count
    [[ ${#job} -le 8192 ]] || return 64
    count=$(jq -er -s '
        select(length == 1) | .[0] |
        select(type == "array" and length >= 2 and length <= 128 and
        all(.[]; type == "string" and index("\u0000") == null) and
        (.[0:2] | IN(["authority","observe"],["condition","evaluate"],["digest","normalize"],
                      ["guard","compare-name"],["selector","compare"]))) | length
    ' <<< "$job") || return 64
    mapfile -d '' -t args < <(jq -j '.[] | ., "\u0000"' <<< "$job")
    (( ${#args[@]} == count )) || return 64
}
