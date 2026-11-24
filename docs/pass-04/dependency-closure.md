# Dependency closure

```text
Rust shirudo API
  -> private Rust FFI
  -> attachment.c + attachment.h
  -> util/upatch.c: prog_specs_parse / prog_specs_xdp_classes / prog_specs_free
       -> util/malloc.c: allocation and scrub/free
       -> glibc byte, string and allocation services
```

The C ABI adapter and upstream parser include `util/upatch.h`, which pulls in `include/shirudo/{upatch,misc,compiler,types,byteorder}.h` and system headers. The parser also includes `include/shirudo/{overflow,string}.h` and `util/{hex,malloc}.h`. The remaining C objects use these utility headers and libc. Linux UAPI and glibc development headers are build prerequisites. `cc -MM` confirmed the repository header relationships.

| Layer | Observed closure |
|---|---|
| Compiled source | ASL `native/attachment.c`; upstream `util/upatch.c`, `util/hex.c`, `util/string.c`, `util/malloc.c`. |
| Whole-object link | `attachment.o` calls the three parser symbols. `upatch.o` includes unused file/container entry points and needs `hex_decode`, `name_has_suffix`, allocation helpers and libc. `hex.o` needs `xmalloc`; `string.o` and `malloc.o` depend on libc. |
| Final optimized link | Map retained adapter, parser, aggregate, free and allocator sections. It discarded the unrelated file-open/parser and hex/string sections. The reusable archive includes the latter two objects so whole-object linkers can resolve references without a mandatory GC flag. |
| Runtime executable | ELF entries for `libgcc_s.so.1`, `libc.so.6` and the x86-64 loader. The reachable parser owns heap allocations. It sets target FDs to -1 and does no target file lookups. No OpenSSL, curl, LuaJIT, libbpf, TPM, BTF or kernel program is loaded by this path. |

Cargo's opt-in build checks the independent checkout root, HEAD and pristine status including ignored files, then compiles the explicit list directly from the checkout. It uses a native x86-64 GNU/Linux host and target, `cc` and GNU `ar rcsD`, optimization and function/data sections, hidden symbols, stack protection and fortify. Flags also select GNU C11, unsigned char, 64-bit file offsets and the upstream aliasing/overflow conventions. The archive is generated under Cargo's output directory. The baseline Cargo build returns before checking for Git, C tools or upstream.

Measured optimized archive size was 43,324 bytes, with five objects and one ASL adapter symbol. Upstream C symbols are hidden and the linked probe has a local `asl_shirudo_attachment_v1` symbol. No raw ABI symbol is a Rust public export. [ABI contract](abi-contract.md)
