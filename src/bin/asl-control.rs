//! Fixed, read-only adapter for the Bash control entry point.
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

#[cfg(feature = "native-shirudo")]
#[path = "control/native.rs"]
mod native;

#[cfg(unix)]
#[path = "control/framing.rs"]
mod framing;

const SCHEMA: &str = "1";
const MAX_OPERANDS: usize = 1_024;
const MAX_ARGV_BYTES: usize = 65_536;
const MAX_RESULT_BYTES: usize = 512;

#[derive(Clone, Copy)]
enum Failure {
    Usage,
    #[cfg(feature = "native-shirudo")]
    Data,
    #[cfg(feature = "native-shirudo")]
    ResourceExhausted,
    #[cfg(not(feature = "native-shirudo"))]
    Unavailable,
    Backend,
    Io,
}

impl Failure {
    fn report(self) -> ExitCode {
        let (status, message) = match self {
            Self::Usage => (64, "invalid command arguments"),
            #[cfg(feature = "native-shirudo")]
            Self::Data => (65, "invalid tool input"),
            #[cfg(feature = "native-shirudo")]
            Self::ResourceExhausted => (75, "tool resource exhausted"),
            #[cfg(not(feature = "native-shirudo"))]
            Self::Unavailable => (69, "native-shirudo unavailable"),
            Self::Backend => (70, "tool backend failed"),
            Self::Io => (74, "tool I/O failed"),
        };
        let _ = writeln!(io::stderr().lock(), "asl: {message}");
        ExitCode::from(status)
    }
}

fn arguments() -> Result<Vec<OsString>, Failure> {
    let mut args = Vec::new();
    let mut bytes = 0;
    for arg in std::env::args_os().skip(1) {
        bytes += arg.as_encoded_bytes().len() + 1;
        if bytes > MAX_ARGV_BYTES || args.len() == MAX_OPERANDS + 2 {
            return Err(Failure::Usage);
        }
        args.push(arg);
    }
    Ok(args)
}

enum Operation {
    Observe,
    Inspect,
    Evaluate,
    Compare,
    NormalizeDigest,
    CompareGuardName,
}

#[cfg(feature = "native-shirudo")]
impl Operation {
    const fn name(&self) -> &'static str {
        match self {
            Self::Observe => "authority observe",
            Self::Inspect => "artifact inspect",
            Self::Evaluate => "condition evaluate",
            Self::Compare => "selector compare",
            Self::NormalizeDigest => "digest normalize",
            Self::CompareGuardName => "guard compare-name",
        }
    }
}

fn operation(args: &[OsString]) -> Result<Operation, Failure> {
    let [group, action, operands @ ..] = args else {
        return Err(Failure::Usage);
    };
    match (group.to_str(), action.to_str(), operands.len()) {
        (Some("authority"), Some("observe"), 0) => Ok(Operation::Observe),
        (Some("artifact"), Some("inspect"), 0) => Ok(Operation::Inspect),
        (Some("condition"), Some("evaluate"), 1 | 2) => Ok(Operation::Evaluate),
        (Some("selector"), Some("compare"), 1..) => Ok(Operation::Compare),
        (Some("digest"), Some("normalize"), 1) => Ok(Operation::NormalizeDigest),
        (Some("guard"), Some("compare-name"), 2) => Ok(Operation::CompareGuardName),
        _ => Err(Failure::Usage),
    }
}

fn run(args: &[OsString]) -> Result<String, Failure> {
    let command = operation(args)?;
    #[cfg(feature = "native-shirudo")]
    {
        let fields = native::evaluate(&command, &args[2..])?;
        let command = command.name();
        Ok(format!(
            "{{\"schema\":{SCHEMA},\"command\":\"{command}\",{fields}}}\n"
        ))
    }
    #[cfg(not(feature = "native-shirudo"))]
    {
        let _ = command;
        Err(Failure::Unavailable)
    }
}

fn publish(record: &str) -> Result<(), Failure> {
    if record.len() > MAX_RESULT_BYTES {
        return Err(Failure::Backend);
    }
    io::stdout()
        .lock()
        .write_all(record.as_bytes())
        .map_err(|_| Failure::Io)?;
    Ok(())
}

fn main() -> ExitCode {
    let result = arguments().and_then(|args| {
        if matches!(args.as_slice(), [name, schema] if name == "probe" && schema == SCHEMA) {
            return Ok(if cfg!(feature = "native-shirudo") {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(69)
            });
        }
        #[cfg(unix)]
        if let [binding, schema] = args.as_slice()
            && schema == SCHEMA
        {
            match binding.to_str() {
                Some("session-probe") => return Ok(ExitCode::SUCCESS),
                Some("read-frame") => return Ok(framing::run(true)),
                Some("capture") => return Ok(framing::run(false)),
                _ => {}
            }
        }
        publish(&run(&args)?)?;
        Ok(ExitCode::SUCCESS)
    });
    result.unwrap_or_else(Failure::report)
}
