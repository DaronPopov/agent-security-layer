# Validation commands

Run the Cargo, shell, runner and loader gates in [PASS 14 validation](../pass-14/validation.md) with the repository toolchain. The six previous ABI sanitizer harnesses and 75 existing upstream cases in that document were rerun. The new bridge and pinned identity unit suite used the following additional commands. The reduced link deliberately omits libbpf. Unreferenced upstream functions are discarded.

```bash
u="$PWD/foreign-repos/shirudo"
out=$(mktemp -d)
flags=(-std=gnu11 -O1 -g -D_GNU_SOURCE -funsigned-char
       -ffunction-sections -fdata-sections -Wl,--gc-sections
       -fsanitize=address,undefined -fno-sanitize-recover=all
       "-I$u" "-I$u/include" "-I$u/util" "-I$u/vendor/libbpf"
       "-I$u/vendor/libbpf/include/uapi")
clang-21 "${flags[@]}" -Wall -Wextra -Werror tests/guard_abi.c \
  native/shirudo/guard.c "$u/util/identity.c" -o "$out/guard-abi"
ASAN_OPTIONS=detect_leaks=1 "$out/guard-abi"
clang-21 "${flags[@]}" "$u"/testing/unit/{unit,identity}.c "$u/util/identity.c" -o "$out/identity"
ASAN_OPTIONS=detect_leaks=1 "$out/identity"
```

The differential seed is `0x15c0ffee`. The harness applies xorshift32 with shifts 13, 17 and 5. It chooses an expected length in 0–255 and fills it with nonzero bytes. It creates a 0–15 byte candidate from the expected prefix and cycles through unchanged, single-byte XOR and shortened candidates. It compares the adapter result to a separate call to upstream `guard_name_matches` with direct terminated buffers. The oracle tests marshalling and status equivalence to the pinned predicate. It does not prove behavior on live BPF objects. The 12,000 pairs yielded 4,035 matches and 7,965 mismatches, all agreeing with the oracle. Eight additional ABI assertions exercised maximum, empty, over-limit, extreme length, null and embedded-NUL input. The upstream identity unit separately covers a fully unterminated kernel field. Rust adds boundary, collision, non-UTF-8, malformed, wrong-arity and unexpected-status checks. The leaf and its C/Rust input marshalling have no heap allocation failure path.

```bash
archive=$(find target/release -name libasl_shirudo_native.a -print -quit)
readelf -Ws "$archive" | awk '/GLOBAL.*HIDDEN.*asl_.*v1/ {print $NF}' | sort -u
readelf -Ws target/release/asl-control
readelf -d target/release/asl-control
nm -D --defined-only target/release/asl-control
strace -f -e trace=process -o "$out/oneshot.trace" \
  shell/asl.sh guard compare-name shirudo_bpffs_s shirudo_bpffs_sb
```

The process trace observed worker exec, exit 0 and supervisor wait/reap, followed by supervisor exit 0. A subsequent `pgrep -x asl-control` found no remaining worker. The linked binary retained the guard leaf and bridge. Its symbols and dependency table showed no retained BPF API references or new dynamically exported native symbols.

## Container replay

Use the existing package lock and canonical export pipeline. PASS 15 changed only the local aliases in a temporary invocation copy of the replay script because the PASS 14 aliases already existed. The final source archive came from a sealed Git tree. Final prose and identity evidence are outside image inputs.

```bash
out=$(mktemp -d)
sed -e 's|directory=$(realpath.*|directory=$PWD/container|' \
    -e 's/asl:pass131-/asl:pass15-final-/g' container/reproduce.sh > "$out/replay.sh"
bash "$out/replay.sh" HEAD /tmp/asl131/immutable-packages "$out/production" production
bash "$out/replay.sh" HEAD /tmp/asl131/immutable-packages "$out/qualification" qualification
for n in 1 2 3; do
  bash container/test.sh "asl:pass15-final-production-release-$n"
done
ASL_QUALIFICATION_IMAGE=asl:pass15-final-qualification-release-1 \
  container/run.sh baseline > "$out/negative.tar"
```

Exit 26 is expected for the 8 MiB baseline matrix. Trial transcripts recorded the effective 8 MiB soft and hard limits and memory-lock failure before CLI dispatch. Production regression checks the worker, schema-1 session compatibility, qualification-file exclusion and the existing confinement policy. Neither test calls live kernel enforcement.
