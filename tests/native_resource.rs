#![cfg(feature = "native-shirudo")]

use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use agent_security_layer::admission::{self, AdmittedExecution, ExecutionError};
use agent_security_layer::resource::{
    ResourceBudget, ResourceError, ResourceLimit, ResourcePolicy,
};
use agent_security_layer::{ExecutionLimits, ExecutionRequest, TransportFailure};

use ResourceLimit::{Finite, Unlimited};

fn execute(
    target: &str,
    args: &[&str],
    policy: ResourcePolicy,
    timeout: Duration,
    bytes: usize,
) -> Result<AdmittedExecution, ExecutionError> {
    let args: Vec<_> = args.iter().map(OsString::from).collect();
    let limits = ExecutionLimits::new(timeout, NonZeroUsize::new(bytes).unwrap()).unwrap();
    let request = ExecutionRequest::new(Path::new(target), &args, limits).unwrap();
    admission::execute(
        Path::new(env!("CARGO_BIN_EXE_asl-memlock-exec")),
        &request,
        policy,
    )
}

fn policy(bytes: u64, authorize: bool) -> ResourcePolicy {
    let budget = ResourceBudget::new(Finite(bytes)).unwrap();
    ResourcePolicy::new(budget, authorize.then_some(budget))
}

#[test]
fn executes_with_verified_limits_and_preserves_native_exit_status() {
    let original = admission::observe().unwrap();
    let budget = ResourceBudget::new(original.soft())
        .unwrap_or_else(|_| ResourceBudget::new(Finite(1)).unwrap());
    if original.hard() == Finite(0) {
        assert!(matches!(
            ResourcePolicy::new(budget, None).admit(original),
            Err(ResourceError::HardLimitInsufficient)
        ));
        return;
    }
    let policy = ResourcePolicy::new(budget, Some(budget));
    let run = |target| execute(target, &[], policy, Duration::from_secs(2), 1024);
    assert_eq!(run("/usr/bin/false").unwrap().output.status.code(), Some(1));
    assert!(
        matches!(run("/asl/nonexistent"), Err(ExecutionError::TargetExec(e)) if e.kind() == std::io::ErrorKind::NotFound)
    );
    assert_eq!(admission::observe().unwrap(), original);
}

#[test]
fn child_adjustment_fixture() {
    if std::env::var_os("ASL_TEST_CHILD_RLIMIT").is_none() {
        return;
    }
    let original = admission::observe().unwrap();
    assert_eq!(original.soft(), Finite(0));
    let run = |authorize| {
        execute(
            "/usr/bin/cat",
            &["/proc/self/limits"],
            policy(1, authorize),
            Duration::from_secs(2),
            4096,
        )
    };
    assert!(matches!(
        run(false),
        Err(ExecutionError::Preflight(
            ResourceError::AdjustmentUnauthorized
        ))
    ));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let result = run(true).unwrap();
                assert_eq!(result.admission.raise_to(), Some(Finite(1)));
                assert_eq!(result.verified.soft(), Finite(1));
                assert_eq!(result.verified.hard(), original.hard());
                assert!(result.output.status.success());
                let text = std::str::from_utf8(&result.output.stdout).unwrap();
                let limits = text
                    .lines()
                    .find_map(|line| line.strip_prefix("Max locked memory"))
                    .unwrap();
                let mut fields = limits.split_whitespace();
                assert_eq!(fields.next(), Some("1"));
                let hard = match original.hard() {
                    Finite(bytes) => bytes.to_string(),
                    Unlimited => "unlimited".into(),
                };
                assert_eq!(fields.next(), Some(hard.as_str()));
            });
        }
    });
    assert_eq!(admission::observe().unwrap(), original);
}

#[test]
fn adjusts_real_os_allowance_in_disposable_process() {
    let original = admission::observe().unwrap();
    if original.hard() == Finite(0) {
        return;
    }
    let result = Command::new("/usr/bin/prlimit")
        .arg("--memlock=0:")
        .arg("--")
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "child_adjustment_fixture"])
        .env("ASL_TEST_CHILD_RLIMIT", "1")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert_eq!(admission::observe().unwrap(), original);
}

#[test]
fn rejects_above_hard_ceiling_before_launch() {
    let original = admission::observe().unwrap();
    if let Finite(_) = original.hard() {
        let budget = ResourceBudget::new(Unlimited).unwrap();
        let policy = ResourcePolicy::new(budget, Some(budget));
        assert!(matches!(
            execute("/asl/nonexistent", &[], policy, Duration::from_secs(1), 256),
            Err(ExecutionError::Preflight(
                ResourceError::HardLimitInsufficient
            ))
        ));
    }
}

#[test]
fn stops_and_reaps_on_deadline_and_output_overflow() {
    let original = admission::observe().unwrap();
    if original.hard() == Finite(0) {
        return;
    }
    let policy = policy(1, true);
    let start = std::time::Instant::now();
    let result = execute(
        "/usr/bin/sleep",
        &["10"],
        policy,
        Duration::from_millis(60),
        1024,
    );
    assert!(matches!(
        result,
        Err(ExecutionError::Transport(
            TransportFailure::DeadlineExceeded
        ))
    ));
    assert!(start.elapsed() < Duration::from_secs(5));
    let result = execute("/usr/bin/yes", &[], policy, Duration::from_secs(2), 256);
    assert!(matches!(
        result,
        Err(ExecutionError::Transport(
            TransportFailure::OutputLimitExceeded
        ))
    ));
    assert_eq!(admission::observe().unwrap(), original);
}
