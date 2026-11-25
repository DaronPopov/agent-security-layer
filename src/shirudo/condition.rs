//! Offline evaluation of a single Shirudo kernel-release prefix predicate.

use std::ffi::CStr;

/// Outcome over caller-supplied facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleasePrefixOutcome {
    Matched,
    NotMatched,
    MissingRelease,
}

/// Input limits and unexpected native responses are evaluation errors.
#[derive(Debug, PartialEq, Eq)]
pub enum ReleasePrefixError {
    LimitExceeded,
    UnexpectedNativeStatus(i32),
}

/// Compare a prefix with an explicitly supplied kernel release.
///
/// Each operand admits up to 255 bytes before its NUL terminator. Matching
/// uses byte semantics. An empty prefix matches every present release.
/// A missing release is reported independently of the match result.
/// Success provides no evidence about the provenance of the supplied bytes.
pub fn evaluate_kernel_release_prefix(
    prefix: &CStr,
    release: Option<&CStr>,
) -> Result<ReleasePrefixOutcome, ReleasePrefixError> {
    decode(crate::native::kernel_prefix(prefix, release))
}

fn decode(status: i32) -> Result<ReleasePrefixOutcome, ReleasePrefixError> {
    match status {
        0 => Ok(ReleasePrefixOutcome::NotMatched),
        1 => Ok(ReleasePrefixOutcome::Matched),
        2 => Ok(ReleasePrefixOutcome::MissingRelease),
        4 => Err(ReleasePrefixError::LimitExceeded),
        status => Err(ReleasePrefixError::UnexpectedNativeStatus(status)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_or_invalid_abi_status_is_an_error() {
        for status in [-1, 3, 42] {
            assert_eq!(
                decode(status),
                Err(ReleasePrefixError::UnexpectedNativeStatus(status))
            );
        }
    }
}
