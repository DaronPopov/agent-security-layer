//! Private Linux libc boundary shared with the separately executed helper.

use crate::resource::{ResourceLimit, ResourceObservation};

#[allow(unsafe_code)]
unsafe extern "C" {
    fn asl_memlock_v1(
        configure: i32,
        expected_soft: u64,
        expected_hard: u64,
        requested: u64,
        out: *mut u64,
    ) -> i32;
}

#[allow(unsafe_code)]
pub(crate) fn memlock(configuration: Option<[u64; 3]>) -> Result<[u64; 2], (i32, u64)> {
    let [soft, hard, requested] = configuration.unwrap_or_default();
    let mut out = [0; 3];
    // SAFETY: out provides three distinct, aligned, initialized writable
    // u64 words for the synchronous call. C keeps no pointer. Scalar inputs
    // are checked against the kernel's limits before any child mutation.
    let status = unsafe {
        asl_memlock_v1(
            i32::from(configuration.is_some()),
            soft,
            hard,
            requested,
            out.as_mut_ptr(),
        )
    };
    if status == 0 {
        Ok([out[0], out[1]])
    } else {
        Err((status, out[2]))
    }
}

pub(crate) const fn decode(value: u64) -> ResourceLimit {
    match value {
        u64::MAX => ResourceLimit::Unlimited,
        value => ResourceLimit::Finite(value),
    }
}

pub(crate) fn observation(
    [soft, hard]: [u64; 2],
) -> Result<ResourceObservation, crate::resource::ResourceError> {
    ResourceObservation::new(decode(soft), decode(hard))
}
