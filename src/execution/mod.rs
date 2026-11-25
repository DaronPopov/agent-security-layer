#[cfg(feature = "native-shirudo")]
pub(crate) mod capture;

use std::ffi::OsString;
use std::io;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Output;
use std::time::Duration;

/// Requested execution bounds. Each output limit is per stream.
#[derive(Debug)]
pub struct ExecutionLimits {
    timeout: Duration,
    output_bytes_per_stream: NonZeroUsize,
}

impl ExecutionLimits {
    pub fn new(timeout: Duration, output_bytes_per_stream: NonZeroUsize) -> io::Result<Self> {
        if timeout.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "execution timeout must be positive",
            ));
        }
        Ok(Self {
            timeout,
            output_bytes_per_stream,
        })
    }

    pub const fn timeout(&self) -> Duration {
        self.timeout
    }

    pub const fn output_bytes_per_stream(&self) -> NonZeroUsize {
        self.output_bytes_per_stream
    }
}

/// Inert input to the native boundary. The trusted caller chooses the executable.
///
/// The constructor checks path syntax. Provenance, authorization, environment,
/// deadline enforcement and child lifecycle belong to the executor.
#[derive(Debug)]
pub struct ExecutionRequest<'a> {
    executable: &'a Path,
    args: &'a [OsString],
    limits: ExecutionLimits,
}

impl<'a> ExecutionRequest<'a> {
    pub fn new(
        executable: &'a Path,
        args: &'a [OsString],
        limits: ExecutionLimits,
    ) -> io::Result<Self> {
        if !executable.is_absolute() || executable.as_os_str().as_encoded_bytes().contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "executable must be an absolute path without NUL bytes",
            ));
        }
        if args.iter().any(|arg| arg.as_encoded_bytes().contains(&0)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "arguments must contain no NUL bytes",
            ));
        }
        Ok(Self {
            executable,
            args,
            limits,
        })
    }

    pub const fn executable(&self) -> &Path {
        self.executable
    }

    pub const fn args(&self) -> &[OsString] {
        self.args
    }

    pub const fn limits(&self) -> &ExecutionLimits {
        &self.limits
    }
}

/// Failure to obtain a completed process transcript.
#[derive(Debug)]
pub enum TransportFailure {
    Spawn(io::Error),
    Capture(io::Error),
    Wait(io::Error),
    DeadlineExceeded,
    OutputLimitExceeded,
}

/// Completed output preserves native termination status and both byte streams.
/// A completed transcript may carry a nonzero exit or signal.
pub type ExecutionOutcome = Result<Output, TransportFailure>;

/// Failure to interpret a transcript using a command-specific contract.
#[derive(Debug, PartialEq, Eq)]
pub enum ProtocolError {
    MissingOutput,
    MalformedOutput,
    UnsupportedProtocol,
}

/// A decoded value or a protocol error, independent of process completion.
///
/// A native transcript cannot be used as a decoded verdict.
///
/// ```compile_fail
/// use agent_security_layer::{ExecutionOutcome, ProtocolOutcome, ReportedVerdict};
///
/// fn interpret(outcome: ExecutionOutcome) -> ProtocolOutcome<ReportedVerdict> {
///     outcome
/// }
/// ```
pub type ProtocolOutcome<T> = Result<T, ProtocolError>;
