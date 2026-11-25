#include <errno.h>
#include <string.h>

#include "digest.h"
#include "util/hex.h"

__s32 asl_shirudo_normalize_digest_v1(const __u8 *input, size_t length,
                                        __u8 *output, size_t capacity)
{
    char text[SHA256_DIGEST_STR_SIZE];
    __u8 digest[32];

    if (!input || length != sizeof(text) - 1 || memchr(input, 0, length))
        return 1;
    if (!output || capacity != sizeof(text))
        return 2;

    memcpy(text, input, length);
    text[length] = '\0';
    int status = sha256_digest_decode(text, digest);
    if (status)
        return status == -EINVAL ? 1 : 2;
    sha256_digest_encode(digest, (char *)output);
    return 0;
}
