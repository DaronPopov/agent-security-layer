//! Foundational values and execution contracts for Agent Security Layer.

#[forbid(unsafe_code)]
mod authority;
#[forbid(unsafe_code)]
mod domain;
#[forbid(unsafe_code)]
mod execution;
#[cfg(feature = "native-shirudo")]
mod native;

#[cfg(feature = "native-shirudo")]
#[path = "shirudo/condition.rs"]
#[forbid(unsafe_code)]
pub mod condition;
#[cfg(feature = "native-shirudo")]
#[path = "shirudo/digest.rs"]
#[forbid(unsafe_code)]
pub mod digest;
#[cfg(feature = "native-shirudo")]
#[path = "shirudo/guard.rs"]
#[forbid(unsafe_code)]
pub mod guard;
#[cfg(feature = "native-shirudo")]
#[path = "shirudo/selector.rs"]
#[forbid(unsafe_code)]
pub mod selector;
#[forbid(unsafe_code)]
pub mod shirudo;

#[cfg(feature = "native-shirudo")]
pub use authority::admission;
pub use authority::resource;
pub use domain::{ArtifactId, ArtifactSnapshot, Capability, ReportedVerdict};
pub use execution::{
    ExecutionLimits, ExecutionOutcome, ExecutionRequest, ProtocolError, ProtocolOutcome,
    TransportFailure,
};
