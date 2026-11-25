# PASS 13.1 production image reproduction

Three independently solved, normalized Linux amd64 production exports matched on this host. The raw BuildKit exports differed. The qualification image was built and exercised once. The dated snapshot, cross-host reproduction, full offline builds, attestations and live kernel enforcement remain unqualified.

## Baseline and cause

Started from `e5d92a93ca2589f39935fdd052d6e1905c009b98` with pristine Shirudo `3dced1795c8772836f65e3efbcabd1f52f3de022`. The original PASS 13 shipping image was retained. Its comparison image was unavailable, so two new no-cache baseline solves were retained as `asl:pass131-baseline-1` and `asl:pass131-baseline-2`.

| Recreated baseline | Config and image ID | OCI manifest from Docker save |
| --- | --- | --- |
| 1 | `5347c6fab592e2f1e9a3300599d03f523881c27b1938a17dc78324bc8c2e3599` | `58754412a712556ded2ca87a2975abb631c5fc1c3572b956ac408af62dc4acd1` |
| 2 | `805d2a9dbf2957cc29fb29ada48482717edc79dc08fc55906f3e9ad967be1504` | `4c009861bde800c81522f5f6c21ff4765a84bcb91ce965ed914de3323fe0310c` |

Image creation timestamps differed by roughly 31 seconds. Runtime environment, user and entrypoint matched. The first two layers matched. Layer 3, which adds the CA archive, first differed at the `tmp` directory mtime. The merged inventory had 308 changed records. Nine file contents differed: `/etc/machine-id`, the ldconfig auxiliary cache, two apt logs, the dpkg log and four saved loader reports. Repeated raw `ldd` calls in the same image showed randomized addresses while names, resolved paths and binary/loader hashes matched. The package setup also generated day-based fields for locked system accounts.

The recipe strips only terminal address fields from saved loader evidence and rejects missing libraries. It clears the generated machine ID, removes the optional ldconfig auxiliary cache and volatile install logs in their creation layer, and fixes the password-change day for the two newly generated locked accounts. The runtime loader cache, package database, licenses and security metadata are retained. No ASLR or upstream hardening changes were made.

After these corrections, two raw images had 303 differing merged metadata records and zero changed file hashes. The classic Docker store still retained wall-clock layer mtimes with `rewrite-timestamp=true`. The release exporter therefore clamps post-epoch layer times and verifies the complete ordered metadata and content of each original layer, including whiteouts, links and extended attributes, before rebuilding the OCI graph. It leaves earlier base layers intact.

## Inputs and independent rebuilds

Docker 29.1.3, Buildx 0.30.1, integrated BuildKit 0.26.2 with the classic Docker image store, Linux amd64. The Dockerfile pins Ubuntu, Rust and Dockerfile frontend digests and checks the CA package and BTF archive. The epoch is 1795522510 (2026-11-24T12:15:10Z), the pinned Shirudo commit time. The build uses `type=image,rewrite-timestamp=true,compression=gzip,compression-level=6,force-compression=true,oci-mediatypes=true`. The release archive uses Python 3.14.4 and zlib 1.3.1 with gzip level 6 and gzip mtime zero. See the invocation and complete input contract in [container architecture](../architecture/container.md).

The bounded signed snapshot acquisition encountered HTTP 503 on resolute-backports and timed out after 90 seconds. The separately named mirror lane captured authenticated bytes for 153 build and 42 runtime packages (156 unique). An updated libexpat selected during a mirror pilot failed the inventory guard. The replay retrieved the previously authenticated package bytes by locked URL and verified all digests before installation with networking disabled at the install step. The package URL and digest lists are checked in. Replay depends on continued availability of those exact bytes or a retained verified bundle.

The three no-cache solves used the same sealed source tree `618440a09bbdd2a66faa9a9f13351021deb11932` and source archive SHA-256 `d80386bea42d4185ec48416ae0ba9703d43c80e7444a97e084a36938ccc0e9dc`. They shared verified immutable package inputs and no mutable build mounts or cache imports. Raw solves ran first, then each raw archive went through the final exporter and was loaded separately under its own tag.

| Solve | Raw build seconds | Raw Docker image ID | Normalized alias |
| --- | ---: | --- | --- |
| 1 | 20.260 | `05d5c6d9da7cf331813ebeb689bd41f0955dc7b0282141a446e01a6841686d86` | `asl:pass131-normalized-test-1` |
| 2 | 20.855 | `1cc06074d80b7ad1eb0c50b03a3aa414f82af2fd3072a04354d2bacc05fe91c9` | `asl:pass131-normalized-test-2` |
| 3 | 20.245 | `190186bd61367e667d8577433dda65df3bd327136c6b29ae92ff748829b0ea0b` | `asl:pass131-normalized-test-3` |

All three normalized outputs matched executable and loader content, package inventory and installed records, canonical merged filesystem and per-layer inventories, ordered uncompressed diff IDs, config bytes and local image ID. The compressed OCI blobs, platform manifest, index and complete OCI tar bytes also matched. The tagged Docker load archives have per-trial aliases. The classic pipeline produced no attestations. The exporter rejects unexpected manifests, so attestation reproduction was outside this comparison. The release image is 147,427,902 bytes in the local store. The common OCI export is 57,108,480 bytes. The merged inventory SHA-256 is `a804e61f59dbeb428782aa73ce75e0ca8df37502eacd1e10601c6d18b8eda35c`. Exact config, manifest, archive and all twelve layer digests are in [identity.json](identity.json). Raw evidence was retained outside Git under `/tmp/asl131/`.

## Regressions and authority

Shipping regressions passed on each separately loaded production image. They exercised one-shot and session behavior, bounded transport, signal cleanup, nested invocation, inherited limits, read-only root and the runtime confinement settings. The runtime remains UID/GID 10001 with all capabilities dropped, no-new-privileges, default seccomp/AppArmor, no network, 512 MiB memory, two CPUs and 128 PIDs. Host memlock remained 8/8 MiB.

The once-built qualification image was 148,014,698 bytes locally, ID `0e1270b99d0674fce14ae5a1a00cebc33c556ea90dba66cf2d59bc67f7f60328`, OCI platform manifest `0741cd1f39a2ac45984d1547cb88a8d69bb096668e6e85afe6b5983c731a49bc`. The 8/8 MiB control recorded 50 lock failures. The explicitly authorized 8/256 MiB lane verified effective limits of 8,388,608/268,435,456 bytes and ran 670 trials, including 420 page-aligned refinements. It recorded 330 startup lock failures and 340 expected dispatch outcomes. The operator bracket remained 28,956 KiB failure to 28,960 KiB success. The builder bracket remained 25,376 to 25,380 KiB. At 32 MiB all ten repetitions per command produced the expected version, help, known artifact or malformed-input result. Fixtures were 704 and 11 bytes. Cgroup memory peaks were 11,931,648 and 23,425,024 bytes, respectively. These observations apply to this environment and workload.

Host validation covered 20 default and 55 native Cargo tests, one doctest per lane, locked checks/builds, formatting, warnings-denied Clippy, five sanitizer harnesses, 67 upstream cases, 19 runner checks, both shell/session lanes, Bash syntax, ShellCheck and the loader-evidence regression. All five native ABI symbols and public Rust interfaces are preserved. Rust dependencies remain zero. Tracked files grew from 179 to 191 and handwritten sources from 66 to 73, from 5,778 to 6,121 lines. The largest handwritten source remains 194 lines. The added source implements verified package replay, loader capture and canonical image export. The dated snapshot and three-way qualification image reproduction remain unqualified. No kernel integration was performed.
