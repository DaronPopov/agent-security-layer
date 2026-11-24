#ifndef ASL_SHIRUDO_ARTIFACT_H
#define ASL_SHIRUDO_ARTIFACT_H

#include <stddef.h>
#include <stdint.h>

enum {
    ARTIFACT_OK = 0,
    ARTIFACT_MALFORMED = 1,
    ARTIFACT_UNSUPPORTED_VERSION = 2,
    ARTIFACT_LIMIT = 3,
    ARTIFACT_UNKNOWN_FORMAT = 4,
    ARTIFACT_ABI_ARGUMENT = 5,
    ARTIFACT_UNALIGNED_DECODER = 6,
    ARTIFACT_MISSING_SECTION = 7,
};

/* Output on success: version, backend, unload, maps, programs, attach offset,
 * attach length. The seven writable words must be disjoint from input bytes.
 * Both buffers remain caller-owned. */
int32_t asl_shirudo_artifact_v1(const uint8_t *bytes, size_t len, uint32_t *out);
#endif
