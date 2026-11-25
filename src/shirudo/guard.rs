//! Offline comparison of caller-supplied BPF guard names.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardNameMatch {
    Matched,
    NotMatched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardNameError {
    InvalidInput,
    UnexpectedNativeStatus(i32),
}

/// Compare a name field of at most 15 bytes with an expected name of at
/// most 255 bytes using Shirudo's kernel name rule. NUL bytes are invalid.
/// The result describes only the supplied names.
pub fn compare_guard_name(name: &[u8], expected: &[u8]) -> Result<GuardNameMatch, GuardNameError> {
    if name.len() > 15 || expected.len() > 255 || name.contains(&0) || expected.contains(&0) {
        return Err(GuardNameError::InvalidInput);
    }
    decode(crate::native::guard_name(name, expected))
}

fn decode(status: i32) -> Result<GuardNameMatch, GuardNameError> {
    match status {
        0 => Ok(GuardNameMatch::Matched),
        1 => Ok(GuardNameMatch::NotMatched),
        2 => Err(GuardNameError::InvalidInput),
        value => Err(GuardNameError::UnexpectedNativeStatus(value)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_native_reply() {
        assert_eq!(decode(-1), Err(GuardNameError::UnexpectedNativeStatus(-1)));
    }
}
