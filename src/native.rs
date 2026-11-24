//! Private Shirudo ABI calls and status translation.

use crate::domain::AttachmentError;

#[allow(unsafe_code)]
unsafe extern "C" {
    fn asl_shirudo_attachment_v1(
        bytes: *const u8,
        len: usize,
        maps: u32,
        programs: u32,
        xdp_classes: *mut u32,
    ) -> i32;
}

#[allow(unsafe_code)]
pub(crate) fn inspect(bytes: &[u8], maps: u32, programs: u32) -> Result<u32, AttachmentError> {
    let mut xdp_classes = 0;
    // SAFETY: bytes is readable for len bytes for the whole synchronous call.
    // Empty slices have a non-null pointer and C checks length before reading.
    // The output is a distinct, aligned, writable uint32_t for this call.
    // The adapter retains neither pointer and frees its private parse result.
    let status = unsafe {
        asl_shirudo_attachment_v1(
            bytes.as_ptr(),
            bytes.len(),
            maps,
            programs,
            &mut xdp_classes,
        )
    };
    decode(status, xdp_classes)
}

fn decode(status: i32, xdp_classes: u32) -> Result<u32, AttachmentError> {
    match status {
        0 if xdp_classes & !27 == 0 => Ok(xdp_classes),
        0 => Err(AttachmentError::UnexpectedXdpClassMask(xdp_classes)),
        1 => Err(AttachmentError::InvalidMetadata),
        2 => Err(AttachmentError::UnsupportedVersion),
        3 => Err(AttachmentError::LimitExceeded),
        4 => Err(AttachmentError::ResourceExhausted),
        _ => Err(AttachmentError::UnexpectedStatus(status)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_abi_replies_do_not_become_semantic_results() {
        assert_eq!(
            decode(0, 4),
            Err(AttachmentError::UnexpectedXdpClassMask(4))
        );
        assert_eq!(decode(5, 0), Err(AttachmentError::UnexpectedStatus(5)));
        assert_eq!(decode(-99, 0), Err(AttachmentError::UnexpectedStatus(-99)));
    }
}
