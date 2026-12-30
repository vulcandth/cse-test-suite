use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

use Status::{Burn, Healthy, Poison, Toxic};

fn outcome(side: Side) -> Outcome {
    if side == Player {
        Outcome::Lost
    } else {
        Outcome::Won
    }
}

fn ending(side: Side, status: Status, hp: u16, held: Item, left: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(hp).status(status).item(held),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.before.active(side).max_hp, 130);
    assert_eq!(t.after.active(side).hp, left);
    assert_eq!(
        t.after.outcome,
        if left == 0 {
            outcome(side)
        } else {
            Outcome::InProgress
        }
    );
    Ok(())
}
both_sides!(
    one_hp_survives_without_status,
    ending(Healthy, 1, item::NO_ITEM, 1)
);
both_sides!(
    poison_can_end_a_battle,
    ending(Poison, 16, item::NO_ITEM, 0)
);
both_sides!(
    one_hp_above_the_poison_threshold,
    ending(Poison, 17, item::NO_ITEM, 1)
);
both_sides!(burn_can_end_a_battle, ending(Burn, 16, item::NO_ITEM, 0));
both_sides!(
    one_hp_above_the_burn_threshold,
    ending(Burn, 17, item::NO_ITEM, 1)
);
both_sides!(
    first_toxic_tick_can_end_a_battle,
    ending(Toxic, 8, item::NO_ITEM, 0)
);
both_sides!(
    one_hp_above_the_first_toxic_threshold,
    ending(Toxic, 9, item::NO_ITEM, 1)
);
both_sides!(
    poison_with_leftovers,
    ending(
        Poison,
        16,
        item::LEFTOVERS,
        if crate::GEN == 2 { 0 } else { 8 }
    ),
    ignore_gen3 = "Gen3 resolves status damage before Leftovers. See docs/regressions.md."
);
both_sides!(
    burn_with_leftovers,
    ending(
        Burn,
        16,
        item::LEFTOVERS,
        if crate::GEN == 2 { 0 } else { 8 }
    ),
    ignore_gen3 = "Gen3 resolves status damage before Leftovers. See docs/regressions.md."
);
both_sides!(
    first_toxic_tick_with_leftovers,
    ending(
        Toxic,
        8,
        item::LEFTOVERS,
        if crate::GEN == 2 { 0 } else { 8 }
    ),
    ignore_gen3 = "Gen3 resolves status damage before Leftovers. See docs/regressions.md."
);
mod delayed;
mod future_sight;
mod order;
mod poison;
mod timers;
mod trap_damage;
mod trapping;

fn knockout(side: Side, hp: u16, status: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [DRAGON_RAGE]).hp(1).status(status),
        mon(EEVEE, [SPLASH]).hp(hp),
    )?;
    let t = play(&mut b, side, DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits[0].damage(), 40);
    let lost = if hp == 40 { side.other() } else { side };
    assert_eq!(t.after.outcome, outcome(lost));
    assert!(t.after.active(lost).fainted());
    assert_eq!(t.after.active(lost.other()).hp, 1);
    Ok(())
}
both_sides!(the_last_knockout_prevents_the_burn_tick, knockout(40, Burn));
both_sides!(
    surviving_with_one_hp_allows_the_burn_tick,
    knockout(41, Burn)
);
both_sides!(
    the_last_knockout_prevents_the_poison_tick,
    knockout(40, Poison)
);
both_sides!(
    surviving_with_one_hp_allows_the_poison_tick,
    knockout(41, Poison)
);
both_sides!(
    the_last_knockout_prevents_the_toxic_tick,
    knockout(40, Toxic)
);
both_sides!(
    surviving_with_one_hp_allows_the_toxic_tick,
    knockout(41, Toxic)
);
