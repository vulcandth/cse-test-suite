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
