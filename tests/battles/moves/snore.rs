use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SNORE, types::NORMAL, 15, Some(40), Some(100))
}

use crate::support::sides::{battle, both_sides, play};
fn act(side: Side, start: Status, roll: u8, hit: bool, flinch: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SNORE]).status(start),
        mon(SNORLAX, [SWORDS_DANCE]),
    )?;
    let t = play(
        b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", roll),
        side,
        SNORE,
        SWORDS_DANCE,
    )?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    assert_eq!(
        t.after.active(side.other()).stage(Attack),
        if flinch { 0 } else { 2 }
    );
    assert_eq!(
        t.after.active(side).pp(SNORE),
        t.before.active(side).pp(SNORE) - 1
    );
    Ok(())
}
both_sides!(
    snore_fails_while_awake,
    act(Status::Healthy, 0, false, false)
);
both_sides!(
    snore_fails_on_waking,
    act(Status::Sleep(1), 0, false, false)
);
both_sides!(
    snore_flinches_during_sleep,
    act(Status::Sleep(2), 0, true, true)
);
both_sides!(
    snore_can_hit_without_flinching,
    act(Status::Sleep(2), 255, true, false)
);
