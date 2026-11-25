//! Host-side bounded supervision of independent ASL one-shot workers.
#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{ExitCode, Stdio};

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::signal::unix::{SignalKind, signal};
use tokio::task::JoinSet;

const MAX_JOBS: usize = 64;
const PIPE_LIMIT: usize = 4096;

struct Request {
    image: Option<String>,
    parallelism: usize,
    memory: String,
    jobs: Vec<String>,
}

fn request() -> Option<Request> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next()?.into_string().ok()?;
    let image = if mode == "inside" {
        None
    } else {
        let sha = mode.strip_prefix("sha256:")?;
        if sha.len() != 64 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        Some(mode)
    };
    let parallelism = args.next()?.to_str()?.parse().ok()?;
    let memory: usize = args.next()?.to_str()?.parse().ok()?;
    if !(1..=8).contains(&parallelism) || !(32..=512).contains(&memory) {
        return None;
    }
    let mut jobs = Vec::new();
    for job in args {
        if jobs.len() == MAX_JOBS || job.len() > 8192 {
            return None;
        }
        jobs.push(job.into_string().ok()?);
    }
    if jobs.is_empty() {
        return None;
    }
    Some(Request {
        image,
        parallelism,
        memory: format!("{memory}m"),
        jobs,
    })
}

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

type Output = (bool, Vec<u8>, Vec<u8>);

async fn worker(image: Option<String>, memory: String, job: String) -> io::Result<Output> {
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
        .args([target, memory, job])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = tokio::spawn(capture(child.stdout.take().expect("piped stdout")));
    let stderr = tokio::spawn(capture(child.stderr.take().expect("piped stderr")));
    let status = child.wait().await;
    let (out, out_overflow) = stdout.await??;
    let (mut err, err_overflow) = stderr.await??;
    if out_overflow || err_overflow {
        err.extend_from_slice(b"ASL worker output exceeded its capture limit\n");
        return Ok((false, Vec::new(), err));
    }
    Ok((status?.success(), out, err))
}

async fn run(request: Request) -> io::Result<ExitCode> {
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut signal_code = None;
    let mut tasks = JoinSet::new();
    let mut jobs = request.jobs.into_iter().enumerate();
    let (mut failed, mut results) = (false, Vec::new());
    loop {
        while signal_code.is_none() && tasks.len() < request.parallelism {
            let Some((id, job)) = jobs.next() else { break };
            let (image, memory) = (request.image.clone(), request.memory.clone());
            tasks.spawn(async move { (id, worker(image, memory, job).await) });
        }
        if tasks.is_empty() {
            break;
        }
        tokio::select! {
            biased;
            _ = term.recv(), if signal_code.is_none() => signal_code = Some(143),
            _ = interrupt.recv(), if signal_code.is_none() => signal_code = Some(130),
            completed = tasks.join_next() => {
                match completed {
                    Some(Ok((id, Ok((true, out, err))))) => {
                        results.push((id, out));
                        let _ = io::stderr().write_all(&err);
                    }
                    Some(Ok((id, result))) => {
                        failed = true;
                        eprintln!("ASL job {} failed", id + 1);
                        match result {
                            Ok((_, _, err)) => { let _ = io::stderr().write_all(&err); }
                            Err(error) => eprintln!("{error}"),
                        }
                    }
                    _ => {
                        failed = true;
                        eprintln!("ASL worker supervision failed");
                    }
                }
            }
        }
    }
    if let Some(code) = signal_code {
        return Ok(ExitCode::from(code));
    }
    results.sort_unstable_by_key(|(id, _)| *id);
    let mut stdout = io::stdout().lock();
    for (_, output) in results {
        stdout.write_all(&output)?;
    }
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn main() -> ExitCode {
    let Some(request) = request() else {
        eprintln!("Usage: asl-batch (inside or SHA256_IMAGE) PARALLELISM MEMORY_MIB JSON_ARGV ...");
        return ExitCode::from(64);
    };
    match tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .and_then(|runtime| runtime.block_on(run(request)))
    {
        Ok(status) => status,
        Err(error) => {
            eprintln!("ASL batch failed: {error}");
            ExitCode::from(74)
        }
    }
}
