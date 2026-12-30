use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DREAM_EATER, types::PSYCHIC_TYPE, 15, Some(100), Some(100))
}

use crate::support::sides::{battle, both_sides, play};
fn drain(side: Side, status: Status, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(GASTLY, [DREAM_EATER]).hp(25),
        mon(SNORLAX, [SPLASH]).status(status),
    )?;
    let t = play(&mut b, side, DREAM_EATER, SPLASH)?;
    assert_eq!(t.first, side);
    let loss = t.before.active(side.other()).hp - t.after.active(side.other()).hp;
    assert_eq!(loss > 0, hit);
    assert_eq!(t.after.active(side).hp - 25, loss / 2);
    Ok(())
}
both_sides!(
    restores_half_damage_against_a_sleeping_target,
    drain(Status::Sleep(3), true)
);
both_sides!(
    eats_the_dream_before_the_last_sleep_tick,
    drain(Status::Sleep(1), true)
);
both_sides!(
    no_damage_or_recovery_against_an_awake_target,
    drain(Status::Healthy, false)
);
both_sides!(paralysis_is_not_sleep, drain(Status::Paralysis, false));
