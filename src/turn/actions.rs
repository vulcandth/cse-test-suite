//! Script the choices offered to the two battlers.
use crate::{Emulator, Move, Side, State};
use anyhow::{Context, Result, ensure};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Move(Move),
    Switch(u8),
    Item(crate::ItemUse),
    /// Throw one ball supplied by the Bug-Catching Contest officer.
    ParkBall,
    Run,
    /// Leave the opponent's move selection to the game.
    Auto,
    /// Let a multi-turn move, Encore or recharge continue.
    Continue,
}

impl From<Move> for Action {
    fn from(movement: Move) -> Self {
        Self::Move(movement)
    }
}

/// Select a party member by its one-based slot.
pub fn switch(slot: u8) -> Action {
    Action::Switch(slot)
}

pub(crate) fn reserve(emu: &Emulator, side: Side, slot: u8) -> Result<()> {
    ensure!(slot != side.slot(emu)?, "slot {slot} is already active");
    let next = crate::state::party(emu, side, slot)?;
    ensure!(!next.is_egg, "slot {slot} is an egg");
    ensure!(!next.fainted(), "slot {slot} has fainted");
    Ok(())
}

pub(crate) fn selection(
    emu: &Emulator,
    state: &State,
    side: Side,
    action: Action,
) -> Result<Option<(u8, u8)>> {
    let user = state.active(side);
    // Crystal still shows the command menu during Bide. Fight can
    // only continue storing, but the player may switch or flee.
    let can_leave = !user.locked_in() || (!emu.gen3 && user.biding());
    match action {
        Action::Auto => {
            ensure!(side == Side::Opponent, "only the opponent has AI");
            Ok(None)
        }
        Action::ParkBall => {
            ensure!(
                side == Side::Player,
                "only the player can throw a Park Ball"
            );
            ensure!(
                emu.byte("wBattleType")? == crate::WildKind::Contest as u8,
                "ParkBall requires a contest"
            );
            ensure!(emu.byte("wParkBallsRemaining")? > 0, "out of Park Balls");
            ensure!(can_leave, "locked into a move");
            Ok(None)
        }
        Action::Item(selection) => {
            ensure!(
                emu.byte("wBattleType")? != crate::WildKind::Contest as u8,
                "use ParkBall during the contest"
            );
            ensure!(side == Side::Player, "only the player can use the Bag");
            ensure!(can_leave, "locked into a move");
            selection.validate(emu)?;
            Ok(None)
        }
        Action::Run => {
            ensure!(
                side == Side::Player && emu.byte("wBattleMode")? == 1,
                "Run requires a player in a wild battle"
            );
            ensure!(can_leave, "locked into a move");
            Ok(None)
        }
        Action::Switch(slot) => {
            ensure!(
                side == Side::Player || emu.byte("wBattleMode")? != 1,
                "a wild opponent cannot switch"
            );
            ensure!(can_leave, "{side:?} is locked into a move");
            ensure!(
                user.wrap_turns == 0 && !state.active(side.other()).mean_look(),
                "{side:?} is trapped"
            );
            reserve(emu, side, slot)?;
            // ParseEnemyAction runs before the trainer chooses to switch.
            if side == Side::Opponent {
                let ids = emu.read::<4>(&side.mon("Moves"))?;
                return Ok(ids
                    .into_iter()
                    .enumerate()
                    .find(|&(i, id)| {
                        id != 0
                            && user.remaining_pp[i] > 0
                            && user.disabled_move != Some(user.moves[i])
                    })
                    .map(|(i, id)| (i as u8, id)));
            }
            Ok(None)
        }
        Action::Continue => {
            ensure!(
                user.locked_in() || user.encored_move.is_some(),
                "{side:?} has no forced move"
            );
            Ok(None)
        }
        Action::Move(m) => {
            let menu = super::FightMenu::read(user, emu.gen3);
            if let Some((_, reason)) = menu.blocked.iter().find(|(v, _)| *v == m) {
                anyhow::bail!("{m:?} is blocked: {}", reason.description());
            }
            ensure!(
                menu.actions.contains(&action),
                "{side:?} cannot select {m:?} from {:?}",
                menu.actions
            );
            if m == Move::STRUGGLE && !user.moves.contains(&m) {
                return Ok(None);
            }
            let i = user
                .moves
                .iter()
                .position(|&v| v == m)
                .context("missing move")?;
            let id = emu.read::<4>(&side.mon("Moves"))?[i];
            Ok(Some((i as u8, id)))
        }
    }
}
