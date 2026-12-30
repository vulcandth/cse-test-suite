use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn order(side: Side, roll: u8, first: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [TACKLE]).item(item::QUICK_CLAW),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.state().active(side).speed < b.state().active(side.other()).speed);
    let caller = if side == Player {
        "DetermineMoveOrder.equal_priority"
    } else {
        "DetermineMoveOrder.player_no_quick_claw"
    };
    let t = play(b.roll_for(caller, roll), side, TACKLE, SPLASH)?;
    held(&b, side, item::QUICK_CLAW)?;
    assert_eq!(t.first == side, first);
    Ok(())
}
both_sides!(a_low_roll_moves_first, order(0, true));
both_sides!(moves_first_on_roll_50, order(50, true));
both_sides!(
    roll_52_moves_first_only_on_core,
    order(52, crate::GEN == 2),
    ignore_gen3 = "Quick Claw still activates on 60 of 256 rolls. See docs/regressions.md."
);
both_sides!(
    roll_59_moves_first_only_on_core,
    order(59, crate::GEN == 2),
    ignore_gen3 = "Quick Claw still activates on 60 of 256 rolls. See docs/regressions.md."
);
both_sides!(moves_second_on_roll_60, order(60, false));

fn priority(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [TACKLE]).item(item::QUICK_CLAW),
        mon(EEVEE, [QUICK_ATTACK]),
    )?;
    let t = play(b.optional_rolls([0]), side, TACKLE, QUICK_ATTACK)?;
    assert_eq!(t.first, side.other());
    held(&b, side, item::QUICK_CLAW)
}
both_sides!(cannot_pass_quick_attack, priority());
