//! Offline reasoning about deployment requirements.

/// One named requirement, satisfied by one of its alternatives.
pub struct Requirement<'a> {
    pub key: &'a str,
    pub alternatives: &'a [&'a str],
}

/// Constraints to validate and assemble. An omitted field is unconstrained.
#[derive(Default)]
pub struct SelectorConstraints<'a> {
    pub architectures: Option<&'a [&'a str]>,
    pub kernel_build_ids: Option<&'a [&'a str]>,
    pub kernel_release_prefixes: Option<&'a [&'a str]>,
    pub kernel_config: Option<&'a [Requirement<'a>]>,
    pub labels: Option<&'a [Requirement<'a>]>,
}

/// An immutable, validated selector with owned storage.
pub struct Selector(Vec<u8>);

#[derive(Debug, PartialEq, Eq)]
pub enum SelectorError {
    EmptyConstraint,
    LimitExceeded,
    InvalidText,
    DuplicateKey,
    AllocationFailed,
    InvalidNativeInput,
    UnexpectedNativeStatus(i32),
}

/// Relationship established from the declared constraints alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectorRelationship {
    /// At least one shared dimension makes the requirements incompatible.
    ProvenDisjoint,
    /// No exclusion was found. A real target satisfying both is unproven.
    NotProvenDisjoint,
}

impl Selector {
    /// Validate and own the supplied constraints without querying any target.
    pub fn new(constraints: SelectorConstraints<'_>) -> Result<Self, SelectorError> {
        let mut bytes = Vec::new();
        for values in [
            constraints.architectures,
            constraints.kernel_build_ids,
            constraints.kernel_release_prefixes,
        ] {
            list(&mut bytes, values)?;
        }
        for entries in [constraints.kernel_config, constraints.labels] {
            let count = count(entries, 64)?;
            append(&mut bytes, &[count])?;
            let entries = entries.unwrap_or_default();
            for (index, item) in entries.iter().enumerate() {
                if entries[..index].iter().any(|prior| prior.key == item.key) {
                    return Err(SelectorError::DuplicateKey);
                }
                text(&mut bytes, item.key)?;
                list(&mut bytes, Some(item.alternatives))?;
            }
        }
        Ok(Self(bytes))
    }

    /// Compare declarations without discovering a target or conferring authority.
    pub fn compare(&self, other: &Self) -> Result<SelectorRelationship, SelectorError> {
        decode(crate::native::compare_selectors(&self.0, &other.0))
    }
}

fn decode(status: i32) -> Result<SelectorRelationship, SelectorError> {
    match status {
        0 => Ok(SelectorRelationship::NotProvenDisjoint),
        1 => Ok(SelectorRelationship::ProvenDisjoint),
        -1 => Err(SelectorError::InvalidNativeInput),
        -2 => Err(SelectorError::LimitExceeded),
        -3 => Err(SelectorError::AllocationFailed),
        other => Err(SelectorError::UnexpectedNativeStatus(other)),
    }
}

fn count<T>(items: Option<&[T]>, max: u8) -> Result<u8, SelectorError> {
    match items {
        None => Ok(0),
        Some([]) => Err(SelectorError::EmptyConstraint),
        Some(items) if items.len() <= usize::from(max) => Ok(items.len() as u8),
        Some(_) => Err(SelectorError::LimitExceeded),
    }
}

fn list(out: &mut Vec<u8>, values: Option<&[&str]>) -> Result<(), SelectorError> {
    append(out, &[count(values, 16)?])?;
    for value in values.unwrap_or_default() {
        text(out, value)?;
    }
    Ok(())
}

fn text(out: &mut Vec<u8>, value: &str) -> Result<(), SelectorError> {
    let length = u8::try_from(value.len()).map_err(|_| SelectorError::LimitExceeded)?;
    if value.bytes().any(|byte| byte < 0x20) {
        return Err(SelectorError::InvalidText);
    }
    append(out, &[length])?;
    append(out, value.as_bytes())
}

fn append(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), SelectorError> {
    out.try_reserve(bytes.len())
        .map_err(|_| SelectorError::AllocationFailed)?;
    out.extend_from_slice(bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_native_replies_remain_errors() {
        assert_eq!(decode(-1), Err(SelectorError::InvalidNativeInput));
        assert_eq!(decode(-3), Err(SelectorError::AllocationFailed));
        assert_eq!(decode(3), Err(SelectorError::UnexpectedNativeStatus(3)));
    }
}
