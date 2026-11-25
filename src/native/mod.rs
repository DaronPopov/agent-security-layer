//! Private Shirudo ABI calls and status translation.

pub(crate) mod resource;

use std::ffi::{CStr, c_char};

use crate::domain::{ArtifactError, AttachmentError};

#[allow(unsafe_code)]
unsafe extern "C" {
    fn asl_shirudo_guard_name_v1(
        name: *const u8,
        name_len: usize,
        full: *const u8,
        full_len: usize,
    ) -> i32;
    fn asl_shirudo_normalize_digest_v1(
        input: *const u8,
        length: usize,
        output: *mut u8,
        capacity: usize,
    ) -> i32;
    fn asl_shirudo_compare_selectors_v1(
        a: *const u8,
        a_len: usize,
        b: *const u8,
        b_len: usize,
    ) -> i32;
    fn asl_shirudo_kernel_prefix_v1(
        prefix: *const c_char,
        prefix_len: usize,
        release: *const c_char,
        release_len: usize,
    ) -> i32;
    fn asl_shirudo_artifact_v1(bytes: *const u8, len: usize, out: *mut u32) -> i32;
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

#[allow(unsafe_code)]
pub(crate) fn inspect_container(bytes: &[u8]) -> Result<[u32; 7], ArtifactError> {
    let mut out = [0; 7];
    // SAFETY: the input slice is readable through this synchronous call.
    // The independent aligned stack array provides seven writable u32 words.
    // C retains neither buffer. It closes the stack view before returning.
    let status = unsafe { asl_shirudo_artifact_v1(bytes.as_ptr(), bytes.len(), out.as_mut_ptr()) };
    match status {
        0 => Ok(out),
        1 => Err(ArtifactError::MalformedContainer),
        2 => Err(ArtifactError::UnsupportedVersion),
        3 => Err(ArtifactError::LimitExceeded),
        4 => Err(ArtifactError::UnknownFormat),
        6 => Err(ArtifactError::UnsupportedDecoderAlignment),
        7 => Err(ArtifactError::MissingRequiredSection),
        _ => Err(ArtifactError::UnexpectedNativeStatus(status)),
    }
}

#[allow(unsafe_code)]
pub(crate) fn kernel_prefix(prefix: &CStr, release: Option<&CStr>) -> i32 {
    let (release, length) = release.map_or((std::ptr::null(), 0), |value| {
        (value.as_ptr(), value.to_bytes_with_nul().len())
    });
    // SAFETY: present CStr operands supply readable immutable byte spans
    // including their terminators. Null plus zero denotes an absent release.
    // The synchronous adapter retains neither pointer and writes no buffers.
    unsafe {
        asl_shirudo_kernel_prefix_v1(
            prefix.as_ptr(),
            prefix.to_bytes_with_nul().len(),
            release,
            length,
        )
    }
}

#[allow(unsafe_code)]
pub(crate) fn compare_selectors(a: &[u8], b: &[u8]) -> i32 {
    // SAFETY: both slices remain readable for their exact lengths. C only
    // reads them synchronously and frees all native layouts before return.
    unsafe { asl_shirudo_compare_selectors_v1(a.as_ptr(), a.len(), b.as_ptr(), b.len()) }
}

#[allow(unsafe_code)]
pub(crate) fn normalize_digest(input: &[u8], output: &mut [u8; 72]) -> i32 {
    // SAFETY: input is readable for its exact length. The exclusive output
    // array supplies 72 writable byte-aligned bytes disjoint from the input.
    // C accesses the buffers synchronously and retains neither pointer.
    unsafe {
        asl_shirudo_normalize_digest_v1(
            input.as_ptr(),
            input.len(),
            output.as_mut_ptr(),
            output.len(),
        )
    }
}

#[allow(unsafe_code)]
pub(crate) fn guard_name(name: &[u8], full: &[u8]) -> i32 {
    // SAFETY: each borrowed slice is readable for its exact byte length.
    // C validates lengths before reading and retains neither pointer.
    unsafe { asl_shirudo_guard_name_v1(name.as_ptr(), name.len(), full.as_ptr(), full.len()) }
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
