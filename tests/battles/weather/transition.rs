use super::*;

fn change(side: Side, first: Move, next: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [first, next]), mon(EEVEE, [SPLASH]))?;
    play(&mut b, side, first, SPLASH)?;
    let t = play(&mut b, side, next, SPLASH)?;
    assert_eq!(t.before.weather, condition(first));
    assert_eq!(t.after.weather, condition(next));
    assert_eq!(t.after.weather_turns, 4);
    let target = t.before.active(side.other());
    assert_eq!(
        target.hp - t.after.active(side.other()).hp,
        tick(next, target.max_hp)
    );
    Ok(())
}

fn last(side: Side, setup: Move, spare: u16) -> Result<()> {
    let hp = tick(setup, 130) + spare;
    let mut b = battle(side, mon(EEVEE, [SPLASH]).hp(hp), mon(MEW, [setup]))?;
    let t = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(t.before.active(side).max_hp, 130);
    assert_eq!(t.after.active(side).hp, spare);
    let outcome = if spare != 0 {
        Outcome::InProgress
    } else if side == Player {
        Outcome::Lost
    } else {
        Outcome::Won
    };
    assert_eq!(t.after.outcome, outcome);
    Ok(())
}
both_sides!(
    sun_replaces_sand_before_damage,
    change(SANDSTORM, SUNNY_DAY)
);
both_sides!(
    rain_replaces_sand_before_damage,
    change(SANDSTORM, RAIN_DANCE)
);
both_sides!(sand_ends_the_battle_at_the_threshold, last(SANDSTORM, 0));
both_sides!(sand_leaves_one_hp_above_the_threshold, last(SANDSTORM, 1));

gen3_only! {
    both_sides!(hail_replaces_sand_before_damage, change(SANDSTORM, HAIL));
    both_sides!(sun_replaces_hail_before_damage, change(HAIL, SUNNY_DAY));
    both_sides!(rain_replaces_hail_before_damage, change(HAIL, RAIN_DANCE));
    both_sides!(sand_replaces_hail_before_damage, change(HAIL, SANDSTORM));
    both_sides!(hail_ends_the_battle_at_the_threshold, last(HAIL, 0));
    both_sides!(hail_leaves_one_hp_above_the_threshold, last(HAIL, 1));
}

fn recall(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(EEVEE, [SPLASH]), mon(MEW, [SPLASH])],
        mon(SNORLAX, [setup, SPLASH]),
    )?;
    let first = play(&mut b, side, SPLASH, setup)?;
    let hp = first.after.active(side).hp;
    assert_eq!(hp, 130 - tick(setup, 130));
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(b.party(side, 1)?.hp, hp);
    let max = t.after.active(side).max_hp;
    assert_eq!(t.after.active(side).hp, max - tick(setup, max));
    let t = play(&mut b, side, switch(1), SPLASH)?;
    assert_eq!(t.before_residual.active(side).hp, hp);
    assert_eq!(t.after.active(side).hp, hp - tick(setup, 130));
    Ok(())
}
both_sides!(sand_follows_the_active_member, recall(SANDSTORM));
gen3_only! {
    both_sides!(hail_follows_the_active_member, recall(HAIL));
}
