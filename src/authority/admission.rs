//! Resource admission and bounded execution for trusted, non-forking commands.

use std::io;
use std::path::Path;
use std::process::{Command, Output};

use super::resource::{
    Admission, ResourceError, ResourceLimit, ResourceObservation, ResourcePolicy,
};
use crate::execution::{ExecutionRequest, TransportFailure, capture};
use crate::native::resource as native_resource;

pub fn observe() -> Result<ResourceObservation, ResourceError> {
    let values = native_resource::memlock(None)
        .map_err(|(_, errno)| ResourceError::Observation(os_error(errno)))?;
    native_resource::observation(values)
}

fn os_error(errno: u64) -> io::Error {
    match i32::try_from(errno) {
        Ok(errno) if errno > 0 => io::Error::from_raw_os_error(errno),
        _ => io::Error::from(io::ErrorKind::InvalidData),
    }
}

const fn encode(limit: ResourceLimit) -> u64 {
    match limit {
        ResourceLimit::Finite(bytes) => bytes,
        ResourceLimit::Unlimited => u64::MAX,
    }
}

#[derive(Debug)]
pub enum ExecutionError {
    Preflight(ResourceError),
    Transport(TransportFailure),
    ChildObservation(io::Error),
    Configuration(io::Error),
    Verification(Option<io::Error>),
    InheritedLimitsChanged,
    HelperProtocol,
    TargetExec(io::Error),
}

#[derive(Debug)]
pub struct AdmittedExecution {
    pub admission: Admission,
    pub verified: ResourceObservation,
    pub output: Output,
}

/// Execute using the trusted installed `asl-memlock-exec` helper.
/// The caller owns provenance, argument policy, cwd and environment for both
/// executables. The target must be non-forking and gets /dev/null on stdin.
pub fn execute(
    helper: &Path,
    request: &ExecutionRequest<'_>,
    policy: ResourcePolicy,
) -> Result<AdmittedExecution, ExecutionError> {
    let observed = observe().map_err(ExecutionError::Preflight)?;
    let admission = policy.admit(observed).map_err(ExecutionError::Preflight)?;
    if !helper.is_absolute() {
        return Err(ExecutionError::Transport(TransportFailure::Spawn(
            io::ErrorKind::InvalidInput.into(),
        )));
    }
    let expected = admission.raise_to().unwrap_or(observed.soft());
    let mut command = Command::new(helper);
    for limit in [observed.soft(), observed.hard(), expected] {
        command.arg(encode(limit).to_string());
    }
    command.arg(request.executable()).args(request.args());
    let (output, reply) =
        capture::run(command, request.limits()).map_err(ExecutionError::Transport)?;
    let verified = verify_reply(&reply, expected, observed.hard())?;
    Ok(AdmittedExecution {
        admission,
        verified,
        output,
    })
}

fn verify_reply(
    reply: &[u8],
    expected: ResourceLimit,
    hard: ResourceLimit,
) -> Result<ResourceObservation, ExecutionError> {
    let reply = std::str::from_utf8(reply).map_err(|_| ExecutionError::HelperProtocol)?;
    let (first, remainder) = reply
        .split_once('\n')
        .ok_or(ExecutionError::HelperProtocol)?;
    let mut fields = first.split_ascii_whitespace();
    let record = (fields.next(), fields.next(), fields.next());
    if fields.next().is_some() {
        return Err(ExecutionError::HelperProtocol);
    }
    let parse = |value: &str| {
        value
            .parse::<u64>()
            .map_err(|_| ExecutionError::HelperProtocol)
    };
    match record {
        (Some("ready"), Some(soft), Some(ceiling)) => {
            let verified = native_resource::observation([parse(soft)?, parse(ceiling)?])
                .map_err(|_| ExecutionError::Verification(None))?;
            if verified.soft() != expected || verified.hard() != hard {
                return Err(ExecutionError::Verification(None));
            }
            if remainder.is_empty() {
                return Ok(verified);
            }
            let errno = remainder
                .strip_prefix("exec ")
                .and_then(|tail| tail.strip_suffix('\n'))
                .ok_or(ExecutionError::HelperProtocol)?;
            Err(ExecutionError::TargetExec(os_error(parse(errno)?)))
        }
        (Some("resource"), Some(stage), Some(errno)) if remainder.is_empty() => {
            let errno = parse(errno)?;
            match (stage, errno) {
                ("1", _) => Err(ExecutionError::ChildObservation(os_error(errno))),
                ("2", _) => Err(ExecutionError::Configuration(os_error(errno))),
                ("3", 0) => Err(ExecutionError::Verification(None)),
                ("3", _) => Err(ExecutionError::Verification(Some(os_error(errno)))),
                ("4", 0) => Err(ExecutionError::InheritedLimitsChanged),
                _ => Err(ExecutionError::HelperProtocol),
            }
        }
        _ => Err(ExecutionError::HelperProtocol),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_helper_failures_and_verifies_both_limits() {
        let soft = ResourceLimit::Finite(2);
        let hard = ResourceLimit::Finite(3);
        let reply = |bytes: &[u8]| verify_reply(bytes, soft, hard);
        assert!(reply(b"ready 2 3\n").is_ok());
        for bytes in [b"ready 1 3\n", b"ready 2 4\n"] {
            assert!(matches!(
                reply(bytes),
                Err(ExecutionError::Verification(None))
            ));
        }
        assert!(
            matches!(reply(b"resource 2 1\n"), Err(ExecutionError::Configuration(e)) if e.kind() == io::ErrorKind::PermissionDenied)
        );
        assert!(matches!(
            reply(b"resource 1 5\n"),
            Err(ExecutionError::ChildObservation(_))
        ));
        assert!(matches!(
            reply(b"resource 3 5\n"),
            Err(ExecutionError::Verification(Some(_)))
        ));
        assert!(matches!(
            reply(b"resource 4 0\n"),
            Err(ExecutionError::InheritedLimitsChanged)
        ));
        assert!(
            matches!(reply(b"ready 2 3\nexec 2\n"), Err(ExecutionError::TargetExec(e)) if e.kind() == io::ErrorKind::NotFound)
        );
        assert!(matches!(reply(b""), Err(ExecutionError::HelperProtocol)));
    }
}
