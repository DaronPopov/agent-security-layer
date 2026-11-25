//! Foundational values and execution contracts for Agent Security Layer.

#[forbid(unsafe_code)]
mod artifact;
#[cfg(feature = "native-shirudo")]
#[forbid(unsafe_code)]
pub mod condition;
#[forbid(unsafe_code)]
mod domain;
#[forbid(unsafe_code)]
mod execution;
#[cfg(feature = "native-shirudo")]
mod native;
#[cfg(feature = "native-shirudo")]
#[forbid(unsafe_code)]
pub mod selector;
#[forbid(unsafe_code)]
pub mod shirudo;

pub use artifact::ArtifactSnapshot;
pub use domain::{ArtifactId, Capability, ReportedVerdict};
pub use execution::{
    ExecutionLimits, ExecutionOutcome, ExecutionRequest, ProtocolError, ProtocolOutcome,
    TransportFailure,
};

#[forbid(unsafe_code)]
pub mod resource;

#[cfg(feature = "native-shirudo")]
#[forbid(unsafe_code)]
pub mod admission;

#[cfg(feature = "native-shirudo")]
mod native_resource;

#[cfg(feature = "native-shirudo")]
#[forbid(unsafe_code)]
mod capture;
