# These manifests are the linux/amd64 entries, not floating tags.
FROM rust:1.100.0-slim-trixie@sha256:6014030547c3168bb80e700b7aaf653fbb92e5ac1e2712c49a1c9ec1beea49d8 AS rust-toolchain
FROM ubuntu:26.04@sha256:0d5255be560e2d2ddcfbfda88549e9e815ef29e7cd7fc62183d5709e6e2963c6 AS snapshot
ADD --checksum=sha256:a7e3bf769aec16ba21ca39cba180d6d311dafcbae68346a05f137c5cc26c9ca6 https://snapshot.ubuntu.com/ubuntu/20261125T000000Z/pool/main/c/ca-certificates/ca-certificates_20260816ubuntu0.26.04.2_all.deb /tmp/ca.deb
RUN dpkg-deb -x /tmp/ca.deb /tmp/ubuntu-ca \
 && mkdir -p /etc/ssl/certs \
 && cat /tmp/ubuntu-ca/usr/share/ca-certificates/mozilla/*.crt > /etc/ssl/certs/ca-certificates.crt \
 && rm -rf /tmp/ubuntu-ca /tmp/ca.deb
ARG UBUNTU_ARCHIVE=https://snapshot.ubuntu.com/ubuntu/20261125T000000Z/
ARG UBUNTU_SECURITY=https://snapshot.ubuntu.com/ubuntu/20261125T000000Z/
RUN sed -i -e "s#^URIs: .*archive.ubuntu.com.*#URIs: $UBUNTU_ARCHIVE#" \
    -e "s#^URIs: .*security.ubuntu.com.*#URIs: $UBUNTU_SECURITY#" /etc/apt/sources.list.d/ubuntu.sources

FROM snapshot AS build
RUN apt-get -o Acquire::https::CAInfo=/etc/ssl/certs/ca-certificates.crt -o Acquire::Check-Valid-Until=false -o Acquire::Retries=0 update --error-on=any \
 && apt-get -o Acquire::https::CAInfo=/etc/ssl/certs/ca-certificates.crt install -y --no-install-recommends binutils ca-certificates clang-21 curl gcc git \
    libc6-dev libcurl4-openssl-dev libelf-dev libluajit-5.1-dev libssl-dev libtss2-dev \
    make pkgconf unzip zlib1g-dev \
 && rm -rf /var/lib/apt/lists/*
COPY --from=rust-toolchain /usr/local/rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu /opt/rust
ENV PATH=/opt/rust/bin:/usr/local/bin:/usr/bin:/bin
RUN ln -s /usr/bin/clang-21 /usr/local/bin/clang
WORKDIR /build
COPY Cargo.toml Cargo.lock rust-toolchain.toml build.rs ./
COPY src/ src/
COPY native/ native/
COPY examples/ examples/
RUN git init foreign-repos/shirudo \
 && git -C foreign-repos/shirudo fetch --depth=1 https://github.com/shirudo-dev/shirudo.git 3dced1795c8772836f65e3efbcabd1f52f3de022 \
 && git -C foreign-repos/shirudo checkout --detach FETCH_HEAD \
 && cargo build --locked --offline --release --features native-shirudo --bins --example qualify_memlock
ADD --checksum=sha256:f3e660ce7b1e0cea8d3d1c19d8f3a75097c8aa9cf1dbc10b7ad81abfa2134a9b https://github.com/shirudo-dev/shirudo/releases/download/test-kernel-45212180772/kernel-packages-x86-64-ci.zip /tmp/kernel.zip
RUN unzip -p /tmp/kernel.zip '*.btf' > /tmp/pinned.btf \
 && echo '10691e174523db0154c2ff1887d85fbba7003aa400589142110e0b5ac01a23e5  /tmp/pinned.btf' | sha256sum -c - \
 && make -C foreign-repos/shirudo -B config \
 && make -C foreign-repos/shirudo -j4 all shirudo-build CLANG=clang-21 BPF_VMLINUX_BTF=/tmp/pinned.btf \
 && test -z "$(git -C foreign-repos/shirudo status --porcelain --untracked-files=no)" \
 && mkdir -p /evidence \
 && { rustc -Vv; cargo -V; gcc -dumpfullversion; ld --version | sed -n '1p'; clang-21 --version; } > /evidence/toolchain.txt \
 && dpkg-query -W > /evidence/build-packages.tsv \
 && readelf -Ws "$(find target/release -name libasl_shirudo_native.a -print -quit)" \
    | awk '/GLOBAL.*HIDDEN.*asl_.*v1/ {print $NF}' | sort -u > /evidence/native-abi.txt \
 && test "$(wc -l < /evidence/native-abi.txt)" -eq 5
RUN set -eu; cd /evidence; \
    echo '49e0e8054b0fff0d7c51879db05cedc6ca9c29f7c1c5004a85306bef1dba6301  build-packages.tsv' | sha256sum -c -; \
    cd /build/foreign-repos/shirudo; \
    find vendor/libbpf -type f \( -name '*.c' -o -name '*.h' \) \
        -exec grep -H -Ei 'SPDX-License-Identifier:|Copyright' {} + \
        | LC_ALL=C sort > /evidence/libbpf-notices.txt; \
    for file in shirudo tools/shirudo-build/shirudo-build /build/target/release/asl-control /build/target/release/asl-memlock-exec; do \
        readelf -l -d "$file" | grep -E 'Requesting program interpreter|\(NEEDED\)|RPATH|RUNPATH' > "/evidence/${file##*/}.elf"; \
    done

