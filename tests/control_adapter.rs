use std::io::Write;
use std::process::{Command, Output, Stdio};

fn call(args: &[&str], bytes: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_asl-control"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(bytes);
    child.wait_with_output().unwrap()
}

fn failure(output: Output, status: i32) {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(output.stderr.starts_with(b"asl: "));
    assert!(output.stderr.len() <= 64);
}

#[test]
fn invalid_command_shapes_have_no_result() {
    for args in [
        &[][..],
        &["exec", "/usr/bin/true"][..],
        &["authority", "observe", "extra"][..],
        &["artifact", "inspect", "/etc/passwd"][..],
        &["condition", "evaluate"][..],
        &["condition", "evaluate", "", "", "extra"][..],
        &["selector", "compare"][..],
        &["probe", "99"][..],
    ] {
        failure(call(args, b""), 64);
    }
}

#[cfg(not(feature = "native-shirudo"))]
#[test]
fn default_backend_is_unavailable_for_all_four_tools() {
    for args in [
        &["authority", "observe"][..],
        &["artifact", "inspect"][..],
        &["condition", "evaluate", ""][..],
        &["selector", "compare", "--"][..],
    ] {
        failure(call(args, b""), 69);
    }
    let probe = call(&["probe", "1"], b"");
    assert_eq!(probe.status.code(), Some(69));
    assert!(probe.stdout.is_empty() && probe.stderr.is_empty());
}

#[cfg(feature = "native-shirudo")]
fn success(output: Output, command: &str, field: &str) {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    assert!(output.stdout.len() <= 512);
    let output = String::from_utf8(output.stdout).unwrap();
    assert!(output.starts_with(&format!("{{\"schema\":1,\"command\":\"{command}\",")));
    assert!(output.contains(field), "{output}");
    assert_eq!(output.lines().count(), 1);
    assert!(output.ends_with("}\n"));
}

#[cfg(feature = "native-shirudo")]
#[test]
fn authority_and_binary_snapshot_are_read_only_results() {
    success(
        call(&["authority", "observe"], b""),
        "authority observe",
        "\"hard_bytes\":",
    );
    let java = include_bytes!("../docs/pass-03/qualification/structural-java.upatch");
    let bpf = include_bytes!("../docs/pass-05/qualification/bpf-load.upatch");
    success(
        call(&["artifact", "inspect"], java),
        "artifact inspect",
        "\"backend\":\"java\"",
    );
    success(
        call(&["artifact", "inspect"], bpf),
        "artifact inspect",
        "\"xdp_class_mask\":",
    );
    for bytes in [
        b"".as_slice(),
        b"bad\0input",
        &vec![0; 1_048_576],
        &vec![0; 1_048_577],
    ] {
        failure(call(&["artifact", "inspect"], bytes), 65);
    }
}

#[cfg(feature = "native-shirudo")]
#[test]
fn condition_preserves_input_bytes_and_missing_fact() {
    let max = "x".repeat(255);
    for (args, outcome) in [
        (&["x"][..], "missing_release"),
        (&["x", ""][..], "not_matched"),
        (&["", ""][..], "matched"),
        (&["a b;\n$()", "a b;\n$()"][..], "matched"),
        (&[max.as_str(), max.as_str()][..], "matched"),
    ] {
        let mut command = vec!["condition", "evaluate"];
        command.extend(args);
        success(
            call(&command, b""),
            "condition evaluate",
            &format!("\"outcome\":\"{outcome}\""),
        );
    }
    failure(call(&["condition", "evaluate", &"x".repeat(256)], b""), 64);
    assert!(
        Command::new(env!("CARGO_BIN_EXE_asl-control"))
            .arg("x\0y")
            .spawn()
            .is_err()
    );
}

#[cfg(feature = "native-shirudo")]
#[test]
fn selector_framing_preserves_absence_empty_value_and_relationship() {
    let max = "x".repeat(255);
    for (args, relationship) in [
        (&["--"][..], "not_proven_disjoint"),
        (
            &["--arch", &max, "--", "--arch", &max][..],
            "not_proven_disjoint",
        ),
        (&["--arch", "x", "--", "--arch", "y"][..], "proven_disjoint"),
        (&["--arch", "", "--", "--arch", "y"][..], "proven_disjoint"),
        (
            &[
                "--label", "zone", "a", "--label", "zone", "b", "--", "--label", "zone", "b",
            ][..],
            "not_proven_disjoint",
        ),
        (
            &["--label", "a b", "a;$(x)", "--", "--label", "a b", "a;$(x)"][..],
            "not_proven_disjoint",
        ),
    ] {
        let mut command = vec!["selector", "compare"];
        command.extend(args);
        success(
            call(&command, b""),
            "selector compare",
            &format!("\"relationship\":\"{relationship}\""),
        );
    }
    for args in [
        &["selector", "compare", "--arch", "--"][..],
        &["selector", "compare", "--", "--label", "key"][..],
        &["selector", "compare", "--", "--"][..],
    ] {
        failure(call(args, b""), 64);
    }
    failure(
        call(&["selector", "compare", "--arch", "x\ny", "--"], b""),
        65,
    );
    failure(
        call(
            &["selector", "compare", "--arch", &"x".repeat(256), "--"],
            b"",
        ),
        65,
    );
    failure(
        call(
            &["selector", "compare", "--arch", &"x".repeat(65_536), "--"],
            b"",
        ),
        64,
    );
    let mut args = vec!["selector", "compare", "--"];
    args.extend(std::iter::repeat_n("x", 1024));
    failure(call(&args, b""), 64);
}
