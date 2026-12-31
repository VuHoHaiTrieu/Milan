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

const ENABLED_BUTTON: &[&str] = &[
    "nut dang bat",
    "nut dang hoat dong",
    "enabled button",
    "active button",
];
const CHECKBOX: &[&str] = &["o chon", "checkbox"];
const SELECTED_TAB: &[&str] = &["the dang chon", "selected tab"];

fn has(text: &str, phrase: &str) -> bool {
    contains_phrase(&text.split_whitespace().collect::<Vec<_>>(), phrase)
}

fn destination(text: &str) -> Option<Destination> {
    let scratchpad = ["ghi chu tam", "scratchpad", "milan note"]
        .iter()
        .any(|term| has(text, term));
    match (scratchpad, has(text, "notepad")) {
        (true, false) => Some(Destination::Scratchpad),
        (false, true) => Some(Destination::Notepad),
        _ => None,
    }
}

fn normalized(goal: &str) -> String {
    normalize(goal)
        .replace('|', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(in crate::assistant::agent::desktop_goal) fn requested_destination(
    goal: &str,
) -> Option<Destination> {
    destination(&normalized(goal))
}

pub(in crate::assistant::agent::desktop_goal) fn requires_two_sources(goal: &str) -> bool {
    let normalized = normalized(goal);
    let words = normalized.split_whitespace().collect::<Vec<_>>();
    destination(&normalized).is_some()
        && ["nhan", "label", "labels"]
            .iter()
            .any(|term| words.contains(term))
        && ENABLED_BUTTON
            .iter()
            .chain(CHECKBOX)
            .chain(SELECTED_TAB)
            .map(|role| {
                let role: Vec<_> = role.split_whitespace().collect();
                words
                    .windows(role.len())
                    .filter(|w| *w == role.as_slice())
                    .count()
            })
            .sum::<usize>()
            >= 2
}

impl DraftGoal {
    pub fn parse(goal: &str, titles: [&str; 2]) -> Option<Self> {
        let text = format!(" {} ", normalized(goal));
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
        let destination = destination(&text)?;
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
            let active = ENABLED_BUTTON.iter().any(|term| has(clause, term));
            let toggle = CHECKBOX.iter().any(|term| has(clause, term));
            let tab = SELECTED_TAB.iter().any(|term| has(clause, term));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_source_request_requires_both_named_windows_in_scope() {
        let goal = "Create a Scratchpad note with the checkbox label from Main intake and the enabled button label from Restricted room";
        assert!(requires_two_sources(goal));
        assert!(DraftGoal::parse(goal, ["Main intake", "Public desk"]).is_none());
        assert!(DraftGoal::parse(goal, ["Main intake", "Restricted room"]).is_some());
        assert!(requires_two_sources(
            "Ghi chú tạm Milan gồm nhãn nút đang bật ở Kho Đông và nhãn nút đang bật ở Điều phối"
        ));
        assert!(!requires_two_sources(
            "Lấy nhãn nút đang bật ở Kho Đông cho ghi chú tạm Milan"
        ));
    }

    #[test]
    fn fallback_menu_cannot_offer_an_alternative_to_requested_notepad() {
        let goal = "Soạn Notepad bằng nhãn đang hiển thị";
        let requested = requested_destination(goal);
        assert_eq!(requested, Some(Destination::Notepad));
        for (destination, expected) in [
            (Destination::Scratchpad, false),
            (Destination::Notepad, true),
        ] {
            let item = Tool::Prepare {
                destination,
                input: Input::Collected,
            };
            assert_eq!(item.preserves_destination(requested), expected);
        }
        assert!(Tool::Collect(0).preserves_destination(requested));
    }
}
