//! Private stdio binding. Reads directly from an owned duplicate of stdin.
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::process::ExitCode;

const FRAME_BYTES: usize = 65_536;
const CAPTURE_BYTES: usize = 2_048;

enum BindingFailure {
    Read,
    Write,
    Partial,
    Oversized,
    Encoding,
}

fn input() -> Result<File, BindingFailure> {
    io::stdin()
        .as_fd()
        .try_clone_to_owned()
        .map(File::from)
        .map_err(|_| BindingFailure::Read)
}

fn read_frame() -> Result<Option<Vec<u8>>, BindingFailure> {
    let mut input = input()?;
    let mut frame = Vec::new();
    let mut byte = [0];
    // Avoid buffered read-ahead: the next frame belongs to another reader.
    loop {
        match input.read(&mut byte) {
            Ok(0) if frame.is_empty() => return Ok(None),
            Ok(0) => return Err(BindingFailure::Partial),
            Ok(_) if byte[0] == b'\n' => break,
            Ok(_) if frame.len() == FRAME_BYTES => return Err(BindingFailure::Oversized),
            Ok(_) => frame.push(byte[0]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => return Err(BindingFailure::Read),
        }
    }
    if frame.last() == Some(&b'\r') {
        frame.pop();
    }
    Ok(Some(frame))
}

fn capture() -> Result<Option<Vec<u8>>, BindingFailure> {
    let mut bytes = Vec::new();
    input()?
        .take((CAPTURE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| BindingFailure::Read)?;
    if bytes.len() > CAPTURE_BYTES {
        return Err(BindingFailure::Oversized);
    }
    Ok(Some(bytes))
}

fn publish(bytes: &[u8]) -> Result<u8, BindingFailure> {
    if bytes.contains(&0) || std::str::from_utf8(bytes).is_err() {
        return Err(BindingFailure::Encoding);
    }
    io::stdout()
        .lock()
        .write_all(bytes)
        .map_err(|_| BindingFailure::Write)?;
    Ok(0)
}

pub(super) fn run(frame: bool) -> ExitCode {
    let result = if frame { read_frame() } else { capture() };
    let status = match result.and_then(|value| match value {
        None => Ok(3),
        Some(bytes) => publish(&bytes),
    }) {
        Ok(status) => status,
        Err(BindingFailure::Partial) => 4,
        Err(BindingFailure::Oversized) => 5,
        Err(BindingFailure::Encoding) => 6,
        Err(BindingFailure::Read | BindingFailure::Write) => 74,
    };
    ExitCode::from(status)
}
