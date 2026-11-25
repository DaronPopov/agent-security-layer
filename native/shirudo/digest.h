#ifndef ASL_SHIRUDO_DIGEST_H
#define ASL_SHIRUDO_DIGEST_H

#include <stddef.h>
#include <stdint.h>

/* 0 success, 1 malformed input. Any other return is a backend fault.
 * Caller supplies readable input and a separate writable 72-byte output. */
int32_t asl_shirudo_normalize_digest_v1(const uint8_t *input, size_t length,
                                       uint8_t *output, size_t capacity);

#endif
