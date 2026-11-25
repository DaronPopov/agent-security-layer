# PASS 14 validation

Run from the ASL root on Linux x86-64. The toolchain came from the repository pin. Cargo.lock contains only ASL.

```bash
rustup show active-toolchain
rustc -V
cargo -V
cargo fmt --version
cargo clippy --version
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
for lane in default native-shirudo; do
    features=()
    if [[ $lane == native-shirudo ]]; then features=(--features native-shirudo); fi
    cargo check --locked --all-targets "${features[@]}"
    cargo test --locked --all-targets "${features[@]}"
    cargo test --locked --doc "${features[@]}"
    cargo build --locked --release "${features[@]}"
    cargo tree --locked --target all "${features[@]}"
    bash tests/shell_tools.sh "$lane"
    bash tests/shell_session.sh "$lane"
done
cargo test --locked --test source_loc repository_source_files_within_limit -- --nocapture
bash tests/shell_control.sh
bash qualification/test.sh
bash container/test-loader-evidence.sh
git ls-files -z '*.sh' | while IFS= read -r -d '' file; do bash -n "$file" || exit; done
shellcheck -x shell/asl.sh tests/{shell_tools,shell_session,shell_control}.sh \
    qualification/{run,test}.sh scripts/qualification/run.sh \
    container/{apt-install,prepare-packages,qualify,reproduce,run,test,test-loader-evidence}.sh
```

ShellCheck 0.11.0 passed for entry points with sources loaded. A supplemental standalone check of every sourced fragment produced existing cross-file variable and shell-context diagnostics. Syntax validation covered every tracked Bash file.

The native harnesses used Clang 21 with ASan, UBSan and leak detection. These commands cover all six ASL bridge harnesses and the reduced upstream units.

```bash
u="$PWD/foreign-repos/shirudo"
dir=$(mktemp -d)
flags=(-std=gnu11 -O1 -g -D_GNU_SOURCE -funsigned-char -fno-strict-aliasing
       -fno-strict-overflow -fno-omit-frame-pointer -fsanitize=address,undefined
       -fno-sanitize-recover=all -I. "-I$u" "-I$u/include" "-I$u/util")
export ASAN_OPTIONS=detect_leaks=1
upatch=("$u"/util/{upatch,hex,string,malloc}.c)
clang-21 "${flags[@]}" tests/native_abi.c native/shirudo/attachment.c "${upatch[@]}" -o "$dir/attachment"
"$dir/attachment"
clang-21 "${flags[@]}" tests/artifact_abi.c native/shirudo/{artifact,attachment}.c \
    "${upatch[@]}" -Wl,--wrap=calloc -o "$dir/artifact"
"$dir/artifact" docs/pass-05/qualification/bpf-load.upatch docs/pass-03/qualification/structural-java.upatch
clang-21 "${flags[@]}" tests/condition_abi.c native/shirudo/condition.c "$u/util/kernel_release.c" -o "$dir/condition"
"$dir/condition"
clang-21 "${flags[@]}" tests/selector_abi.c native/shirudo/selector.c \
    "$u"/util/{bpm_tree_overlap,kernel_release}.c -Wl,--wrap=calloc -o "$dir/selector"
"$dir/selector"
clang-21 "${flags[@]}" tests/resource_abi.c native/system/resource.c \
    -Wl,--wrap=getrlimit,--wrap=setrlimit -o "$dir/resource"
"$dir/resource"
clang-21 "${flags[@]}" -Wall -Wextra -Werror tests/digest_abi.c native/shirudo/digest.c \
    "$u"/util/{hex,string,malloc}.c -o "$dir/digest"
"$dir/digest"
clang-21 "${flags[@]}" "$u"/testing/unit/{unit,upatch}.c "${upatch[@]}" -o "$dir/upatch"
"$dir/upatch"
for suite in kernel_release conditions kconfig; do
    clang-21 "${flags[@]}" "$u"/testing/unit/{unit,"$suite"}.c \
        "$u"/util/{kernel_release,conditions,kconfig,string,malloc}.c -o "$dir/$suite"
    "$dir/$suite"
done
clang-21 "${flags[@]}" "$u"/testing/unit/{unit,hex}.c "$u"/util/{hex,string,malloc}.c -o "$dir/hex"
"$dir/hex"
```

The overlap suite ran from the existing independently built pinned upstream test tree. Its Git revision matched the pin. The t6004 suite ran from a fresh archive of the checkout. Counts were upatch 21, kernel release 3, conditions 10, kconfig 5, hex 8, overlap 6 and t6004 22.

```bash
LD_LIBRARY_PATH=/tmp/asl08-build/sys/usr/lib/x86_64-linux-gnu /tmp/asl08-build/src/build/unit/bpm_tree_overlap
mkdir "$dir/upstream"
git -C "$u" archive HEAD | tar -x -C "$dir/upstream"
(
    cd "$dir/upstream"
    cc -std=gnu11 -O2 -Iinclude -I. testing/helper/test-conditions.c \
        util/{conditions,string,malloc}.c -o testing/helper/test-conditions
    sh testing/functional/tamperproof/t6004-conditions.sh
)
```

The digest harness compared 18,105 inputs against direct upstream calls with zero mismatches. It exercised each nonzero byte at each of 71 positions, checked canonical output and checked that rejection preserved the destination. Separate boundary tests covered null, NUL, empty, truncated, oversized, `SIZE_MAX` and bad output buffers. Rust tests exercised unknown statuses, malformed native success output, direct and adapter equivalence, and invalid data. Session tests covered native availability, request correlation, reset accounting, nested Bash, NUL, malformed input, timeout, worker cleanup and output limits. There is no native heap allocation to fault. The Rust output reservation is fallible, and an actual allocation failure was untested. The established synthetic transport cases use trusted backend doubles.

## Container replay

The package context was the retained checksum-verified PASS 13.1 bundle. The install steps rechecked locked bytes with networking disabled. The builds used the existing no-cache `container/reproduce.sh` pipeline and sealed Git tree `67e3612637dd51ebbbfbcb2dad9f69e8f610726c`. The final docs and test-only additions were outside image inputs. The initially interrupted third solves were retried from each original source archive with the same build command and canonical exporter. These commands describe the replay inputs and runtime checks. The paths and tags need to be unused for a fresh run.

```bash
revision=HEAD
container/reproduce.sh "$revision" /tmp/asl131/immutable-packages /tmp/asl14/production-final production
container/reproduce.sh "$revision" /tmp/asl131/immutable-packages /tmp/asl14/qualification qualification
for n in 1 2 3; do bash container/test.sh "asl:pass131-production-release-$n"; done
ASL_QUALIFICATION_IMAGE=asl:pass131-qualification-release-1 container/run.sh baseline > /tmp/asl14/negative.tar
```

The baseline qualifier returned 26, as expected for the bounded budget matrix. Its result records verify 8 MiB soft and hard. Ten trials each of version, help, builder help, known input and malformed input stopped at memory locking. The 704-byte known Java fixture and malformed input were separately exercised through ASL's artifact inspection worker in the shipping regression. The production CLI's successful dispatch trials require the expanded operator setup and were outside this run.
