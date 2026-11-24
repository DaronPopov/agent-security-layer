#include <errno.h>

#include "attachment.h"
#include "util/upatch.h"

_Static_assert(UPATCH_XDP_ALL == 27, "ASL v1 XDP classes changed");

enum {
    ASL_MAX_METADATA_BYTES = 1024 * 1024,
    ASL_MAX_PROGRAMS = 256,
};

__s32 asl_shirudo_attachment_v1(const __u8 *bytes, size_t len,
                                  __u32 maps, __u32 programs,
                                  __u32 *xdp_classes)
{
    struct prog_spec *specs;
    int status;

    if (!bytes || !xdp_classes)
        return ASL_INVALID_ARGUMENT;
    if (len > ASL_MAX_METADATA_BYTES || maps > UPATCH_MAPS_MAX ||
        programs > ASL_MAX_PROGRAMS)
        return ASL_LIMIT_EXCEEDED;

    status = prog_specs_parse(bytes, (__u32)len, maps, programs, &specs);
    switch (status) {
    case 0:
        *xdp_classes = prog_specs_xdp_classes(specs, programs);
        prog_specs_free(specs, programs);
        return ASL_OK;
    case -EINVAL:
        return ASL_INVALID_METADATA;
    case -EOPNOTSUPP:
        return ASL_UNSUPPORTED_VERSION;
    case -EOVERFLOW:
        return ASL_LIMIT_EXCEEDED;
    case -ENOMEM:
        return ASL_RESOURCE_EXHAUSTED;
    default:
        return status;
    }
}
