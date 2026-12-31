use super::{Destination, Input, Tool, WorkingText};
use crate::{
    assistant::{agent::desktop_goal::ScopedLabel, contains_phrase, normalize},
    desktop_uia::{ControlKind, ControlState},
};

#[derive(Clone, Copy)]
struct Source {
    window: usize,
    kind: ControlKind,
    state: Option<ControlState>,
}

pub(in crate::assistant::agent::desktop_goal) struct DraftGoal {
    sources: [Source; 2],
    pub destination: Destination,
}

fn has(text: &str, phrase: &str) -> bool {
    contains_phrase(&text.split_whitespace().collect::<Vec<_>>(), phrase)
}

impl DraftGoal {
    pub fn parse(goal: &str, titles: [&str; 2]) -> Option<Self> {
        let text = format!(" {} ", normalize(goal).replace('|', " "));
        if [
            "khong",
            "dung chep",
            "chi doc",
            "bo qua",
            "not",
            "without",
            "don t",
            "leave",
            "save",
            "luu",
            "xoa",
            "delete",
            "close",
            "dong cua so",
        ]
        .iter()
        .any(|term| has(&text, term))
            || !["nhan", "label", "labels"]
                .iter()
                .any(|term| has(&text, term))
        {
            return None;
        }
        let scratchpad = ["ghi chu tam", "scratchpad", "milan note"]
            .iter()
            .any(|term| has(&text, term));
        let notepad = has(&text, "notepad");
        let destination = match (scratchpad, notepad) {
            (true, false) => Destination::Scratchpad,
            (false, true) => Destination::Notepad,
            _ => return None,
        };
        let find = |window: usize| {
            let title = normalize(titles[window]);
            if title.len() < 4 || title.contains('|') {
                return None;
            }
            let needle = format!(" {title} ");
            let mut matches = text.match_indices(&needle);
            let (start, matched) = matches.next()?;
            // Repeated source names are ambiguous for this deterministic route.
            if text[start + 1..].contains(&needle) || matches.next().is_some() {
                return None;
            }
            Some((start, start + matched.len() - 1, window + 1))
        };
        let mut positions = [find(0)?, find(1)?];
        positions.sort_by_key(|position| position.0);
        let [(first, end, first_window), (second, _, second_window)] = positions;
        if end >= second {
            return None;
        }
        let predicate = |clause: &str, window| {
            let active = [
                "nut dang bat",
                "nut dang hoat dong",
                "enabled button",
                "active button",
            ]
            .iter()
            .any(|term| has(clause, term));
            let toggle = ["o chon", "checkbox"].iter().any(|term| has(clause, term));
            let tab = ["the dang chon", "selected tab"]
                .iter()
                .any(|term| has(clause, term));
            let (kind, state) = match (active, toggle, tab) {
                (true, false, false) => (ControlKind::Button, None),
                (false, true, false) => (
                    ControlKind::Toggle,
                    ["da danh dau", "checked"]
                        .iter()
                        .any(|term| has(clause, term))
                        .then_some(ControlState::Checked),
                ),
                (false, false, true) => (ControlKind::Tab, Some(ControlState::Selected)),
                _ => return None,
            };
            Some(Source {
                window,
                kind,
                state,
            })
        };
        Some(Self {
            sources: [
                predicate(&text[..first], first_window)?,
                predicate(&text[end..second], second_window)?,
            ],
            destination,
        })
    }

    pub fn next(
        &self,
        observations: &[ScopedLabel],
        working: &WorkingText,
        offers: &[Tool],
    ) -> Option<Tool> {
        let bind = |source: Source| {
            let mut matches = observations.iter().enumerate().filter(|(_, item)| {
                item.window == source.window
                    && item.control.kind == source.kind
                    && item.control.enabled
                    && source
                        .state
                        .is_none_or(|state| item.control.state == Some(state))
            });
            let (index, _) = matches.next()?;
            matches.next().is_none().then_some(index)
        };
        let indices = [bind(self.sources[0])?, bind(self.sources[1])?];
        let next = if let Some(mismatch) = working
            .evidence()
            .iter()
            .zip(indices)
            .position(|(held, index)| *held != observations[index])
        {
            Tool::Remove(mismatch)
        } else if let Some(&index) = indices.get(working.evidence().len()) {
            Tool::Collect(index)
        } else {
            Tool::Prepare {
                destination: self.destination,
                input: Input::Collected,
            }
        };
        offers.contains(&next).then_some(next)
    }
}
