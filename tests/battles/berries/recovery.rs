use super::*;
use item::{BERRY, BERRY_JUICE, GOLD_BERRY, NO_ITEM};

fn recover(side: Side, supply: Item, hp: u16, gain: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SPLASH]).hp(hp + 40).item(supply),
        mon(EKANS, [DRAGON_RAGE]),
    )?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.before.active(side).max_hp, 235);
    assert_eq!(t.hits[0].hp_after, hp);
    assert_eq!(t.after.active(side).hp, hp + gain);
    held(&b, side, if gain > 0 { NO_ITEM } else { supply })
}

fn at_limit(side: Side, supply: Item, start: u16, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).level(5).hp(start).item(supply),
        mon(EKANS, [SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.before.active(side).max_hp, 18);
    assert_eq!(t.after.active(side).hp, expected);
    held(&b, side, if expected > start { NO_ITEM } else { supply })
}

fn last_hit(side: Side, supply: Item, hp: u16, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).level(20).hp(hp + 40).item(supply),
        mon(EKANS, [DRAGON_RAGE]),
    )?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.before.active(side).max_hp, 44);
    assert_eq!(t.hits[0].hp_after, hp);
    assert_eq!(t.after.active(side).hp, expected);
    held(&b, side, if hp == 0 { supply } else { NO_ITEM })
}

fn timing(side: Side, supply: Item, gain: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SPLASH]).hp(150).item(supply),
        mon(EKANS, [DRAGON_RAGE]),
    )?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.hits[0].hp_after, 110);
    assert_eq!(t.after.active(side).hp, 110 + gain);
    assert_eq!(t.after_first.active(side).hp, 110);
    assert_eq!(t.before_residual.active(side).hp, 110);
    Ok(())
}

both_sides!(berry_just_below_half, recover(BERRY, 117, 10));
both_sides!(berry_just_above_half, recover(BERRY, 118, 0));
both_sides!(berry_no_overheal, at_limit(BERRY, 8, 18));
both_sides!(berry_one_above_half, at_limit(BERRY, 10, 10));
both_sides!(berry_at_one_hp, last_hit(BERRY, 1, 11));
both_sides!(berry_no_revival, last_hit(BERRY, 0, 0));
both_sides!(berry_after_the_first_move, timing(BERRY, 10));

both_sides!(berry_juice_just_below_half, recover(BERRY_JUICE, 117, 20));
both_sides!(berry_juice_just_above_half, recover(BERRY_JUICE, 118, 0));
both_sides!(berry_juice_no_overheal, at_limit(BERRY_JUICE, 8, 18));
both_sides!(berry_juice_one_above_half, at_limit(BERRY_JUICE, 10, 10));
both_sides!(berry_juice_at_one_hp, last_hit(BERRY_JUICE, 1, 21));
both_sides!(berry_juice_no_revival, last_hit(BERRY_JUICE, 0, 0));
both_sides!(berry_juice_after_the_first_move, timing(BERRY_JUICE, 20));

both_sides!(gold_berry_just_below_half, recover(GOLD_BERRY, 117, 30));
both_sides!(gold_berry_just_above_half, recover(GOLD_BERRY, 118, 0));
both_sides!(gold_berry_no_overheal, at_limit(GOLD_BERRY, 8, 18));
both_sides!(gold_berry_one_above_half, at_limit(GOLD_BERRY, 10, 10));
both_sides!(gold_berry_at_one_hp, last_hit(GOLD_BERRY, 1, 31));
both_sides!(gold_berry_no_revival, last_hit(GOLD_BERRY, 0, 0));
both_sides!(gold_berry_after_the_first_move, timing(GOLD_BERRY, 30));
