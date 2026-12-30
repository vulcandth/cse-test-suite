//! PC-style view of the fixture's legal choices. CSE still executes the
//! PP and Disable checks in both Struggle paths and all forced actions.
use crate::{Action, Active, Move};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveRestriction {
    NoPp,
    Disabled,
    Encore,
}

impl MoveRestriction {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::NoPp => "no PP left",
            Self::Disabled => "disabled",
            Self::Encore => "Encore",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FightMenu {
    pub actions: Vec<Action>,
    pub blocked: Vec<(Move, MoveRestriction)>,
}

impl FightMenu {
    pub(crate) fn read(user: &Active, gen3: bool) -> Self {
        let mut actions = Vec::new();
        let mut blocked = Vec::new();
        if user.locked_in() {
            actions.push(Action::Continue);
        } else {
            for (slot, &m) in user.moves.iter().enumerate() {
                if m == Move::NO_MOVE {
                    continue;
                }
                if user.remaining_pp[slot] == 0 {
                    blocked.push((m, MoveRestriction::NoPp));
                } else if user.disabled_move == Some(m) {
                    blocked.push((m, MoveRestriction::Disabled));
                } else if user.encored_move.is_some_and(|last| last != m) {
                    blocked.push((m, MoveRestriction::Encore));
                } else {
                    actions.push(Action::Move(m));
                }
            }
            if actions.is_empty() {
                // Crystal forces another attempt at the disabled Encore
                // move. Generation III substitutes Struggle on this turn.
                if !gen3 && user.encored_move.is_some() && user.encored_move == user.disabled_move {
                    actions.push(Action::Continue);
                } else {
                    actions.push(Action::Move(Move::STRUGGLE));
                }
            }
        }
        Self { actions, blocked }
    }
}
