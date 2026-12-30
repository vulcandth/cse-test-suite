use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        NIGHTMARE,
        types::GHOST,
        15,
        None,
        if crate::GEN == 3 { Some(100) } else { None },
    )
}

use crate::support::sides::{battle, both_sides, play};
fn apply(side: Side, status: Status, hurt: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [NIGHTMARE, SPLASH]),
        mon(SNORLAX, [SPLASH]).status(status),
    )?;
    let t = play(&mut b, side, NIGHTMARE, SPLASH)?;
    let target = t.after.active(side.other());
    assert_eq!(target.nightmare(), hurt);
    assert_eq!(
        target.max_hp - target.hp,
        if hurt { target.max_hp / 4 } else { 0 }
    );
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let next = t.after.active(side.other());
    assert!(!next.nightmare());
    assert_eq!(next.hp, target.hp);
    Ok(())
}
both_sides!(
    nightmare_drains_a_quarter_until_wake,
    apply(Status::Sleep(2), true)
);
both_sides!(
    waking_before_damage_ends_nightmare,
    apply(Status::Sleep(1), false)
);
both_sides!(
    nightmare_fails_against_an_awake_target,
    apply(Status::Healthy, false)
);
