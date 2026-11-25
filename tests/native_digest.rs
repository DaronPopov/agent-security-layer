#![cfg(feature = "native-shirudo")]

use std::process::Command;

use agent_security_layer::digest::{DigestError, normalize_sha256_digest};

#[test]
fn normalizes_only_exact_digest_references() {
    let input = format!("sha256:{}", "aBcDeF0123456789".repeat(4));
    let expected = input.to_ascii_lowercase();
    assert_eq!(
        normalize_sha256_digest(input.as_bytes()),
        Ok(expected.clone())
    );
    assert_eq!(normalize_sha256_digest(expected.as_bytes()), Ok(expected));
    for invalid in [
        String::new(),
        input[..70].into(),
        format!("{input}0"),
        input.replacen("sha256:", "SHA256:", 1),
        input.replacen('B', "\0", 1),
        input.replacen('B', "G", 1),
        input.replacen("aB", "é", 1),
    ] {
        assert_eq!(
            normalize_sha256_digest(invalid.as_bytes()),
            Err(DigestError::Malformed)
        );
    }
}

#[test]
fn direct_adapter_uses_the_same_digest_contract() {
    let input = format!("sha256:{}", "ABCDEF01".repeat(8));
    let adapter = |input: &str| {
        Command::new(env!("CARGO_BIN_EXE_asl-control"))
            .args(["digest", "normalize", input])
            .output()
            .unwrap()
    };
    let out = adapter(&input);
    let expected = normalize_sha256_digest(input.as_bytes()).unwrap();
    assert!(out.status.success() && out.stderr.is_empty());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("{{\"schema\":1,\"command\":\"digest normalize\",\"digest\":\"{expected}\"}}\n")
    );
    let out = adapter("' ; $()");
    assert_eq!(out.status.code(), Some(65));
    assert!(out.stdout.is_empty());
}
