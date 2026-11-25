#![forbid(unsafe_op_in_unsafe_fn)]

use std::io::{self, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

use agent_security_layer::resource;

#[path = "../native/resource.rs"]
mod native_resource;

fn execute(control: &mut UnixStream) -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut configuration = [0; 3];
    for value in &mut configuration {
        *value = args
            .next()
            .and_then(|arg| arg.to_str()?.parse().ok())
            .ok_or(io::ErrorKind::InvalidInput)?;
    }
    let executable = args.next().ok_or(io::ErrorKind::InvalidInput)?;
    if !std::path::Path::new(&executable).is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    match native_resource::memlock(Some(configuration)) {
        Ok(values) => {
            let observation =
                native_resource::observation(values).map_err(|_| io::ErrorKind::InvalidData)?;
            debug_assert!(observation.soft() >= native_resource::decode(configuration[2]));
            writeln!(control, "ready {} {}", values[0], values[1])?;
        }
        Err((stage, errno)) => {
            writeln!(control, "resource {stage} {errno}")?;
            return Ok(());
        }
    }
    let error = Command::new(executable)
        .args(args)
        .stdin(Stdio::null())
        .exec();
    writeln!(control, "exec {}", error.raw_os_error().unwrap_or(0))
}

fn main() -> std::process::ExitCode {
    // Clone stdin's private socket with CLOEXEC. The target gets /dev/null.
    let result = io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .and_then(|fd| execute(&mut UnixStream::from(fd)));
    if result.is_err() {
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::from(125)
}
