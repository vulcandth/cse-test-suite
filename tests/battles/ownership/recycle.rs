use super::*;
use item::{BERRY_JUICE, GOLD_BERRY};

fn recycle(b: &mut Battle, side: Side) -> Result<Turn> {
    let t = play(b, side, RECYCLE, SPLASH)?;
    assert_eq!(
        t.before.active(side).pp(RECYCLE),
        t.after.active(side).pp(RECYCLE) + 1
    );
    assert_eq!(
        t.after.active(side.other()).hp,
        t.before.active(side.other()).hp
    );
    Ok(t)
}

fn restore(side: Side, supply: Item, gain: u16, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [RECYCLE, SPLASH]).hp(hp).item(supply),
        mon(MEW, [SPLASH]),
    )?;
    let start = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(start.after.active(side).hp, hp + gain);
    held(&b, side, NO_ITEM)?;
    let t = recycle(&mut b, side)?;
    let eat = hp + gain <= 65 && supply != NO_ITEM;
    assert_eq!(
        t.after.active(side).hp,
        hp + if eat { 2 * gain } else { gain }
    );
    held(&b, side, if eat { NO_ITEM } else { supply })
}

both_sides!(
    an_unused_slot_has_nothing_to_restore,
    restore(NO_ITEM, 0, 65)
);
both_sides!(
    a_used_berry_returns,
    restore(BERRY, 10, 65),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    used_berry_juice_returns,
    restore(BERRY_JUICE, 20, 65),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    a_used_gold_berry_returns,
    restore(GOLD_BERRY, 30, 65),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    a_returned_berry_can_be_eaten_again,
    restore(BERRY, 10, 55),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    returned_berry_juice_can_be_consumed_again,
    restore(BERRY_JUICE, 20, 45),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    a_returned_gold_berry_can_be_eaten_again,
    restore(GOLD_BERRY, 30, 35),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);

fn position(side: Side, used: Item, held_item: Item) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(EEVEE, [SPLASH]).hp(65).item(used),
            mon(MEW, [RECYCLE]).item(held_item),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, SPLASH, SPLASH)?;
    held(&b, side, NO_ITEM)?;
    play(&mut b, side, switch(2), SPLASH)?;
    held(&b, side, held_item)?;
    recycle(&mut b, side)?;
    assert_eq!(b.party(side, 1)?.item, NO_ITEM);
    held(
        &b,
        side,
        if held_item == NO_ITEM {
            used
        } else {
            held_item
        },
    )
}

both_sides!(
    the_next_occupant_recovers_the_berry,
    position(BERRY, NO_ITEM),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    the_next_occupant_recovers_the_gold_berry,
    position(GOLD_BERRY, NO_ITEM),
    ignore_gen3 = "Recycle does not restore the consumed item. See docs/regressions.md."
);
both_sides!(
    the_next_occupant_needs_an_empty_slot,
    position(BERRY, EVERSTONE)
);
both_sides!(
    the_previous_occupant_used_nothing,
    position(NO_ITEM, NO_ITEM)
);

fn other(side: Side, used: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, RECYCLE]),
        mon(EEVEE, [SPLASH]).hp(65).item(used),
    )?;
    play(&mut b, side, SPLASH, SPLASH)?;
    held(&b, side.other(), NO_ITEM)?;
    recycle(&mut b, side)?;
    held(&b, side, NO_ITEM)
}

both_sides!(cannot_reclaim_the_other_sides_berry, other(BERRY));
both_sides!(neither_side_ate_a_berry, other(NO_ITEM));
