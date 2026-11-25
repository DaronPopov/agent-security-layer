//! Immutable locked-memory policy. Amounts are bytes of OS allowance.

use std::io;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ResourceLimit {
    Finite(u64),
    Unlimited,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceBudget(ResourceLimit);

impl ResourceBudget {
    pub fn new(limit: ResourceLimit) -> Result<Self, ResourceError> {
        match limit {
            ResourceLimit::Finite(0) => Err(ResourceError::ZeroBudget),
            ResourceLimit::Finite(u64::MAX) => Err(ResourceError::ReservedFiniteValue),
            _ => Ok(Self(limit)),
        }
    }

    pub const fn limit(self) -> ResourceLimit {
        self.0
    }
}

pub const MEMLOCK_REQUIRED: bool = true;
/// No workload-independent numeric requirement has been qualified.
pub const MEMLOCK_BUDGET_BYTES: Option<u64> = None;
pub const MEMLOCK_AUTO_CONFIGURE: bool = false;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailurePolicy {
    Reject,
}

pub const MEMLOCK_FAILURE_POLICY: FailurePolicy = FailurePolicy::Reject;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourcePolicy {
    budget: ResourceBudget,
    adjustment_ceiling: Option<ResourceBudget>,
}

impl ResourcePolicy {
    /// Trusted operator configuration. A ceiling explicitly authorizes raising
    /// the child soft limit up to that amount, subject to the OS hard limit.
    pub const fn new(budget: ResourceBudget, adjustment_ceiling: Option<ResourceBudget>) -> Self {
        Self {
            budget,
            adjustment_ceiling,
        }
    }

    pub fn from_operator(
        budget: Option<ResourceBudget>,
        adjustment_ceiling: Option<ResourceBudget>,
    ) -> Result<Self, ResourceError> {
        let budget = match (budget, MEMLOCK_BUDGET_BYTES) {
            (Some(budget), _) => budget,
            (None, Some(bytes)) => ResourceBudget::new(ResourceLimit::Finite(bytes))?,
            (None, None) => return Err(ResourceError::UnqualifiedBudget),
        };
        Ok(Self::new(budget, adjustment_ceiling))
    }

    pub const fn budget(self) -> ResourceBudget {
        self.budget
    }

    pub fn admit(self, observed: ResourceObservation) -> Result<Admission, ResourceError> {
        let raise_to = match evaluate(self.budget, Some(observed)) {
            ResourceDecision::AlreadySatisfied => None,
            ResourceDecision::AdjustmentPermitted => {
                let requested = self.budget.limit();
                if !self
                    .adjustment_ceiling
                    .is_some_and(|ceiling| requested <= ceiling.limit())
                {
                    return Err(ResourceError::AdjustmentUnauthorized);
                }
                Some(requested)
            }
            ResourceDecision::HardLimitInsufficient => {
                return Err(ResourceError::HardLimitInsufficient);
            }
            ResourceDecision::ObservationUnavailable => {
                return Err(ResourceError::ObservationUnavailable);
            }
        };
        Ok(Admission { observed, raise_to })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceObservation {
    soft: ResourceLimit,
    hard: ResourceLimit,
}

impl ResourceObservation {
    pub fn new(soft: ResourceLimit, hard: ResourceLimit) -> Result<Self, ResourceError> {
        if [soft, hard].contains(&ResourceLimit::Finite(u64::MAX)) {
            return Err(ResourceError::ReservedFiniteValue);
        }
        if soft > hard {
            return Err(ResourceError::InconsistentObservation);
        }
        Ok(Self { soft, hard })
    }

    pub const fn soft(self) -> ResourceLimit {
        self.soft
    }

    pub const fn hard(self) -> ResourceLimit {
        self.hard
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceDecision {
    AlreadySatisfied,
    AdjustmentPermitted,
    HardLimitInsufficient,
    ObservationUnavailable,
}

pub fn evaluate(budget: ResourceBudget, observed: Option<ResourceObservation>) -> ResourceDecision {
    let Some(observed) = observed else {
        return ResourceDecision::ObservationUnavailable;
    };
    let requested = budget.limit();
    if requested <= observed.soft() {
        ResourceDecision::AlreadySatisfied
    } else if requested <= observed.hard() {
        ResourceDecision::AdjustmentPermitted
    } else {
        ResourceDecision::HardLimitInsufficient
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Admission {
    observed: ResourceObservation,
    raise_to: Option<ResourceLimit>,
}

impl Admission {
    pub const fn observed(self) -> ResourceObservation {
        self.observed
    }

    pub const fn raise_to(self) -> Option<ResourceLimit> {
        self.raise_to
    }
}

#[derive(Debug)]
pub enum ResourceError {
    ZeroBudget,
    ReservedFiniteValue,
    UnqualifiedBudget,
    InconsistentObservation,
    ObservationUnavailable,
    Observation(io::Error),
    HardLimitInsufficient,
    AdjustmentUnauthorized,
}
