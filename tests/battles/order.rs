use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

fn speed(side: Side, status: Status, expected: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(JOLTEON, [SPLASH]).status(status),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let order = t.order.expect("two moves were chosen");
    assert_eq!(order.priority(side), 0);
    assert_eq!(order.priority(side.other()), 0);
    assert_eq!(order.tie_roll, None);
    assert_eq!(t.first == side, expected);
    Ok(())
}
both_sides!(ordinary_moves_follow_speed, speed(Status::Healthy, true));
both_sides!(
    paralysis_delays_the_faster_user,
    speed(Status::Paralysis, false)
);
both_sides!(burn_preserves_speed_order, speed(Status::Burn, true));

fn agility(side: Side, previous: Move, first: bool) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [AGILITY, SPLASH]), mon(MEW, [SPLASH]))?;
    let setup = play(&mut b, side, previous, SPLASH)?;
    assert_eq!(setup.first, side.other());
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.first == side, first);
    Ok(())
}
both_sides!(agility_changes_the_next_turn, agility(AGILITY, true));
both_sides!(
    without_agility_the_faster_foe_keeps_the_lead,
    agility(SPLASH, false)
);
mod held;
mod switches;
mod tiers;
mod ties;
