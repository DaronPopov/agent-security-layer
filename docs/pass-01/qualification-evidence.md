# Qualification evidence

## Reference and preservation

- Remote fetch and push URL `https://github.com/shirudo-dev/shirudo.git`.
- Local branch `main` tracking `origin/main`. HEAD and the local remote-tracking ref both resolved to `3dced1795c8772836f65e3efbcabd1f52f3de022`. This records the checkout and its cached tracking ref.
- Initial and final `git status --porcelain=v1 -b` returned only `## main...origin/main`. The final check with `--ignored` returned no entries. Reports are outside the source tree.
- Experiments used an archive of HEAD under `/tmp/shirudo-pass01.ztk1js`, as UID 1000 on Linux amd64. No privileged commands, host changes or policy deployment were part of the experiments.

## Observed results

| Probe | Observed result | Scope |
|---|---|---|
| `make config` | Exit 2. Configure reported missing TPM2-TSS ESAPI >= 4.0 and TCTI loader, libelf, libcurl >= 7.75 and LuaJIT. | `Makefile.config:210–289`. No production binaries built. OpenSSL on host was 3.5.5. |
| Quote checker source closure | Manual static PIE compile, repeated with GNU feature macros, blocked by missing `curl/curl.h` included by `util/crypto.h:16`. | `Makefile.shirudo:576–624` specifies the intended linkage. The runtime JSON row protocol was not exercised. |
| Status conditions | Compiled the existing helper and ran `t6004-conditions.sh`. All 22 cases passed. Matched and mismatched evidence produced `status=ok` and `status=tampered`, each with child exit 0. A missing argument returned 2 and usage on stderr. | `testing/helper/test-conditions.c:46–115`, `testing/functional/tamperproof/t6004-conditions.sh:13–end`. Synthetic observations and a test-helper protocol. |
| Artifact parser | Existing upstream unit suite passed all 21 cases in a reduced build. | `testing/unit/upatch.c:557–end`. Includes signed metadata consistency and synthetic Java container parsing. Cryptographic verification and JVM execution were outside this suite. |
| Export/link inspection | `nm -D --defined-only` on the probe shared object showed `hex_decode`, `hex_alloc`, `sha256_digest_decode`, `xfree` and other non-static helper symbols. `readelf -d` showed `libc.so.6` as the only NEEDED entry. `nm -u upatch.o` showed libc and internal utility references. | This shared object was constructed for inspection. Upstream's artifact, target and operator linkage remain source-derived. |
| Four C ABI calls | Rust 1.99.1, Zig 0.16.0, g++ 15.2.0 in C++23 mode and Go 1.26.5/cgo called upstream `hex_decode` on valid and invalid inputs. The Rust re-run showed invalid `caXX` returns `-EINVAL` after writing the first output byte into a fresh buffer. | `util/hex.c:50–64`. Rust, Zig and C++ linked C objects. Go linked the disposable shared library. Native stateful calls and private aggregate layouts were outside the probe. |
| Artifact FD ownership | Malformed memory and file inputs returned `-EINVAL`. The input FD offset stayed at 3 and the caller closed it successfully after closing the view. | `util/upatch.c:414–489`. Observed rejection path. Success-path ownership is documented from the implementation. |

## Reproduction

Create a disposable archive of the pinned commit. Run the following there as an ordinary user. The reduced builds deliberately use a smaller source closure and fewer flags than the production recipes.

```sh
gcc -std=gnu11 -O2 -Iinclude -I. testing/helper/test-conditions.c \
    util/conditions.c util/string.c util/malloc.c -o testing/helper/test-conditions
sh testing/functional/tamperproof/t6004-conditions.sh

gcc -std=gnu11 -O2 -fPIC -Iinclude -c util/hex.c util/string.c util/malloc.c
gcc -shared -o libhex-probe.so hex.o string.o malloc.o
gcc -std=gnu11 -O2 -Iinclude -I. -c util/upatch.c
gcc -D_GNU_SOURCE -std=gnu11 -O2 -Iinclude -I. -Iutil \
    testing/unit/unit.c testing/unit/upatch.c upatch.o hex.o string.o malloc.o \
    -o upatch-unit
./upatch-unit
nm -D --defined-only libhex-probe.so
readelf -d libhex-probe.so
nm -u upatch.o
```

The FFI harnesses used the C signature `int hex_decode(const char *, unsigned char *, size_t)`, a two-byte writable array, and NUL-terminated `cafe` and `caXX`. The success result is 0 with bytes CA FE. The failure result is -22 on this host. The FD probe opens a local malformed regular file read-only, sets its offset, calls `upatch_open_fd`, checks the offset and closes it. Disposable harnesses and build outputs remain in the temporary directory while available.

## Remaining qualification

On a dependency-complete, unprivileged runner, build or obtain operator executables tied to the pinned revision, check their linkage and capture real structured output and failures. Exercise production startup under the intended process limits. Measure startup and decoding if an actual workload makes the cost material. Privileged kernel, real TPM, signed deployment, registry publication, Java activation and full end-to-end reproduction remain unqualified in this pass.
