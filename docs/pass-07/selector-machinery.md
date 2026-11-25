# Native selector machinery

Source references are relative to pinned Shirudo `3dced1795c8772836f65e3efbcabd1f52f3de022`.

| Source | Responsibility |
|---|---|
| `util/bpm_tree.h:12–70` | Three inline lists and two pointer-owned maps. Each map entry stores one key, a fixed array of value slots and an occupied count. Zero counts convey omission. Native layout is mutable during construction. The comparison borrows const selectors. |
| `util/bpm_tree.c:21–85,152–218,221–365` | Grows/copies/frees owned maps. Publication parser decodes JSON, rejects duplicate map keys and explicitly empty lists, and transfers copied/allocated data into the publication. ASL does not bring this machinery into the native closure. |
| `util/bpm_tree.c:384–448,537–606,661–692` | Checks operation text, emits selector fields and binds the publication operation digest. Canonical publication text and signing stay outside ASL construction. |
| `util/bpm_tree_overlap.c:16–32,47–56,73–84,102–121` | `tree_selectors_disjoint` calls `lists_share` → `list_holds` → `strcmp` for exact lists; `prefixes_share` → `kernel_release_prefix_matches` for release prefixes; `kvs_exclude` → key `strcmp` and `lists_share` for each map. No allocation, discovery, mutation or shared state. |
| `util/kernel_release.c:8–19`, `include/shirudo/string.h:133–138` | Prefix test uses `strlen`, `strncmp` and the terminal/dot/hyphen check. |
| `util/bpm_tree_overlap.c:123–167` | Related coverage/withdrawal helpers reason about later delete operations. The adapter does not expose them. |
| `tools/shirudo-build/bpm-publish.c:963–987` | Publisher skips an earlier live add's XDP class conflict check only when selectors prove disjoint, among other exclusions. Otherwise it still investigates the artifact's classes before deciding. |
| `util/bpm_tree_state.c:338–474`, `builtin-bpm.c:2457–2476` | Live applicability queries uname, build ID, kconfig and labels, and can fail. It is a different boundary from offline comparison. |

The upstream unit suite exercises wildcard, exact lists, release boundaries, map conflicts and withdrawal. The upstream CBMC harness models disjointness and coverage over bounded selectors. The suite was run here. The CBMC proof was inspected and not executed.
