use super::*;
use TimeOfDay::{Day, Morning, Night};

fn restore(
    side: Side,
    species: Species,
    movement: Move,
    max: u16,
    start: u16,
    expected: u16,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(species, [movement]).hp(start),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let a = t.after.active(side);
    assert_eq!(a.max_hp, max);
    assert_eq!(a.hp, expected);
    assert_eq!(t.before.active(side).pp(movement), a.pp(movement) + 1);
    assert!(t.hits.is_empty());
    assert_eq!(t.messages.contains("HPIsFullText"), start == max);
    Ok(())
}
both_sides!(recover_last_hp, restore(MEW, RECOVER, 175, 1, 88));
both_sides!(recover_odd_half, restore(MEW, RECOVER, 175, 87, 174));
both_sides!(recover_fills_exactly, restore(MEW, RECOVER, 175, 88, 175));
both_sides!(recover_one_missing, restore(MEW, RECOVER, 175, 174, 175));
both_sides!(recover_full, restore(MEW, RECOVER, 175, 175, 175));
both_sides!(recover_even_half, restore(FERALIGATR, RECOVER, 160, 10, 90));
both_sides!(
    recover_crosses_byte,
    restore(CHANSEY, RECOVER, 325, 100, 262)
);
both_sides!(recover_missing_255, restore(CHANSEY, RECOVER, 325, 70, 232));
both_sides!(softboiled_last_hp, restore(MEW, SOFTBOILED, 175, 1, 88));
both_sides!(softboiled_odd_half, restore(MEW, SOFTBOILED, 175, 87, 174));
both_sides!(
    softboiled_fills_exactly,
    restore(MEW, SOFTBOILED, 175, 88, 175)
);
both_sides!(
    softboiled_one_missing,
    restore(MEW, SOFTBOILED, 175, 174, 175)
);
both_sides!(softboiled_full, restore(MEW, SOFTBOILED, 175, 175, 175));
both_sides!(
    softboiled_even_half,
    restore(FERALIGATR, SOFTBOILED, 160, 10, 90)
);
both_sides!(
    softboiled_crosses_byte,
    restore(CHANSEY, SOFTBOILED, 325, 100, 262)
);
both_sides!(
    softboiled_missing_255,
    restore(CHANSEY, SOFTBOILED, 325, 70, 232)
);
both_sides!(milk_drink_last_hp, restore(MEW, MILK_DRINK, 175, 1, 88));
both_sides!(milk_drink_odd_half, restore(MEW, MILK_DRINK, 175, 87, 174));
both_sides!(
    milk_drink_fills_exactly,
    restore(MEW, MILK_DRINK, 175, 88, 175)
);
both_sides!(
    milk_drink_one_missing,
    restore(MEW, MILK_DRINK, 175, 174, 175)
);
both_sides!(milk_drink_full, restore(MEW, MILK_DRINK, 175, 175, 175));
both_sides!(
    milk_drink_even_half,
    restore(FERALIGATR, MILK_DRINK, 160, 10, 90)
);
both_sides!(
    milk_drink_crosses_byte,
    restore(CHANSEY, MILK_DRINK, 325, 100, 262)
);
both_sides!(
    milk_drink_missing_255,
    restore(CHANSEY, MILK_DRINK, 325, 70, 232)
);

