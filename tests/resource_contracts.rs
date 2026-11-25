use agent_security_layer::resource::{
    ResourceBudget, ResourceDecision, ResourceError, ResourceLimit, ResourceObservation,
    ResourcePolicy, evaluate,
};

use ResourceDecision::*;
use ResourceLimit::*;

fn budget(limit: ResourceLimit) -> ResourceBudget {
    ResourceBudget::new(limit).unwrap()
}

#[test]
fn validates_budgets_and_observations() {
    assert!(matches!(
        ResourceBudget::new(Finite(0)),
        Err(ResourceError::ZeroBudget)
    ));
    assert!(matches!(
        ResourceBudget::new(Finite(u64::MAX)),
        Err(ResourceError::ReservedFiniteValue)
    ));
    assert_eq!(budget(Finite(u64::MAX - 1)).limit(), Finite(u64::MAX - 1));
    assert_eq!(budget(Unlimited).limit(), Unlimited);
    assert_eq!(
        ResourceObservation::new(Finite(0), Finite(0))
            .unwrap()
            .soft(),
        Finite(0)
    );
    assert!(matches!(
        ResourceObservation::new(Unlimited, Finite(1)),
        Err(ResourceError::InconsistentObservation)
    ));
    assert!(matches!(
        ResourceObservation::new(Finite(2), Finite(1)),
        Err(ResourceError::InconsistentObservation)
    ));
    assert!(matches!(
        ResourceObservation::new(Finite(0), Finite(u64::MAX)),
        Err(ResourceError::ReservedFiniteValue)
    ));
}

#[test]
fn evaluates_finite_and_unlimited_boundaries() {
    for (soft, hard, requested, decision) in [
        (Finite(0), Finite(0), Finite(1), HardLimitInsufficient),
        (Finite(1), Finite(2), Finite(1), AlreadySatisfied),
        (Finite(1), Finite(2), Finite(2), AdjustmentPermitted),
        (Finite(1), Finite(2), Finite(3), HardLimitInsufficient),
        (
            Finite(1),
            Finite(u64::MAX - 1),
            Unlimited,
            HardLimitInsufficient,
        ),
        (
            Finite(1),
            Unlimited,
            Finite(u64::MAX - 1),
            AdjustmentPermitted,
        ),
        (Finite(1), Unlimited, Unlimited, AdjustmentPermitted),
        (Unlimited, Unlimited, Unlimited, AlreadySatisfied),
    ] {
        let observed = ResourceObservation::new(soft, hard).unwrap();
        assert_eq!(evaluate(budget(requested), Some(observed)), decision);
    }
    assert_eq!(evaluate(budget(Unlimited), None), ObservationUnavailable);
}

#[test]
fn policy_separates_authorization_from_ceiling_and_never_lowers_soft_limit() {
    let requested = budget(Finite(2));
    let limits = ResourceObservation::new(Finite(1), Finite(2)).unwrap();
    assert!(matches!(
        ResourcePolicy::from_operator(None, Some(requested)),
        Err(ResourceError::UnqualifiedBudget)
    ));
    for ceiling in [None, Some(budget(Finite(1)))] {
        let policy = ResourcePolicy::from_operator(Some(requested), ceiling).unwrap();
        assert_eq!(policy.budget(), requested);
        assert!(matches!(
            policy.admit(limits),
            Err(ResourceError::AdjustmentUnauthorized)
        ));
    }
    let policy = ResourcePolicy::new(requested, Some(requested));
    assert_eq!(policy.admit(limits).unwrap().raise_to(), Some(Finite(2)));
    let already = ResourceObservation::new(Finite(3), Finite(4)).unwrap();
    assert_eq!(policy.admit(already).unwrap().raise_to(), None);
    let too_low = ResourceObservation::new(Finite(1), Finite(1)).unwrap();
    assert!(matches!(
        policy.admit(too_low),
        Err(ResourceError::HardLimitInsufficient)
    ));
}

#[test]
fn concurrent_policy_evaluations_are_independent() {
    let requested = budget(Finite(100));
    let policy = ResourcePolicy::new(requested, Some(requested));
    std::thread::scope(|scope| {
        for soft in [50, 100, 150, 200] {
            scope.spawn(move || {
                let observed = ResourceObservation::new(Finite(soft), Finite(200)).unwrap();
                for _ in 0..1000 {
                    assert_eq!(
                        policy.admit(observed).unwrap().raise_to(),
                        (soft < 100).then_some(Finite(100))
                    );
                }
            });
        }
    });
}
