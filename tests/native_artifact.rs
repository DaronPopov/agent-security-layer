#![cfg(feature = "native-shirudo")]
#![forbid(unsafe_code)]

use agent_security_layer::ArtifactSnapshot;
use agent_security_layer::shirudo::{
    ArtifactBackend, ArtifactDirective, ArtifactError, ArtifactObservation, AttachmentError,
    inspect_artifact, inspect_attachment_metadata,
};

const BPF: &[u8] = include_bytes!("../docs/pass-05/qualification/bpf-load.upatch");
const UNLOAD: &[u8] = include_bytes!("../docs/pass-05/qualification/bpf-unload.upatch");
const JAVA: &[u8] = include_bytes!("../docs/pass-03/qualification/structural-java.upatch");

fn inspect(bytes: Vec<u8>) -> Result<ArtifactObservation, ArtifactError> {
    inspect_artifact(&ArtifactSnapshot::new(bytes))
}

#[test]
fn composes_the_attachment_from_the_same_owned_buffer() {
    let input = BPF.to_vec();
    let address = input.as_ptr();
    let snapshot = ArtifactSnapshot::new(input);
    assert_eq!(snapshot.as_bytes().as_ptr(), address);
    let result = inspect_artifact(&snapshot).unwrap();
    assert_eq!(result.version, 1);
    assert_eq!(result.backend, ArtifactBackend::Bpf);
    assert_eq!(result.directive, ArtifactDirective::Load);
    assert_eq!(result.declared_counts.maps, 0);
    assert_eq!(result.declared_counts.programs, 1);
    let direct =
        inspect_attachment_metadata(&snapshot.as_bytes()[376..552], result.declared_counts);
    assert_eq!(result.attachment.as_ref(), direct.as_ref().ok());
    drop(snapshot);
    assert_eq!(result.attachment.unwrap().xdp_class_mask(), 1);
}

#[test]
fn java_and_unload_have_no_attachment_summary() {
    let java = inspect(JAVA.to_vec()).unwrap();
    assert_eq!(java.backend, ArtifactBackend::Java);
    assert_eq!(java.directive, ArtifactDirective::Load);
    assert!(java.attachment.is_none());
    let unload = inspect(UNLOAD.to_vec()).unwrap();
    assert_eq!(unload.backend, ArtifactBackend::Bpf);
    assert_eq!(unload.directive, ArtifactDirective::Unload);
    assert!(unload.attachment.is_none());
}

#[test]
fn rejects_empty_truncated_and_unsupported_containers() {
    for len in 0..BPF.len() {
        assert!(inspect(BPF[..len].to_vec()).is_err(), "prefix {len}");
    }
    let mut bytes = BPF.to_vec();
    bytes[0] ^= 1;
    assert_eq!(inspect(bytes), Err(ArtifactError::UnknownFormat));
    let mut bytes = BPF.to_vec();
    bytes[8] = 2;
    assert_eq!(inspect(bytes), Err(ArtifactError::UnsupportedVersion));
}

#[test]
fn rejects_out_of_range_sections_and_missing_attachment() {
    let mut bad = BPF.to_vec();
    bad[328..336].fill(0xff);
    assert_eq!(inspect(bad), Err(ArtifactError::MalformedContainer));
    let mut bad = BPF.to_vec();
    bad[552..556].copy_from_slice(b"NOPE");
    assert_eq!(inspect(bad), Err(ArtifactError::MissingRequiredSection));
    let mut bad = BPF.to_vec();
    bad[340] = 2;
    assert_eq!(
        inspect(bad),
        Err(ArtifactError::InvalidAttachment(
            AttachmentError::InvalidMetadata
        ))
    );
    let mut bad = BPF.to_vec();
    bad[380] = 2;
    assert_eq!(
        inspect(bad),
        Err(ArtifactError::InvalidAttachment(
            AttachmentError::UnsupportedVersion
        ))
    );
}

#[test]
fn rejects_a_candidate_unaligned_decoder_before_parsing() {
    let mut bad = BPF.to_vec();
    bad[552..556].copy_from_slice(b"DCDB");
    let offset = if (bad.as_ptr() as usize + 376).is_multiple_of(4) {
        1
    } else {
        0
    };
    bad[560] = offset;
    assert_eq!(
        inspect(bad),
        Err(ArtifactError::UnsupportedDecoderAlignment)
    );
}

#[test]
fn honors_artifact_and_attachment_limits() {
    let mut input = BPF.to_vec();
    input.resize(16 * 1024 * 1024, 0);
    assert!(inspect_artifact(&ArtifactSnapshot::new(input)).is_ok());
    let mut larger = BPF.to_vec();
    larger.resize(16 * 1024 * 1024 + 1, 0);
    assert_eq!(inspect(larger), Err(ArtifactError::LimitExceeded));
    let mut input = BPF.to_vec();
    input[340] = 65;
    assert_eq!(inspect(input), Err(ArtifactError::LimitExceeded));

    let extent = 1024 * 1024 + 1;
    let mut input = BPF[..552].to_vec();
    input.resize(376 + extent, 0);
    input.extend(&BPF[552..]);
    let directory = 376 + extent;
    let extent = u32::try_from(extent).unwrap();
    input[332..336].copy_from_slice(&(extent + 32).to_le_bytes());
    input[directory + 12..directory + 16].copy_from_slice(&extent.to_le_bytes());
    input[directory + 24..directory + 28].copy_from_slice(&extent.to_le_bytes());
    assert_eq!(
        inspect(input),
        Err(ArtifactError::InvalidAttachment(
            AttachmentError::LimitExceeded
        ))
    );
}

#[test]
fn deterministic_single_byte_mutations_preserve_composition_invariants() {
    for offset in 0..BPF.len() {
        let mut mutated = BPF.to_vec();
        mutated[offset] ^= 0x80;
        if let Ok(observation) = inspect(mutated) {
            assert_eq!(observation.version, 1);
            assert!(observation.declared_counts.maps <= 64);
            assert!(observation.declared_counts.programs <= 256);
            assert_eq!(
                observation.attachment.is_some(),
                observation.backend == ArtifactBackend::Bpf
                    && observation.directive == ArtifactDirective::Load
            );
        }
    }
}

#[test]
fn duplicate_directory_tags_and_header_overlap_follow_upstream_semantics() {
    let mut duplicate = BPF[..568].to_vec();
    duplicate.extend(&BPF[552..568]);
    duplicate.extend(&BPF[568..]);
    duplicate[332..336].copy_from_slice(&224u32.to_le_bytes());
    duplicate[596] = 2;
    assert_eq!(
        inspect(duplicate),
        Err(ArtifactError::MissingRequiredSection)
    );

    let mut overlap = BPF.to_vec();
    overlap[312..316].copy_from_slice(&360u32.to_le_bytes());
    assert!(inspect(overlap).is_ok());
}
