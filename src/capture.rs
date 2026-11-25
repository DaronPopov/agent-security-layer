use std::io::{self, Read};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::{ExecutionLimits, TransportFailure};

struct Capture {
    reader: UnixStream,
    bytes: Vec<u8>,
    limit: usize,
    eof: bool,
}

impl Capture {
    fn open(limit: usize) -> io::Result<(Self, Stdio)> {
        let (reader, writer) = UnixStream::pair()?;
        reader.set_nonblocking(true)?;
        Ok((
            Self {
                reader,
                bytes: Vec::new(),
                limit,
                eof: false,
            },
            OwnedFd::from(writer).into(),
        ))
    }

    fn drain(&mut self, child_exited: bool) -> Result<(), TransportFailure> {
        if self.eof {
            return Ok(());
        }
        let mut buf = [0; 8192];
        let length = self
            .limit
            .saturating_sub(self.bytes.len())
            .saturating_add(1)
            .min(buf.len());
        match self.reader.read(&mut buf[..length]) {
            Ok(0) => self.eof = true,
            Ok(n) if n > self.limit - self.bytes.len() => {
                return Err(TransportFailure::OutputLimitExceeded);
            }
            Ok(n) => self.bytes.extend_from_slice(&buf[..n]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            // The exit may have raced with a final write. The caller passes
            // child_exited only after reaping, so an open idle writer now
            // means an unexpected inherited descriptor.
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if child_exited {
                    return Err(TransportFailure::Capture(error));
                }
            }
            Err(error) => return Err(TransportFailure::Capture(error)),
        }
        Ok(())
    }
}

pub(crate) fn run(
    mut command: Command,
    limits: &ExecutionLimits,
) -> Result<(Output, Vec<u8>), TransportFailure> {
    let start = Instant::now();
    let limit = limits.output_bytes_per_stream().get();
    let (mut stdout, out) = Capture::open(limit).map_err(TransportFailure::Capture)?;
    let (mut stderr, err) = Capture::open(limit).map_err(TransportFailure::Capture)?;
    let (mut control, handshake) = Capture::open(256).map_err(TransportFailure::Capture)?;
    let mut child = command
        .stdin(handshake)
        .stdout(out)
        .stderr(err)
        .spawn()
        .map_err(TransportFailure::Spawn)?;
    drop(command);
    let result = collect(
        &mut child,
        [&mut stdout, &mut stderr, &mut control],
        start,
        limits.timeout(),
    );
    let status = match result {
        Ok(status) => status,
        Err(error) => {
            if child.try_wait().map_err(TransportFailure::Wait)?.is_none() {
                if let Err(kill_error) = child.kill()
                    && child.try_wait().map_err(TransportFailure::Wait)?.is_none()
                {
                    return Err(TransportFailure::Wait(kill_error));
                }
                child.wait().map_err(TransportFailure::Wait)?;
            }
            return Err(error);
        }
    };
    Ok((
        Output {
            status,
            stdout: stdout.bytes,
            stderr: stderr.bytes,
        },
        control.bytes,
    ))
}

fn collect(
    child: &mut Child,
    mut streams: [&mut Capture; 3],
    start: Instant,
    timeout: Duration,
) -> Result<std::process::ExitStatus, TransportFailure> {
    loop {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Err(TransportFailure::DeadlineExceeded);
        }
        let status = child.try_wait().map_err(TransportFailure::Wait)?;
        for stream in &mut streams {
            stream.drain(status.is_some())?;
        }
        if let Some(status) = status {
            if streams.iter().all(|stream| stream.eof) {
                return Ok(status);
            }
        } else {
            std::thread::sleep(remaining.min(Duration::from_micros(250)));
        }
    }
}
