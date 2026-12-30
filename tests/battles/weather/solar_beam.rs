use super::*;

// The turn that releases SolarBeam determines its damage. A weather
// change during the charging turn is applied before the second action.
fn beam(side: Side, start: Move, change: Move, expected: u16) -> Result<()> {
    let mut b = crate::support::sides::builder(
        side,
        mon(MEW, [start, SOLARBEAM]),
        mon(
            MEW,
            [if change == SPLASH { SUNNY_DAY } else { change }, SPLASH],
        ),
    )
    .stage(side, Speed, 1)
    .start()?;
    play(&mut b, side, start, SPLASH)?;
    let t = play(&mut b, side, SOLARBEAM, change)?;
    assert_eq!(t.first, side);
    let t = if start == SUNNY_DAY {
        assert!(!t.after.active(side).charging());
        t
    } else {
        assert_eq!(t.hits_by(side).count(), 0);
        assert!(t.after.active(side).charging());
        play(&mut b, side, Continue, SPLASH)?
    };
    assert_eq!(
        t.before.weather,
        condition(if change == SPLASH { start } else { change })
    );
    assert_eq!(t.after.active(side).pp(SOLARBEAM), 9);
    assert!(!t.after.active(side).charging());
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.movement, SOLARBEAM);
    assert_eq!(hit.damage(), expected);
    Ok(())
}
both_sides!(solar_beam_in_clear, beam(SPLASH, SPLASH, 54));
both_sides!(solar_beam_in_sun, beam(SUNNY_DAY, SPLASH, 54));
both_sides!(
    solar_beam_in_rain,
    beam(RAIN_DANCE, SPLASH, if crate::GEN == 2 { 27 } else { 28 }),
    ignore_gen3 = "Gen3 halves damage after adding two HP. See docs/regressions.md."
);
both_sides!(
    solar_beam_in_sand,
    beam(SANDSTORM, SPLASH, if crate::GEN == 2 { 54 } else { 28 }),
    ignore_gen3 = "Gen3 omits the sand penalty. See docs/regressions.md."
);
both_sides!(
    clear_changes_to_rain_during_charge,
    beam(SPLASH, RAIN_DANCE, if crate::GEN == 2 { 27 } else { 28 }),
    ignore_gen3 = "Gen3 halves damage after adding two HP. See docs/regressions.md."
);
both_sides!(
    clear_changes_to_sand_during_charge,
    beam(SPLASH, SANDSTORM, if crate::GEN == 2 { 54 } else { 28 }),
    ignore_gen3 = "Gen3 omits the sand penalty. See docs/regressions.md."
);
both_sides!(
    rain_changes_to_sun_during_charge,
    beam(RAIN_DANCE, SUNNY_DAY, 54)
);
both_sides!(
    sand_changes_to_sun_during_charge,
    beam(SANDSTORM, SUNNY_DAY, 54)
);

gen3_only! {
    both_sides!(
        solar_beam_in_hail,
        beam(HAIL, SPLASH, 28),
        ignore_gen3 = "Gen3 halves damage after adding two HP. See docs/regressions.md."
    );
    both_sides!(
        clear_changes_to_hail_during_charge,
        beam(SPLASH, HAIL, 28),
        ignore_gen3 = "Gen3 halves damage after adding two HP. See docs/regressions.md."
    );
    both_sides!(hail_changes_to_sun_during_charge, beam(HAIL, SUNNY_DAY, 54));
}
