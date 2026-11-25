#!/bin/bash
# Operator-side amd64 gate. No runtime mounts, daemon configuration or retags.
set -euo pipefail
export PATH=/usr/bin:/bin LC_ALL=C
directory=$(realpath -- "$(dirname -- "$0")")
cd "$directory/.."
[[ $# == 4 && $2 == /* && $3 == /* ]] || {
    printf '%s\n' 'Usage: reproduce.sh REV_OR_TREE ABS_BUNDLE NEW_ABS_EVIDENCE_DIR production|qualification' >&2
    exit 64
}
source_tree=$(git rev-parse --verify "$1^{tree}")
bundle=$(realpath -- "$2")
output=$3 target=$4
[[ $target == production || $target == qualification ]] || exit 64
mkdir -- "$output"
printf '%s\n' "$source_tree" > "$output/source-tree"
docker version > "$output/docker-version"
docker buildx version > "$output/buildx-version"
docker buildx inspect > "$output/buildkit"
git archive --format=tar "$1" > "$output/source.tar"
sha256sum < "$output/source.tar" > "$output/source.sha256"
for n in 1 2 3; do
    image=asl:pass131-$target-release-$n
    raw=asl:pass131-$target-raw-$n
    if docker image inspect "$image" >/dev/null 2>&1 || docker image inspect "$raw" >/dev/null 2>&1; then
        printf 'Existing image tag %s\n' "$image" >&2
        exit 64
    fi
    # Fresh no-cache solve, no cache mounts/imports, and an immutable verified
    # package context. Build-only host networking is for the pinned fetches.
    {
        time timeout -k 10 180 docker buildx build --no-cache --network=host \
            --platform linux/amd64 --target "$target" -f container/Dockerfile \
            --build-context "packages=$bundle" --build-arg SOURCE_DATE_EPOCH=1795522510 \
            --output type=image,rewrite-timestamp=true,compression=gzip,compression-level=6,force-compression=true,oci-mediatypes=true \
            -t "$raw" - < "$output/source.tar"
    } > "$output/build-$n.log" 2>&1
    docker image inspect --format '{{.Id}} {{.Size}}' "$raw" > "$output/raw-$n"
    timeout -k 5 60 docker image save "$raw" > "$output/docker-$n.tar"
    PYTHONDONTWRITEBYTECODE=1 timeout -k 5 90 python3 "$directory/verify-image.py" \
        "$output/docker-$n.tar" "$output/image-$n" "$image"
    timeout -k 5 60 docker image load -i "$output/image-$n/load.docker.tar" > "$output/load-$n.log"
    docker image inspect --format '{{.Id}} {{.Size}}' "$image" > "$output/local-$n"
    read -r local_id _ < "$output/local-$n"
    [[ $local_id == "$(jq -r .config "$output/image-$n/identity.json")" ]]
    printf '%s ' "$image"
    jq -c '{config,oci_manifest,oci_tar}' "$output/image-$n/identity.json"
done
for n in 2 3; do
    cmp "$output/local-1" "$output/local-$n"
    diff -rq --exclude=load.docker.tar "$output/image-1" "$output/image-$n"
done
