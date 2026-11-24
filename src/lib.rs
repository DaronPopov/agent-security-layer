//! Foundational values and execution contracts for Agent Security Layer.

mod domain;
mod execution;
pub mod shirudo;

pub use domain::{ArtifactId, Capability, ReportedVerdict};
pub use execution::{
    ExecutionLimits, ExecutionOutcome, ExecutionRequest, ProtocolError, ProtocolOutcome,
    TransportFailure,
};
