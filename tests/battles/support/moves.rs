//! Read the record through the game's 16-bit ID conversion and move loader.
use crate::{PROFILE, support::prelude::*};
use cse_test_suite::Emulator;

pub(crate) fn attributes(
    movement: Move,
    kind: Type,
    pp: u8,
    power: Option<u8>,
    accuracy: Option<u8>,
) -> Result<()> {
    let mut emu = Emulator::new(PROFILE, Player)?;
    emu.load_move(movement.id())?;
    assert_eq!(
        emu.byte("wPlayerMoveStructType")?,
        kind.id(),
        "type of {movement:?}"
    );
    assert_eq!(emu.byte("wPlayerMoveStructPP")?, pp, "PP of {movement:?}");
    if let Some(power) = power {
        assert_eq!(
            emu.byte("wPlayerMoveStructPower")?,
            power,
            "power of {movement:?}"
        );
    }
    if let Some(accuracy) = accuracy {
        let limit = (u16::from(accuracy) * 255 / 100) as u8;
        assert_eq!(
            emu.byte("wPlayerMoveStructAccuracy")?,
            limit,
            "accuracy of {movement:?}"
        );
    }
    Ok(())
}

use crate::support::sides::{builder, play};

pub(crate) fn change(
    side: Side,
    movement: Move,
    stat: Stat,
    delta: i8,
    initial: i8,
    expected: i8,
) -> Result<()> {
    let target = if delta > 0 { side } else { side.other() };
    let mut b = builder(side, mon(MEW, [movement]), mon(SNORLAX, [SPLASH]))
        .stage(target, stat, initial)
        .start()?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(target).stage(stat), expected);
    assert_eq!(t.after.active(target.other()).stage(stat), 0);
    Ok(())
}

/// Exercise the fix for the second Defense-drop check after a substitute breaks.
pub(crate) fn defense_drop(
    side: Side,
    movement: Move,
    level: u8,
    setup: Move,
    roll: u8,
) -> Result<()> {
    use crate::support::sides::{battle, play};
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, movement]).level(level),
        mon(FURRET, [SPLASH, SUBSTITUTE]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    const EFFECT: &str = "BattleCommand_EffectChance.got_move_chance";
    // Supply the same roll at both sites when replaying original Crystal.
    let t = play(
        b.optional_roll_for(EFFECT, roll)
            .optional_roll_for(EFFECT, roll)
            .optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255),
        side,
        movement,
        SPLASH,
    )?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    assert!(h.hp_after > 0);
    assert_eq!(h.hit_substitute, setup == SUBSTITUTE);
    if h.hit_substitute {
        assert_eq!(h.substitute_after == 0, level == 75);
        assert_eq!(h.damage(), 0);
    } else {
        assert!(h.damage() > 0);
    }
    let expected = if setup == SPLASH && roll == 0 { -1 } else { 0 };
    assert_eq!(t.after.active(side.other()).stage(Defense), expected);
    Ok(())
}
