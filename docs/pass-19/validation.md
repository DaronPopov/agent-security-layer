# Validation

The run started from clean local and remote main at `4e4575746ef25be77685897f7d8c97a067d6a016`, with pristine Shirudo at `3dced1795c8772836f65e3efbcabd1f52f3de022`. Rust 1.100.0 and edition 2024 remained pinned. The core dependency graph contained only ASL. Tokio remains isolated in the batch package.

Use the core, native and shell gates in [PASS 14](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-14/validation.md), the sanitizer and upstream additions in [PASS 15](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-15/validation.md), and the batch and ownership regressions in [PASS 17](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-17/validation.md) and [PASS 18](../pass-18/validation.md). The suite exercised 20 default tests, 61 native tests, six batch tests, both core doctest runs, seven sanitizer harnesses and 78 pinned upstream cases. Locked builds and checks, formatting, warnings-denied Clippy, Bash syntax, ShellCheck, source LOC, session, loader closure and runner checks passed. Cargo Audit covered the 16 batch lock entries without findings against RustSec database revision `c5279d0b0c9e8b70df666eb6d1edbabcfd1176bd`.

Use the retained immutable local image aliases or replay the canonical images using the PASS 18 commands before running these commands. The out path must be new and writable. A working user systemd manager with CPU, memory and PID controllers and the existing access to the stock Docker daemon are required.

```bash
out=$(mktemp -d)
python3 -B tests/coexistence/run.py "$out/coexistence.jsonl"
python3 -B tests/coexistence/run.py "$out/asl-only.jsonl" --asl-only
python3 -B tests/coexistence/summarize.py "$out/coexistence.jsonl" "$out/asl-only.jsonl" "$out/summary.json"
prod=asl:pass18-final-production-release-1
qual=asl:pass18-final-qualification-release-1
prod_id=$(docker image inspect --format '{{.Id}}' "$prod")
qual_id=$(docker image inspect --format '{{.Id}}' "$qual")
bash tests/container_batch_image.sh "$prod"
bash tests/container_batch.sh "$prod_id"
bash tests/batch_failures.sh "$prod_id"
bash tests/batch_cgroup.sh
bash tests/batch_ownership.sh
bash docs/pass-18/cgroup-sibling.sh
for n in 1 2 3; do bash container/test.sh "asl:pass18-final-production-release-$n"; done
ASL_QUALIFICATION_IMAGE=$qual container/run.sh baseline > "$out/memlock8.tar"
bash docs/pass-18/memlock-lane.sh "$qual_id" 32 > "$out/memlock32.tar"
for runtime in runc io.containerd.runc.v2 nvidia; do
    ASL_PRODUCTION_IMAGE=$prod ASL_DELEGATED_RUNTIME=$runtime \
        container/run.sh delegated-batch 2 32 '["authority","observe"]'
done
ASL_PRODUCTION_IMAGE=$prod ASL_DELEGATED_RUNTIME=runc ASL_BATCH_CGROUP_ROOT=/sys/fs/cgroup/.. \
    container/run.sh delegated-batch 2 32 '["authority","observe"]'
```

The baseline memlock runner is expected to return 26 and delegated negative controls are expected to return 69 with no result stream. The exact 32 MiB hard-limit rerun independently confirms the previous serial result. Peak locked memory remains PASS 18's traced evidence. Parallel locking and its interference with protected applications remain unqualified.

No image-consumed files changed. The changed worker wrapper is a host script excluded from the build context and the harness lives under `tests/`. The Dockerfile, Shirudo pin, verified build package recipes and canonical exporter were preserved. The three previously sealed no-cache solves per target were verified again by config ID and canonical archive checksum. A fresh build solve was unnecessary. [Production identity](../pass-18/production-identity.json) · [Qualification identity](../pass-18/qualification-identity.json)
