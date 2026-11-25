#![cfg(feature = "native-shirudo")]
#![forbid(unsafe_code)]

use agent_security_layer::selector::{
    Requirement, Selector, SelectorConstraints, SelectorError, SelectorRelationship::*,
};

fn selector(constraints: SelectorConstraints<'_>) -> Selector {
    Selector::new(constraints).unwrap()
}

fn architecture(values: &[&str]) -> Selector {
    selector(SelectorConstraints {
        architectures: Some(values),
        ..Default::default()
    })
}

#[test]
fn wildcard_symmetry_and_equivalent_alternatives() {
    let any = selector(SelectorConstraints::default());
    let x86 = architecture(&["x86_64"]);
    let arm = architecture(&["aarch64"]);
    let multi = architecture(&["aarch64", "x86_64", "x86_64"]);
    let reordered = architecture(&["x86_64", "aarch64"]);
    for (a, b, expected) in [
        (&any, &any, NotProvenDisjoint),
        (&any, &x86, NotProvenDisjoint),
        (&x86, &x86, NotProvenDisjoint),
        (&x86, &arm, ProvenDisjoint),
        (&multi, &x86, NotProvenDisjoint),
        (&multi, &reordered, NotProvenDisjoint),
    ] {
        assert_eq!(a.compare(b), Ok(expected));
        assert_eq!(b.compare(a), Ok(expected));
    }
}

#[test]
fn kernel_prefix_and_build_id_are_distinct_categories() {
    let constraints = |prefix, id| {
        selector(SelectorConstraints {
            kernel_release_prefixes: Some(&[prefix]),
            kernel_build_ids: Some(&[id]),
            ..Default::default()
        })
    };
    let base = constraints("6.1", "aa");
    for (prefix, id, expected) in [
        ("6.1", "aa", NotProvenDisjoint),
        ("6.1.3", "aa", NotProvenDisjoint),
        ("6.1-custom", "aa", NotProvenDisjoint),
        ("6.10", "aa", ProvenDisjoint),
        ("6.1+custom", "aa", ProvenDisjoint),
        ("6.1", "bb", ProvenDisjoint),
        ("", "aa", NotProvenDisjoint),
    ] {
        assert_eq!(base.compare(&constraints(prefix, id)), Ok(expected));
    }
}

#[test]
fn map_keys_conjoin_but_namespaces_stay_independent() {
    let y = Requirement {
        key: "CONFIG_X",
        alternatives: &["y"],
    };
    let n = Requirement {
        key: "CONFIG_X",
        alternatives: &["n"],
    };
    let left = selector(SelectorConstraints {
        kernel_config: Some(&[y]),
        architectures: Some(&["x86_64", "aarch64"]),
        ..Default::default()
    });
    let other_namespace = selector(SelectorConstraints {
        labels: Some(&[Requirement {
            key: n.key,
            alternatives: n.alternatives,
        }]),
        architectures: Some(&["aarch64"]),
        ..Default::default()
    });
    let conflict = selector(SelectorConstraints {
        kernel_config: Some(&[n]),
        architectures: Some(&["aarch64"]),
        ..Default::default()
    });
    assert_eq!(left.compare(&other_namespace), Ok(NotProvenDisjoint));
    assert_eq!(left.compare(&conflict), Ok(ProvenDisjoint));
    let same_label_key = selector(SelectorConstraints {
        labels: Some(&[Requirement {
            key: "CONFIG_X",
            alternatives: &["y"],
        }]),
        ..Default::default()
    });
    assert_eq!(same_label_key.compare(&other_namespace), Ok(ProvenDisjoint));
}

#[test]
fn invalid_construction_is_separate_from_non_disjointness() {
    for (values, error) in [
        (&[][..], SelectorError::EmptyConstraint),
        (&["x"; 17][..], SelectorError::LimitExceeded),
        (&["nul\0"][..], SelectorError::InvalidText),
        (&["line\n"][..], SelectorError::InvalidText),
    ] {
        assert_eq!(
            Selector::new(SelectorConstraints {
                architectures: Some(values),
                ..Default::default()
            })
            .err(),
            Some(error)
        );
    }
    let entries = [
        Requirement {
            key: "k",
            alternatives: &["x"],
        },
        Requirement {
            key: "k",
            alternatives: &["y"],
        },
    ];
    assert_eq!(
        Selector::new(SelectorConstraints {
            labels: Some(&entries),
            ..Default::default()
        })
        .err(),
        Some(SelectorError::DuplicateKey)
    );
    assert_eq!(
        architecture(&["x"]).compare(&architecture(&["x"])),
        Ok(NotProvenDisjoint)
    );
}

#[test]
fn maximum_selectors_are_owned_and_order_independent() {
    let make = |reverse: bool| {
        let value = "x".repeat(255);
        let values = [value.as_str(); 16];
        let keys: Vec<_> = (0..64)
            .map(|i| format!("{:0255}", if reverse { 63 - i } else { i }))
            .collect();
        let entries: Vec<_> = keys
            .iter()
            .map(|key| Requirement {
                key,
                alternatives: &values,
            })
            .collect();
        assert_eq!(
            Selector::new(SelectorConstraints {
                labels: Some(&[Requirement {
                    key: "empty",
                    alternatives: &[]
                }]),
                ..Default::default()
            })
            .err(),
            Some(SelectorError::EmptyConstraint)
        );
        selector(SelectorConstraints {
            architectures: Some(&values),
            kernel_build_ids: Some(&values),
            kernel_release_prefixes: Some(&values),
            kernel_config: Some(&entries),
            labels: Some(&entries),
        })
    };
    let a = make(false);
    let b = make(true);
    std::thread::scope(|scope| {
        for (left, right) in [(&a, &b), (&b, &a)] {
            scope.spawn(move || {
                for _ in 0..3 {
                    assert_eq!(left.compare(right), Ok(NotProvenDisjoint));
                }
            });
        }
    });
}
