# Validation commands

The baseline and final core gates used the exact command sequence in [PASS 14 validation](../pass-14/validation.md). Native harness and upstream suite recipes are in [PASS 14 validation](../pass-14/validation.md) and [PASS 15 validation](../pass-15/validation.md). PASS 17 reran the existing seven bridge harnesses and all 78 pinned upstream cases.

```bash
cargo fmt --manifest-path container/batch/Cargo.toml -- --check
cargo check --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets
cargo clippy --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets -- -D warnings
cargo test --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch --all-targets
cargo build --locked --offline --release --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
cargo build --locked --offline --manifest-path container/batch/Cargo.toml --target-dir target/container-batch
cargo audit --file container/batch/Cargo.lock
cargo tree --locked --manifest-path container/batch/Cargo.toml -e features
shellcheck -x shell/asl.sh shell/control/batch-worker.sh container/batch-worker.sh \
  tests/{batch_cgroup,batch_ownership,batch_failures,benchmark_batch,container_batch,container_batch_image}.sh
```

The batch package is binary-only. Core doc tests ran in both lanes. Cargo batch tests cover arithmetic, tighter ancestors, retained pipes, bounded capture, command identity and direct child deadline. Shell fixture commands only exist in the test files. The explicit fault container test produces a temporary image and removes it after the assertions.

```bash
image=asl:pass17-final-production-release-1
id=$(docker image inspect --format '{{.Id}}' "$image")
bash tests/container_batch_image.sh "$image"
bash tests/container_batch.sh "$id"
bash tests/batch_failures.sh "$id"
bash tests/batch_cgroup.sh
bash tests/batch_ownership.sh
for n in 1 2 3; do bash container/test.sh "asl:pass17-final-production-release-$n"; done
ASL_PRODUCTION_IMAGE=$image ASL_DELEGATED_RUNTIME=runc \
  container/run.sh delegated-batch 2 32 '["authority","observe"]'
ASL_QUALIFICATION_IMAGE=asl:pass17-final-qualification-release-1 \
  container/run.sh baseline > /tmp/asl17/final-negative.tar
strace -f -ttt -T -o /tmp/asl17/cgroup-stage.trace -e trace=process,openat,write,mkdir,rmdir \
  bash tests/batch_cgroup.sh
bash tests/benchmark_batch.sh "$image" > /tmp/asl17/final-bench.tsv
```

Expected nonzero results are 69 with empty stdout for default Docker delegation, and 26 with failed memory-lock startup for the inherited memlock matrix. The user-scope tests only change their disposable systemd scope. Host probes and synthetic faults do not qualify the in-container delegated path.

The verified bundle and strict exporter commands are in [PASS 16 validation](../pass-16/validation.md). The disposable replay copy used `asl:pass17-final-` tags and pruned only the identified build-stage IDs from the just-completed solve. No package locks, canonical exporter or upstream source changed. Production inputs were sealed before measurement-only tests and final documentation were added. A test-only module declaration lives in the final Rust source and is excluded from release compilation.
