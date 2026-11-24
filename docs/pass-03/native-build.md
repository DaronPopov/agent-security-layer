# Native build

The pinned Shirudo commit is `3dced1795c8772836f65e3efbcabd1f52f3de022`. Two disposable clones provided Git metadata to the version generator and separated operator and quote-check objects. Tests ran as UID 1000 on Ubuntu 26.04.1, Linux x86-64, kernel `7.0.0-38-generic`. APT downloaded development/runtime packages and `dpkg-deb -x` extracted them into a private prefix. Package versions and hashes are retained below. This procedure relies on the stated distro base and host runtime closure. Bit-for-bit reproduction on another base was not tested. [Package versions](qualification/debian-packages.txt) · [Package hashes](qualification/debian-sha256.txt)

| Input | Used |
|---|---|
| Native compiler / BPF compiler | GCC 15.2.0 and Ubuntu Clang 21.1.8 (6ubuntu1), including BPF v4. |
| TPM2-TSS | ESAPI, TCTI loader, SYS and MU packages 4.1.3-6. Runtime device access was outside scope. |
| libelf, compression | libelf 0.194-4; zlib 1.3.1 from host package `1:1.3.dfsg+really1.3.1-1ubuntu3.2`; zstd 1.5.7+dfsg-3. |
| HTTPS and crypto | libcurl 8.18.0-1ubuntu2.8 and its pkg-config dependencies. Host OpenSSL 3.5.5 (`3.5.5-1ubuntu3.7`) for operator profile. Upstream dependency recipe staged OpenSSL 3.5.9 for the static quote checker. |
| LuaJIT | `2.1.0+openresty20251030-1`. |
| BPF and BTF | Vendored libbpf `cd5bc55288d4fd999595c8f2af6a5408cbe92a52`. Kernel CI BTF from bpf-next `2bf3351c5f894697e8443eeef5333d4c4ce90cab`, the value in `testing/kernel/bpf-next.commit`. |

The host BTF could generate a header but could not compile the BPF gates. It lacks the signing identifiers `BPF_SIG_VERIFIED` and `BPF_SIG_KEYRING_BPF` required by `bpf/bpf2.c:173–218`. Used the x86-64 package ZIP from the matching upstream CI release, verified its SHA256SUMS entry and extracted only the BTF. BTF SHA-256 is `10691e174523db0154c2ff1887d85fbba7003aa400589142110e0b5ac01a23e5`. The build's `BPF_VMLINUX_BTF` option generated the header without installing packages or a kernel. [Pinned CI kernel release](https://github.com/shirudo-dev/shirudo/releases/tag/test-kernel-45212180772)

## Build procedure

Set `build_root` to a private scratch directory. Use the pinned clone as `src`, a separate clone as `quote-src`, unpack versioned packages into `sys`, and extract the BTF to `pinned.btf`. On the stated Ubuntu base, the following commands show the production recipes used. The staging directory was `/tmp/shirudo-pass03.iQnXtw`.

```sh
export PKG_CONFIG_SYSROOT_DIR="$build_root/sys"
export PKG_CONFIG_PATH="$build_root/sys/usr/lib/x86_64-linux-gnu/pkgconfig"
export CPATH="$build_root/sys/usr/include:$build_root/sys/usr/include/x86_64-linux-gnu"
export LIBRARY_PATH="$build_root/sys/usr/lib/x86_64-linux-gnu"
export LD_LIBRARY_PATH="$LIBRARY_PATH"

cd "$build_root/src"
make -B config
make -j12 all BPF_VMLINUX_BTF="$build_root/pinned.btf"
make -j12 shirudo-build BPF_VMLINUX_BTF="$build_root/pinned.btf"

cd "$build_root/quote-src"
make -B config
make -j12 quote-check-deps QUOTE_CHECK_OPENSSL="$build_root/quote-openssl"
env -u PKG_CONFIG_SYSROOT_DIR make -j8 quote-check \
    QUOTE_CHECK_OPENSSL="$build_root/quote-openssl"
```

The operator configure initially lacked curl's private pkg-config modules. Extracting the full metadata chain resolved it. Regenerating configure output with the sysroot removed invalid host include paths. Staging the dynamic libelf runtime avoided selecting a static archive with unresolved zstd references. Quote checker linking against host static OpenSSL failed on the missing distro jitterentropy archive. The upstream OpenSSL recipe built a separate archive. Omitting the package sysroot for its final link kept pkg-config from relocating that private archive path. The target static profile's `make target-config` reported an unstaged static closure. No target executable was produced in this pass.

## Executable inventory

| Executable | Bytes | Linkage | SHA-256 |
|---|---:|---|---|
| `shirudo` | 7,020,640 | Dynamic PIE, vendored static libbpf | `22d1a21f242fc286ac83dbdc894e56f71719567b32809ba8fa5564fd14db5a6c` |
| `shirudo-build` | 5,093,760 | Dynamic PIE, vendored static libbpf | `73dd02b051532ca245e3a2a9a98bc46077ab6a4d2e83cec09cd03103d0781de5` |
| `shirudo-quote-check` | 8,338,176 | Static PIE, no ELF interpreter or NEEDED entries | `af9db8f256c8794b0af7e59c0fd6cfcbb780bca3fcf6ea2a3b7cb3cfca5870bf` |

Both dynamic executables resolve glibc and OpenSSL, plus ELF, zlib and curl. The main executable additionally directly needs TPM2-TSS and LuaJIT. ELF dependency resolution succeeded with the staged directory in the loader path. It does not prove resolution of subsequently loaded TPM backends or other plugins. The static quote checker link warned about potential dynamic lookup paths in glibc/OpenSSL. Its observed fixture path needed no external service. [Observed dynamic closure](qualification/elf-closure.txt)

The generated operator version-ID in `util/version_id.c` is `2d9a63009d60e145d401818a70a4d1bbf3a4d1da6147d80968099707f8f8384a`. This observation comes from the generated source. Native invocation failed before dispatch. The disposable source clones kept the pinned HEAD and had no tracked modifications. Operator and target recipes are described at `Makefile.shirudo:532–624`.
