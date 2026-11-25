use super::*;

#[tokio::test(flavor = "current_thread")]
async fn capture_drains_and_keeps_only_the_cap() {
    let input = vec![b'a'; PIPE_LIMIT + 81];
    let (bytes, overflow) = capture(input.as_slice()).await.unwrap();
    assert_eq!(bytes.len(), PIPE_LIMIT);
    assert!(overflow);
}

#[tokio::test(flavor = "current_thread")]
async fn retained_pipe_is_bounded_and_reader_is_joined() {
    let (readable, writable) = tokio::io::duplex(32);
    let reader = tokio::spawn(capture(readable));
    assert_eq!(
        finish(reader).await.unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    drop(writable);
}

#[tokio::test(flavor = "current_thread")]
async fn validator_rejects_wrong_command_and_bad_framing() {
    let job = r#"["authority","observe"]"#;
    let good = b"{\"schema\":1,\"command\":\"authority observe\"}\n";
    assert!(valid_record(good, job).await.unwrap());
    assert!(
        !valid_record(good, r#"["digest","normalize"]"#)
            .await
            .unwrap()
    );
    assert!(!valid_record(b"{broken}\n", job).await.unwrap());
    assert!(!valid_record(b"{}\n{}\n", job).await.unwrap());
}

#[tokio::test(flavor = "current_thread")]
async fn timed_out_direct_child_is_reaped() {
    let mut child = Command::new("/usr/bin/sleep").arg("20").spawn().unwrap();
    let (status, expired) = wait(&mut child, Duration::from_millis(1)).await;
    assert!(expired);
    assert!(status.is_some_and(|status| !status.success()));
    assert!(child.id().is_none());
}
