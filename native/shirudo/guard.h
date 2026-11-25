#ifndef ASL_SHIRUDO_GUARD_H
#define ASL_SHIRUDO_GUARD_H
#include <stddef.h>
#include <stdint.h>

int32_t asl_shirudo_guard_name_v1(const uint8_t *name, size_t name_len,
                                 const uint8_t *full, size_t full_len);
#endif
