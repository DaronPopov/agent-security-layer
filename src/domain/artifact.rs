//! Ownership of immutable artifact bytes.

/// An owned snapshot. Construction transfers the buffer without copying bytes.
///
/// Identity claims, filesystem location and verification evidence are separate.
pub struct ArtifactSnapshot(Vec<u8>);

impl ArtifactSnapshot {
    pub const fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
