#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "native/shirudo/artifact.h"
#include "native/shirudo/attachment.h"
#include "util/upatch.h"

static bool fail_allocation;
void *__real_calloc(size_t count, size_t size);

void *__wrap_calloc(size_t count, size_t size)
{
    if (fail_allocation)
        return NULL;
    return __real_calloc(count, size);
}

static size_t read_fixture(const char *path, __u8 *bytes, size_t cap)
{
    FILE *file = fopen(path, "rb");
    size_t size;

    assert(file);
    size = fread(bytes, 1, cap, file);
    assert(size > 0 && size < cap && feof(file));
    assert(fclose(file) == 0);
    return size;
}

int main(int argc, char **argv)
{
    _Alignas(__u32) __u8 storage[1025];
    __u8 *bytes = storage + 1;
    struct upatch reference;
    __u32 out[7], len, xdp;
    const __u8 *attach;
    size_t size;

    assert(argc == 3);
    size = read_fixture(argv[1], bytes, sizeof(storage) - 1);
    assert(asl_shirudo_artifact_v1(bytes, size, out) == ARTIFACT_OK);
    assert(upatch_open_memory(bytes, size, &reference) == 0);
    attach = upatch_signed_attach(&reference, &len);
    assert(out[0] == reference.hdr.version && out[1] == reference.hdr.type);
    assert(out[2] == upatch_is_unload(&reference));
    assert(out[3] == reference.hdr.nr_maps && out[4] == reference.hdr.nr_progs);
    assert(attach == bytes + out[5] && len == out[6]);
    upatch_close(&reference);
    assert(asl_shirudo_attachment_v1(bytes + out[5], out[6], out[3], out[4], &xdp) == ASL_OK);
    assert(xdp == 1);
    fail_allocation = true;
    assert(asl_shirudo_artifact_v1(bytes, size, out) == ARTIFACT_OK);
    assert(asl_shirudo_attachment_v1(bytes + out[5], out[6], out[3], out[4], &xdp) ==
           ASL_RESOURCE_EXHAUSTED);
    assert(xdp == 1);
    fail_allocation = false;

    for (size_t i = 0; i < size; i++) {
        int status;

        out[0] = 999;
        status = asl_shirudo_artifact_v1(bytes, i, out);
        assert(status != ARTIFACT_OK && out[0] == 999);

        bytes[i] ^= 0x80;
        status = asl_shirudo_artifact_v1(bytes, size, out);
        if (status == ARTIFACT_OK && out[6]) {
            assert(out[5] <= size && out[6] <= size - out[5]);
            (void)asl_shirudo_attachment_v1(bytes + out[5], out[6], out[3], out[4], &xdp);
        }
        bytes[i] ^= 0x80;
    }

    memcpy(bytes + 552, "DCDB", 4);
    assert(asl_shirudo_artifact_v1(bytes, size, out) == ARTIFACT_UNALIGNED_DECODER);

    size = read_fixture(argv[2], bytes, sizeof(storage) - 1);
    assert(upatch_open_memory(bytes, size, &reference) == 0);
    assert(asl_shirudo_artifact_v1(bytes, size, out) == ARTIFACT_OK);
    assert(out[1] == reference.hdr.type && out[1] == UPATCH_TYPE_JAVA && out[6] == 0);
    upatch_close(&reference);
    return 0;
}
