use agent_security_layer::{
    ArtifactId, ArtifactSnapshot, Capability, ExecutionLimits, ExecutionOutcome, ExecutionRequest,
    ProtocolError, ProtocolOutcome, ReportedVerdict, TransportFailure, resource, shirudo,
};

#[test]
fn default_public_paths_remain_importable() {
    let _: Option<(
        ArtifactId,
        ArtifactSnapshot,
        ExecutionLimits,
        ExecutionRequest<'_>,
    )> = None;
    let _: Option<(
        ExecutionOutcome,
        ProtocolOutcome<ReportedVerdict>,
        ProtocolError,
    )> = None;
    let _: Option<TransportFailure> = None;
    let _: fn() -> Capability = shirudo::artifact_inspection;
    let _: fn(&std::process::Output) -> shirudo::StartupObservation = shirudo::observe_cli_startup;
    let _: Option<(
        resource::ResourcePolicy,
        resource::ResourceObservation,
        resource::Admission,
    )> = None;
    assert_eq!(
        shirudo::SHIRUDO_REFERENCE_REVISION,
        "3dced1795c8772836f65e3efbcabd1f52f3de022"
    );
}

#[cfg(feature = "native-shirudo")]
#[test]
fn native_public_paths_remain_importable() {
    use agent_security_layer::{admission, condition, selector};

    let _: fn() -> Result<resource::ResourceObservation, resource::ResourceError> =
        admission::observe;
    let _ = admission::execute;
    let _ = condition::evaluate_kernel_release_prefix;
    let _ = selector::Selector::compare;
    let _ = shirudo::inspect_attachment_metadata;
    let _: fn(&ArtifactSnapshot) -> Result<shirudo::ArtifactObservation, shirudo::ArtifactError> =
        shirudo::inspect_artifact;
}
