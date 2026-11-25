# PASS 15 native guard-name comparison

ASL added one pure operation, `guard compare-name NAME EXPECTED_NAME`, using pinned Shirudo `guard_name_matches`. The Rust entry point is `guard::compare_guard_name`. It returns the upstream comparison of a supplied BPF name field and a supplied expected name under the 15-byte truncation rule. The Bash command works as a stateless schema-1 one-shot. The existing session routes the same command through the same worker. A match can result from distinct expected names that share a prefix. Neither name is observed from the system. See the [inventory and ranking](upstream-inventory.md), [contract and composition example](contract.md) and [validation commands](validation.md).

Started from clean main and origin/main at `bcd62b2601e5682da70fa722edc33d37d2b53e13`. The Shirudo checkout stayed pristine at `3dced1795c8772836f65e3efbcabd1f52f3de022`. The hidden archive inventory preserves `asl_memlock_v1`, `asl_shirudo_artifact_v1`, `asl_shirudo_attachment_v1`, `asl_shirudo_compare_selectors_v1`, `asl_shirudo_kernel_prefix_v1` and `asl_shirudo_normalize_digest_v1`. The only new bridge is `asl_shirudo_guard_name_v1`. The worker retains only the guard bridge and predicate from the new C closure, with no new dynamic exports or linked libbpf. Cargo.lock remains unchanged and the dependency inventory contains only ASL. The LOC gate counted 83 handwritten sources and 6,626 lines, with a maximum of 198. Tracked file count is 213.

## Qualification

20 default and 61 native Cargo tests passed, with one doctest per lane. Formatting, locked check/build, warnings-denied Clippy, shell tests, ShellCheck on entry points with sources loaded, Bash syntax, 19 runner checks and the loader regression passed. Seven sanitizer harnesses and 78 pinned upstream unit and fixture cases passed. The guard bridge agreed with all 12,000 direct oracle cases plus separate boundary assertions. Worker exec, exit and reap were traced, and the process check found no remaining worker. There is no allocation failure path in the new native or typed input comparison.

## Production images

Three independent clean solves per target used the verified PASS 13.1 package bundle and canonical exporter. Final image inputs came from Git tree `846c4a0654d13d818793374cb01ddf71bc752fb7`, source tar SHA-256 `c6389a75b1680fcbbfb7ac7472a46208a610199dc4e88d21e31385417aaf11a3`. Within each target, the exporter comparison matched layer inventories, uncompressed diff IDs, compressed layer blobs, config, manifest, index and full OCI archive. Raw image identities differed. Docker load tar aliases are trial-specific.

| Target | Canonical image ID | Canonical OCI tar SHA-256 | Local size, bytes |
| --- | --- | --- | ---: |
| Production | `4772d2b7e2dfa6678f79448de74321913d2dbe090ee9bf95c20bff1d085c5922` | `63c44d091ce88f6d26918dea21d184bd8a7351fa54521704aaf8e30277cdd0fb` | 147,434,785 |
| Qualification | `643d6e89dd07a3393f5ffa7c9608f3a6f5e60fc8e5fec2a3443e29f973daa8dc` | `70eff931245fa20f5de899bb7432b15f311734f97d2dd4c85f3166a8fb80a6da` | 148,022,133 |

| Solve | Production raw image ID | Qualification raw image ID |
| --- | --- | --- |
| 1 | `d5200d3c53fbccf94e19e56f9a9d3b16101d12760d866d1a8c7ebe2db8451057` | `04bc7e64c0b970e13084d3ad5cf4028fa70361b4b5f9f1aaa262945a23793904` |
| 2 | `08832f749913298d18de285dd09d988b925b3e4c9f0e117e7645ca4f3a5efd7f` | `a6fe27d361f5f5b083c1ca226ca34c1ee2ec7efc1c76861f98a65d43c03eefc0` |
| 3 | `f7d3cf9a8d47531640191d904b93acb432f005bc4102352e48911fcce3e31b3d` | `12a3c30cedd9b2375accc55adbc85591a81b1b21ea43b98c17a1e433409ad8ca` |

Full [production](production-identity.json) and [qualification](qualification-identity.json) identities include the OCI manifests and layers. Shipping adapter size was 509,200 bytes. All three production images passed the runtime regression with existing resource and confinement settings. The production image excludes the qualification runner, entrypoint, fixture and driver. The 8 MiB soft/hard negative control ran 50 trials, ten each for version, operator help, builder help, known fixture and malformed fixture. Every trial recorded memory-lock failure before confirmed CLI dispatch. The qualification matrix returned 26 as expected. Expanded-budget trials were outside this pass's authorization. Successful production CLI dispatch remains prior-pass evidence. Live kernel enforcement, cross-host and offline reproduction, and attestations remain outside this qualification.

## Performance and cleanup

Benchmarks ran on Linux 7.0.0-38-generic x86-64, Intel i7-11700, with the optimized Rust 1.100.0 release build. The fixture was `shirudo_bpffs_s` and `shirudo_bpffs_sb`. The typed primitive used `Instant` over batches of 100,000 calls with black-boxed inputs and checked outcomes. Five batches warmed up the code and 50 batches supplied per-call averages. The process lanes used Python's monotonic clock around command launch through stdout/stderr collection and verified the result after timing. Each used 10 warmups and 50 samples. The units and timing boundaries are distinct.

| Scope | Units | Median | Min | p95 | Max |
| --- | --- | ---: | ---: | ---: | ---: |
| Typed Rust primitive, including FFI | ns/call | 22.130 | 21.428 | 23.266 | 23.952 |
| Direct adapter process | ms/process | 0.415 | 0.376 | 0.524 | 0.567 |
| One-shot Bash with worker | ms/process | 4.496 | 4.236 | 5.335 | 5.465 |

The local harnesses were `/tmp/asl15/primitive.rs` and `/tmp/asl15/bench.py`. The primitive linked the Cargo release library with `rustc --edition 2024 -O --extern agent_security_layer=target/release/libagent_security_layer.rlib -L native=ARCHIVE_DIRECTORY`. The benchmark runner used `python3 /tmp/asl15/bench.py`.

An interim C audit identified zero-length spans that should bypass libc pointer use. The final bridge skips those calls. Interim images were superseded and their 12 task-owned tags and 2,266,994,688 bytes of disposable archives were removed. Root filesystem availability increased by 3,586,343,912 bytes during targeted interim cache pruning, with final build activity still running. Final images, raw and canonical evidence, benchmark harnesses and the negative-control tar remain outside Git under `/tmp/asl15`. No registry publication or host policy change occurred.

`serial_chunk_validate` is the next offline candidate when a consumer can independently supply pagination context. Report aggregation needs trustworthy source observations before exposing authoritative status.
