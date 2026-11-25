//! Shirudo source identity and operation qualification.

#[cfg(feature = "native-shirudo")]
pub use crate::domain::AttachmentError;
use crate::domain::Capability;

/// Source revision studied in PASS 01. Binary compatibility requires separate evidence.
pub const SHIRUDO_REFERENCE_REVISION: &str = "3dced1795c8772836f65e3efbcabd1f52f3de022";

/// Production CLI artifact inspection remains unqualified by ASL.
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

#[cfg(feature = "native-shirudo")]
pub use crate::domain::ArtifactError;

#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub enum ArtifactBackend {
    Bpf,
    Java,
}

#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub enum ArtifactDirective {
    Load,
    Unload,
}

/// Structural observations of a Shirudo upatch. The counts are declarations.
#[cfg(feature = "native-shirudo")]
#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactObservation {
    pub version: u32,
    pub backend: ArtifactBackend,
    pub directive: ArtifactDirective,
    pub declared_counts: AttachmentCounts,
    pub attachment: Option<AttachmentSummary>,
}

/// Inspect owned bytes offline. Success establishes structural observations only.
///
/// Use independent process isolation for adversarial inputs when native faults
/// must be contained. This operation performs no filesystem or trust lookup.
#[cfg(feature = "native-shirudo")]
pub fn inspect_artifact(
    snapshot: &crate::ArtifactSnapshot,
) -> Result<ArtifactObservation, ArtifactError> {
    let bytes = snapshot.as_bytes();
    compose_artifact(bytes, crate::native::inspect_container(bytes)?)
}

#[cfg(feature = "native-shirudo")]
fn compose_artifact(
    bytes: &[u8],
    [version, backend, unload, maps, programs, offset, length]: [u32; 7],
) -> Result<ArtifactObservation, ArtifactError> {
    if version != 1 || maps > 64 || programs > 256 {
        return Err(ArtifactError::UnexpectedNativeResult);
    }
    let backend = match backend {
        1 => ArtifactBackend::Bpf,
        2 => ArtifactBackend::Java,
        _ => return Err(ArtifactError::UnexpectedNativeResult),
    };
    let directive = match unload {
        0 => ArtifactDirective::Load,
        1 => ArtifactDirective::Unload,
        _ => return Err(ArtifactError::UnexpectedNativeResult),
    };
    let declared_counts = AttachmentCounts { maps, programs };
    let attachment = match (&backend, &directive, offset, length) {
        (ArtifactBackend::Bpf, ArtifactDirective::Load, offset, length)
            if offset > 0 && length > 0 =>
        {
            let end = offset
                .checked_add(length)
                .ok_or(ArtifactError::UnexpectedNativeResult)?;
            let bytes = bytes
                .get(offset as usize..end as usize)
                .ok_or(ArtifactError::UnexpectedNativeResult)?;
            Some(
                inspect_attachment_metadata(bytes, declared_counts)
                    .map_err(ArtifactError::InvalidAttachment)?,
            )
        }
        (ArtifactBackend::Java, _, 0, 0) | (_, ArtifactDirective::Unload, 0, 0) => None,
        _ => return Err(ArtifactError::UnexpectedNativeResult),
    };
    Ok(ArtifactObservation {
        version,
        backend,
        directive,
        declared_counts,
        attachment,
    })
}

#[cfg(all(test, feature = "native-shirudo"))]
mod tests {
    use super::*;

    #[test]
    fn rejects_inconsistent_native_ranges_and_discriminants() {
        for reply in [
            [1, 1, 0, 0, 1, u32::MAX, 1],
            [1, 1, 0, 0, 1, 3, 2],
            [1, 1, 0, 0, 1, 0, 0],
            [1, 2, 0, 0, 0, 1, 1],
            [1, 3, 0, 0, 0, 0, 0],
        ] {
            assert_eq!(
                compose_artifact(&[0; 4], reply),
                Err(ArtifactError::UnexpectedNativeResult)
            );
        }
    }
}

/// Observed evidence from a trusted Shirudo CLI transcript with C diagnostics.
/// Other exit statuses and diagnostics require command-specific interpretation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupObservation {
    MemoryLockFailed,
    HardeningFailed,
    Unconfirmed,
}

pub fn observe_cli_startup(output: &std::process::Output) -> StartupObservation {
    if output.status.code() != Some(1) {
        return StartupObservation::Unconfirmed;
    }
    if output
        .stderr
        .starts_with(b"hardening: cannot lock process memory: ")
    {
        StartupObservation::MemoryLockFailed
    } else if output.stderr.starts_with(b"hardening: cannot ") {
        StartupObservation::HardeningFailed
    } else {
        StartupObservation::Unconfirmed
    }
}
