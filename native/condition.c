#include <string.h>

#include "condition.h"
#include "util/kernel_release.h"

enum { MAX_CSTRING_BYTES = 256 };

static bool valid_operand(const char *operand, size_t length)
{
    return operand && length && memchr(operand, '\0', length) == operand + length - 1;
}

int32_t asl_shirudo_kernel_prefix_v1(const char *prefix, size_t prefix_len,
                                       const char *release, size_t release_len)
{
    if (prefix_len > MAX_CSTRING_BYTES || release_len > MAX_CSTRING_BYTES)
        return CONDITION_LIMIT_EXCEEDED;
    if (!valid_operand(prefix, prefix_len))
        return CONDITION_INVALID_INPUT;
    if (!release && !release_len)
        return CONDITION_MISSING_RELEASE;
    if (!valid_operand(release, release_len))
        return CONDITION_INVALID_INPUT;
    return kernel_release_prefix_matches(release, prefix) ?
        CONDITION_MATCHED : CONDITION_NOT_MATCHED;
}
