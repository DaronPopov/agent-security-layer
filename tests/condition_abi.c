#include <assert.h>
#include <string.h>

#include "native/shirudo/condition.h"
#include "util/kernel_release.h"

int main(void)
{
    const char *samples[] = {
        "", "6.1", "6.10", "6.1.0", "6.1-custom", "6.1+custom",
        "6.1_CUSTOM", "06.1", "six", "six-more", "SIX", "\xff",
    };
    char limit[257];

    for (size_t i = 0; i < sizeof(samples) / sizeof(samples[0]); i++) {
        for (size_t j = 0; j < sizeof(samples) / sizeof(samples[0]); j++) {
            const char *prefix = samples[i], *release = samples[j];
            int expected = kernel_release_prefix_matches(release, prefix) ?
                CONDITION_MATCHED : CONDITION_NOT_MATCHED;

            assert(asl_shirudo_kernel_prefix_v1(prefix, strlen(prefix) + 1,
                release, strlen(release) + 1) == expected);
        }
    }
    assert(asl_shirudo_kernel_prefix_v1("", 1, NULL, 0) == CONDITION_MISSING_RELEASE);
    assert(asl_shirudo_kernel_prefix_v1("", 1, NULL, 1) == CONDITION_INVALID_INPUT);
    assert(asl_shirudo_kernel_prefix_v1(NULL, 0, "", 1) == CONDITION_INVALID_INPUT);
    assert(asl_shirudo_kernel_prefix_v1("6.1", 3, "", 1) == CONDITION_INVALID_INPUT);
    assert(asl_shirudo_kernel_prefix_v1("x\0y", 4, "", 1) == CONDITION_INVALID_INPUT);
    assert(asl_shirudo_kernel_prefix_v1("", 1, "", 0) == CONDITION_INVALID_INPUT);

    memset(limit, 'x', sizeof(limit));
    limit[255] = '\0';
    limit[256] = '\0';
    assert(asl_shirudo_kernel_prefix_v1(limit, 256, limit, 256) == CONDITION_MATCHED);
    assert(asl_shirudo_kernel_prefix_v1(limit, 257, "", 1) == CONDITION_LIMIT_EXCEEDED);
    assert(asl_shirudo_kernel_prefix_v1("", 1, limit, 257) == CONDITION_LIMIT_EXCEEDED);

    for (size_t i = 0; i < 255; ++i) {
        limit[i] = '\0';
        assert(asl_shirudo_kernel_prefix_v1(limit, 256, "", 1) == CONDITION_INVALID_INPUT);
        limit[i] = 'x';
        assert(asl_shirudo_kernel_prefix_v1(limit, 256, limit, 256) == CONDITION_MATCHED);
    }
    return 0;
}
