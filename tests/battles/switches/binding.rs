use super::*;

fn pair(side: Side, movement: Move) -> Result<Battle> {
    battle(
        side,
        mon(MEW, [SPLASH, SUBSTITUTE, RAPID_SPIN]),
        mon(SNORLAX, [movement, SPLASH]).level(25),
    )
}

fn first(side: Side, movement: Move, choice: Move, bound: bool) -> Result<()> {
    let mut b = pair(side, movement)?;
    let t = play(&mut b, side, choice, movement)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].hit_substitute, choice == SUBSTITUTE);
    assert_eq!(t.after.active(side).wrap_turns > 0, bound);
    Ok(())
}

fn next(side: Side, movement: Move, choice: Move, bound: bool, loss: bool) -> Result<()> {
    let mut b = pair(side, movement)?;
    let t = play(&mut b, side, SPLASH, movement)?;
    assert!(t.after.active(side).wrap_turns >= 2);
    let t = play(&mut b, side, choice, SPLASH)?;
    if choice == SUBSTITUTE {
        assert!(t.after.active(side).behind_substitute());
    }
    let user = t.after.active(side);
    assert_eq!(user.wrap_turns > 0, bound);
    let damage = t.before_residual.active(side).hp - user.hp;
    assert_eq!(damage, if loss { user.max_hp / 16 } else { 0 });
    Ok(())
}

both_sides!(
    wrap_cannot_start_through_a_substitute,
    first(WRAP, SUBSTITUTE, false)
);
both_sides!(
    wrap_starts_against_an_exposed_member,
    first(WRAP, SPLASH, true)
);
both_sides!(
    wrap_when_the_target_uses_substitute,
    next(WRAP, SUBSTITUTE, false, false)
);
both_sides!(
    wrap_keeps_the_target_trapped_after_splash,
    next(WRAP, SPLASH, true, true)
);
both_sides!(
    rapid_spin_releases_the_target_of_wrap,
    next(WRAP, RAPID_SPIN, false, false)
);

both_sides!(
    fire_spin_cannot_start_through_a_substitute,
    first(FIRE_SPIN, SUBSTITUTE, false)
);
both_sides!(
    fire_spin_starts_against_an_exposed_member,
    first(FIRE_SPIN, SPLASH, true)
);
both_sides!(
    fire_spin_when_the_target_uses_substitute,
    next(FIRE_SPIN, SUBSTITUTE, false, false)
);
both_sides!(
    fire_spin_keeps_the_target_trapped_after_splash,
    next(FIRE_SPIN, SPLASH, true, true)
);
both_sides!(
    rapid_spin_releases_the_target_of_fire_spin,
    next(FIRE_SPIN, RAPID_SPIN, false, false)
);

both_sides!(
    whirlpool_cannot_start_through_a_substitute,
    first(WHIRLPOOL, SUBSTITUTE, false)
);
both_sides!(
    whirlpool_starts_against_an_exposed_member,
    first(WHIRLPOOL, SPLASH, true)
);
both_sides!(
    whirlpool_when_the_target_uses_substitute,
    next(WHIRLPOOL, SUBSTITUTE, false, false)
);
both_sides!(
    whirlpool_keeps_the_target_trapped_after_splash,
    next(WHIRLPOOL, SPLASH, true, true)
);
both_sides!(
    rapid_spin_releases_the_target_of_whirlpool,
    next(WHIRLPOOL, RAPID_SPIN, false, false)
);

both_sides!(
    bind_cannot_start_through_a_substitute,
    first(BIND, SUBSTITUTE, false)
);
both_sides!(
    bind_starts_against_an_exposed_member,
    first(BIND, SPLASH, true)
);
both_sides!(
    bind_when_the_target_uses_substitute,
    next(BIND, SUBSTITUTE, false, false)
);
both_sides!(
    bind_keeps_the_target_trapped_after_splash,
    next(BIND, SPLASH, true, true)
);
both_sides!(
    rapid_spin_releases_the_target_of_bind,
    next(BIND, RAPID_SPIN, false, false)
);

both_sides!(
    clamp_cannot_start_through_a_substitute,
    first(CLAMP, SUBSTITUTE, false)
);
both_sides!(
    clamp_starts_against_an_exposed_member,
    first(CLAMP, SPLASH, true)
);
both_sides!(
    clamp_when_the_target_uses_substitute,
    next(CLAMP, SUBSTITUTE, false, false)
);
both_sides!(
    clamp_keeps_the_target_trapped_after_splash,
    next(CLAMP, SPLASH, true, true)
);
both_sides!(
    rapid_spin_releases_the_target_of_clamp,
    next(CLAMP, RAPID_SPIN, false, false)
);
