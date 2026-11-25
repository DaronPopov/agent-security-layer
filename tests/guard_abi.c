#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "../native/shirudo/guard.h"
#include "util/identity.h"

static __u32 random_word(__u32 *state)
{
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    return *state;
}

int main(void)
{
    __u32 state = 0x15c0ffee;
    unsigned matches = 0;
    for (unsigned i = 0; i < 12000; ++i) {
        char field[16] = {0}, full[256] = {0};
        size_t full_len = random_word(&state) % sizeof(full);
        size_t length = full_len < 15 ? full_len : 15;
        for (size_t j = 0; j < full_len; ++j)
            full[j] = (char)(1 + random_word(&state) % 255);
        memcpy(field, full, length);
        if (i % 3 == 1 && length)
            field[random_word(&state) % length] ^= 0x80;
        if (i % 3 == 2 && length)
            field[--length] = 0;
        length = strlen(field);
        bool expected = guard_name_matches(field, full);
        assert(asl_shirudo_guard_name_v1(
            (const __u8 *)field, length, (const __u8 *)full, full_len) ==
            (expected ? 0 : 1));
        matches += expected;
    }
    const __u8 a[] = {'x', 0, 'y'};
    __u8 maximal[255];
    memset(maximal, 'a', sizeof(maximal));
    assert(asl_shirudo_guard_name_v1(maximal, 15, maximal, 255) == 0);
    assert(asl_shirudo_guard_name_v1(maximal, 0, maximal, 0) == 0);
    assert(asl_shirudo_guard_name_v1(maximal, 16, maximal, 255) == 2);
    assert(asl_shirudo_guard_name_v1(maximal, 15, maximal, 256) == 2);
    assert(asl_shirudo_guard_name_v1(maximal, SIZE_MAX, maximal, 255) == 2);
    assert(asl_shirudo_guard_name_v1(NULL, 0, maximal, 0) == 2);
    assert(asl_shirudo_guard_name_v1(a, sizeof(a), maximal, 0) == 2);
    assert(asl_shirudo_guard_name_v1(maximal, 0, a, sizeof(a)) == 2);
    printf("12000 cases, %u matched, %u did not match\n", matches, 12000 - matches);
}
