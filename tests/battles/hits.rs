use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

const COUNT: &str = "BattleCommand_EndLoop.not_triple_kick";
const KICKS: &str = "BattleCommand_EndLoop.reject_triple_kick_sample";
const ACCURACY: &str = "BattleCommand_CheckHit.skip_brightpowder";
const BAND: &str = "BattleCommand_ApplyDamage.focus_band";

/// The first two outcomes need one draw. The two longer outcomes need a second.
pub(super) fn select_count(b: &mut Battle, count: usize) {
    match count {
        2 | 3 => {
            b.roll_for(COUNT, (count - 2) as u8);
        }
        4 | 5 => {
            b.roll_for(COUNT, 2).roll_for(COUNT, (count - 2) as u8);
        }
        _ => panic!("invalid strike count {count}"),
    }
}

fn verify(t: &Turn, side: Side, movement: Move, count: usize) {
    assert_eq!(t.hits.len(), count);
    let mut hp = t.before.active(side.other()).hp;
    for hit in &t.hits {
        assert_eq!(hit.user, side);
        assert_eq!(hit.target, side.other());
        assert_eq!(hit.movement, movement);
        assert_eq!(hit.hp_before, hp);
        assert!(hit.damage() > 0);
        hp = hit.hp_after;
    }
    assert_eq!(hp, t.after.active(side.other()).hp);
    assert_eq!(
        t.after.active(side).pp(movement) + 1,
        t.before.active(side).pp(movement)
    );
    if count >= 2 {
        t.messages.assert_contains("HitTimesText");
    }
}
mod ailments;
mod counts;
mod critical;
mod reaction;
mod records;
mod recovery;
mod substitute;
mod survival;
mod triple_kick;
