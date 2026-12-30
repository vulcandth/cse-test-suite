use super::*;

// Two unboosted level 50 Mew give an offense/defense ratio of 1.
// At maximum roll weather modifies the result after +2 on Core and
// before +2 on Gen3. A neutral move of power 40 starts with floor(17.6).
fn damage(side: Side, setup: Move, attack: Move, expected: u16) -> Result<()> {
    let mut b = battle(side, mon(MEW, [setup, attack]), mon(MEW, [SPLASH]))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, attack, SPLASH)?;
    assert_eq!(t.before.weather, condition(setup));
    let hit = t.hits_by(side).next().unwrap();
    assert_eq!(hit.movement, attack);
    assert!(!hit.critical);
    assert_eq!(hit.damage(), expected);
    Ok(())
}
both_sides!(ember_in_clear, damage(SPLASH, EMBER, 19));
both_sides!(
    ember_in_sun,
    damage(SUNNY_DAY, EMBER, if crate::GEN == 2 { 28 } else { 27 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(
    ember_in_rain,
    damage(RAIN_DANCE, EMBER, if crate::GEN == 2 { 9 } else { 10 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(ember_in_sand, damage(SANDSTORM, EMBER, 19));
both_sides!(fire_punch_in_clear, damage(SPLASH, FIRE_PUNCH, 35));
both_sides!(
    fire_punch_in_sun,
    damage(SUNNY_DAY, FIRE_PUNCH, if crate::GEN == 2 { 52 } else { 51 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(
    fire_punch_in_rain,
    damage(
        RAIN_DANCE,
        FIRE_PUNCH,
        if crate::GEN == 2 { 17 } else { 18 }
    ),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(fire_punch_in_sand, damage(SANDSTORM, FIRE_PUNCH, 35));
both_sides!(water_gun_in_clear, damage(SPLASH, WATER_GUN, 19));
both_sides!(
    water_gun_in_sun,
    damage(SUNNY_DAY, WATER_GUN, if crate::GEN == 2 { 9 } else { 10 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(
    water_gun_in_rain,
    damage(RAIN_DANCE, WATER_GUN, if crate::GEN == 2 { 28 } else { 27 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(water_gun_in_sand, damage(SANDSTORM, WATER_GUN, 19));
both_sides!(waterfall_in_clear, damage(SPLASH, WATERFALL, 37));
both_sides!(
    waterfall_in_sun,
    damage(SUNNY_DAY, WATERFALL, if crate::GEN == 2 { 18 } else { 19 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(
    waterfall_in_rain,
    damage(RAIN_DANCE, WATERFALL, if crate::GEN == 2 { 55 } else { 54 }),
    ignore_gen3 = "Gen3 applies the weather factor after adding two HP. See docs/regressions.md."
);
both_sides!(waterfall_in_sand, damage(SANDSTORM, WATERFALL, 37));
both_sides!(strength_in_clear, damage(SPLASH, STRENGTH, 37));
both_sides!(strength_in_sun, damage(SUNNY_DAY, STRENGTH, 37));
both_sides!(strength_in_rain, damage(RAIN_DANCE, STRENGTH, 37));
both_sides!(strength_in_sand, damage(SANDSTORM, STRENGTH, 37));

gen3_only! {
    both_sides!(ember_in_hail, damage(HAIL, EMBER, 19));
    both_sides!(fire_punch_in_hail, damage(HAIL, FIRE_PUNCH, 35));
    both_sides!(water_gun_in_hail, damage(HAIL, WATER_GUN, 19));
    both_sides!(waterfall_in_hail, damage(HAIL, WATERFALL, 37));
    both_sides!(strength_in_hail, damage(HAIL, STRENGTH, 37));
    both_sides!(dragon_claw_in_clear, damage(SPLASH, DRAGON_CLAW, 37));
    both_sides!(dragon_claw_in_sun, damage(SUNNY_DAY, DRAGON_CLAW, 37));
    both_sides!(dragon_claw_in_rain, damage(RAIN_DANCE, DRAGON_CLAW, 37));
    both_sides!(dragon_claw_in_sand, damage(SANDSTORM, DRAGON_CLAW, 37));
    both_sides!(dragon_claw_in_hail, damage(HAIL, DRAGON_CLAW, 37));
}
