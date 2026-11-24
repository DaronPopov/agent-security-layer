#![cfg(feature = "native-shirudo")]
#![forbid(unsafe_code)]

use agent_security_layer::shirudo::{
    AttachmentCounts, AttachmentError, inspect_attachment_metadata,
};

const COUNTS: AttachmentCounts = AttachmentCounts {
    maps: 0,
    programs: 1,
};
const ENTRY_BYTES: usize = 160;

fn metadata(attachments: &[(u32, u32)]) -> Vec<u8> {
    // UPGM v1 synthetic records, matching upstream testing/unit/upatch.c.
    let mut bytes = b"UPGM".to_vec();
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(u32::try_from(attachments.len()).unwrap().to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    for &(kind, classes) in attachments {
        let mut entry = [0; ENTRY_BYTES];
        entry[4..8].copy_from_slice(&kind.to_le_bytes());
        entry[8..12].copy_from_slice(&classes.to_le_bytes());
        bytes.extend(entry);
    }
    bytes
}

#[test]
fn summarizes_only_declared_xdp_classes() {
    let bytes = metadata(&[(8, 1), (0, 0), (8, 8)]);
    let counts = AttachmentCounts {
        programs: 3,
        ..COUNTS
    };
    assert_eq!(
        inspect_attachment_metadata(&bytes, counts)
            .unwrap()
            .xdp_class_mask(),
        9
    );
    assert_eq!(
        inspect_attachment_metadata(&metadata(&[(0, 0)]), COUNTS)
            .unwrap()
            .xdp_class_mask(),
        0
    );
    assert_eq!(
        inspect_attachment_metadata(&metadata(&[(8, 16)]), COUNTS)
            .unwrap()
            .xdp_class_mask(),
        16
    );
}

#[test]
fn rejects_invalid_formats_and_count_mismatches() {
    let bytes = metadata(&[(0, 0)]);
    for len in 0..bytes.len() {
        assert_eq!(
            inspect_attachment_metadata(&bytes[..len], COUNTS),
            Err(AttachmentError::InvalidMetadata)
        );
    }
    assert_eq!(
        inspect_attachment_metadata(&bytes, AttachmentCounts { maps: 1, ..COUNTS }),
        Err(AttachmentError::InvalidMetadata)
    );
    assert_eq!(
        inspect_attachment_metadata(
            &bytes,
            AttachmentCounts {
                programs: 2,
                ..COUNTS
            }
        ),
        Err(AttachmentError::InvalidMetadata)
    );
    let mut invalid = bytes.clone();
    invalid.push(0);
    assert_eq!(
        inspect_attachment_metadata(&invalid, COUNTS),
        Err(AttachmentError::InvalidMetadata)
    );
    invalid[4] = 2;
    assert_eq!(
        inspect_attachment_metadata(&invalid, COUNTS),
        Err(AttachmentError::UnsupportedVersion)
    );
    invalid[0] = 0;
    assert_eq!(
        inspect_attachment_metadata(&invalid, COUNTS),
        Err(AttachmentError::InvalidMetadata)
    );
}

#[test]
fn boundary_checks_precede_native_allocation() {
    let mut bytes = metadata(&[(0, 0); 256]);
    bytes[12] = 64;
    let counts = AttachmentCounts {
        maps: 64,
        programs: 256,
    };
    assert!(inspect_attachment_metadata(&bytes, counts).is_ok());
    assert_eq!(
        inspect_attachment_metadata(&bytes, AttachmentCounts { maps: 65, ..counts }),
        Err(AttachmentError::LimitExceeded)
    );
    assert_eq!(
        inspect_attachment_metadata(
            &bytes,
            AttachmentCounts {
                programs: 257,
                ..counts
            }
        ),
        Err(AttachmentError::LimitExceeded)
    );
    let mut oversized = vec![0; 1024 * 1024];
    assert_eq!(
        inspect_attachment_metadata(&oversized, COUNTS),
        Err(AttachmentError::InvalidMetadata)
    );
    oversized.push(0);
    assert_eq!(
        inspect_attachment_metadata(&oversized, COUNTS),
        Err(AttachmentError::LimitExceeded)
    );
}

#[test]
fn rejects_overlap_and_failure_after_native_suballocations() {
    let overlap = metadata(&[(8, 1), (8, 1)]);
    assert_eq!(
        inspect_attachment_metadata(
            &overlap,
            AttachmentCounts {
                programs: 2,
                ..COUNTS
            }
        ),
        Err(AttachmentError::InvalidMetadata)
    );

    let mut bytes = metadata(&[(12, 0)]);
    bytes.extend(b"UPKS");
    for field in [1u32, 1, 0, 0, 2, 4] {
        bytes.extend(field.to_le_bytes());
    }
    bytes.extend(b"a\0b\0");
    assert!(inspect_attachment_metadata(&bytes, COUNTS).is_ok());
    let last_name = bytes.len() - 2;
    bytes[last_name] = b'a';
    assert_eq!(
        inspect_attachment_metadata(&bytes, COUNTS),
        Err(AttachmentError::InvalidMetadata)
    );
}

#[test]
fn concurrent_calls_use_independent_buffers_and_owned_summaries() {
    std::thread::scope(|scope| {
        for class in [1, 2, 8, 16] {
            scope.spawn(move || {
                let first = inspect_attachment_metadata(&metadata(&[(8, class)]), COUNTS).unwrap();
                let mut source = metadata(&[(8, class)]);
                for _ in 0..128 {
                    let summary = inspect_attachment_metadata(&source, COUNTS).unwrap();
                    assert_eq!(summary, first);
                }
                source.fill(0);
                assert_eq!(first.xdp_class_mask(), class);
            });
        }
    });
}
