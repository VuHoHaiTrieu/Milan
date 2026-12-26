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
        self.check()?;
        if actions.is_empty() {
            return Err("no_available_action");
        }
        let deadline = self.deadline.min(Instant::now() + Duration::from_secs(12));
        let chosen = choose(observation, actions.len(), deadline);
        self.check()?;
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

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
}
