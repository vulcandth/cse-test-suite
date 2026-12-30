//! Script the choices offered to the two battlers.
use crate::{Emulator, Move, Side, State};
use anyhow::{Context, Result, ensure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Move),
    /// Leave the opponent's move selection to the game.
    Auto,
    /// Let a multi-turn move or recharge continue.
    Continue,
}

impl From<Move> for Action {
    fn from(movement: Move) -> Self {
        Self::Move(movement)
    }
}

pub(crate) fn selection(
    emu: &Emulator,
    state: &State,
    side: Side,
    action: Action,
) -> Result<Option<(u8, u8)>> {
    let user = state.active(side);
    match action {
        Action::Auto => {
            ensure!(side == Side::Opponent, "only the opponent has AI");
            Ok(None)
        }
        Action::Continue => {
            ensure!(
                user.charging()
                    || user.recharging()
                    || user.rampaging()
                    || user.biding()
                    || user.rolling_out()
                    || user.encored_move.is_some(),
                "{side:?} has no forced move"
            );
            Ok(None)
        }
        Action::Move(m) => {
            let i = user
                .moves
                .iter()
                .position(|&v| v == m && v != Move::NO_MOVE)
                .with_context(|| format!("{side:?} does not know {m:?}"))?;
            ensure!(user.remaining_pp[i] > 0, "{m:?} has no PP");
            ensure!(user.disabled_move != Some(m), "{m:?} is disabled");
            let id = emu.read::<4>(&side.mon("Moves"))?[i];
            Ok(Some((i as u8, id)))
        }
    }
}