// Compare HP before the move with HP immediately after it. Weather may take
// another tick later in the turn, after the recovery has already happened.
fn light(side: Side, movement: Move, time: TimeOfDay, weather: Move, expected: u16) -> Result<()> {
    daylight(side, movement, time, weather, 50, expected)
}
fn daylight(
    side: Side,
    movement: Move,
    time: TimeOfDay,
    weather: Move,
    start: u16,
    expected: u16,
) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [movement, SPLASH]).hp(start),
        mon(
            SNORLAX,
            if weather == SPLASH {
                vec![SPLASH]
            } else {
                vec![weather, SPLASH]
            },
        )
        .level(20),
    )
    .time_of_day(time)
    .start()?;
    let setup = play(&mut b, side, SPLASH, weather)?;
    let active = match weather {
        SUNNY_DAY => Weather::Sun,
        RAIN_DANCE => Weather::Rain,
        SANDSTORM => Weather::Sandstorm,
        HAIL => Weather::Hail,
        SPLASH => Weather::Clear,
        _ => unreachable!(),
    };
    assert_eq!(setup.after.weather, active);
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    let before = t.before.active(side);
    assert_eq!(before.max_hp, 175);
    let healed = t.after_first.active(side);
    assert_eq!(healed.hp - before.hp, expected);
    assert_eq!(healed.pp(movement) + 1, before.pp(movement));
    Ok(())
}
both_sides!(
    morning_sun_morning_clear,
    light(MORNING_SUN, Morning, SPLASH, 87)
);
both_sides!(
    morning_sun_day_clear,
    light(
        MORNING_SUN,
        Day,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_night_clear,
    light(
        MORNING_SUN,
        Night,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_morning_clear,
    light(
        SYNTHESIS,
        Morning,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(synthesis_day_clear, light(SYNTHESIS, Day, SPLASH, 87));
both_sides!(
    synthesis_night_clear,
    light(
        SYNTHESIS,
        Night,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_morning_clear,
    light(
        MOONLIGHT,
        Morning,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_day_clear,
    light(
        MOONLIGHT,
        Day,
        SPLASH,
        if crate::GEN == 2 { 43 } else { 87 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(moonlight_night_clear, light(MOONLIGHT, Night, SPLASH, 87));
both_sides!(
    morning_sun_morning_sun,
    light(
        MORNING_SUN,
        Morning,
        SUNNY_DAY,
        if crate::GEN == 2 { 125 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_day_sun,
    light(
        MORNING_SUN,
        Day,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_night_sun,
    light(
        MORNING_SUN,
        Night,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_morning_sun,
    light(
        SYNTHESIS,
        Morning,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_day_sun,
    light(
        SYNTHESIS,
        Day,
        SUNNY_DAY,
        if crate::GEN == 2 { 125 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_night_sun,
    light(
        SYNTHESIS,
        Night,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_morning_sun,
    light(
        MOONLIGHT,
        Morning,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_day_sun,
    light(
        MOONLIGHT,
        Day,
        SUNNY_DAY,
        if crate::GEN == 2 { 87 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_night_sun,
    light(
        MOONLIGHT,
        Night,
        SUNNY_DAY,
        if crate::GEN == 2 { 125 } else { 116 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_morning_rain,
    light(MORNING_SUN, Morning, RAIN_DANCE, 43)
);
both_sides!(
    morning_sun_day_rain,
    light(
        MORNING_SUN,
        Day,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_night_rain,
    light(
        MORNING_SUN,
        Night,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_morning_rain,
    light(
        SYNTHESIS,
        Morning,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(synthesis_day_rain, light(SYNTHESIS, Day, RAIN_DANCE, 43));
both_sides!(
    synthesis_night_rain,
    light(
        SYNTHESIS,
        Night,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_morning_rain,
    light(
        MOONLIGHT,
        Morning,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_day_rain,
    light(
        MOONLIGHT,
        Day,
        RAIN_DANCE,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_night_rain,
    light(MOONLIGHT, Night, RAIN_DANCE, 43)
);
both_sides!(
    morning_sun_morning_sand,
    light(MORNING_SUN, Morning, SANDSTORM, 43)
);
both_sides!(
    morning_sun_day_sand,
    light(
        MORNING_SUN,
        Day,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    morning_sun_night_sand,
    light(
        MORNING_SUN,
        Night,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    synthesis_morning_sand,
    light(
        SYNTHESIS,
        Morning,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(synthesis_day_sand, light(SYNTHESIS, Day, SANDSTORM, 43));
both_sides!(
    synthesis_night_sand,
    light(
        SYNTHESIS,
        Night,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_morning_sand,
    light(
        MOONLIGHT,
        Morning,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(
    moonlight_day_sand,
    light(
        MOONLIGHT,
        Day,
        SANDSTORM,
        if crate::GEN == 2 { 21 } else { 43 }
    ),
    ignore_gen3 =
        "Gen3 still uses the Gen II time and weather multipliers. See docs/regressions.md."
);
both_sides!(moonlight_night_sand, light(MOONLIGHT, Night, SANDSTORM, 43));
gen3_only! {
    both_sides!(
        morning_sun_morning_hail,
        light(MORNING_SUN, Morning, HAIL, 43)
    );
    both_sides!(
        morning_sun_day_hail,
        light(MORNING_SUN, Day, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(
        morning_sun_night_hail,
        light(MORNING_SUN, Night, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(
        synthesis_morning_hail,
        light(SYNTHESIS, Morning, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(synthesis_day_hail, light(SYNTHESIS, Day, HAIL, 43));
    both_sides!(
        synthesis_night_hail,
        light(SYNTHESIS, Night, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(
        moonlight_morning_hail,
        light(MOONLIGHT, Morning, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(
        moonlight_day_hail,
        light(MOONLIGHT, Day, HAIL, 43),
        ignore_both =
            "Gen3 still halves hail recovery outside the preferred time. See docs/regressions.md."
    );
    both_sides!(moonlight_night_hail, light(MOONLIGHT, Night, HAIL, 43));
}

both_sides!(
    morning_sun_one_missing_sun,
    daylight(MORNING_SUN, Morning, SUNNY_DAY, 174, 1)
);

both_sides!(
    morning_sun_one_missing_clear,
    daylight(MORNING_SUN, Morning, SPLASH, 174, 1)
);

both_sides!(
    synthesis_one_missing_sun,
    daylight(SYNTHESIS, Day, SUNNY_DAY, 174, 1)
);

both_sides!(
    synthesis_one_missing_clear,
    daylight(SYNTHESIS, Day, SPLASH, 174, 1)
);

both_sides!(
    moonlight_one_missing_sun,
    daylight(MOONLIGHT, Night, SUNNY_DAY, 174, 1)
);

both_sides!(
    moonlight_one_missing_clear,
    daylight(MOONLIGHT, Night, SPLASH, 174, 1)
);
