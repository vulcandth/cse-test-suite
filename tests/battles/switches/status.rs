use super::*;

fn health(side: Side, original: Status, next: Status, change: Action, divisor: u16) -> Result<()> {
    let team = [
        mon(MEW, [SPLASH, BATON_PASS]).status(original),
        mon(EEVEE, [SPLASH]).status(next),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let outgoing = t.after.active(side).hp;
    let t = play(&mut b, side, change, SPLASH)?;
    let reserve = t.after.active(side);
    assert_eq!(reserve.slot, 2);
    assert_eq!(b.party(side, 1)?.hp, outgoing);
    assert_eq!(b.party(side, 1)?.status, original);
    assert_eq!(reserve.status, next);
    let damage = reserve.max_hp.checked_div(divisor).unwrap_or(0);
    assert_eq!(reserve.max_hp - reserve.hp, damage);
    Ok(())
}

both_sides!(
    switch_leaves_burn_on_the_bench,
    health(Status::Burn, Status::Healthy, switch(2), 0)
);
both_sides!(
    switch_to_a_member_with_burn,
    health(Status::Healthy, Status::Burn, switch(2), 8)
);

both_sides!(
    switch_leaves_poison_on_the_bench,
    health(Status::Poison, Status::Healthy, switch(2), 0)
);
both_sides!(
    switch_to_a_member_with_poison,
    health(Status::Healthy, Status::Poison, switch(2), 8)
);

both_sides!(
    switch_keeps_the_reserves_sleep_count,
    health(Status::Healthy, Status::Sleep(3), switch(2), 0)
);
both_sides!(
    switch_keeps_the_reserves_paralysis,
    health(Status::Healthy, Status::Paralysis, switch(2), 0)
);

both_sides!(
    baton_pass_leaves_burn_on_the_bench,
    health(Status::Burn, Status::Healthy, BATON_PASS.into(), 0)
);
both_sides!(
    baton_pass_to_a_member_with_burn,
    health(Status::Healthy, Status::Burn, BATON_PASS.into(), 8)
);

both_sides!(
    baton_pass_leaves_poison_on_the_bench,
    health(Status::Poison, Status::Healthy, BATON_PASS.into(), 0)
);
both_sides!(
    baton_pass_to_a_member_with_poison,
    health(Status::Healthy, Status::Poison, BATON_PASS.into(), 8)
);

both_sides!(
    baton_pass_keeps_the_reserves_sleep_count,
    health(Status::Healthy, Status::Sleep(3), BATON_PASS.into(), 0)
);
both_sides!(
    baton_pass_keeps_the_reserves_paralysis,
    health(Status::Healthy, Status::Paralysis, BATON_PASS.into(), 0)
);

fn recalled(side: Side, leave: bool) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [SPLASH]).status(Status::Toxic),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).toxic_count, 2);
    let hp = t.after.active(side).hp;
    if leave {
        play(&mut b, side, switch(2), SPLASH)?;
        play(&mut b, side, switch(1), SPLASH)?;
    } else {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let active = b.state().active(side);
    let damage = match (leave, crate::GEN) {
        (false, _) => 3 * (active.max_hp / 16),
        (true, 2) => active.max_hp / 8,
        (true, _) => active.max_hp / 16,
    };
    assert_eq!(hp - active.hp, damage);
    Ok(())
}

core_only! {
    both_sides!(poison_damage_on_return, recalled(true));
}
gen3_only! {
    both_sides!(poison_damage_on_return, recalled(true), ignore_both = "Gen3 converts bad poison to ordinary poison. See docs/regressions.md.");
}
both_sides!(poison_damage_on_the_third_active_turn, recalled(false));

fn ordinary_poison(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        [
            mon(MEW, [SPLASH]).status(Status::Poison),
            mon(EEVEE, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    let hp = t.after.active(side).hp;
    play(&mut b, side, switch(2), SPLASH)?;
    let t = play(&mut b, side, switch(1), SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(user.status, Status::Poison);
    assert_eq!(hp - user.hp, user.max_hp / 8);
    Ok(())
}

both_sides!(ordinary_poison_on_return, ordinary_poison());
