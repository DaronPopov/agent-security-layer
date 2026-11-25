#include <string.h>
#include <linux/bpf.h>

#include "guard.h"
#include "util/identity.h"

_Static_assert(BPF_OBJ_NAME_LEN == 16, "guard name ABI width changed");

__s32 asl_shirudo_guard_name_v1(const __u8 *name, size_t name_len,
                               const __u8 *full, size_t full_len)
{
    char field[BPF_OBJ_NAME_LEN] = {0};
    char expected[256] = {0};

    if (!name || !full || name_len >= sizeof(field) ||
        full_len >= sizeof(expected) || (name_len && memchr(name, 0, name_len)) ||
        (full_len && memchr(full, 0, full_len)))
        return 2;

    if (name_len)
        memcpy(field, name, name_len);
    if (full_len)
        memcpy(expected, full, full_len);
    return guard_name_matches(field, expected) ? 0 : 1;
}
