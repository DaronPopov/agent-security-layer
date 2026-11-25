//! Operator driver for one allowlisted qualification trial.
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::time::{Duration, Instant};

use agent_security_layer::admission::{self, ExecutionError};
use agent_security_layer::resource::{ResourceBudget, ResourceLimit, ResourcePolicy};
use agent_security_layer::shirudo::observe_cli_startup;
use agent_security_layer::{ExecutionLimits, ExecutionRequest, TransportFailure};

fn number(value: &OsString) -> io::Result<u64> {
    value
        .to_str()
        .and_then(|text| text.parse().ok())
        .ok_or(io::ErrorKind::InvalidInput.into())
}

fn run() -> io::Result<()> {
    let started = Instant::now();
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [helper, target, class, budget, soft, hard, seconds, output] = args.as_slice() else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    let status = fs::read_to_string("/proc/self/status")?;
    let output = Path::new(output);
    let mut privilege = fs::File::create(output.join("privilege"))?;
    for field in ["CapEff", "CapPrm", "CapAmb", "NoNewPrivs", "Uid", "Gid"] {
        let values = status
            .lines()
            .find_map(|line| {
                line.strip_prefix(field)
                    .and_then(|line| line.strip_prefix(':'))
            })
            .ok_or(io::ErrorKind::InvalidData)?;
        let value = values
            .split_ascii_whitespace()
            .next()
            .ok_or(io::ErrorKind::InvalidData)?;
        writeln!(privilege, "{field}:{values}")?;
        let permitted = match field {
            "NoNewPrivs" => value == "1",
            "Uid" | "Gid" => values
                .split_ascii_whitespace()
                .all(|id| id != "0" && id == value),
            _ => value == "0000000000000000",
        };
        if !permitted {
            println!("PrivilegeDenied\t-\t-\t-\t-\t-\t-\t-\t-");
            return Ok(());
        }
    }
    let arguments = match class.to_str() {
        Some("version") => &["version"][..],
        Some("help") => &["help"][..],
        Some("builder") => &["--help"][..],
        Some("known") => &["upatch", "info", "--json", "known.upatch"][..],
        Some("malformed") => &["upatch", "info", "--json", "bad.upatch"][..],
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    let args: Vec<_> = arguments.iter().map(OsString::from).collect();
    let budget_bytes = number(budget)?;
    let expected = (
        ResourceLimit::Finite(number(soft)?),
        ResourceLimit::Finite(number(hard)?),
    );
    let budget = ResourceBudget::new(ResourceLimit::Finite(budget_bytes))
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    let policy = ResourcePolicy::from_operator(Some(budget), Some(budget))
        .map_err(|error| io::Error::other(format!("{error:?}")))?;
    let limits = ExecutionLimits::new(
        Duration::from_secs(number(seconds)?),
        NonZeroUsize::new(16_384).unwrap(),
    )?;
    let request = ExecutionRequest::new(Path::new(target), &args, limits)?;
    let observed = admission::observe().map_err(|error| io::Error::other(format!("{error:?}")))?;
    if (observed.soft(), observed.hard()) != expected {
        println!(
            "EffectiveLimitsMismatch\t-\t-\t-\t-\t-\t-\t{:?}\t{:?}",
            observed.soft(),
            observed.hard()
        );
        return Ok(());
    }
    let execute_started = Instant::now();
    let result = admission::execute(Path::new(helper), &request, policy);
    let execute_us = execute_started.elapsed().as_micros();
    let driver_us = started.elapsed().as_micros();
    match result {
        Ok(result) => {
            fs::write(output.join("stdout"), &result.output.stdout)?;
            fs::write(output.join("stderr"), &result.output.stderr)?;
            let (ResourceLimit::Finite(verified), ResourceLimit::Finite(verified_hard)) =
                (result.verified.soft(), result.verified.hard())
            else {
                return Err(io::ErrorKind::InvalidData.into());
            };
            let code = result.output.status.code().unwrap_or(-1);
            let signal = result.output.status.signal().unwrap_or(0);
            let startup = observe_cli_startup(&result.output);
            println!(
                "Completed\t{code}\t{signal}\t{startup:?}\t{execute_us}\t{driver_us}\t{verified}\t{}\t{verified_hard}",
                number(soft)?
            );
        }
        Err(error) => {
            let outcome = match &error {
                ExecutionError::Transport(TransportFailure::DeadlineExceeded) => "Timeout",
                ExecutionError::Transport(TransportFailure::OutputLimitExceeded) => "OutputCap",
                ExecutionError::TargetExec(_) => "TargetExec",
                ExecutionError::Preflight(_) => "Preflight",
                ExecutionError::Configuration(_) => "Configuration",
                ExecutionError::Verification(_) | ExecutionError::InheritedLimitsChanged => {
                    "Verification"
                }
                _ => "AdmissionError",
            };
            fs::File::create(output.join("error"))?.write_all(format!("{error:?}\n").as_bytes())?;
            println!(
                "{outcome}\t-\t-\t-\t{execute_us}\t{driver_us}\t-\t{}\t{}",
                number(soft)?,
                number(hard)?
            );
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    run()
}
