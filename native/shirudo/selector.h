#ifndef ASL_SHIRUDO_SELECTOR_H
#define ASL_SHIRUDO_SELECTOR_H

#include <stddef.h>
#include <stdint.h>

/* Both inputs are readable for their lengths and remain caller-owned.
 * See docs/pass-07/abi-safety.md for v1 encoding and statuses. */
int32_t asl_shirudo_compare_selectors_v1(const uint8_t *a, size_t a_len,
                                       const uint8_t *b, size_t b_len);
#endif
