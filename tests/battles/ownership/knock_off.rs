use super::*;

// Up to Gen IV the party record stays intact. Test the effect in battle
// separately so an implementation may track suppression with a flag.
fn power(side: Side, supply: Item) -> Result<()> {
    let damage = |item| -> Result<u16> {
        let mut b = battle(side, mon(MEW, [KNOCK_OFF]), mon(EEVEE, [SPLASH]).item(item))?;
        let t = attack(&mut b, side, KNOCK_OFF)?;
        Ok(t.hits[0].damage())
    };
    assert_eq!(damage(supply)?, damage(NO_ITEM)?);
    Ok(())
}

both_sides!(metal_coat_does_not_increase_power, power(METAL_COAT));
both_sides!(mail_does_not_increase_power, power(FLOWER_MAIL));
both_sides!(an_everstone_does_not_increase_power, power(EVERSTONE));

fn recovery(side: Side, movement: Move, item: Item, start: u16, restored: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]),
        mon(EEVEE, [SPLASH]).hp(start).item(item),
    )?;
    let t = attack(&mut b, side, movement)?;
    let damaged = t.hits[0].hp_after;
    assert!(damaged > 0 && damaged < start);
    if item == BERRY {
        assert!(damaged <= 65);
    }
    assert_eq!(t.after.active(side.other()).hp, damaged + restored);
    let used = item == BERRY && restored > 0;
    assert_eq!(
        b.party(side.other(), 1)?.item,
        if used { NO_ITEM } else { item }
    );
    held(&b, side, NO_ITEM)
}

both_sides!(
    stops_the_berry_before_recovery,
    recovery(KNOCK_OFF, BERRY, 66, 0)
);
both_sides!(
    a_regular_hit_allows_berry_recovery,
    recovery(POUND, BERRY, 66, 10)
);
both_sides!(
    stops_leftovers_on_the_hit_turn,
    recovery(KNOCK_OFF, LEFTOVERS, 110, 0)
);
both_sides!(
    a_regular_hit_allows_leftovers,
    recovery(POUND, LEFTOVERS, 110, 8)
);
both_sides!(
    an_ordinary_hit_on_an_empty_slot,
    recovery(POUND, NO_ITEM, 110, 0)
);
both_sides!(
    an_empty_slot_gives_no_recovery,
    recovery(KNOCK_OFF, NO_ITEM, 110, 0)
);

fn cover(side: Side, level: u8, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [KNOCK_OFF, SPLASH]).level(level),
        mon(EEVEE, [SUBSTITUTE, SPLASH]).item(LEFTOVERS),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, KNOCK_OFF, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    let covered = setup == SUBSTITUTE;
    assert_eq!(h.hit_substitute, covered);
    if covered {
        assert!(h.substitute_damage() > 0);
        assert_eq!(h.substitute_after == 0, level == 100);
    } else {
        assert!(h.damage() > 0);
    }
    assert_eq!(
        t.after.active(side.other()).hp,
        h.hp_after + if covered { 8 } else { 0 }
    );
    assert_eq!(b.party(side.other(), 1)?.item, LEFTOVERS);
    Ok(())
}

both_sides!(
    an_intact_substitute_protects_leftovers,
    cover(30, SUBSTITUTE)
);
both_sides!(
    a_broken_substitute_protects_leftovers,
    cover(100, SUBSTITUTE)
);
both_sides!(
    a_direct_hit_at_level_30,
    cover(30, SPLASH)
);
both_sides!(
    a_direct_hit_at_level_100,
    cover(100, SPLASH)
);

fn switch_back(side: Side, movement: Move, bench: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement, SPLASH]),
        [
            mon(EEVEE, [SPLASH]).hp(95).item(LEFTOVERS),
            mon(SNORLAX, [SPLASH]).hp(140).item(LEFTOVERS),
        ],
    )?;
    attack(&mut b, side, movement)?;
    if bench {
        let t = play(&mut b, side, SPLASH, switch(2))?;
        assert_eq!(t.after.active(side.other()).hp, 154);
        play(&mut b, side, SPLASH, switch(1))?;
    }
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let old = t.before.active(side.other()).hp;
    assert!(old <= 122);
    assert_eq!(
        t.after.active(side.other()).hp,
        old + if movement == KNOCK_OFF { 0 } else { 8 }
    );
    assert_eq!(b.party(side.other(), 1)?.item, LEFTOVERS);
    Ok(())
}

both_sides!(
    suppression_survives_a_switch,
    switch_back(KNOCK_OFF, true)
);
both_sides!(
    suppression_survives_an_idle_turn,
    switch_back(KNOCK_OFF, false)
);
both_sides!(
    a_regular_hit_allows_recovery_on_return,
    switch_back(POUND, true)
);
both_sides!(
    a_regular_hit_allows_recovery_next_turn,
    switch_back(POUND, false)
);

fn steal_after(movement: Move, theft: Move, item: Item) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [movement, theft]),
        mon(SNORLAX, [SPLASH]).item(item),
    )?;
    attack(&mut b, Player, movement)?;
    attack(&mut b, Player, theft)?;
    let taken = movement != KNOCK_OFF && item != FLOWER_MAIL;
    held(&b, Player, if taken { item } else { NO_ITEM })?;
    assert_eq!(
        b.party(Opponent, 1)?.item,
        if taken { NO_ITEM } else { item }
    );
    Ok(())
}

#[test]
fn suppression_blocks_thief() -> Result<()> {
    steal_after(KNOCK_OFF,THIEF,METAL_COAT)
}

#[test]
fn a_regular_hit_allows_thief() -> Result<()> {
    steal_after(POUND, THIEF, METAL_COAT)
}

#[test]
fn mail_is_still_safe_from_thief() -> Result<()> {
    steal_after(KNOCK_OFF, THIEF, FLOWER_MAIL)
}

#[test]
fn suppression_blocks_covet() -> Result<()> {
    steal_after(KNOCK_OFF,COVET,METAL_COAT)
}

#[test]
fn a_regular_hit_allows_covet() -> Result<()> {
    steal_after(POUND, COVET, METAL_COAT)
}

#[test]
fn mail_is_still_safe_from_covet() -> Result<()> {
    steal_after(KNOCK_OFF, COVET, FLOWER_MAIL)
}

// The suppression bit belongs to a party slot. Use identical species and
// items so neither value can identify the holder after a switch.
fn slots(side: Side, first_hit: Move) -> Result<()> {
    let holder = side.other();
    let team = vec![mon(EEVEE, [SPLASH]).hp(65).item(LEFTOVERS); 6];
    let mut b = battle(side, mon(MEW, [SPLASH, POUND, KNOCK_OFF]), team)?;
    attack(&mut b, side, first_hit)?;
    play(&mut b, side, SPLASH, switch(6))?;
    attack(&mut b, side, KNOCK_OFF)?;

    for (slot, suppressed) in [(5, false), (1, first_hit == KNOCK_OFF), (6, true)] {
        let t = play(&mut b, side, SPLASH, switch(slot))?;
        let user = t.after.active(holder);
        assert_eq!(user.slot, slot);
        assert_eq!(user.item, if suppressed { NO_ITEM } else { LEFTOVERS });
        assert_eq!(b.party(holder, slot)?.item, LEFTOVERS);
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        let before = t.before.active(holder).hp;
        assert_eq!(t.after.active(holder).hp, before + if suppressed { 0 } else { 8 });
    }
    Ok(())
}

both_sides!(knocking_off_the_sixth_slot_leaves_the_lead_alone, slots(POUND));
both_sides!(the_first_and_sixth_slots_stay_suppressed, slots(KNOCK_OFF));
