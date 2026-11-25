# Validation commands

The core, shell, runner and loader gate commands are in [PASS 14 validation](../pass-14/validation.md). The native sanitizer harnesses and upstream tree commands are in [PASS 14 validation](../pass-14/validation.md) and [PASS 15 validation](../pass-15/validation.md). PASS 16 also exercised the separate batch manifest.

```bash
cargo fmt --manifest-path container/batch/Cargo.toml -- --check
cargo check --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets
cargo clippy --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets -- -D warnings
cargo test --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets
cargo build --locked --offline --release --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
cargo build --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
cargo tree --locked --manifest-path container/batch/Cargo.toml -e features
cargo audit --file container/batch/Cargo.lock
shellcheck -x shell/asl.sh shell/control/batch-worker.sh container/batch-worker.sh \
  tests/{batch_cgroup,batch_failures,benchmark_batch,container_batch,container_batch_image}.sh
```

The Docker integration suite uses a trusted temporary image derived from the shipping image, with a synthetic entrypoint for invalid output and failures. The trusted entrypoint emits only the fixture data specified in the test. The underlying wrapper, resource and cleanup paths are the actual production paths.

```bash
image=asl:pass16-final-production-release-1
id=$(docker image inspect --format '{{.Id}}' "$image")
bash tests/container_batch_image.sh "$image"
bash tests/container_batch.sh "$id"
bash tests/batch_failures.sh "$id"
bash tests/batch_cgroup.sh
for n in 1 2 3; do bash container/test.sh "asl:pass16-final-production-release-$n"; done
ASL_PRODUCTION_IMAGE=$image ASL_DELEGATED_RUNTIME=runc \
  container/run.sh delegated-batch 2 32 '["authority","observe"]'
ASL_QUALIFICATION_IMAGE=asl:pass16-final-qualification-release-1 \
  container/run.sh baseline > /tmp/asl16/negative.tar
bash tests/benchmark_batch.sh "$image"
```

Expected exits are 69 from the stock nondelegated container and 26 from the inherited 8 MiB memlock negative control. The benchmark arguments use a 32 MiB address-space cap per worker. Each warm series has two warmups and ten recorded invocations, with 12 offered jobs each. The mixed case admits one intentional invalid request among eleven successful calculations. Cold startup has one warmup and five recorded Docker launches with one valid job each. The benchmark emits seconds-derived integer microseconds and distinct cgroup peak rows for each warm series. The measurement includes invocation launch and completed output collection, and excludes post-run validation. The sequential control validates the same record fields.

The existing `container/reproduce.sh` built both targets. A disposable script copy gave the images unused aliases and reclaimed only identified build-stage cache records produced by the current solve after export and verification. Build recipe, canonical exporter, pinned sources, and package bundle were otherwise unchanged. The initial exporter attempt detected a non-time PAX difference on a long license path. PASS 16 shortened the license directory layout by removing the redundant registry directory component, preserving crate version and license bytes. All final runs used the strict unchanged exporter. Raw logs and archives are under `/tmp/asl16`.

The batch package is binary-only. The explicit `cargo test --doc` probe reports no library target. The two core doctest lanes passed. The batch package's Cargo test target has zero Rust tests. Its behavioral integration cases are the shell suites above.
