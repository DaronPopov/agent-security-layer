use std::ffi::OsString;
use std::io;
use std::num::NonZeroUsize;
use std::path::Path;
use std::time::Duration;

use agent_security_layer::{
    ArtifactId, Capability, ExecutionLimits, ExecutionOutcome, ExecutionRequest, ProtocolError,
    ProtocolOutcome, ReportedVerdict, TransportFailure, shirudo,
};

fn limits() -> ExecutionLimits {
    ExecutionLimits::new(Duration::from_secs(1), NonZeroUsize::new(128).unwrap()).unwrap()
}

#[test]
fn artifact_identity_preserves_supplied_digest() {
    let id = ArtifactId::from_sha256([0xff; 32]);
    assert_eq!(id.as_sha256(), &[0xff; 32]);
    assert_ne!(id, ArtifactId::from_sha256([0; 32]));
}

#[test]
fn timeout_must_be_positive() {
    let error = ExecutionLimits::new(Duration::ZERO, NonZeroUsize::MIN).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn executable_must_be_absolute_and_nul_free() {
    for path in ["shirudo", "/usr/bin/shirudo\0"] {
        let error = ExecutionRequest::new(Path::new(path), &[], limits()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}

#[test]
fn arguments_must_be_nul_free() {
    let args = [OsString::from("arg\0")];
    let error = ExecutionRequest::new(Path::new("/usr/bin/shirudo"), &args, limits()).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn execution_request_preserves_native_arguments_and_bounds() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    let executable = Path::new("/usr/bin/shirudo");
    let args = [OsString::from_vec(vec![b'a', 0xff])];
    let request = ExecutionRequest::new(executable, &args, limits()).unwrap();
    assert_eq!(request.executable(), executable);
    assert_eq!(request.args()[0].as_bytes(), &[b'a', 0xff]);
    assert_eq!(request.limits().timeout(), Duration::from_secs(1));
    assert_eq!(request.limits().output_bytes_per_stream().get(), 128);
}

#[cfg(unix)]
#[test]
fn successful_process_can_carry_a_rejected_verdict() {
    use std::os::unix::process::ExitStatusExt;
    use std::process::{ExitStatus, Output};

    let execution: ExecutionOutcome = Ok(Output {
        status: ExitStatus::from_raw(0),
        stdout: b"fixture verdict".to_vec(),
        stderr: vec![0xff],
    });
    assert!(matches!(execution, Ok(transcript)
        if transcript.status.success()
            && transcript.stdout == b"fixture verdict"
            && transcript.stderr == [0xff]));

    let verdict: ProtocolOutcome<ReportedVerdict> = Ok(ReportedVerdict::Rejected);
    assert_eq!(verdict, Ok(ReportedVerdict::Rejected));
}

#[test]
fn failures_stay_in_their_own_layers() {
    let execution: ExecutionOutcome = Err(TransportFailure::DeadlineExceeded);
    let protocol: ProtocolOutcome<ReportedVerdict> = Err(ProtocolError::MalformedOutput);
    assert!(matches!(execution, Err(TransportFailure::DeadlineExceeded)));
    assert_eq!(protocol, Err(ProtocolError::MalformedOutput));
}

#[test]
fn unknown_capability_is_distinct_from_unsupported() {
    assert_eq!(shirudo::artifact_inspection(), Capability::Unknown);
    assert_ne!(shirudo::artifact_inspection(), Capability::Unsupported);
}
