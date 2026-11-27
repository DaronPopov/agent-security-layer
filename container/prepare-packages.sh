#!/bin/bash
set -euo pipefail
export LC_ALL=C
directory=$(realpath -- "$(dirname -- "$0")")
[[ $# == 1 && $1 == /* ]] || exit 64
bundle=$1
mkdir -- "$bundle"
mkdir -- "$bundle"/{blobs,build,runtime}

# The filenames and digests were captured from the signed Ubuntu APT indices
# and checked against the downloaded archives. Mirror replay uses those bytes.
export bundle
# shellcheck disable=SC2016 # Expansion belongs to the child Bash.
xargs -r -n 2 -P 6 /bin/bash -euc '
    digest=$1 path=$2
    [[ $digest =~ ^[a-f0-9]{64}$ && $path == pool/* && $path != *..* ]]
    destination="$bundle/blobs/$digest"
    for origin in \
        https://us.archive.ubuntu.com/ubuntu \
        https://snapshot.ubuntu.com/ubuntu/20261125T000000Z; do
        if curl --fail --silent --proto "=https" --max-time 30 --retry 1 \
            "$origin/$path" -o "$destination" &&
            printf "%s  %s\n" "$digest" "$destination" | sha256sum -c --status -; then
            exit 0
        fi
    done
    printf "Unable to obtain checksum-locked package: %s\n" "$path" >&2
    exit 1
' _ < "$directory/debs.urls"
for lane in build runtime; do
    while read -r hash name; do
        ln -- "$bundle/blobs/$hash" "$bundle/$lane/$name"
    done < "$directory/$lane-debs.sha256"
    (cd "$bundle/$lane"; sha256sum --strict -c "$directory/$lane-debs.sha256")
done
rm -r -- "$bundle/blobs"
