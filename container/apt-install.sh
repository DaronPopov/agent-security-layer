#!/bin/bash
set -euo pipefail
export LC_ALL=C DEBIAN_FRONTEND=noninteractive
cd -- "$1"
resolved=$(mktemp)
trap 'rm -f -- "$resolved"' EXIT
sha256sum -- *.deb > "$resolved"
cmp "$2" "$resolved"
# The entire transitive set was authenticated at acquisition. There is no APT
# update or dependency download in this stage, including on a cache miss.
apt-get install -y --no-install-recommends "$1"/*.deb
