#include <errno.h>
#include "artifact.h"
#include "util/upatch.h"

/* Mirror only the range checks needed to safely screen decoder alignment.
 * Upstream still checks the container grammar and all directory entries. */
static bool unaligned_decoder(const __u8 *bytes, size_t size)
{
    const __u8 *data, *directory;
    const struct upatch_signed_trailer *layout = NULL;
    __u32 offset, length, dir, count;
    size_t end;

    offset = get_le32(bytes + offsetof(struct upatch_header, data_off));
    length = get_le32(bytes + offsetof(struct upatch_header, data_len));
    if (offset > size || length > size - offset || length < sizeof(*layout))
        return false;

    data = bytes + offset;
    end = length - sizeof(*layout);
    if (get_le32(data + end) != UPATCH_SIGNED_TRAILER_MAGIC ||
        get_le32(data + end + offsetof(struct upatch_signed_trailer, version)) !=
            UPATCH_SIGNED_VERSION)
        return false;

    dir = get_le32(data + end + offsetof(struct upatch_signed_trailer, dir_off));
    count = get_le32(data + end + offsetof(struct upatch_signed_trailer, nr_sections));
    if (!count || count > UPATCH_SIGNED_SECTIONS_MAX || dir > end ||
        count * sizeof(struct upatch_signed_section) != end - dir)
        return false;

    directory = data + dir;
    for (__u32 i = 0; i < count; i++, directory += sizeof(struct upatch_signed_section)) {
        if (get_le32(directory) == UPATCH_SECTION_DECODERS) {
            __u32 section = get_le32(directory + offsetof(struct upatch_signed_section, off));

            if (section <= dir &&
                (__u64)(data + section) % _Alignof(struct upatch_decoder_blob))
                return true;
        }
    }
    return false;
}

__s32 asl_shirudo_artifact_v1(const __u8 *bytes, size_t len, __u32 *out)
{
    struct upatch patch;
    const __u8 *attach;
    __u32 attach_len;
    int status;

    if (!bytes || !out)
        return ARTIFACT_ABI_ARGUMENT;
    if (len > UPATCH_FILE_MAX)
        return ARTIFACT_LIMIT;
    if (len < sizeof(__le64))
        return ARTIFACT_MALFORMED;
    if (get_le64(bytes) != UPATCH_MAGIC)
        return ARTIFACT_UNKNOWN_FORMAT;
    if (len < UPATCH_HEADER_SIZE)
        return ARTIFACT_MALFORMED;
    if (get_le32(bytes + offsetof(struct upatch_header, version)) != UPATCH_VERSION)
        return ARTIFACT_UNSUPPORTED_VERSION;
    if (unaligned_decoder(bytes, len))
        return ARTIFACT_UNALIGNED_DECODER;

    status = upatch_open_memory(bytes, len, &patch);
    if (status)
        return status == -EINVAL ? ARTIFACT_MALFORMED : status;

    attach = upatch_signed_attach(&patch, &attach_len);
    if (patch.hdr.nr_maps > UPATCH_MAPS_MAX || patch.hdr.nr_progs > 256) {
        status = ARTIFACT_LIMIT;
    } else if (upatch_is_unload(&patch)) {
        if (!upatch_signed_unload_payload(&patch))
            status = ARTIFACT_MISSING_SECTION;
        attach = NULL;
        attach_len = 0;
    } else if (patch.hdr.type == UPATCH_TYPE_BPF && !attach) {
        status = ARTIFACT_MISSING_SECTION;
    } else if (patch.hdr.type == UPATCH_TYPE_JAVA) {
        __u32 jar_len;

        if (!upatch_signed_jar(&patch, &jar_len))
            status = ARTIFACT_MISSING_SECTION;
        attach = NULL;
        attach_len = 0;
    }
    if (!status) {
        out[0] = patch.hdr.version;
        out[1] = patch.hdr.type;
        out[2] = upatch_is_unload(&patch);
        out[3] = patch.hdr.nr_maps;
        out[4] = patch.hdr.nr_progs;
        out[5] = attach ? (__u32)(attach - bytes) : 0;
        out[6] = attach_len;
    }
    upatch_close(&patch);
    return status;
}
