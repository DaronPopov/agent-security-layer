# Validation and reproduction

Start with the pinned repository toolchain. Use [PASS 14 validation](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-14/validation.md) for the default/native Cargo, shell, runner, loader and six native harnesses. Add the seventh harness and the identity suite from [PASS 15 validation](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-15/validation.md), and use the separate batch gates in [PASS 17 validation](https://github.com/DaronPopov/agent-security-layer/blob/89bdb873a471b8fed2c6728e549dd1b5e74ec544/docs/pass-17/validation.md). The PASS 18 overlap suite was linked from the unchanged pinned source, with functions outside the reduced test closure discarded by the linker. The pinned libcurl development package was extracted to a temporary sysroot for headers.

```bash
u="$PWD/foreign-repos/shirudo"
clang-21 "${flags[@]}" "$u"/testing/unit/{unit,bpm_tree_overlap}.c \
    "$u"/util/{bpm_tree,bpm_tree_overlap,kernel_release,string,malloc}.c -o "$out/overlap"
ASAN_OPTIONS=detect_leaks=1 "$out/overlap"
```

The `flags` array in the overlap command is the PASS 15 array, including sanitizer and section-GC options. The t6004 fixture suite ran from a pristine Git archive of the upstream pin. The seven bridge harnesses and all 78 cases in the established upstream gate passed. The 20 default, 61 native, six batch tests and two core doctest runs passed. The default/native and batch locked checks and release builds, warnings-denied Clippy, formatting, source LOC, Bash syntax, ShellCheck, shell tools, session, qualification runner and loader regressions passed. Cargo Audit scanned 16 batch lock entries against RustSec database revision `c5279d0b0c9e8b70df666eb6d1edbabcfd1176bd` without findings. There is no batch library doctest target.

The canonical exporter and image recipe were reused unchanged. The original primary mirror returned 404 for 11 pinned files. The alternate mirror recovery fetched the exact existing digests through the dated snapshot or existing Ubuntu mirrors. Both package lane inventories passed strict SHA-256 verification before the image builds. No lock file changed.

```bash
revision=5451fd2ff358b294845c34a129ddd5c3f97c72c6
bundle=/tmp/asl18/packages
out=/tmp/asl18
sed -e 's|directory=$(realpath.*|directory=$PWD/container|' \
    -e 's/asl:pass131-/asl:pass18-final-/g' container/reproduce.sh > "$out/replay.sh"
for target in production qualification; do
    bash "$out/replay.sh" "$revision" "$bundle" "$out/final-$target" "$target"
done
```

The measured runs reclaimed newly identified unshared build cache IDs after each solve to fit available storage. The exporter diff compared every canonical inventory and archive, with the Docker load alias archive excluded. The alias-specific load archive is separate from the canonical OCI archive. The retained raw image identities differ from canonical identities. Initial unused provisional builds were stopped and their recorded cache IDs reclaimed.

```bash
prod=asl:pass18-final-production-release-1
qual=asl:pass18-final-qualification-release-1
prod_id=$(docker image inspect --format '{{.Id}}' "$prod")
qual_id=$(docker image inspect --format '{{.Id}}' "$qual")
for n in 1 2 3; do bash container/test.sh "asl:pass18-final-production-release-$n"; done
bash tests/container_batch_image.sh "$prod"
bash tests/container_batch.sh "$prod_id"
bash tests/batch_failures.sh "$prod_id"
bash tests/batch_cgroup.sh
bash tests/batch_ownership.sh
bash docs/pass-18/cgroup-sibling.sh
for runtime in runc io.containerd.runc.v2 nvidia; do
    ASL_PRODUCTION_IMAGE=$prod ASL_DELEGATED_RUNTIME=$runtime \
        container/run.sh delegated-batch 2 32 '["authority","observe"]'
done
ASL_PRODUCTION_IMAGE=$prod ASL_DELEGATED_RUNTIME=runc ASL_BATCH_CGROUP_ROOT=/sys/fs/cgroup/.. \
    container/run.sh delegated-batch 2 32 '["authority","observe"]'
ASL_QUALIFICATION_IMAGE=$qual container/run.sh baseline > "$out/final-baseline.tar"
ASL_QUALIFICATION_IMAGE=$qual container/run.sh authorized-sweep > "$out/final-sweep.tar"
for budget in 8 16 32 64 128 256; do
    bash docs/pass-18/memlock-lane.sh "$qual_id" "$budget" > "$out/final-budget-$budget.tar"
done
for budget in 8 16 32 64 128 256; do
    bash docs/pass-18/memlock-lane.sh "$qual_id" "$budget" --trace > "$out/final-trace-$budget.tar"
done
bash tests/benchmark_batch.sh "$prod" > "$out/final-bench.tsv"
```

The negative delegation commands must return 69 with empty stdout. The original baseline matrix must return 26 because its larger points are unavailable. The separate 8 MiB lane requests only 8 MiB, so the experimental harness can return zero while every target command fails startup. Inspect the trial records for workload results. Full run archives are retained under `/tmp/asl18` on the qualification host.
