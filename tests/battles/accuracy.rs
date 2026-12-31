use crate::support::{
    prelude::*,
    sides::{battle, both_sides, builder, play},
};

/// Give the hit check a byte without consuming it for any other reason.
fn test_roll(b: &mut Battle, roll: u8) -> &mut Battle {
    b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll)
}

fn smoke(side: Side, setup: Move, roll: u8, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, WATER_GUN]),
        mon(SNORLAX, [SMOKESCREEN, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(test_roll(&mut b, roll), side, WATER_GUN, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(
    just_below_three_quarters_after_an_accuracy_drop,
    smoke(SMOKESCREEN, 190, true)
);
both_sides!(
    at_three_quarters_after_an_accuracy_drop,
    smoke(SMOKESCREEN, 191, false)
);
both_sides!(the_same_roll_hits_without_smoke, smoke(SPLASH, 191, true));
mod avoidance;
mod evasion;
mod guaranteed;
mod hidden;
mod modifiers;
gen3_only! {
    mod sweep;
    mod underwater;
}
mod rolls;
mod weather;
