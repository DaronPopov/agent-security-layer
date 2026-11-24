#ifndef ASL_SHIRUDO_ATTACHMENT_H
#define ASL_SHIRUDO_ATTACHMENT_H

#include <stddef.h>
#include <stdint.h>

enum {
    ASL_OK = 0,
    ASL_INVALID_METADATA = 1,
    ASL_UNSUPPORTED_VERSION = 2,
    ASL_LIMIT_EXCEEDED = 3,
    ASL_RESOURCE_EXHAUSTED = 4,
    ASL_INVALID_ARGUMENT = 5,
};

/*
 * Input is readable for len bytes and immutable during the call. The output
 * points to a distinct, writable uint32_t. It is written only on success.
 * No pointer is retained. An unexpected upstream negative status is preserved.
 */
int32_t asl_shirudo_attachment_v1(const uint8_t *bytes, size_t len,
                                  uint32_t maps, uint32_t programs,
                                  uint32_t *xdp_classes);
#endif
