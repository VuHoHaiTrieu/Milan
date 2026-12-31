//! Shared decision boundary for local goal execution. Adapters own targets,
//! observations, permissions and postconditions. A model can select an offered
//! action by index; it cannot construct a target or an action payload.
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub(super) struct Runtime<'a> {
    pub deadline: Instant,
    pub cancelled: &'a dyn Fn() -> bool,
}

impl Runtime<'_> {
    pub fn select_tool<T: Copy>(
        &self,
        actions: &[T],
        observation: Value,
        describe: impl Fn(&T) -> Value,
        choose: impl FnOnce(Value, usize, Instant) -> Result<usize, &'static str>,
    ) -> Result<T, &'static str> {
        self.select_tool_with_limit(
            actions,
            observation,
            describe,
            Duration::from_secs(12),
            choose,
        )
    }

    pub fn select_tool_with_limit<T: Copy>(
        &self,
        actions: &[T],
        mut observation: Value,
        describe: impl Fn(&T) -> Value,
        limit: Duration,
        choose: impl FnOnce(Value, usize, Instant) -> Result<usize, &'static str>,
    ) -> Result<T, &'static str> {
        let context = observation.as_object_mut().ok_or("invalid_observation")?;
        context.insert("menu".to_owned(), json!(menu(actions, describe)));
        self.select_with_limit(actions, observation, limit, choose)
    }

    pub fn reserve_for_verification(&self, verification: Duration) -> Runtime<'_> {
        Runtime {
            deadline: self.deadline - verification,
            cancelled: self.cancelled,
        }
    }

    pub fn check(&self) -> Result<(), &'static str> {
        if (self.cancelled)() {
            Err("stopped")
        } else if Instant::now() >= self.deadline {
            Err("timed_out")
        } else {
            Ok(())
        }
    }

    pub fn select<T: Copy>(
        &self,
        actions: &[T],
        observation: Value,
        choose: impl FnOnce(Value, usize, Instant) -> Result<usize, &'static str>,
    ) -> Result<T, &'static str> {
        self.select_with_limit(actions, observation, Duration::from_secs(12), choose)
    }

    fn select_with_limit<T: Copy>(
        &self,
        actions: &[T],
        observation: Value,
        limit: Duration,
        choose: impl FnOnce(Value, usize, Instant) -> Result<usize, &'static str>,
    ) -> Result<T, &'static str> {
        self.check()?;
        if actions.is_empty() {
            return Err("no_available_action");
        }
        let deadline = self
            .deadline
            .min(Instant::now() + limit.min(Duration::from_secs(21)));
        let chosen = choose(observation, actions.len(), deadline);
        self.check()?;
        if Instant::now() >= deadline {
            return Err("decision_timed_out");
        }
        chosen.and_then(|index| actions.get(index).copied().ok_or("invalid_choice"))
    }
}

pub(super) fn menu<T>(actions: &[T], describe: impl Fn(&T) -> Value) -> Vec<Value> {
    actions
        .iter()
        .enumerate()
        .map(|(index, action)| json!({"index": index, "tool": describe(action)}))
        .collect()
}

pub(super) enum TerminalOutcome {
    UseVerifiedEvidence,
    MarkIncomplete,
}

impl TerminalOutcome {
    pub fn describe(self, action: &str) -> Value {
        let outcome = match self {
            Self::UseVerifiedEvidence => "Return the verified result to the user",
            Self::MarkIncomplete => "Abandon the unfinished goal and report it incomplete",
        };
        json!({"action":action,"outcome":outcome})
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn planner_menu_distinguishes_evidence_from_an_unfinished_exit() {
        let finish = TerminalOutcome::UseVerifiedEvidence.describe("finish");
        let abandon = TerminalOutcome::MarkIncomplete.describe("abandon");
        assert_eq!(finish["action"], "finish");
        assert_eq!(abandon["action"], "abandon");
        assert_eq!(finish["outcome"], "Return the verified result to the user");
        assert_eq!(
            abandon["outcome"],
            "Abandon the unfinished goal and report it incomplete"
        );
    }

    #[test]
    fn stale_model_choices_cannot_leave_the_runtime() {
        let stopped = Cell::new(false);
        let runtime = Runtime {
            deadline: Instant::now() + Duration::from_secs(2),
            cancelled: &|| stopped.get(),
        };
        assert_eq!(
            runtime.select(&[1, 2], json!({}), |_, _, _| Ok(2)),
            Err("invalid_choice")
        );
        assert_eq!(
            runtime.select(&[1, 2], json!({}), |_, _, _| {
                stopped.set(true);
                Ok(1)
            }),
            Err("stopped")
        );
    }

    #[test]
    fn planner_timeout_leaves_time_for_readback_and_still_honors_stop() {
        let stopped = Cell::new(false);
        let runtime = Runtime {
            deadline: Instant::now() + Duration::from_secs(2),
            cancelled: &|| stopped.get(),
        };
        let planner = runtime.reserve_for_verification(Duration::from_secs(4));

        assert_eq!(
            planner.select(&[1], json!({}), |_, _, _| panic!("planner already expired")),
            Err("timed_out")
        );
        assert_eq!(runtime.check(), Ok(()));
        stopped.set(true);
        assert_eq!(planner.check(), Err("stopped"));
        assert_eq!(runtime.check(), Err("stopped"));
    }
}
