use super::*;
use crate::support::sides::held;
use item::{NO_ITEM, QUICK_CLAW};

fn quick(side: Side, supply: Item, action: Move, other: Move, roll: u8, first: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [action]).item(supply),
        mon(EEVEE, [other]),
    )?;
    let caller = if side == Player {
        "DetermineMoveOrder.equal_priority"
    } else {
        "DetermineMoveOrder.player_no_quick_claw"
    };
    let t = play(b.optional_roll_for(caller, roll), side, action, other)?;
    assert_eq!(t.first == side, first);
    held(&b, side, supply)
}

both_sides!(
    quick_claw_allows_a_slow_status_move,
    quick(QUICK_CLAW, SWORDS_DANCE, SPLASH, 0, true)
);
both_sides!(
    a_failed_quick_claw_uses_speed,
    quick(QUICK_CLAW, SWORDS_DANCE, SPLASH, 255, false)
);
both_sides!(
    normal_order_without_quick_claw,
    quick(NO_ITEM, SWORDS_DANCE, SPLASH, 0, false)
);
both_sides!(
    quick_claw_cannot_pass_a_higher_tier,
    quick(QUICK_CLAW, SWORDS_DANCE, QUICK_ATTACK, 0, false)
);
both_sides!(
    quick_claw_breaks_a_priority_tie,
    quick(QUICK_CLAW, QUICK_ATTACK, QUICK_ATTACK, 0, true)
);
both_sides!(
    quick_claw_cannot_lift_counter_past_tackle,
    quick(QUICK_CLAW, COUNTER, TACKLE, 0, false)
);
