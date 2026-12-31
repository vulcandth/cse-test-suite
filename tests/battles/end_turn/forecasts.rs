//! Future Sight and Doom Desire share one delayed attack per side.
use super::*;

fn caster() -> Mon {
    mon(MEW, [FUTURE_SIGHT, DOOM_DESIRE, SPLASH])
}

fn pending(b: &Battle, side: Side, count: u8, movement: Move) -> Result<()> {
    let emu = b.emulator();
    assert_eq!(emu.byte(&side.var("FutureSightCount"))?, count);
    let id = emu.byte(&side.var("FutureSightMove"))?;
    assert_eq!(emu.move_from_id(id)?, movement);
    Ok(())
}

fn impact(t: &Turn, side: Side, movement: Move, slot: u8) {
    let mut hits = t.hits_by(side);
    let hit = hits.next().unwrap();
    assert_eq!(hit.movement, movement);
    assert_eq!(hit.target_slot, slot);
    assert_eq!(hit.damage(), if movement == FUTURE_SIGHT { 37 } else { 54 });
    assert!(!hit.critical);
    assert!(hits.next().is_none());
}

fn opposite(side: Side, change: bool) -> Result<()> {
    let mut b = battle(
        side,
        [caster(), mon(UMBREON, [SPLASH])],
        [caster(), mon(SNORLAX, [SPLASH])],
    )?;
    let other = side.other();
    let t = play(&mut b, side, DOOM_DESIRE, FUTURE_SIGHT)?;
    assert!(t.hits.is_empty());
    t.messages.assert_has("ChoseDoomDesireText");
    t.messages.assert_has("ForesawAttackText");
    pending(&b, side, 3, DOOM_DESIRE)?;
    pending(&b, other, 3, FUTURE_SIGHT)?;
    if change {
        b.turn(switch(2), switch(2))?;
    } else {
        b.turn(SPLASH, SPLASH)?;
    }
    pending(&b, side, 2, DOOM_DESIRE)?;
    pending(&b, other, 2, FUTURE_SIGHT)?;
    let t = b.turn(SPLASH, SPLASH)?;
    let slot = 1 + u8::from(change);
    impact(&t, side, DOOM_DESIRE, slot);
    impact(&t, other, FUTURE_SIGHT, slot);
    assert_eq!(b.party(side, 1)?.pp(DOOM_DESIRE), 4);
    assert_eq!(b.party(other, 1)?.pp(FUTURE_SIGHT), 14);
    pending(&b, side, 0, NO_MOVE)?;
    pending(&b, other, 0, NO_MOVE)?;
    Ok(())
}
both_sides!(opposite_attacks_arrive_together, opposite(false));
both_sides!(the_replacements_take_the_original_damage, opposite(true));

fn same(side: Side, first: Move, second: Move) -> Result<()> {
    let mut b = battle(side, caster(), caster())?;
    play(&mut b, side, first, SPLASH)?;
    let t = play(&mut b, side, second, SPLASH)?;
    assert!(t.hits.is_empty());
    pending(&b, side, 2, first)?;
    assert_eq!(t.after.active(side).pp(DOOM_DESIRE), 4);
    assert_eq!(t.after.active(side).pp(FUTURE_SIGHT), 14);
    impact(&b.turn(SPLASH, SPLASH)?, side, first, 1);
    pending(&b, side, 0, NO_MOVE)?;
    play(&mut b, side, second, SPLASH)?;
    pending(&b, side, 3, second)?;
    b.turn(SPLASH, SPLASH)?;
    impact(&b.turn(SPLASH, SPLASH)?, side, second, 1);
    pending(&b, side, 0, NO_MOVE)?;
    Ok(())
}
both_sides!(
    doom_desire_cannot_replace_future_sight,
    same(FUTURE_SIGHT, DOOM_DESIRE)
);
both_sides!(
    future_sight_cannot_replace_doom_desire,
    same(DOOM_DESIRE, FUTURE_SIGHT)
);

fn accuracy(side: Side, roll: u8, lands: bool) -> Result<()> {
    let mut b = battle(side, caster(), caster())?;
    let opening = play(&mut b, side, DOOM_DESIRE, SPLASH)?;
    assert!(opening.accuracy_checks.is_empty());
    b.turn(SPLASH, SPLASH)?;
    let t = b.accuracy_roll(side, roll).turn(SPLASH, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(lands));
    assert_eq!(t.after.active(side).pp(DOOM_DESIRE), 4);
    pending(&b, side, 0, NO_MOVE)?;
    Ok(())
}
both_sides!(last_doom_desire_hit, accuracy(215, true));
both_sides!(first_doom_desire_miss, accuracy(216, false));
