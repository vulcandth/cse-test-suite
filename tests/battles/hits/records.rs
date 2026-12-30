use super::*;

fn exchange(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [TACKLE]), mon(SNORLAX, [SCRATCH]))?;
    let t = play(&mut b, side, TACKLE, SCRATCH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 2);
    for (&h, (user, movement)) in t.hits.iter().zip([(side, TACKLE), (side.other(), SCRATCH)]) {
        assert_eq!(
            (h.user, h.movement, h.target, h.target_slot),
            (user, movement, user.other(), 1)
        );
        assert_eq!(h.hp_before, t.before.active(h.target).hp);
        assert_eq!(h.hp_after, t.after.active(h.target).hp);
        assert!(h.damage() > 0);
    }
    Ok(())
}
both_sides!(faster_side_hits_first, exchange());

fn damage(side: Side, movement: Move, hp: u16, remaining: u16) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]), mon(EEVEE, [SPLASH]).hp(hp))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    assert_eq!(h.hp_before, hp);
    assert_eq!(h.hp_after, remaining);
    assert_eq!(h.damage(), hp - remaining);
    assert_eq!(h.survival, None);
    assert_eq!(t.after.active(side.other()).hp, remaining);
    Ok(())
}
both_sides!(
    nonlethal_hit_retains_full_damage,
    damage(DRAGON_RAGE, 41, 1)
);
both_sides!(damage_cannot_exceed_remaining_hp, damage(DRAGON_RAGE, 5, 0));
both_sides!(false_swipe_can_do_zero_damage, damage(FALSE_SWIPE, 1, 1));
both_sides!(false_swipe_leaves_one_hp, damage(FALSE_SWIPE, 2, 1));
both_sides!(tackle_removes_last_hp, damage(TACKLE, 1, 0));

fn skip(side: Side, movement: Move, target: Species, response: Move, count: usize) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]), mon(target, [response]).hp(1))?;
    let t = play(&mut b, side, movement, response)?;
    assert_eq!(t.hits.len(), count);
    assert_eq!(
        t.after.active(side.other()).hp,
        if count == 0 || response == ENDURE {
            1
        } else {
            0
        }
    );
    Ok(())
}
both_sides!(
    type_immunity_has_no_strike,
    skip(FALSE_SWIPE, GASTLY, SPLASH, 0)
);
both_sides!(
    neutral_target_registers_one_strike,
    skip(SCRATCH, EEVEE, SPLASH, 1)
);
both_sides!(protect_has_no_strike, skip(FALSE_SWIPE, EEVEE, PROTECT, 0));
both_sides!(endure_registers_the_strike, skip(SCRATCH, EEVEE, ENDURE, 1));

fn departure(side: Side, movement: Move, slot: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]),
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    let t = play(&mut b, side, movement, switch(2))?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    assert_eq!(h.target_slot, slot);
    assert!(h.damage() > 0);
    let active = t.after.active(side.other());
    assert_eq!(active.slot, 2);
    // The opponent's active HP is copied to its party record on withdrawal.
    let hp = if slot == active.slot {
        active.hp
    } else {
        b.party(side.other(), slot)?.hp
    };
    assert_eq!(hp, h.hp_after);
    Ok(())
}
both_sides!(pursuit_follows_departing_member, departure(PURSUIT, 1));
both_sides!(tackle_hits_replacement, departure(TACKLE, 2));

fn accuracy(side: Side, movement: Move, hits: usize, checks: usize) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]), mon(EEVEE, [SPLASH]))?;
    let t = play(b.optional_roll_for(ACCURACY, 255), side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), hits);
    assert_eq!(t.accuracy_checks.len(), checks);
    Ok(())
}
both_sides!(miss_has_one_roll_and_no_hit, accuracy(TACKLE, 0, 1));
both_sides!(guaranteed_hit_has_no_roll, accuracy(SWIFT, 1, 0));

fn indirect(side: Side, movement: Move, status: Status, count: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).status(status),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.after.active(side).hp < t.before.active(side).hp);
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.hits_by(side.other()).count(), 0);
    Ok(())
}
both_sides!(
    recoil_is_not_an_extra_strike,
    indirect(TAKE_DOWN, Status::Healthy, 1)
);
both_sides!(poison_is_not_a_strike, indirect(SPLASH, Status::Poison, 0));

fn delay(side: Side, again: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [FUTURE_SIGHT, SPLASH]),
        mon(SNORLAX, [SPLASH]),
    )?;
    let first = play(&mut b, side, FUTURE_SIGHT, SPLASH)?;
    assert!(first.hits.is_empty());
    let second = play(&mut b, side, again, SPLASH)?;
    assert!(second.hits.is_empty());
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    assert_eq!(
        (h.user, h.target, h.movement),
        (side, side.other(), FUTURE_SIGHT)
    );
    assert!(h.damage() > 0);
    assert_eq!(h.hp_after, t.after.active(h.target).hp);
    assert!(play(&mut b, side, SPLASH, SPLASH)?.hits.is_empty());
    Ok(())
}
both_sides!(future_sight_records_on_impact, delay(SPLASH));
both_sides!(second_future_sight_fails_while_pending, delay(FUTURE_SIGHT));
