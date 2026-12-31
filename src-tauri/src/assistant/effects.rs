//! An offered effect carries data only. A trusted caller supplies the exact
//! scope after interactive approval. Neither type is deserializable.
use std::time::{Duration, Instant};

#[cfg(all(test, windows))]
mod task_scope;

pub(crate) struct Pending<P> {
    plan: P,
    expires: Instant,
}

pub(crate) struct Grant<P, S> {
    pending: Pending<P>,
    scope: S,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    NotApplied(&'static str),
    Unverified(&'static str),
}

impl Failure {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::NotApplied(code) | Self::Unverified(code) => code,
        }
    }
}

impl<P> Pending<P> {
    pub(crate) fn new(plan: P, ttl: Duration) -> Self {
        Self {
            plan,
            expires: Instant::now() + ttl,
        }
    }

    pub(crate) fn current(&self) -> bool {
        Instant::now() < self.expires
    }

    pub(crate) fn approve<S>(self, approved_scope: S) -> Grant<P, S> {
        Grant {
            pending: self,
            scope: approved_scope,
        }
    }
}

impl<P, S> Grant<P, S> {
    /// The adapter returns a receipt only after checking the real postcondition.
    /// If a write may have happened, the adapter must report Unverified on
    /// failure and must not automatically retry it.
    pub(crate) fn execute<T>(
        self,
        cancelled: impl Fn() -> bool,
        apply: impl FnOnce(P, S, &dyn Fn() -> Result<(), Failure>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let expires = self.pending.expires;
        let before_effect = || {
            if cancelled() {
                Err(Failure::NotApplied("stopped"))
            } else if Instant::now() >= expires {
                Err(Failure::NotApplied("approval_unavailable"))
            } else {
                Ok(())
            }
        };
        before_effect()?;
        apply(self.pending.plan, self.scope, &before_effect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cancelled_expired_and_stale_effects_fail_before_a_write() {
        let ttl = Duration::from_secs(10);
        assert!(Pending::new((), ttl).current());
        assert_eq!(
            Pending::new((), Duration::ZERO)
                .approve(())
                .execute(|| false, |_, _, _| -> Result<(), _> { panic!("expired") }),
            Err(Failure::NotApplied("approval_unavailable"))
        );
        let cancelled = Cell::new(false);
        assert_eq!(
            Pending::new((), ttl).approve(()).execute(
                || cancelled.get(),
                |_, _, check| {
                    cancelled.set(true);
                    check()?;
                    panic!("cancelled during revalidation");
                },
            ),
            Err::<(), _>(Failure::NotApplied("stopped"))
        );
        assert_eq!(
            Pending::new("expected", ttl).approve("approved").execute(
                || false,
                |expected, approved, check| {
                    check()?;
                    assert_eq!((expected, approved), ("expected", "approved"));
                    Err::<(), _>(Failure::NotApplied("target_changed"))
                },
            ),
            Err(Failure::NotApplied("target_changed"))
        );
    }

    #[test]
    fn unverified_effect_is_returned_without_retry() {
        let calls = Cell::new(0);
        let result = Pending::new((), Duration::from_secs(10))
            .approve(())
            .execute(
                || false,
                |_, _, check| {
                    check()?;
                    calls.set(calls.get() + 1);
                    Err::<(), _>(Failure::Unverified("readback_failed"))
                },
            );
        assert_eq!(result.unwrap_err().code(), "readback_failed");
        assert_eq!(calls.get(), 1);
    }
}
