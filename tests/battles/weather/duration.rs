use super::*;

fn duration(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [setup, SPLASH]), mon(EEVEE, [SPLASH]))?;
    let end = match setup {
        SUNNY_DAY => "TheSunlightFaded",
        RAIN_DANCE => "TheRainStopped",
        SANDSTORM => "TheSandstormSubsided",
        HAIL => "TheHailStopped",
        _ => unreachable!(),
    };
    for n in 1..=6 {
        let t = play(&mut b, side, if n == 1 { setup } else { SPLASH }, SPLASH)?;
        assert_eq!(
            t.before_residual.weather,
            if n <= 5 {
                condition(setup)
            } else {
                Weather::Clear
            }
        );
        assert_eq!(
            t.after.weather,
            if n < 5 {
                condition(setup)
            } else {
                Weather::Clear
            }
        );
        assert_eq!(t.after.weather_turns, 5u8.saturating_sub(n));
        assert_eq!(t.messages.contains(end), n == 5);
        for s in [Player, Opponent] {
            let mon = t.before_residual.active(s);
            assert_eq!(
                mon.hp - t.after.active(s).hp,
                if n < 5 { tick(setup, mon.max_hp) } else { 0 }
            );
        }
    }
    Ok(())
}
fn repeat(side: Side, setup: Move, turn: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [setup, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    for _ in 2..turn {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let t = play(&mut b, side, setup, SPLASH)?;
    let reset = turn == 6 || crate::GEN == 2 && matches!(setup, SUNNY_DAY | RAIN_DANCE);
    assert_eq!(
        t.before.active(side).pp(setup) - t.after.active(side).pp(setup),
        1
    );
    assert_eq!(t.after.weather_turns, if reset { 4 } else { 5 - turn });
    assert_eq!(
        t.after.weather,
        if reset || turn < 5 {
            condition(setup)
        } else {
            Weather::Clear
        }
    );
    Ok(())
}
both_sides!(sun_lasts_five_turns, duration(SUNNY_DAY));
both_sides!(rain_lasts_five_turns, duration(RAIN_DANCE));
both_sides!(sand_lasts_five_turns, duration(SANDSTORM));
both_sides!(
    sun_again_on_turn_2,
    repeat(SUNNY_DAY, 2),
    ignore_gen3 = "Gen3 renews active rain or sun. See docs/regressions.md."
);
both_sides!(
    sun_again_on_turn_5,
    repeat(SUNNY_DAY, 5),
    ignore_gen3 = "Gen3 renews active rain or sun. See docs/regressions.md."
);
both_sides!(sun_again_on_turn_6, repeat(SUNNY_DAY, 6));
both_sides!(
    rain_again_on_turn_2,
    repeat(RAIN_DANCE, 2),
    ignore_gen3 = "Gen3 renews active rain or sun. See docs/regressions.md."
);
both_sides!(
    rain_again_on_turn_5,
    repeat(RAIN_DANCE, 5),
    ignore_gen3 = "Gen3 renews active rain or sun. See docs/regressions.md."
);
both_sides!(rain_again_on_turn_6, repeat(RAIN_DANCE, 6));
both_sides!(sand_again_on_turn_2, repeat(SANDSTORM, 2));
both_sides!(sand_again_on_turn_5, repeat(SANDSTORM, 5));
both_sides!(sand_again_on_turn_6, repeat(SANDSTORM, 6));

gen3_only! {
    both_sides!(hail_lasts_five_turns, duration(HAIL));
    both_sides!(hail_again_on_turn_2, repeat(HAIL, 2));
    both_sides!(hail_again_on_turn_5, repeat(HAIL, 5));
    both_sides!(hail_again_on_turn_6, repeat(HAIL, 6));
}
