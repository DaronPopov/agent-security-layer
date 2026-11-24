//! Shirudo source identity and operation qualification.

#[cfg(feature = "native-shirudo")]
pub use crate::domain::AttachmentError;
use crate::domain::Capability;

/// Source revision studied in PASS 01. Binary compatibility requires separate evidence.
pub const SHIRUDO_REFERENCE_REVISION: &str = "3dced1795c8772836f65e3efbcabd1f52f3de022";

/// Production artifact inspection remains unqualified by ASL.
pub const fn artifact_inspection() -> Capability {
    Capability::Unknown
}

/// The enclosing metadata's declared map and program counts.
#[cfg(feature = "native-shirudo")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttachmentCounts {
    pub maps: u32,
    pub programs: u32,
}

/// Observations from a structurally parsed Shirudo attachment metadata block.
#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub struct AttachmentSummary {
    xdp_class_mask: u32,
}

#[cfg(feature = "native-shirudo")]
impl AttachmentSummary {
    /// Union of the declared XDP device classes in Shirudo's v1 bit encoding.
    pub const fn xdp_class_mask(&self) -> u32 {
        self.xdp_class_mask
    }
}

/// Parses a borrowed UPGM block against independently supplied enclosing counts.
///
/// The adapter limits input to 1 MiB, 64 maps and 256 programs. The result
/// describes structure only and carries no signature, policy or target assurance.
/// Use process isolation for inputs whose native parsing requires fault isolation.
#[cfg(feature = "native-shirudo")]
pub fn inspect_attachment_metadata(
    bytes: &[u8],
    counts: AttachmentCounts,
) -> Result<AttachmentSummary, AttachmentError> {
    crate::native::inspect(bytes, counts.maps, counts.programs)
        .map(|xdp_class_mask| AttachmentSummary { xdp_class_mask })
}
