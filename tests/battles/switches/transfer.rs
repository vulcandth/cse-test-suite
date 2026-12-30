use super::*;

fn residual(
    side: Side,
    effect: Move,
    change: Action,
    recipient: Species,
    divisor: u16,
) -> Result<()> {
    let team = [mon(MEW, [SPLASH, BATON_PASS]), mon(recipient, [SPLASH])];
    let caster = mon(GASTLY, [effect, SPLASH]).level(20);
    let mut b = battle(side, team, caster)?;
    if effect == LEECH_SEED {
        b.accuracy_roll(side.other(), 0);
    }
    let first = play(&mut b, side, SPLASH, effect)?;
    let affliction = |user: &Active| match effect {
        LEECH_SEED => user.seeded(),
        CURSE => user.cursed(),
        _ => unreachable!(),
    };
    assert!(affliction(first.after.active(side)));
    let next = play(&mut b, side, change, SPLASH)?;
    let reserve = next.after.active(side);
    assert_eq!(reserve.slot, 2);
    assert_eq!(affliction(reserve), divisor > 0);
    let loss = reserve.max_hp.checked_div(divisor).unwrap_or(0);
    assert_eq!(reserve.max_hp - reserve.hp, loss);
    Ok(())
}

fn confusion(side: Side, change: Action, expected: u8) -> Result<()> {
    let team = [mon(MEW, [SPLASH, BATON_PASS]), mon(SMEARGLE, [SPLASH])];
    let mut b = battle(side, team, mon(SNORLAX, [CONFUSE_RAY, SPLASH]))?;
    b.optional_rolls([3, 3, 3]);
    let t = play(&mut b, side, SPLASH, CONFUSE_RAY)?;
    assert_eq!(t.after.active(side).confusion_turns, 5);
    if change == Action::from(BATON_PASS) {
        b.optional_rolls([255]);
    }
    let t = play(&mut b, side, change, SPLASH)?;
    let reserve = t.after.active(side);
    assert_eq!(reserve.slot, 2);
    assert_eq!(reserve.confused(), expected > 0);
    assert_eq!(reserve.confusion_turns, expected);
    Ok(())
}

fn substitute(side: Side, change: Action, retained: bool) -> Result<()> {
    let team = [mon(MEW, [SUBSTITUTE, BATON_PASS]), mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, team, mon(SNORLAX, [SEISMIC_TOSS]).level(18))?;
    let t = play(&mut b, side, SUBSTITUTE, SEISMIC_TOSS)?;
    let left = t.before.active(side).max_hp / 4 - 18;
    assert!(left > 18);
    assert_eq!(t.after.active(side).substitute_hp, left);
    let t = play(&mut b, side, change, SEISMIC_TOSS)?;
    let hit = &t.hits[0];
    assert_eq!(hit.target_slot, 2);
    assert_eq!(hit.hit_substitute, retained);
    assert_eq!(hit.substitute_before, if retained { left } else { 0 });
    assert_eq!(hit.damage(), if retained { 0 } else { 18 });
    assert_eq!(
        t.after.active(side).substitute_hp,
        if retained { left - 18 } else { 0 }
    );
    Ok(())
}

fn focus(side: Side, change: Action, retained: bool) -> Result<()> {
    let team = [
        mon(MEW, [FOCUS_ENERGY, BATON_PASS]),
        mon(MAGIKARP, [SPLASH]),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, FOCUS_ENERGY, SPLASH)?;
    assert!(t.after.active(side).focused());
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(t.after.active(side).focused(), retained);
    Ok(())
}

both_sides!(
    baton_pass_transfers_curse_damage,
    residual(CURSE, BATON_PASS.into(), EEVEE, 4)
);
both_sides!(
    a_switch_removes_curse_damage,
    residual(CURSE, switch(2), EEVEE, 0)
);
both_sides!(
    baton_pass_transfers_leech_seed_damage,
    residual(LEECH_SEED, BATON_PASS.into(), EEVEE, 8)
);
both_sides!(
    a_switch_removes_leech_seed_damage,
    residual(LEECH_SEED, switch(2), EEVEE, 0)
);
both_sides!(
    a_grass_type_inherits_leech_seed,
    residual(LEECH_SEED, BATON_PASS.into(), CHIKORITA, 8)
);
both_sides!(
    a_grass_type_avoids_leech_seed_on_a_switch,
    residual(LEECH_SEED, switch(2), CHIKORITA, 0)
);
both_sides!(
    baton_pass_keeps_remaining_confusion,
    confusion(BATON_PASS.into(), 4)
);
both_sides!(
    a_switch_removes_remaining_confusion,
    confusion(switch(2), 0)
);
both_sides!(
    a_damaged_substitute_keeps_its_hp,
    substitute(BATON_PASS.into(), true)
);
both_sides!(
    a_switch_exposes_the_reserve_to_the_next_hit,
    substitute(switch(2), false)
);
both_sides!(
    baton_pass_keeps_focus_energy,
    focus(BATON_PASS.into(), true)
);
both_sides!(a_switch_removes_focus_energy, focus(switch(2), false));
