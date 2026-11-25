//! Own one wrapper process and the bounded collection of its streams.

use std::io;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;
use tokio::process::Child;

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
    pub unresolved: bool,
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

async fn wait(child: &mut Child, budget: Duration) -> (Option<ExitStatus>, bool) {
    if let Ok(result) = timeout(budget, child.wait()).await {
        return (result.ok(), false);
    }
    if let Ok(Some(status)) = child.try_wait() {
        return (Some(status), false);
    }
    if let Some(pid) = child.id() {
        let mut command = Command::new("/bin/kill");
        command
            .args(["-TERM", "--", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        // Signal delivery itself is a bounded subprocess.
        // If it stalls, move on to the owned child's forced-reap path.
        if let Ok(mut signal) = command.spawn()
            && timeout(Duration::from_secs(1), signal.wait())
                .await
                .is_err()
        {
            let _ = signal.start_kill();
            let _ = timeout(Duration::from_secs(1), signal.wait()).await;
        }
    }
    if let Ok(Ok(status)) = timeout(Duration::from_secs(3), child.wait()).await {
        return (Some(status), true);
    }
    let _ = child.start_kill();
    let _ = timeout(Duration::from_secs(2), child.wait()).await;
    (None, true)
}

pub(super) async fn worker(
    image: Option<String>,
    memory: String,
    job: String,
    identity: String,
) -> io::Result<Output> {
    let budget = Duration::from_secs(if image.is_some() { 36 } else { 10 });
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
        .args([target, memory, job.clone(), identity.clone()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = tokio::spawn(capture(child.stdout.take().expect("piped stdout")));
    let stderr = tokio::spawn(capture(child.stderr.take().expect("piped stderr")));
    let (status, expired) = wait(&mut child, budget).await;
    let (stdout, stderr) = tokio::join!(finish(stdout), finish(stderr));
    let mut errors = Vec::new();
    let unresolved = status.is_none()
        || status.is_some_and(|value| value.code().is_none() || value.code() == Some(76));
    if let Some(status) = status
        && !status.success()
    {
        errors.push(status.to_string());
    }
    if expired {
        errors.push("wrapper deadline expired".into());
    }
    if unresolved {
        errors.push(format!("ownership unresolved for {identity}"));
    }
    let stdout = collect(stdout, "stdout", &mut errors);
    let stderr = collect(stderr, "stderr", &mut errors);
    if errors.is_empty() {
        match valid_record(&stdout, &job).await {
            Ok(true) => {}
            Ok(false) => errors.push("invalid schema-1 worker output".into()),
            Err(error) => errors.push(format!("validator: {error}")),
        }
    }
    Ok(Output {
        stdout,
        stderr,
        failure: (!errors.is_empty()).then(|| errors.join("; ")),
        unresolved,
    })
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
