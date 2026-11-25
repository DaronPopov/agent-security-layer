//! Offline canonicalization of caller-supplied OCI SHA-256 digest text.

/// Failure to normalize a digest reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestError {
    Malformed,
    ResourceExhausted,
    UnexpectedNativeStatus(i32),
    UnexpectedNativeResult,
}

/// Normalize a 71-byte OCI SHA-256 reference to lowercase hexadecimal.
///
/// The prefix must be exactly `sha256:`. This checks only the supplied reference
/// syntax and preserves the caller-supplied digest value.
pub fn normalize_sha256_digest(input: &[u8]) -> Result<String, DigestError> {
    if input.len() != 71 || input.contains(&0) {
        return Err(DigestError::Malformed);
    }
    let mut output = [0; 72];
    let status = crate::native::normalize_digest(input, &mut output);
    decode(status, &output)
}

fn decode(status: i32, output: &[u8; 72]) -> Result<String, DigestError> {
    match status {
        0 => {}
        1 => return Err(DigestError::Malformed),
        value => return Err(DigestError::UnexpectedNativeStatus(value)),
    }
    if !output.starts_with(b"sha256:")
        || output[71] != 0
        || !output[7..71]
            .iter()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(DigestError::UnexpectedNativeResult);
    }
    let text =
        std::str::from_utf8(&output[..71]).map_err(|_| DigestError::UnexpectedNativeResult)?;
    let mut result = String::new();
    result
        .try_reserve_exact(text.len())
        .map_err(|_| DigestError::ResourceExhausted)?;
    result.push_str(text);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_replies_fail_closed() {
        let mut output =
            *b"sha256:0000000000000000000000000000000000000000000000000000000000000000\0";
        assert_eq!(
            decode(-1, &output),
            Err(DigestError::UnexpectedNativeStatus(-1))
        );
        output[71] = b'x';
        assert_eq!(decode(0, &output), Err(DigestError::UnexpectedNativeResult));
        output[71] = 0;
        output[7] = b'A';
        assert_eq!(decode(0, &output), Err(DigestError::UnexpectedNativeResult));
    }
}
