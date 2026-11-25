//! Invocation-scoped bounded supervision of independent ASL one-shot workers.
#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};
use tokio::task::JoinSet;

const MAX_JOBS: usize = 64;
mod admission;
mod worker;
use worker::worker;

struct Request {
    image: Option<String>,
    parallelism: usize,
    memory: usize,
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
        memory,
        jobs,
    })
}

async fn run(request: Request) -> io::Result<ExitCode> {
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let deadline = tokio::time::sleep(Duration::from_secs(180));
    tokio::pin!(deadline);
    let invocation = std::fs::read_to_string("/proc/sys/kernel/random/uuid")?;
    let invocation = invocation.trim();
    if invocation.len() != 36
        || !invocation
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid invocation UUID",
        ));
    }
    if request.image.is_none()
        && std::env::var_os("ASL_BATCH_CGROUP_MODE").is_some_and(|mode| mode == "1")
    {
        let parent =
            std::env::var_os("ASL_BATCH_CGROUP_ROOT").unwrap_or_else(|| "/sys/fs/cgroup".into());
        if let Err(error) = admission::admit(
            Path::new(&parent),
            request.parallelism as u64,
            request.memory as u64,
        ) {
            writeln!(io::stderr(), "ASL batch admission denied: {error}")?;
            return Ok(ExitCode::from(69));
        }
    }
    let mut signal_code = None;
    let mut expired = false;
    let mut unresolved = false;
    let mut tasks = JoinSet::<(usize, io::Result<worker::Output>)>::new();
    let mut jobs = request.jobs.into_iter().enumerate().peekable();
    let mut results = Vec::new();
    loop {
        let admit = signal_code.is_none()
            && !expired
            && !unresolved
            && tasks.len() < request.parallelism
            && jobs.peek().is_some();
        if tasks.is_empty() && !admit {
            // Give already-ready signals priority over final publication.
            tokio::select! {
                biased;
                _ = term.recv(), if signal_code.is_none() => signal_code = Some(143),
                _ = interrupt.recv(), if signal_code.is_none() => signal_code = Some(130),
                _ = std::future::ready(()) => {}
            }
            break;
        }
        tokio::select! {
            biased;
            _ = term.recv(), if signal_code.is_none() => signal_code = Some(143),
            _ = interrupt.recv(), if signal_code.is_none() => signal_code = Some(130),
            _ = &mut deadline, if !expired => expired = true,
            completed = tasks.join_next(), if !tasks.is_empty() => {
                let result = completed.expect("nonempty join set");
                unresolved |= match &result {
                    Ok((_, Ok(output))) => output.unresolved,
                    Ok((_, Err(_))) => false,
                    Err(_) => true,
                };
                results.push(result);
            }
            _ = std::future::ready(()), if admit => {
                let (id, job) = jobs.next().expect("pending job");
                let identity = format!("asl-{invocation}-{}", id + 1);
                let image = request.image.clone();
                let memory = format!("{}m", request.memory);
                tasks.spawn(async move { (id, worker(image, memory, job, identity).await) });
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
    if unresolved {
        return Ok(ExitCode::from(76));
    }
    if expired {
        return Ok(ExitCode::from(124));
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
