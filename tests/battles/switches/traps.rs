use super::*;

fn trap(side: Side, movement: Move) -> Result<Battle> {
    let target = [mon(MEW, [SPLASH, BATON_PASS]), mon(EEVEE, [SPLASH])];
    let source = [
        mon(SNORLAX, [movement, SPLASH, BATON_PASS]).level(30),
        mon(PIKACHU, [SPLASH]),
    ];
    let mut b = battle(side, target, source)?;
    play(&mut b, side, SPLASH, movement)?;
    Ok(b)
}

fn blocked(b: &Battle, side: Side) -> Result<bool> {
    let active = b.state().active(side);
    let trapped = active.wrap_turns > 0 || b.state().active(side.other()).mean_look();
    let check = b.check_action(side, switch(3 - active.slot));
    if let Err(error) = &check {
        assert!(error.to_string().contains("trapped"), "{error}");
    }
    assert_eq!(check.is_err(), trapped);
    Ok(trapped)
}

fn escape(side: Side, movement: Move, expected: bool) -> Result<()> {
    let b = trap(side, movement)?;
    b.check_action(side.other(), switch(2))?;
    assert_eq!(blocked(&b, side)?, expected);
    Ok(())
}

fn departure(
    side: Side,
    movement: Move,
    target: Action,
    source: Action,
    retained: bool,
) -> Result<()> {
    let mut b = trap(side, movement)?;
    assert!(blocked(&b, side)?);
    let t = play(&mut b, side, target, source)?;
    let user = t.after.active(side);
    assert_eq!(user.slot, if target == SPLASH.into() { 1 } else { 2 });
    assert_eq!(
        t.after.active(side.other()).slot,
        if source == SPLASH.into() { 1 } else { 2 }
    );
    assert_eq!(blocked(&b, side)?, retained);
    if !retained {
        assert_eq!(user.hp, t.before_residual.active(side).hp);
    }
    Ok(())
}

both_sides!(a_plain_attack_allows_a_switch, escape(TACKLE, false));
both_sides!(
    a_ground_attack_without_binding_allows_a_switch,
    escape(MUD_SLAP, false)
);
gen3_only! {
    both_sides!(sand_tomb_prevents_a_normal_switch,escape(SAND_TOMB,true), ignore_both = "Sand Tomb deals damage without trapping. See docs/regressions.md.");
}

both_sides!(mean_look_prevents_a_normal_switch, escape(MEAN_LOOK, true));
both_sides!(
    mean_look_continues_if_the_source_stays,
    departure(MEAN_LOOK, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    mean_look_ends_when_the_source_switches,
    departure(MEAN_LOOK, SPLASH.into(), switch(2), false)
);
both_sides!(
    mean_look_when_the_source_uses_baton_pass,
    departure(MEAN_LOOK, SPLASH.into(), BATON_PASS.into(), true)
);
both_sides!(
    mean_look_when_the_target_uses_baton_pass,
    departure(MEAN_LOOK, BATON_PASS.into(), SPLASH.into(), true)
);

both_sides!(
    spider_web_prevents_a_normal_switch,
    escape(SPIDER_WEB, true)
);
both_sides!(
    spider_web_continues_if_the_source_stays,
    departure(SPIDER_WEB, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    spider_web_ends_when_the_source_switches,
    departure(SPIDER_WEB, SPLASH.into(), switch(2), false)
);
both_sides!(
    spider_web_when_the_source_uses_baton_pass,
    departure(SPIDER_WEB, SPLASH.into(), BATON_PASS.into(), true)
);
both_sides!(
    spider_web_when_the_target_uses_baton_pass,
    departure(SPIDER_WEB, BATON_PASS.into(), SPLASH.into(), true)
);

both_sides!(wrap_prevents_a_normal_switch, escape(WRAP, true));
both_sides!(
    wrap_continues_if_the_source_stays,
    departure(WRAP, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    wrap_ends_when_the_source_switches,
    departure(WRAP, SPLASH.into(), switch(2), false)
);
both_sides!(
    wrap_when_the_source_uses_baton_pass,
    departure(WRAP, SPLASH.into(), BATON_PASS.into(), false)
);
both_sides!(
    wrap_when_the_target_uses_baton_pass,
    departure(WRAP, BATON_PASS.into(), SPLASH.into(), false)
);

both_sides!(fire_spin_prevents_a_normal_switch, escape(FIRE_SPIN, true));
both_sides!(
    fire_spin_continues_if_the_source_stays,
    departure(FIRE_SPIN, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    fire_spin_ends_when_the_source_switches,
    departure(FIRE_SPIN, SPLASH.into(), switch(2), false)
);
both_sides!(
    fire_spin_when_the_source_uses_baton_pass,
    departure(FIRE_SPIN, SPLASH.into(), BATON_PASS.into(), false)
);
both_sides!(
    fire_spin_when_the_target_uses_baton_pass,
    departure(FIRE_SPIN, BATON_PASS.into(), SPLASH.into(), false)
);

both_sides!(whirlpool_prevents_a_normal_switch, escape(WHIRLPOOL, true));
both_sides!(
    whirlpool_continues_if_the_source_stays,
    departure(WHIRLPOOL, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    whirlpool_ends_when_the_source_switches,
    departure(WHIRLPOOL, SPLASH.into(), switch(2), false)
);
both_sides!(
    whirlpool_when_the_source_uses_baton_pass,
    departure(WHIRLPOOL, SPLASH.into(), BATON_PASS.into(), false)
);
both_sides!(
    whirlpool_when_the_target_uses_baton_pass,
    departure(WHIRLPOOL, BATON_PASS.into(), SPLASH.into(), false)
);

both_sides!(bind_prevents_a_normal_switch, escape(BIND, true));
both_sides!(
    bind_continues_if_the_source_stays,
    departure(BIND, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    bind_ends_when_the_source_switches,
    departure(BIND, SPLASH.into(), switch(2), false)
);
both_sides!(
    bind_when_the_source_uses_baton_pass,
    departure(BIND, SPLASH.into(), BATON_PASS.into(), false)
);
both_sides!(
    bind_when_the_target_uses_baton_pass,
    departure(BIND, BATON_PASS.into(), SPLASH.into(), false)
);

both_sides!(clamp_prevents_a_normal_switch, escape(CLAMP, true));
both_sides!(
    clamp_continues_if_the_source_stays,
    departure(CLAMP, SPLASH.into(), SPLASH.into(), true)
);
both_sides!(
    clamp_ends_when_the_source_switches,
    departure(CLAMP, SPLASH.into(), switch(2), false)
);
both_sides!(
    clamp_when_the_source_uses_baton_pass,
    departure(CLAMP, SPLASH.into(), BATON_PASS.into(), false)
);
both_sides!(
    clamp_when_the_target_uses_baton_pass,
    departure(CLAMP, BATON_PASS.into(), SPLASH.into(), false)
);
