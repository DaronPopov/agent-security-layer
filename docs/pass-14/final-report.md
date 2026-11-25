# PASS 14 Shirudo vocabulary expansion

ASL now canonicalizes caller-supplied OCI SHA-256 references through `digest::normalize_sha256_digest`, the direct adapter, `shell/asl.sh digest normalize` and the existing schema-1 stdio session. The fixed-size operation composes upstream `sha256_digest_decode` and `sha256_digest_encode`. It preserves the asserted digest value and checks the text syntax without filesystem reads, hashing or authorization. Default builds report native unavailability. See the [upstream inventory](upstream-inventory.md), [ABI and JSON contract](contract.md) and [validation commands](validation.md).

## Baseline and ABI

Started on main at `1ca64f29c740eeb0b22f1edac191dd5256091427` with a clean checkout and fetched origin/main at the same SHA. Shirudo remained pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`, including the ignored-file check. The baseline ran 20 default and 55 native tests with one doctest per lane. Tracked files grew from 191 to 202. Handwritten source grew from 73 files and 6,121 lines to 78 files and 6,389 lines. The largest file is 198 physical lines. The Rust dependency count is zero.

The existing private ABI symbols remain `asl_memlock_v1`, `asl_shirudo_artifact_v1`, `asl_shirudo_attachment_v1`, `asl_shirudo_compare_selectors_v1` and `asl_shirudo_kernel_prefix_v1`. PASS 14 adds `asl_shirudo_normalize_digest_v1`. All six were observed as hidden globals in the native archive, and all six are recorded by the shipping image.

## Qualification

20 default and 58 native Cargo tests passed, plus one doctest per lane. Formatting, locked checks and builds, warnings-denied Clippy, dependency and LOC gates passed. Six bridge sanitizer harnesses, 75 pinned upstream unit and fixture cases, both shell tool and session lanes, the shell control regression, Bash syntax, ShellCheck on entry points with sourced files, 19 qualification runner checks and the loader-evidence regression passed. The digest bridge matched direct upstream calls on 18,105 differential samples. The test harness also exercised explicit ABI length, NUL and capacity failures. Rust validation rejected malformed success replies and unknown native statuses.

## Production and release

Three independent no-cache production builds and three independent no-cache qualification builds used the sealed source input and verified PASS 13.1 package replay. The third build of each target was retried from its original archive after disk exhaustion. For each target, all three canonical exports matched on the same host. Each ordered layer inventory, uncompressed diff ID, compressed blob, config, manifest, index and complete OCI archive matched. Raw image IDs differed for every solve within each target. The tag-specific Docker load archives carry different aliases.

| Target | Canonical config and local image ID | OCI tar SHA-256 | Local bytes |
| --- | --- | --- | ---: |
| Production | `a3d1a064f82fcae0901b1c52eaf3b230e093ca46201ad2ce01389c47e728f894` | `a343b332f78abb616e56a44b52c4fbf938cde02acbddc911272e1277371b19c0` | 147,432,944 |
| Qualification | `35eab4a764d41c972c0292e8b8f3adf7a2298c2e53cba1c6e5b85ed6bb1b3fcc` | `34ae805d93564d620110daa54dd509d6f55fed825110ccd95632b5499c9b3f3e` | 148,020,556 |

| Solve | Production raw image ID | Qualification raw image ID |
| --- | --- | --- |
| 1 | `f0bf93fd5b56d8eeaa68191e40ce94cae9831ba404d7b4cf03177f163b2c58cf` | `370300603dfec7da513eb7db627140344c1034fb2d40b6b9617ba4e66cb91801` |
| 2 | `0ff1f9fe42bc434c405056fd1ee319ceb7e1bd575f8b94868322255b48c9e346` | `804fb2ae99e133f63ae347b39e9f0a56ad3f2257e8ab7ef2ab68ff9d1d87e84e` |
| 3 | `8c5ddfc342ada448a3e93aa2cab6564737674c5a2feb5d85b283982cccce1b4f` | `7e8748da0e2f2ba455670ad2a16ff1bc964abe0b07f41d5da6fdc468803414e3` |

Complete identities are recorded for the [production target](production-identity.json) and the [qualification target](qualification-identity.json). Raw archives and logs are outside Git under `/tmp/asl14`. Historical PASS 13.1 identity evidence is retained.

Shipping regression passed on all three normalized production aliases under the existing envelope, including one-shot and session digest normalization, host/image output parity, inherited-limit observation, nested invocation and session cleanup. UID/GID 10001, all capabilities dropped, no-new-privileges, default seccomp and AppArmor, no network, read-only root, 512 MiB memory, two CPUs and 128 PIDs were preserved. The bounded 8/8 MiB qualifier selected its five existing read-only CLI workloads and recorded 50 memory-lock failures before dispatch, with exit 26 for the partial matrix. The separately authorized expanded setup from prior passes was outside this run. Successful production CLI dispatch therefore remains prior-pass evidence. Host memlock remained 8/8 MiB. Cross-host, offline and dated-snapshot builds, attestations, live kernel enforcement and broader workload headroom remain unqualified. No image was published to a registry.

Shipping executables were 507,456 bytes for `asl-control`, 487,208 for `asl-memlock-exec`, 7,020,496 for Shirudo and 5,093,680 for the builder. Host release adapter size was 502,968 bytes before and 507,712 after.

## Performance

Local host measurements used Python monotonic wall time and validated each JSON response. Each cell used ten warmup invocations followed by fifty measurements. Direct and one-shot timings include launching the process and reading its output. Warm session timings cover a single flushed JSON request through receipt of its correlated record on an already running session. The representative condition fixture was prefix `6.8` and release `6.8.12`. The digest fixture was a 71-byte reference with mixed-case hex. The baseline used the starting release binary and shell from the baseline Git revision with the same harness.

| Operation | Direct adapter, ms median [min, max] | One-shot Bash, ms median [min, max] | Warm session, ms median [min, max] |
| --- | ---: | ---: | ---: |
| Condition before | 0.394 [0.355, 0.474] | 4.341 [4.192, 5.310] | 13.925 [13.172, 15.333] |
| Condition after | 0.397 [0.368, 0.521] | 4.324 [4.081, 5.454] | 13.903 [13.276, 16.495] |
| Digest after | 0.386 [0.361, 0.438] | 4.456 [4.221, 5.592] | 13.683 [13.357, 15.398] |

One sampled GNU time maximum RSS for digest normalization was 2,368 KiB for the direct adapter, 8,384 KiB for one-shot Bash and 8,340 KiB for a one-request session. These samples are process high-water measures. Aggregate concurrent process-tree RSS and warm-session memory were unmeasured. Shipping regression cgroup peaks were 6,553,600, 7,626,752 and 6,922,240 bytes for its measured confinement probe on the three production aliases.
