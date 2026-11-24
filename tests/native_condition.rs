#![cfg(feature = "native-shirudo")]
#![forbid(unsafe_code)]

use std::ffi::{CStr, CString};

use agent_security_layer::condition::{
    ReleasePrefixError, ReleasePrefixOutcome, evaluate_kernel_release_prefix,
};

#[test]
fn matches_the_native_delimiter_and_byte_rules() {
    use ReleasePrefixOutcome::{Matched, NotMatched};

    for (prefix, release, expected) in [
        (c"6.1", c"6.1", Matched),
        (c"6.1", c"6.1.0", Matched),
        (c"6.1", c"6.1-custom", Matched),
        (c"6.1", c"6.10", NotMatched),
        (c"6.1", c"6.1+custom", NotMatched),
        (c"6.1", c"6.1_custom", NotMatched),
        (c"6.1", c"06.1", NotMatched),
        (c"abc", c"ABC", NotMatched),
        (c"\xff", c"\xff-more", Matched),
        (c"99999999999999999999", c"99999999999999999999", Matched),
    ] {
        assert_eq!(
            evaluate_kernel_release_prefix(prefix, Some(release)),
            Ok(expected)
        );
    }
}

#[test]
fn empty_operands_and_missing_fact_are_distinct() {
    use ReleasePrefixOutcome::{Matched, MissingRelease, NotMatched};

    assert_eq!(evaluate_kernel_release_prefix(c"", Some(c"")), Ok(Matched));
    assert_eq!(
        evaluate_kernel_release_prefix(c"6.1", Some(c"")),
        Ok(NotMatched)
    );
    assert_eq!(
        evaluate_kernel_release_prefix(c"", None),
        Ok(MissingRelease)
    );
    assert_eq!(
        evaluate_kernel_release_prefix(c"6.1", None),
        Ok(MissingRelease)
    );
    let mut malformed = *b"6.1x\0";
    malformed[1] = 0;
    assert!(CStr::from_bytes_with_nul(&malformed).is_err());
    assert!(CStr::from_bytes_with_nul(b"6.1").is_err());
}

#[test]
fn bounds_apply_to_both_operands_and_when_release_is_missing() {
    let max = CString::new(vec![b'x'; 255]).unwrap();
    let too_long = CString::new(vec![b'x'; 256]).unwrap();

    assert_eq!(
        evaluate_kernel_release_prefix(&max, Some(&max)),
        Ok(ReleasePrefixOutcome::Matched)
    );
    for (prefix, release) in [
        (too_long.as_c_str(), None),
        (c"6.1", Some(too_long.as_c_str())),
    ] {
        assert_eq!(
            evaluate_kernel_release_prefix(prefix, release),
            Err(ReleasePrefixError::LimitExceeded)
        );
    }
}

#[test]
fn independent_calls_preserve_results_after_errors() {
    std::thread::scope(|scope| {
        for release in [c"6.1", c"6.10", c"6.1-custom", c"6.1-other"] {
            scope.spawn(move || {
                let too_long = CString::new(vec![b'x'; 256]).unwrap();
                let expected = if release == c"6.10" {
                    ReleasePrefixOutcome::NotMatched
                } else {
                    ReleasePrefixOutcome::Matched
                };
                for _ in 0..128 {
                    assert_eq!(
                        evaluate_kernel_release_prefix(&too_long, None),
                        Err(ReleasePrefixError::LimitExceeded)
                    );
                    assert_eq!(
                        evaluate_kernel_release_prefix(c"6.1", Some(release)),
                        Ok(expected)
                    );
                }
            });
        }
    });
}
