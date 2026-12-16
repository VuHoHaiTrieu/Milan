use super::{ModelMode, Notice, ProviderError, local_model};
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Action {
    SetText,
    Invoke,
    Finish,
    Stop,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Observation {
    ScratchpadBlank,
    ScratchpadTextVerifiedWithApply,
    NotepadBlank,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Trace {
    provider: &'static str,
    model: Option<&'static str>,
    choices: Vec<Action>,
}

pub(crate) struct Planner {
    model: Option<Arc<local_model::Model>>,
    pub(crate) trace: Trace,
}

impl Planner {
    pub(crate) fn new(mode: Option<ModelMode>, stopped: &AtomicBool, deadline: Instant) -> Self {
        let mut planner = Self {
            model: None,
            trace: Trace {
                provider: "rules",
                model: None,
                choices: Vec::new(),
            },
        };
        if let Some(mode) = mode {
            match local_model::start(mode, &|| stopped.load(Ordering::Acquire), deadline) {
                Ok(model) => {
                    planner.trace.provider = "qwen";
                    planner.trace.model = Some(model.name());
                    planner.model = Some(Arc::new(model));
                }
                Err(Notice::Stopped) => {}
                Err(_) => planner.trace.provider = "fallback",
            }
        }
        planner
    }

    pub(crate) fn choose(
        &mut self,
        observation: Observation,
        stopped: &AtomicBool,
        deadline: Instant,
    ) -> Result<Action, &'static str> {
        if self.trace.choices.len() >= 2 {
            return Err("step_limit");
        }
        if stopped.load(Ordering::Acquire) {
            return Err("stopped");
        }
        let (default, offered): (_, &'static [Action]) = match observation {
            Observation::ScratchpadBlank | Observation::NotepadBlank => {
                (Action::SetText, &[Action::SetText, Action::Stop][..])
            }
            Observation::ScratchpadTextVerifiedWithApply => (
                Action::Invoke,
                &[Action::Invoke, Action::Finish, Action::Stop][..],
            ),
        };
        let action = if let Some(model) = &self.model {
            choose_bounded(model, observation, offered, stopped, deadline)?
        } else {
            default
        };
        self.trace.choices.push(action);
        if action == Action::Stop || stopped.load(Ordering::Acquire) {
            return Err("stopped");
        }
        if Instant::now() >= deadline {
            return Err("timed_out");
        }
        Ok(action)
    }
}

fn choose_bounded(
    model: &Arc<local_model::Model>,
    observation: Observation,
    offered: &'static [Action],
    stopped: &AtomicBool,
    deadline: Instant,
) -> Result<Action, &'static str> {
    let limit = deadline.min(Instant::now() + Duration::from_secs(14));
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker_model = Arc::clone(model);
    // WinHTTP's response timeout does not by itself provide a wall-clock cancellation deadline.
    thread::Builder::new()
        .name("milan-ai-native-decision".into())
        .spawn(move || {
            let decision = worker_model.choose_control(observation, offered, limit);
            let _ = sender.send(decision);
        })
        .map_err(|_| "model_choice_unavailable")?;

    loop {
        if stopped.load(Ordering::Acquire) {
            model.interrupt_control();
            return Err("stopped");
        }
        let left = limit.saturating_duration_since(Instant::now());
        if left.is_zero() {
            model.interrupt_control();
            return Err("model_choice_timed_out");
        }
        match receiver.recv_timeout(left.min(Duration::from_millis(75))) {
            Ok(Ok(action)) => return Ok(action),
            Ok(Err(ProviderError::Invalid)) => return Err("model_choice_invalid"),
            Ok(Err(ProviderError::Unavailable)) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("model_choice_unavailable");
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}
