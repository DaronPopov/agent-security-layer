#ifndef ASL_SHIRUDO_CONDITION_H
#define ASL_SHIRUDO_CONDITION_H

#include <stddef.h>
#include <stdint.h>

enum {
    CONDITION_NOT_MATCHED = 0,
    CONDITION_MATCHED = 1,
    CONDITION_MISSING_RELEASE = 2,
    CONDITION_INVALID_INPUT = 3,
    CONDITION_LIMIT_EXCEEDED = 4,
};

/* Lengths include the sole terminating NUL. Present bytes stay readable
 * until return. A null release with length zero denotes an absent fact. */
int32_t asl_shirudo_kernel_prefix_v1(const char *prefix, size_t prefix_len,
                                       const char *release, size_t release_len);
#endif
