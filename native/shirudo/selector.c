#include <stdlib.h>
#include <string.h>

#include "selector.h"
#include "util/bpm_tree.h"
#include "util/bpm_tree_overlap.h"

enum {
    INVALID = -1,
    LIMIT = -2,
    NO_MEMORY = -3,
    ENTRY_BYTES = TREE_STRING_MAX + 1 + TREE_MAX_SELECTOR_VALUES * TREE_STRING_MAX,
    ENCODED_MAX = 5 + 3 * TREE_MAX_SELECTOR_VALUES * TREE_STRING_MAX +
                  (TREE_MAX_KCONFIG + TREE_MAX_LABELS) * ENTRY_BYTES,
};

struct input {
    const __u8 *bytes;
    size_t remaining;
};

static int byte(struct input *in)
{
    if (!in->remaining)
        return INVALID;
    in->remaining--;
    return *in->bytes++;
}

static int text(struct input *in, char dst[TREE_STRING_MAX])
{
    int len = byte(in);

    if (len < 0 || (size_t)len > in->remaining)
        return INVALID;
    for (int i = 0; i < len; i++)
        if (in->bytes[i] < 0x20)
            return INVALID;
    memcpy(dst, in->bytes, (size_t)len);
    dst[len] = '\0';
    in->bytes += len;
    in->remaining -= (size_t)len;
    return 0;
}

static int list(struct input *in, char (*values)[TREE_STRING_MAX], int *count)
{
    int n = byte(in);

    if (n < 0)
        return INVALID;
    if (n > TREE_MAX_SELECTOR_VALUES)
        return LIMIT;
    for (int i = 0; i < n; i++)
        if (text(in, values[i]))
            return INVALID;
    *count = n;
    return 0;
}

static int map(struct input *in, struct tree_selector_kv **pairs, int *count, int max)
{
    int n = byte(in);

    if (n < 0)
        return INVALID;
    if (n > max)
        return LIMIT;
    if (!n)
        return 0;
    *pairs = calloc((size_t)n, sizeof(**pairs));
    if (!*pairs)
        return NO_MEMORY;
    for (int i = 0; i < n; i++) {
        struct tree_selector_kv *entry = &(*pairs)[i];
        int ret;

        if (text(in, entry->key))
            return INVALID;
        for (int j = 0; j < i; j++)
            if (!strcmp((*pairs)[j].key, entry->key))
                return INVALID;
        ret = list(in, entry->values, &entry->n_values);
        if (ret)
            return ret;
        if (!entry->n_values)
            return INVALID;
    }
    *count = n;
    return 0;
}

static int decode(const __u8 *bytes, size_t length, struct tree_selector *out)
{
    struct input in = { bytes, length };
    int ret;

    if (!bytes)
        return INVALID;
    if (length > ENCODED_MAX)
        return LIMIT;
    ret = list(&in, out->architecture, &out->n_architecture);
    if (!ret)
        ret = list(&in, out->kernel_build_id, &out->n_kernel_build_id);
    if (!ret)
        ret = list(&in, out->kernel_release_prefix, &out->n_kernel_release_prefix);
    if (!ret)
        ret = map(&in, &out->kconfig, &out->n_kconfig, TREE_MAX_KCONFIG);
    if (!ret)
        ret = map(&in, &out->labels, &out->n_labels, TREE_MAX_LABELS);
    return !ret && in.remaining ? INVALID : ret;
}

__s32 asl_shirudo_compare_selectors_v1(const __u8 *a, size_t a_len,
                                     const __u8 *b, size_t b_len)
{
    struct tree_selector left = {}, right = {};
    int ret = decode(a, a_len, &left);

    if (!ret)
        ret = decode(b, b_len, &right);
    if (!ret)
        ret = tree_selectors_disjoint(&left, &right);
    free(right.labels);
    free(right.kconfig);
    free(left.labels);
    free(left.kconfig);
    return ret;
}
