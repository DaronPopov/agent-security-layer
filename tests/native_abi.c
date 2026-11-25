#include <assert.h>

#include "native/shirudo/attachment.h"

int main(void)
{
    enum { LENGTH = 208, FIRST_NAME = 205, SECOND_NAME = 207 };
    /* One UPGM entry followed by a UPKS block containing two names. */
    _Alignas(uint32_t) uint8_t input[LENGTH + 1] = {
        [1] = 'U', [2] = 'P', [3] = 'G', [4] = 'M', [5] = 1, [9] = 1,
        [21] = 12, [177] = 'U', [178] = 'P', [179] = 'K', [180] = 'S',
        [181] = 1, [185] = 1, [197] = 2, [201] = 4,
        [FIRST_NAME] = 'a', [SECOND_NAME] = 'b',
    };
    const uint8_t *unaligned = input + 1;
    uint32_t output = 777;

    assert(asl_shirudo_attachment_v1(NULL, 0, 0, 1, &output) == ASL_INVALID_ARGUMENT);
    assert(asl_shirudo_attachment_v1(unaligned, LENGTH, 0, 1, NULL) == ASL_INVALID_ARGUMENT);
    assert(asl_shirudo_attachment_v1(unaligned, LENGTH, 0, 1, &output) == ASL_OK);
    assert(output == 0);

    input[SECOND_NAME] = 'a';
    for (unsigned int i = 0; i < 2000; ++i) {
        output = 777;
        assert(asl_shirudo_attachment_v1(unaligned, LENGTH, 0, 1, &output) == ASL_INVALID_METADATA);
        assert(output == 777);
        assert(asl_shirudo_attachment_v1(unaligned, i % LENGTH, 0, 1, &output) == ASL_INVALID_METADATA);
        assert(output == 777);
    }
    return 0;
}
