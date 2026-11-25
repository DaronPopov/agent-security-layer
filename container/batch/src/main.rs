//! Invocation-scoped bounded supervision of independent ASL one-shot workers.
#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;

use tokio::signal::unix::{SignalKind, signal};
use tokio::task::JoinSet;

const MAX_JOBS: usize = 64;
mod worker;
use worker::worker;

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

async fn run(request: Request) -> io::Result<ExitCode> {
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut signal_code = None;
    let mut tasks = JoinSet::new();
    let mut jobs = request.jobs.into_iter().enumerate();
    let mut results = Vec::new();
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
                results.push(completed.expect("nonempty join set"));
            }
        }
    }
    // Publish only after every wrapper has completed. A stalled consumer
    // cannot prevent timeout handling, cleanup, or admitting the next job.
    results.sort_unstable_by_key(|result| result.as_ref().map_or(usize::MAX, |(id, _)| *id));
    let mut failed = false;
    let mut stderr = io::stderr().lock();
    for result in &results {
        match result {
            Ok((id, Ok(output))) => {
                if let Some(error) = &output.failure {
                    failed = true;
                    writeln!(stderr, "ASL job {} failed: {error}", id + 1)?;
                }
                stderr.write_all(&output.stderr)?;
            }
            Ok((id, Err(error))) => {
                failed = true;
                writeln!(stderr, "ASL job {} failed: {error}", id + 1)?;
            }
            Err(error) => {
                failed = true;
                writeln!(stderr, "ASL worker supervision failed: {error}")?;
            }
        }
    }
    if let Some(code) = signal_code {
        return Ok(ExitCode::from(code));
    }
    let mut stdout = io::stdout().lock();
    for (_, result) in results.into_iter().flatten() {
        if let Ok(output) = result
            && output.failure.is_none()
        {
            stdout.write_all(&output.stdout)?;
        }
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
        .enable_time()
        .build()
        .and_then(|runtime| runtime.block_on(run(request)))
    {
        Ok(status) => status,
        Err(error) => {
            let _ = writeln!(io::stderr(), "ASL batch failed: {error}");
            ExitCode::from(74)
        }
    }
}
