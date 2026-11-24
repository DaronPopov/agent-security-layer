//! Shirudo source identity and operation qualification.

use crate::domain::Capability;

/// Source revision studied in PASS 01. Binary compatibility requires separate evidence.
pub const SHIRUDO_REFERENCE_REVISION: &str = "3dced1795c8772836f65e3efbcabd1f52f3de022";

/// Production artifact inspection remains unqualified by ASL.
pub const fn artifact_inspection() -> Capability {
    Capability::Unknown
}
