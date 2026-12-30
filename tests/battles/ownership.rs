use crate::support::{
    prelude::*,
    sides::{battle, both_sides, builder, held, play},
};

use item::{BERRY, EVERSTONE, FLOWER_MAIL, LEFTOVERS, METAL_COAT, NO_ITEM, PINK_BOW};

mod capture;
mod retention;
mod substitute;
mod thief;
mod wild;
gen3_only! {
    mod covet;
    mod knock_off;
    mod recycle;
    mod trick;
}

// In ordinary story battles the Gen III opponent cannot steal a player's item.
// There is no such restriction in Gen II. Link and facility rules are separate.
fn can_take(side: Side) -> bool {
    crate::GEN == 2 || side == Player
}

fn attack(b: &mut Battle, side: Side, movement: Move) -> Result<Turn> {
    // Crystal samples even 100% effects. Select the successful branch there.
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    let t = play(b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert!(t.hits[0].damage() > 0);
    Ok(t)
}

fn steal(side: Side, movement: Move, own: Item, theirs: Item, available: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).item(own),
        mon(EEVEE, [SPLASH]).item(theirs),
    )?;
    let t = attack(&mut b, side, movement)?;
    let taken = available && can_take(side);
    held(&b, side, if taken { theirs } else { own })?;
    held(&b, side.other(), if taken { NO_ITEM } else { theirs })?;
    assert_eq!(t.messages.contains("Stole"), taken);
    Ok(())
}

fn knockout(side: Side, movement: Move, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]),
        mon(EEVEE, [SPLASH]).item(METAL_COAT).hp(hp),
    )?;
    let t = attack(&mut b, side, movement)?;
    assert_eq!(t.hits[0].hp_after == 0, hp == 1);
    held(&b, side, if can_take(side) { METAL_COAT } else { NO_ITEM })?;
    held(
        &b,
        side.other(),
        if can_take(side) { NO_ITEM } else { METAL_COAT },
    )
}

fn recovery(side: Side, movement: Move, supply: Item, gain: u16, consumed: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).hp(70),
        mon(SNORLAX, [SPLASH]).item(supply),
    )?;
    let t = attack(&mut b, side, movement)?;
    let stolen = can_take(side);
    assert_eq!(t.after.active(side).hp, 70 + if stolen { gain } else { 0 });
    held(&b, side, if stolen && !consumed { supply } else { NO_ITEM })?;
    held(&b, side.other(), if stolen { NO_ITEM } else { supply })
}

fn intercept(side: Side, movement: Move, own: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).item(own),
        mon(EEVEE, [SPLASH]).item(BERRY).hp(67),
    )?;
    let t = attack(&mut b, side, movement)?;
    let damaged = t.hits[0].hp_after;
    assert!((1..=65).contains(&damaged));
    let stolen = own == NO_ITEM && can_take(side);
    assert_eq!(
        t.after.active(side.other()).hp,
        damaged + if stolen { 0 } else { 10 }
    );
    held(&b, side, if stolen { BERRY } else { own })?;
    held(&b, side.other(), NO_ITEM)
}

// HP recovery is checked at turn end in both generations. A newly stolen
// Berry does not restore HP between the two attacks.
fn receive(side: Side, movement: Move, hp: u16, first: bool) -> Result<()> {
    let target = if first { SNORLAX } else { JOLTEON };
    let mut b = battle(
        side,
        mon(MEW, [movement]).hp(hp),
        mon(target, [SPLASH]).item(BERRY),
    )?;
    let t = attack(&mut b, side, movement)?;
    assert_eq!(t.first == side, first);
    assert_eq!(t.before.active(side).max_hp, 175);
    assert_eq!(t.before_residual.active(side).hp, hp);
    let eat = can_take(side) && hp <= 87;
    assert_eq!(t.after.active(side).hp, hp + if eat { 10 } else { 0 });
    held(
        &b,
        side,
        if can_take(side) && !eat {
            BERRY
        } else {
            NO_ITEM
        },
    )?;
    held(
        &b,
        side.other(),
        if can_take(side) { NO_ITEM } else { BERRY },
    )
}

fn survive(side: Side, movement: Move, supply: Item, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).hp(hp),
        mon(SNORLAX, [SEISMIC_TOSS]).item(supply),
    )?;
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    let t = play(&mut b, side, movement, SEISMIC_TOSS)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.hits[1].hp_after, hp - 50);
    let eat = can_take(side) && hp > 50 && supply == BERRY;
    assert_eq!(t.after.active(side).hp, hp - 50 + if eat { 10 } else { 0 });
    held(
        &b,
        side,
        if can_take(side) && !eat {
            supply
        } else {
            NO_ITEM
        },
    )?;
    held(
        &b,
        side.other(),
        if can_take(side) { NO_ITEM } else { supply },
    )
}

fn powder(side: Side, movement: Move, roll: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]),
        mon(EEVEE, [SPLASH]).item(item::BRIGHTPOWDER),
    )?;
    b.accuracy_roll(side, roll)
        .optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), usize::from(roll == 0));
    let take = can_take(side) && roll == 0;
    held(&b, side, if take { item::BRIGHTPOWDER } else { NO_ITEM })?;
    held(
        &b,
        side.other(),
        if take { NO_ITEM } else { item::BRIGHTPOWDER },
    )
}
