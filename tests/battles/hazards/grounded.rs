use super::*;

fn entry(side: Side, setup: Move, species: Species, change: Action, divisor: u16) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH, BATON_PASS]), mon(species, [SPLASH])],
        mon(FORRETRESS, [SPIKES, SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(t.after.active(side).spikes, u8::from(setup == SPIKES));
    assert_eq!(t.after.active(side.other()).spikes, 0);
    let t = play(&mut b, side, change, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.slot, 2);
    assert_eq!(
        active.max_hp - active.hp,
        active.max_hp.checked_div(divisor).unwrap_or(0)
    );
    Ok(())
}

both_sides!(
    grounded_member_loses_an_eighth,
    entry(SPIKES, EEVEE, switch(2), 8)
);
both_sides!(
    grounded_member_takes_no_damage_on_a_clear_field,
    entry(SPLASH, EEVEE, switch(2), 0)
);
both_sides!(
    flying_type_avoids_spikes,
    entry(SPIKES, PIDGEY, switch(2), 0)
);
both_sides!(
    baton_pass_triggers_spikes,
    entry(SPIKES, EEVEE, BATON_PASS.into(), 8)
);
both_sides!(
    baton_pass_to_a_flying_type_avoids_spikes,
    entry(SPIKES, PIDGEY, BATON_PASS.into(), 0)
);

fn layers(side: Side, times: u8, divisor: u16) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [SPLASH, BATON_PASS]),
            mon(EEVEE, [SPLASH, RAPID_SPIN]),
        ],
        mon(FORRETRESS, [SPIKES, SPLASH]),
    )?;
    for _ in 0..times {
        play(&mut b, side, SPLASH, SPIKES)?;
    }
    let t = play(&mut b, side, BATON_PASS, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.slot, 2);
    assert_eq!(active.max_hp - active.hp, active.max_hp / divisor);
    let expected = if crate::GEN == 3 { times.min(3) } else { 1 };
    assert_eq!(active.spikes, expected);

    let cleared = play(&mut b, side, RAPID_SPIN, SPLASH)?;
    assert_eq!(cleared.after.active(side).spikes, 0);
    Ok(())
}

both_sides!(one_layer_costs_one_eighth, layers(1, 8));
core_only! {
    both_sides!(second_attempt_cannot_stack_spikes, layers(2,8));
}
gen3_only! {
    both_sides!(two_layers_cost_one_sixth, layers(2,6), ignore_both = "Gen3 still has one layer of Spikes. See docs/regressions.md.");
    both_sides!(three_layers_cost_one_quarter, layers(3,4), ignore_both = "Gen3 still has one layer of Spikes. See docs/regressions.md.");
    both_sides!(fourth_attempt_does_not_increase_damage, layers(4,4), ignore_both = "Gen3 still has one layer of Spikes. See docs/regressions.md.");
}
