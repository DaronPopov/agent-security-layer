mod artifact;

pub use artifact::ArtifactSnapshot;

/// A supplied SHA-256 content identity, distinct from a filesystem locator.
///
/// Construction records the supplied digest. It performs no hashing or checking.
#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactId([u8; 32]);

impl ArtifactId {
    pub const fn from_sha256(digest: [u8; 32]) -> Self {
        Self(digest)
    }

    pub const fn as_sha256(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Capability knowledge scoped to a backend and its available evidence.
#[derive(Debug, PartialEq, Eq)]
pub enum Capability {
    Supported,
    Unsupported,
    Unknown,
}

/// A verdict reported by a protocol peer, with no independent trust claim.
#[derive(Debug, PartialEq, Eq)]
pub enum ReportedVerdict {
    Accepted,
    Rejected,
}

/// Errors from inspection of an attachment metadata block.
#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub enum AttachmentError {
    InvalidMetadata,
    UnsupportedVersion,
    LimitExceeded,
    ResourceExhausted,
    UnexpectedStatus(i32),
    UnexpectedXdpClassMask(u32),
}

/// Errors from offline structural artifact inspection.
#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub enum ArtifactError {
    UnknownFormat,
    UnsupportedVersion,
    MalformedContainer,
    LimitExceeded,
    UnsupportedDecoderAlignment,
    MissingRequiredSection,
    InvalidAttachment(AttachmentError),
    UnexpectedNativeStatus(i32),
    UnexpectedNativeResult,
}
