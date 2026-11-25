# PASS 10 path and validation map

| PASS 09 path | Current path |
|---|---|
| `src/{artifact.rs,domain.rs}` | `src/domain/{artifact.rs,mod.rs}` |
| `src/{resource,admission}.rs` | `src/authority/{resource,admission}.rs` |
| `src/{execution.rs,capture.rs}` | `src/execution/{mod.rs,capture.rs}` |
| `src/{shirudo.rs,condition.rs,selector.rs}` | `src/shirudo/{mod.rs,condition.rs,selector.rs}` |
| `src/{native.rs,native_resource.rs}` | `src/native/{mod.rs,resource.rs}` |
| `native/{artifact,attachment,condition,selector}.[ch]` | `native/shirudo/` with the same filenames |
| `native/resource.c` | `native/system/resource.c` |
| `scripts/qualification/*.sh` | `qualification/*.sh`. The old `run.sh` remains a thin compatibility entry point. |

The old run command was published in the operator README and has a concrete external consumer path. Historical report recipes refer to the checkout used for their pass. For use against the current tree, substitute the corresponding path above. Historical fixture and evidence paths remain exact. Cargo's package, feature name, entry points, binary/example names, `OUT_DIR/libasl_shirudo_native.a`, and public Rust import spellings are unchanged. Cargo auto-discovers integration tests in `tests/`.

The linked archive's five ASL ABI symbols are `asl_shirudo_attachment_v1`, `asl_shirudo_artifact_v1`, `asl_shirudo_kernel_prefix_v1`, `asl_shirudo_compare_selectors_v1` and `asl_memlock_v1`. Build flags retain hidden C visibility. Cargo links six upstream utility objects, with sources listed in `build.rs`, from the pristine independently pinned checkout. No native ABI signatures or implementations moved across authority boundaries.

CI runs pinned toolchain verification, rustfmt, locked all-target checks and tests, all-feature Clippy with warnings denied, default/native doctests and release builds, source LOC and dependency checks, Bash syntax and its dispatch regression, then verifies upstream. For full local regression, run the historical sanitizer recipes with the C path substitutions above, the pinned 67-case unit/fixture set, then run the shell checks from the repository root.

```sh
shellcheck -x shell/asl.sh scripts/qualification/run.sh qualification/{run,test}.sh tests/shell_control.sh
bash tests/shell_control.sh
cargo build --locked --release --features native-shirudo --bin asl-memlock-exec --example qualify_memlock
qualification/test.sh
```

The recursive source inventory counts all relocated Rust, C and Bash files under the same physical-line rule. Its exact unsafe override allowlist follows the two private Rust files.
