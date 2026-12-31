//! Follow the held slot through the exit, including the award and cleanup.
use super::*;
use item::{BERRY, METAL_COAT, NO_ITEM, PINK_BOW};

fn berry(low: bool, exit: Action, result: Outcome) -> Result<()> {
    let mut b = wild(lead().item(BERRY).hp(if low { 30 } else { 150 }))?;
    let turn = b.turn(SPLASH, SPLASH)?;
    let expected = if low { NO_ITEM } else { BERRY };
    assert_eq!(turn.after.player.item, expected);
    assert_eq!(turn.after.player.hp, if low { 40 } else { 150 });
    let last = b.turn(exit, SPLASH)?;
    assert_eq!(last.after.outcome, result);
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    assert_eq!(b.quantity(BERRY)?, 0);
    closed(&b)
}

#[test]
fn an_eaten_berry_stays_consumed() -> Result<()> {
    berry(true, DRAGON_RAGE.into(), Outcome::Won)
}

#[test]
fn an_unused_berry_stays_with_the_holder() -> Result<()> {
    berry(false, DRAGON_RAGE.into(), Outcome::Won)
}

#[test]
fn an_escape_does_not_restore_the_berry() -> Result<()> {
    berry(true, Run, Outcome::Escaped)
}

#[test]
fn an_escape_preserves_an_unused_berry() -> Result<()> {
    berry(false, Run, Outcome::Escaped)
}

#[test]
fn a_capture_does_not_restore_the_berry() -> Result<()> {
    berry(true, use_item(item::MASTER_BALL).into(), Outcome::Caught)
}

#[test]
fn a_capture_preserves_an_unused_berry() -> Result<()> {
    berry(false, use_item(item::MASTER_BALL).into(), Outcome::Caught)
}

fn theft(movement: Move, held: Item, trainer: bool, win: bool) -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [movement, DRAGON_RAGE]).item(held),
        mon(SNORLAX, [SPLASH]).hp(40).item(METAL_COAT),
    )
    .bag([(METAL_COAT, 2), (PINK_BOW, 3)]);
    let mut b = if trainer { setup } else { setup.wild() }.start()?;
    let first = b
        .optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0)
        .turn(movement, SPLASH)?;
    assert_eq!(first.after.outcome, Outcome::InProgress);
    let expected = if held == NO_ITEM { METAL_COAT } else { held };
    assert_eq!(first.after.player.item, expected);
    assert_eq!(
        first.after.opponent.item,
        if held == NO_ITEM { NO_ITEM } else { METAL_COAT }
    );
    let t = b.turn(if win { DRAGON_RAGE.into() } else { Run }, SPLASH)?;
    assert_eq!(
        t.after.outcome,
        if win { Outcome::Won } else { Outcome::Escaped }
    );
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, expected);
    assert_eq!(b.quantity(METAL_COAT)?, 2);
    assert_eq!(b.quantity(PINK_BOW)?, 3);
    closed(&b)
}

macro_rules! thief {
    ($name:ident, $movement:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn wild_win_keeps_the_item() -> Result<()> {
                theft($movement, NO_ITEM, false, true)
            }

            #[test]
            fn trainer_win_keeps_the_item() -> Result<()> {
                theft($movement, NO_ITEM, true, true)
            }

            #[test]
            fn escape_keeps_the_item() -> Result<()> {
                theft($movement, NO_ITEM, false, false)
            }

            #[test]
            fn a_full_slot_keeps_its_item_on_escape() -> Result<()> {
                theft($movement, PINK_BOW, false, false)
            }

            #[test]
            fn a_full_slot_keeps_its_item_on_victory() -> Result<()> {
                theft($movement, PINK_BOW, true, true)
            }
        }
    };
}

thief!(thief, THIEF);
gen3_only! {
    thief!(covet, COVET);
    mod exchanges;
}
