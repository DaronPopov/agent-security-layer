#include <assert.h>
#include <stdlib.h>
#include <string.h>

#include "native/shirudo/selector.h"
#include "util/bpm_tree.h"
#include "util/bpm_tree_overlap.h"

static int allocations_before_failure = -1;
void *__real_calloc(size_t count, size_t size);

void *__wrap_calloc(size_t count, size_t size)
{
    if (allocations_before_failure == 0)
        return NULL;
    if (allocations_before_failure > 0)
        allocations_before_failure--;
    return __real_calloc(count, size);
}

static void encode_text(__u8 **position, const char *value)
{
    size_t length = strlen(value);

    *(*position)++ = (__u8)length;
    memcpy(*position, value, length);
    *position += length;
}

static void encode_list(__u8 **position, const char (*values)[TREE_STRING_MAX], int count)
{
    *(*position)++ = (__u8)count;
    for (int i = 0; i < count; i++)
        encode_text(position, values[i]);
}

static void encode_map(__u8 **position, const struct tree_selector_kv *pairs, int count)
{
    *(*position)++ = (__u8)count;
    for (int i = 0; i < count; i++) {
        encode_text(position, pairs[i].key);
        encode_list(position, pairs[i].values, pairs[i].n_values);
    }
}

static size_t encode(__u8 *bytes, const struct tree_selector *s)
{
    __u8 *p = bytes;

    encode_list(&p, s->architecture, s->n_architecture);
    encode_list(&p, s->kernel_build_id, s->n_kernel_build_id);
    encode_list(&p, s->kernel_release_prefix, s->n_kernel_release_prefix);
    encode_map(&p, s->kconfig, s->n_kconfig);
    encode_map(&p, s->labels, s->n_labels);
    return (size_t)(p - bytes);
}

static void compare(const struct tree_selector *a, const struct tree_selector *b)
{
    __u8 left[1024], right[1024];
    size_t alen = encode(left, a), blen = encode(right, b);
    int expected = tree_selectors_disjoint(a, b);

    assert(asl_shirudo_compare_selectors_v1(left, alen, right, blen) == expected);
    assert(asl_shirudo_compare_selectors_v1(right, blen, left, alen) == expected);
}

static void maximum_selector(void)
{
    const size_t capacity = 569477;
    struct tree_selector_kv *pairs = calloc(TREE_MAX_KCONFIG, sizeof(*pairs));
    __u8 *bytes = malloc(capacity);
    struct tree_selector s = {
        .n_architecture = TREE_MAX_SELECTOR_VALUES,
        .n_kernel_build_id = TREE_MAX_SELECTOR_VALUES,
        .n_kernel_release_prefix = TREE_MAX_SELECTOR_VALUES,
        .kconfig = pairs, .n_kconfig = TREE_MAX_KCONFIG,
        .labels = pairs, .n_labels = TREE_MAX_LABELS,
    };

    assert(pairs && bytes);
    for (int i = 0; i < TREE_MAX_SELECTOR_VALUES; i++) {
        memset(s.architecture[i], 'a', TREE_STRING_MAX - 1);
        memset(s.kernel_build_id[i], 'b', TREE_STRING_MAX - 1);
        memset(s.kernel_release_prefix[i], 'c', TREE_STRING_MAX - 1);
    }
    for (int i = 0; i < TREE_MAX_KCONFIG; i++) {
        memset(pairs[i].key, 'k', TREE_STRING_MAX - 1);
        pairs[i].key[0] = (char)('0' + i);
        pairs[i].n_values = TREE_MAX_SELECTOR_VALUES;
        for (int j = 0; j < TREE_MAX_SELECTOR_VALUES; j++)
            memset(pairs[i].values[j], 'v', TREE_STRING_MAX - 1);
    }
    assert(encode(bytes, &s) == capacity);
    assert(asl_shirudo_compare_selectors_v1(bytes, capacity, bytes, capacity) ==
           tree_selectors_disjoint(&s, &s));
    free(bytes);
    free(pairs);
}

int main(void)
{
    const char *prefixes[] = {"", "6.1", "6.1-custom", "6.10", "6.1+other"};
    struct tree_selector_kv y = {.key = "CONFIG_X", .values = {"y"}, .n_values = 1};
    struct tree_selector_kv n = {.key = "CONFIG_X", .values = {"n"}, .n_values = 1};
    struct tree_selector a = {.kconfig = &y, .labels = &y};
    struct tree_selector b = {.kconfig = &n, .labels = &n};
    const __u8 empty[5] = {};
    __u8 left[1024], right[1024];
    size_t alen, blen;

    for (unsigned int mask = 0; mask < 32; mask++) {
        a.n_architecture = !!(mask & 1);
        memcpy(a.architecture[0], "x86_64", sizeof("x86_64"));
        b.n_architecture = 1;
        memcpy(b.architecture[0], "arm64", sizeof("arm64"));
        a.n_kernel_build_id = !!(mask & 2);
        memcpy(a.kernel_build_id[0], "aa", sizeof("aa"));
        b.n_kernel_build_id = 1;
        memcpy(b.kernel_build_id[0], "bb", sizeof("bb"));
        a.n_kernel_release_prefix = !!(mask & 4);
        b.n_kernel_release_prefix = 1;
        a.n_kconfig = !!(mask & 8);
        a.n_labels = !!(mask & 16);
        b.n_kconfig = b.n_labels = 1;
        for (size_t i = 0; i < sizeof(prefixes) / sizeof(prefixes[0]); i++) {
            memcpy(a.kernel_release_prefix[0], prefixes[i], strlen(prefixes[i]) + 1);
            for (size_t j = 0; j < sizeof(prefixes) / sizeof(prefixes[0]); j++) {
                memcpy(b.kernel_release_prefix[0], prefixes[j], strlen(prefixes[j]) + 1);
                compare(&a, &b);
            }
        }
        compare(&a, &a);
    }

    alen = encode(left, &a);
    blen = encode(right, &b);
    for (size_t i = 0; i < blen; i++)
        assert(asl_shirudo_compare_selectors_v1(left, alen, right, i) == -1);
    for (int i = 0; i < 4; i++) {
        allocations_before_failure = i;
        assert(asl_shirudo_compare_selectors_v1(left, alen, right, blen) == -3);
    }
    allocations_before_failure = -1;
    compare(&a, &b);
    assert(asl_shirudo_compare_selectors_v1(NULL, 5, empty, 5) == -1);
    assert(asl_shirudo_compare_selectors_v1(empty, 1000000, empty, 5) == -2);
    assert(asl_shirudo_compare_selectors_v1((const __u8[]){17}, 1, empty, 5) == -2);
    assert(asl_shirudo_compare_selectors_v1((const __u8[]){1,1,0}, 3, empty, 5) == -1);
    assert(asl_shirudo_compare_selectors_v1((const __u8[]){0,0,0,0,0,9}, 6, empty, 5) == -1);
    const __u8 duplicate[] = {0, 0, 0, 2, 1, 'k', 1, 1, 'a', 1, 'k', 1, 1, 'b', 0};
    assert(asl_shirudo_compare_selectors_v1(duplicate, sizeof(duplicate), empty, 5) == -1);
    maximum_selector();
    return 0;
}
