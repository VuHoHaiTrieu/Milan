use serde_json::{Value, json};

use super::ScopedLabel;
use crate::assistant::tasks::valid_scratchpad_text;

#[cfg(test)]
pub(super) mod evaluation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Destination {
    Scratchpad,
    Notepad,
}

impl Destination {
    pub(super) fn action(self) -> &'static str {
        match self {
            Self::Scratchpad => "prepareScratchpad",
            Self::Notepad => "prepareEditorDraft",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    Observation(usize),
    Collected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Collect(usize),
    Remove(usize),
    Prepare {
        destination: Destination,
        input: Input,
    },
}

#[derive(Default)]
pub(super) struct WorkingText {
    labels: Vec<ScopedLabel>,
}

impl WorkingText {
    pub(super) fn prune(&mut self, observations: &[ScopedLabel]) -> bool {
        let before = self.labels.len();
        self.labels.retain(|label| observations.contains(label));
        self.labels.len() != before
    }

    pub(super) fn evidence(&self) -> &[ScopedLabel] {
        &self.labels
    }

    fn collectable(&self, label: &ScopedLabel) -> bool {
        self.labels.len() < 2
            && !self.labels.contains(label)
            && valid_scratchpad_text(&label.control.label)
            && (self.labels.is_empty()
                || valid_scratchpad_text(&format!(
                    "{} | {}",
                    self.labels[0].control.label, label.control.label
                )))
    }

    pub(super) fn collect(&mut self, label: &ScopedLabel) -> Result<(), &'static str> {
        if !self.collectable(label) {
            return Err("invalid_choice");
        }
        self.labels.push(label.clone());
        Ok(())
    }

    pub(super) fn remove(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.labels.len() {
            return Err("invalid_choice");
        }
        self.labels.remove(index);
        Ok(())
    }

    pub(super) fn text(&self, input: Input, observations: &[ScopedLabel]) -> Option<String> {
        let text = match input {
            Input::Observation(index) => observations.get(index)?.control.label.clone(),
            Input::Collected if self.labels.iter().all(|label| observations.contains(label)) => {
                self.labels
                    .iter()
                    .map(|label| label.control.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" | ")
            }
            Input::Collected => return None,
        };
        valid_scratchpad_text(&text).then_some(text)
    }

    pub(super) fn menu(&self, observations: &[ScopedLabel], editor_available: bool) -> Vec<Tool> {
        let destinations = [Destination::Scratchpad, Destination::Notepad];
        let prepare = |input| {
            destinations.into_iter().filter_map(move |destination| {
                (editor_available || destination == Destination::Scratchpad)
                    .then_some(Tool::Prepare { destination, input })
            })
        };
        let mut tools = Vec::new();
        if self.text(Input::Collected, observations).is_some() {
            tools.extend(prepare(Input::Collected));
        }
        tools.extend((0..self.labels.len()).map(Tool::Remove));
        for window in 1..=2 {
            for (index, label) in observations
                .iter()
                .enumerate()
                .filter(|(_, label)| {
                    label.window == window && valid_scratchpad_text(&label.control.label)
                })
                .take(4)
            {
                if self.collectable(label) {
                    tools.push(Tool::Collect(index));
                }
                if self.labels.is_empty() {
                    tools.extend(prepare(Input::Observation(index)));
                }
            }
        }
        tools
    }

    pub(super) fn describe(&self, tool: Tool, observations: &[ScopedLabel]) -> Value {
        match tool {
            Tool::Collect(index) => json!({"action":"collectLabel", "control":observations[index]}),
            Tool::Remove(index) => {
                json!({"action":"removeCollectedLabel", "control":self.labels[index]})
            }
            Tool::Prepare {
                destination,
                input: Input::Observation(index),
            } => {
                json!({"action":destination.action(), "source":observations[index]})
            }
            Tool::Prepare {
                destination,
                input: Input::Collected,
            } => {
                json!({"action":destination.action(), "source":"all collected labels in order", "count":self.labels.len()})
            }
        }
    }
}
