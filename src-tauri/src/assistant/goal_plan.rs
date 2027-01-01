//! Bounded search over adapter-declared state transitions. Only the first
//! step can leave this module. Its adapter still checks the live precondition,
//! user scope and postcondition before reporting any effect.
use std::{
    collections::{HashSet, VecDeque},
    hash::Hash,
};

const MAX_STATES: usize = 192;
const MAX_STEPS: u8 = 8;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Decision<A> {
    Complete,
    Next(A),
    Unreachable,
    BudgetExhausted,
}

pub(super) fn next<S: Copy + Eq + Hash, A: Copy>(
    observed: S,
    verified_goal: impl Fn(S) -> bool,
    transitions: impl Fn(S, &mut Vec<(A, S)>),
) -> Decision<A> {
    if verified_goal(observed) {
        return Decision::Complete;
    }
    let mut seen = HashSet::from([observed]);
    let mut pending = VecDeque::from([(observed, None, 0)]);
    let mut offered = Vec::new();
    let mut exhausted = false;
    while let Some((state, first, depth)) = pending.pop_front() {
        offered.clear();
        transitions(state, &mut offered);
        for (action, resulting_state) in offered.drain(..) {
            if seen.contains(&resulting_state) {
                continue;
            }
            if depth >= MAX_STEPS || seen.len() >= MAX_STATES {
                exhausted = true;
                continue;
            }
            let first = first.unwrap_or(action);
            if verified_goal(resulting_state) {
                return Decision::Next(first);
            }
            seen.insert(resulting_state);
            pending.push_back((resulting_state, Some(first), depth + 1));
        }
    }
    if exhausted {
        Decision::BudgetExhausted
    } else {
        Decision::Unreachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replans_after_a_capability_is_withdrawn_and_reports_no_route() {
        let plan = |state, alternate| {
            next(
                state,
                |state| state == 4,
                |state, offers| match state {
                    0 if alternate => offers.push(("observe alternative", 2)),
                    0 => offers.push(("observe preferred", 1)),
                    1 if !alternate => offers.push(("verified entry", 4)),
                    1 => offers.push(("reobserve", 0)),
                    2 => offers.push(("verified entry", 4)),
                    _ => {}
                },
            )
        };
        assert_eq!(plan(0, false), Decision::Next("observe preferred"));
        assert_eq!(plan(1, true), Decision::Next("reobserve"));
        assert_eq!(plan(2, true), Decision::Next("verified entry"));
        assert_eq!(plan(3, false), Decision::Unreachable);
        assert_eq!(plan(4, false), Decision::Complete);
    }

    #[test]
    fn a_cycle_and_an_overlong_chain_do_not_supply_a_completion() {
        let path = |goal| {
            next(
                0,
                |state| state == goal,
                |state, offers| {
                    offers.extend([(0, 0), (1, state + 1)]);
                },
            )
        };
        assert_eq!(path(MAX_STEPS), Decision::Next(1));
        assert_eq!(path(MAX_STEPS + 1), Decision::BudgetExhausted);
    }
}
