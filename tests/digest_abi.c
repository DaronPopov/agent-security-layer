#include <assert.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>

#include "../native/shirudo/digest.h"
#include "util/hex.h"

int main(void)
{
    char input[72] = "sha256:";
    __u8 raw[32], actual[72];
    char expected[72];
    unsigned comparisons = 0;

    memset(input + 7, 'a', 64);
    /* Compare the bounded bridge against a direct call at each position,
     * for every non-NUL byte representable in the upstream string API. */
    for (size_t i = 0; i < 71; ++i) {
        char original = input[i];
        for (unsigned value = 1; value <= 255; ++value) {
            input[i] = (char)value;
            int upstream = sha256_digest_decode(input, raw);
            memset(actual, 0xa5, sizeof(actual));
            int status = asl_shirudo_normalize_digest_v1(
                (const __u8 *)input, 71, actual, sizeof(actual));
            if (!upstream) {
                sha256_digest_encode(raw, expected);
                assert(status == 0);
                assert(!memcmp(actual, expected, sizeof(expected)));
            } else {
                assert(upstream == -EINVAL && status == 1);
                for (size_t j = 0; j < sizeof(actual); ++j)
                    assert(actual[j] == 0xa5);
            }
            ++comparisons;
        }
        input[i] = original;
    }
    assert(asl_shirudo_normalize_digest_v1(NULL, 0, actual, 72) == 1);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 70, actual, 72) == 1);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 72, actual, 72) == 1);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, SIZE_MAX, actual, 72) == 1);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 71, NULL, 72) == 2);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 71, actual, 71) == 2);
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 71, actual, SIZE_MAX) == 2);
    input[7] = 0;
    assert(asl_shirudo_normalize_digest_v1((const __u8 *)input, 71, actual, 72) == 1);
    printf("%u upstream comparisons passed\n", comparisons);
}
