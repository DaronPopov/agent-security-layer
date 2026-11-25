#![cfg(feature = "native-shirudo")]

use std::process::Command;

use agent_security_layer::guard::{GuardNameError, GuardNameMatch, compare_guard_name};

#[test]
fn guard_name_compares_bounded_supplied_bytes() {
    use GuardNameMatch::{Matched, NotMatched};
    for (name, expected, outcome) in [
        (b"".as_slice(), b"".as_slice(), Matched),
        (b"", b"x", NotMatched),
        (b"shirudo_tasks", b"shirudo_tasks", Matched),
        (b"shirudo_tasks", b"shirudo_tasks_", NotMatched),
        (b"shirudo_bpffs_s", b"shirudo_bpffs_sb", Matched),
        (b"shirudo_bpffs_s", b"shirudo_bpffs_separate", Matched),
        (&[255], &[255], Matched),
        (&[b'a'; 15], &[b'a'; 255], Matched),
    ] {
        assert_eq!(compare_guard_name(name, expected), Ok(outcome));
    }
    for (name, expected) in [
        (&[b'a'; 16][..], b"".as_slice()),
        (b"", &[b'a'; 256]),
        (b"x\0y", b"x"),
        (b"x", b"x\0y"),
    ] {
        assert_eq!(
            compare_guard_name(name, expected),
            Err(GuardNameError::InvalidInput)
        );
    }
}

#[test]
fn direct_adapter_preserves_verdict_and_input_status() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_asl-control"))
            .args(["guard", "compare-name"])
            .args(args)
            .output()
            .unwrap()
    };
    let result = run(&["shirudo_bpffs_s", "shirudo_bpffs_sb"]);
    assert!(result.status.success() && result.stderr.is_empty());
    assert_eq!(
        result.stdout,
        b"{\"schema\":1,\"command\":\"guard compare-name\",\"outcome\":\"matched\"}\n"
    );
    let result = run(&["abcdefghijklmnop", "abcdefghijklmnop"]);
    assert_eq!(result.status.code(), Some(65));
    assert!(result.stdout.is_empty() && !result.stderr.is_empty());
    assert_eq!(run(&["only_one"]).status.code(), Some(64));
}