FROM snapshot AS shipping
RUN apt-get -o Acquire::https::CAInfo=/etc/ssl/certs/ca-certificates.crt -o Acquire::Check-Valid-Until=false -o Acquire::Retries=0 update --error-on=any \
 && apt-get -o Acquire::https::CAInfo=/etc/ssl/certs/ca-certificates.crt install -y --no-install-recommends bash coreutils jq libcurl4t64 libelf1t64 libgcc-s1 \
    libluajit-5.1-2 libssl3t64 libtss2-esys-3.0.2-0t64 libtss2-tctildr0t64 zlib1g \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /opt/asl
COPY shell/ shell/
COPY --from=build /build/target/release/asl-control /build/target/release/asl-memlock-exec target/release/
COPY --from=build /build/foreign-repos/shirudo/shirudo /build/foreign-repos/shirudo/tools/shirudo-build/shirudo-build bin/
COPY --from=build /build/foreign-repos/shirudo/LICENSE /build/foreign-repos/shirudo/AUTHORS.md /usr/share/doc/shirudo/
COPY --from=build /evidence/ /usr/share/asl/
RUN set -eu; dir=/usr/share/asl; \
    printf 'asl:x:10001:10001:ASL:/tmp:/usr/sbin/nologin\n' >> /etc/passwd; \
    printf 'asl:x:10001:\n' >> /etc/group; \
    dpkg-query -W > "$dir/runtime-packages.tsv"; \
    (cd "$dir"; echo 'acfaa8996354d3268d3f0f4be01fab7982a71669a17f443c8c92e04c56862db5  runtime-packages.tsv' | sha256sum -c -); \
    sha256sum bin/* target/release/* > "$dir/executables.sha256"; \
    for file in bin/* target/release/*; do \
        ldd "$file" > "$dir/${file##*/}.ldd"; \
        if grep -q 'not found' "$dir/${file##*/}.ldd"; then exit 1; fi; \
    done; \
    awk '$3 ~ /^\// {print $3} $1 ~ /^\// {print $1}' "$dir/"*.ldd | sort -u > "$dir/loader-paths"; \
    xargs -r sha256sum < "$dir/loader-paths" > "$dir/loader.sha256"
USER 10001:10001
ENV HOME=/tmp LC_ALL=C
ENTRYPOINT ["/opt/asl/shell/asl.sh"]

FROM shipping AS qualification
COPY qualification/ qualification/
COPY container/qualify.sh container/
COPY docs/pass-03/qualification/structural-java.upatch docs/pass-03/qualification/
COPY --from=build /build/target/release/examples/qualify_memlock target/release/examples/
USER 10001:10001
ENTRYPOINT ["/opt/asl/container/qualify.sh"]

FROM shipping AS production
