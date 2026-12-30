use super::*;
use crate::support::sides::held;
use item::{BERRY, BERRY_JUICE, GOLD_BERRY, NO_ITEM};

fn recover(side: Side, item: Item, start: u16, gain: u16) -> Result<()> {
    // First measure one kick with the same IVs, level and damage roll.
    let ready = |supply, hp| {
        battle(
            side,
            mon(MEW, [DOUBLE_KICK]).level(35),
            mon(SNORLAX, [SPLASH]).hp(hp).item(supply),
        )
    };
    let mut control = ready(NO_ITEM, 235)?;
    let base = play(&mut control, side, DOUBLE_KICK, SPLASH)?;
    let loss = base.hits[0].damage();
    assert_eq!(loss, 22);
    let mut b = ready(item, start)?;
    let t = play(&mut b, side, DOUBLE_KICK, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.before.active(side.other()).max_hp, 235);
    assert_eq!(t.hits.len(), 2);
    let (first, second) = (t.hits[0], t.hits[1]);
    assert_eq!(first.hp_after, start - loss);
    assert_eq!(first.hp_after_items, first.hp_after);
    assert_eq!(second.hp_before, first.hp_after);
    let end = start.saturating_sub(2 * loss);
    assert_eq!(second.hp_after, end);
    assert_eq!(second.hp_after_items, end);
    assert_eq!(t.after.active(side.other()).hp, end + gain);
    held(&b, side.other(), if gain > 0 { NO_ITEM } else { item })
}
both_sides!(berry_first_hit_at_half, recover(BERRY, 139, 10));
both_sides!(berry_first_hit_above_half, recover(BERRY, 140, 10));
both_sides!(berry_both_hits_above_half, recover(BERRY, 162, 0));
both_sides!(berry_survives_on_one, recover(BERRY, 45, 10));
both_sides!(berry_second_hit_fatal, recover(BERRY, 44, 0));
both_sides!(berry_juice_first_hit_at_half, recover(BERRY_JUICE, 139, 20));
both_sides!(
    berry_juice_first_hit_above_half,
    recover(BERRY_JUICE, 140, 20)
);
both_sides!(
    berry_juice_both_hits_above_half,
    recover(BERRY_JUICE, 162, 0)
);
both_sides!(berry_juice_survives_on_one, recover(BERRY_JUICE, 45, 20));
both_sides!(berry_juice_second_hit_fatal, recover(BERRY_JUICE, 44, 0));
both_sides!(gold_berry_first_hit_at_half, recover(GOLD_BERRY, 139, 30));
both_sides!(
    gold_berry_first_hit_above_half,
    recover(GOLD_BERRY, 140, 30)
);
both_sides!(gold_berry_both_hits_above_half, recover(GOLD_BERRY, 162, 0));
both_sides!(gold_berry_survives_on_one, recover(GOLD_BERRY, 45, 30));
both_sides!(gold_berry_second_hit_fatal, recover(GOLD_BERRY, 44, 0));
both_sides!(no_item_first_hit_at_half, recover(NO_ITEM, 139, 0));
both_sides!(no_item_first_hit_above_half, recover(NO_ITEM, 140, 0));
both_sides!(no_item_both_hits_above_half, recover(NO_ITEM, 162, 0));
both_sides!(no_item_survives_on_one, recover(NO_ITEM, 45, 0));
both_sides!(no_item_second_hit_fatal, recover(NO_ITEM, 44, 0));

fn user(side: Side, count: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [FURY_SWIPES]).level(25),
        mon(SNORLAX, [SPLASH]),
    )?;
    select_count(&mut b, count);
    let t = play(&mut b, side, FURY_SWIPES, SPLASH)?;
    verify(&t, side, FURY_SWIPES, count);
    assert_eq!(t.before.active(side).hp, t.after.active(side).hp);
    Ok(())
}
both_sides!(no_cost_for_2_hits, user(2));
both_sides!(no_cost_for_3_hits, user(3));
both_sides!(no_cost_for_4_hits, user(4));
both_sides!(no_cost_for_5_hits, user(5));
