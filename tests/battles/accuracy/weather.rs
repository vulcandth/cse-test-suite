use super::*;
fn strike(
    side: Side,
    attack: Move,
    setup: Move,
    roll: u8,
    expected: bool,
    check: bool,
) -> Result<()> {
    let user = mon(MEW, [setup, attack]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(test_roll(&mut b, roll), side, attack, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(expected));
    assert_eq!(t.accuracy_checks.len(), usize::from(check));
    Ok(())
}

both_sides!(
    thunder_hits_below_seventy_percent,
    strike(THUNDER, SPLASH, 177, true, true)
);
both_sides!(
    thunder_misses_at_seventy_percent,
    strike(THUNDER, SPLASH, 178, false, true)
);
both_sides!(
    rain_skips_the_thunder_check,
    strike(THUNDER, RAIN_DANCE, 255, true, false)
);
both_sides!(
    sunny_thunder_hits_on_roll_126,
    strike(THUNDER, SUNNY_DAY, 126, true, true)
);
both_sides!(
    sunny_thunder_hits_on_roll_127,
    strike(THUNDER, SUNNY_DAY, 127, true, true)
);
both_sides!(
    rain_does_not_guarantee_blizzard,
    strike(BLIZZARD, RAIN_DANCE, 255, false, true)
);
both_sides!(
    clear_weather_does_not_guarantee_blizzard,
    strike(BLIZZARD, SPLASH, 255, false, true)
);

gen3_only! {
    // The CSE Hail change explicitly includes guaranteed Blizzard.
    both_sides!(
        hail_skips_the_blizzard_check,
        strike(BLIZZARD, HAIL, 255, true, false)
    );
    both_sides!(
        hail_does_not_guarantee_thunder,
        strike(THUNDER, HAIL, 255, false, true)
    );
    both_sides!(
        hail_does_not_guarantee_hydro_pump,
        strike(HYDRO_PUMP, HAIL, 255, false, true)
    );
}

both_sides!(
    sunny_thunder_misses_on_roll_128,
    strike(THUNDER, SUNNY_DAY, 128, false, true)
);
both_sides!(
    clear_weather_permits_the_same_thunder_roll,
    strike(THUNDER, SPLASH, 128, true, true)
);
