//! Own one wrapper process and the bounded collection of its streams.

use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::task::JoinHandle;
use tokio::time::timeout;

const PIPE_LIMIT: usize = 4096;

async fn capture(mut pipe: impl AsyncRead + Unpin) -> io::Result<(Vec<u8>, bool)> {
    let mut kept = Vec::new();
    let mut buffer = [0; 1024];
    let mut overflow = false;
    loop {
        let count = pipe.read(&mut buffer).await?;
        if count == 0 {
            return Ok((kept, overflow));
        }
        let keep = count.min(PIPE_LIMIT - kept.len());
        kept.extend_from_slice(&buffer[..keep]);
        overflow |= keep != count;
    }
}

async fn finish(
    mut reader: JoinHandle<io::Result<(Vec<u8>, bool)>>,
) -> io::Result<(Vec<u8>, bool)> {
    match timeout(Duration::from_secs(2), &mut reader).await {
        Ok(result) => result?,
        Err(_) => {
            reader.abort();
            let _ = reader.await;
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "pipe did not close",
            ))
        }
    }
}

fn collect(result: io::Result<(Vec<u8>, bool)>, stream: &str, errors: &mut Vec<String>) -> Vec<u8> {
    match result {
        Ok((bytes, overflow)) => {
            if overflow {
                errors.push(format!("{stream} exceeded its capture limit"));
            }
            bytes
        }
        Err(error) => {
            errors.push(format!("{stream}: {error}"));
            Vec::new()
        }
    }
}

pub(super) struct Output {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub failure: Option<String>,
}

async fn valid_record(bytes: &[u8], job: &str) -> io::Result<bool> {
    let Ok(raw) = std::str::from_utf8(bytes) else {
        return Ok(false);
    };
    if !raw.ends_with('\n') || raw.lines().count() != 1 || raw.contains('\0') {
        return Ok(false);
    }
    let mut command = Command::new("/usr/bin/jq");
    command
        .args(["-n", "-e", "--arg", "raw", raw, "--arg", "job", job])
        .arg(
            r#"($raw | fromjson) as $result |
               ($result | type == "object") and $result.schema == 1 and
               $result.command == ($job | fromjson | .[0:2] | join(" "))"#,
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut validator = command.spawn()?;
    match timeout(Duration::from_secs(2), validator.wait()).await {
        Ok(status) => Ok(status?.success()),
        Err(_) => {
            validator.kill().await?;
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "jq validation timed out",
            ))
        }
    }
}

pub(super) async fn worker(
    image: Option<String>,
    memory: String,
    job: String,
) -> io::Result<Output> {
    let (script, target) = match image {
        Some(image) => (
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../batch-worker.sh"),
            image,
        ),
        None => (
            PathBuf::from("/opt/asl/shell/control/batch-worker.sh"),
            "/opt/asl/target/release/asl-control".into(),
        ),
    };
    let mut child = Command::new("/bin/bash")
        .arg(script)
        .args([target, memory, job.clone()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = tokio::spawn(capture(child.stdout.take().expect("piped stdout")));
    let stderr = tokio::spawn(capture(child.stderr.take().expect("piped stderr")));
    let status = child.wait().await;
    let (stdout, stderr) = tokio::join!(finish(stdout), finish(stderr));
    let mut errors = Vec::new();
    match status {
        Ok(status) if !status.success() => errors.push(status.to_string()),
        Err(error) => errors.push(format!("wait: {error}")),
        _ => {}
    }
    let stdout = collect(stdout, "stdout", &mut errors);
    let stderr = collect(stderr, "stderr", &mut errors);
    if errors.is_empty() && !valid_record(&stdout, &job).await? {
        errors.push("invalid schema-1 worker output".into());
    }
    Ok(Output {
        stdout,
        stderr,
        failure: (!errors.is_empty()).then(|| errors.join("; ")),
    })
}
