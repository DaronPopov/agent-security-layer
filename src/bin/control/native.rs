//! Translate fixed command operands to the existing safe Rust APIs.

use std::ffi::{CString, OsString};
use std::io::{self, Read};

use agent_security_layer::digest::{DigestError, normalize_sha256_digest};
use agent_security_layer::guard::{GuardNameError, GuardNameMatch, compare_guard_name};
use agent_security_layer::resource::ResourceLimit;
use agent_security_layer::shirudo::{
    ArtifactBackend, ArtifactDirective, ArtifactError, AttachmentError,
};
use agent_security_layer::{ArtifactSnapshot, admission, condition, shirudo};

use crate::{Failure, Operation};

#[path = "selector.rs"]
mod selector;

const ARTIFACT_BYTES: usize = 1_048_576;
const CONDITION_BYTES: usize = 255;

pub(super) fn evaluate(command: &Operation, operands: &[OsString]) -> Result<String, Failure> {
    match command {
        Operation::Observe => observe(),
        Operation::Inspect => inspect(),
        Operation::Evaluate => evaluate_condition(operands),
        Operation::Compare => selector::compare(operands),
        Operation::NormalizeDigest => normalize_digest(&operands[0]),
        Operation::CompareGuardName => compare_guard(operands),
    }
}

fn allowance(limit: ResourceLimit) -> String {
    match limit {
        ResourceLimit::Finite(bytes) => bytes.to_string(),
        ResourceLimit::Unlimited => "\"unlimited\"".into(),
    }
}

fn observe() -> Result<String, Failure> {
    let observed = admission::observe().map_err(|_| Failure::Backend)?;
    Ok(format!(
        "\"resource\":\"memlock\",\"soft_bytes\":{},\"hard_bytes\":{}",
        allowance(observed.soft()),
        allowance(observed.hard())
    ))
}

fn artifact_failure(error: ArtifactError) -> Failure {
    use ArtifactError::*;
    match error {
        UnknownFormat
        | UnsupportedVersion
        | MalformedContainer
        | LimitExceeded
        | UnsupportedDecoderAlignment
        | MissingRequiredSection
        | InvalidAttachment(
            AttachmentError::InvalidMetadata
            | AttachmentError::UnsupportedVersion
            | AttachmentError::LimitExceeded,
        ) => Failure::Data,
        UnexpectedNativeStatus(_)
        | UnexpectedNativeResult
        | InvalidAttachment(
            AttachmentError::ResourceExhausted
            | AttachmentError::UnexpectedStatus(_)
            | AttachmentError::UnexpectedXdpClassMask(_),
        ) => Failure::Backend,
    }
}

fn inspect() -> Result<String, Failure> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(ARTIFACT_BYTES + 1)
        .map_err(|_| Failure::Backend)?;
    io::stdin()
        .lock()
        .take((ARTIFACT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::Io)?;
    if bytes.is_empty() || bytes.len() > ARTIFACT_BYTES {
        return Err(Failure::Data);
    }
    let result =
        shirudo::inspect_artifact(&ArtifactSnapshot::new(bytes)).map_err(artifact_failure)?;
    let backend = match result.backend {
        ArtifactBackend::Java => "java",
        ArtifactBackend::Bpf => "bpf",
    };
    let directive = match result.directive {
        ArtifactDirective::Load => "load",
        ArtifactDirective::Unload => "unload",
    };
    let mask = result.attachment.map_or_else(
        || "null".to_owned(),
        |value| value.xdp_class_mask().to_string(),
    );
    Ok(format!(
        "\"artifact_version\":{},\"backend\":\"{backend}\",\"directive\":\"{directive}\",\"declared_maps\":{},\"declared_programs\":{},\"xdp_class_mask\":{mask}",
        result.version, result.declared_counts.maps, result.declared_counts.programs,
    ))
}

fn condition_text(arg: &OsString) -> Result<CString, Failure> {
    let bytes = arg.as_encoded_bytes();
    if bytes.len() > CONDITION_BYTES {
        return Err(Failure::Usage);
    }
    CString::new(bytes).map_err(|_| Failure::Usage)
}

fn evaluate_condition(args: &[OsString]) -> Result<String, Failure> {
    let prefix = condition_text(&args[0])?;
    let release = args.get(1).map(condition_text).transpose()?;
    let outcome = condition::evaluate_kernel_release_prefix(&prefix, release.as_deref())
        .map_err(|_| Failure::Backend)?;
    let value = match outcome {
        condition::ReleasePrefixOutcome::Matched => "matched",
        condition::ReleasePrefixOutcome::NotMatched => "not_matched",
        condition::ReleasePrefixOutcome::MissingRelease => "missing_release",
    };
    Ok(format!("\"outcome\":\"{value}\""))
}

fn normalize_digest(operand: &OsString) -> Result<String, Failure> {
    let digest =
        normalize_sha256_digest(operand.as_encoded_bytes()).map_err(|error| match error {
            DigestError::Malformed => Failure::Data,
            DigestError::ResourceExhausted => Failure::ResourceExhausted,
            DigestError::UnexpectedNativeStatus(_) | DigestError::UnexpectedNativeResult => {
                Failure::Backend
            }
        })?;
    Ok(format!(r#""digest":"{digest}""#))
}

fn compare_guard(operands: &[OsString]) -> Result<String, Failure> {
    let outcome = compare_guard_name(
        operands[0].as_encoded_bytes(),
        operands[1].as_encoded_bytes(),
    )
    .map_err(|error| match error {
        GuardNameError::InvalidInput => Failure::Data,
        GuardNameError::UnexpectedNativeStatus(_) => Failure::Backend,
    })?;
    let outcome = match outcome {
        GuardNameMatch::Matched => "matched",
        GuardNameMatch::NotMatched => "not_matched",
    };
    Ok(format!(r#""outcome":"{outcome}""#))
}
