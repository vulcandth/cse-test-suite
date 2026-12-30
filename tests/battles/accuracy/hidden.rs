use super::*;

// Use the faster target's first turn of a two-turn move. The slower
// attacker's accuracy stage and roll are independent test inputs.
fn reach(side: Side, setup: Move, movement: Move, stage: i8, roll: u8, hit: bool) -> Result<()> {
    let mut b = builder(side, mon(SNORLAX, [movement]), mon(MEW, [setup]))
        .stage(side, Accuracy, stage)
        .start()?;
    let t = play(test_roll(&mut b, roll), side, movement, setup)?;
    if movement == MAGNITUDE {
        // A failed dispatch can look like a legitimate miss. Require a power roll.
        assert_eq!(
            t.random_checks
                .iter()
                .filter(|r| r.caller == "BattleCommand_GetMagnitude")
                .count(),
            1
        );
    }
    assert_eq!(t.first, side.other());
    let target = t.after_first.active(side.other());
    if setup == FLY {
        assert!(target.airborne());
    }
    if setup == DIG {
        assert!(target.underground());
    }
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}

both_sides!(fly_avoids_tackle, reach(FLY, TACKLE, 0, 0, false));
both_sides!(dig_avoids_tackle, reach(DIG, TACKLE, 0, 0, false));
both_sides!(fly_avoids_body_slam, reach(FLY, BODY_SLAM, 0, 0, false));
both_sides!(dig_avoids_body_slam, reach(DIG, BODY_SLAM, 0, 0, false));
both_sides!(fly_avoids_stomp, reach(FLY, STOMP, 0, 0, false));
both_sides!(dig_avoids_stomp, reach(DIG, STOMP, 0, 0, false));
both_sides!(fly_avoids_swift, reach(FLY, SWIFT, 0, 0, false));
both_sides!(dig_avoids_swift, reach(DIG, SWIFT, 0, 0, false));
both_sides!(
    fly_avoids_faint_attack,
    reach(FLY, FAINT_ATTACK, 0, 0, false)
);
both_sides!(
    dig_avoids_faint_attack,
    reach(DIG, FAINT_ATTACK, 0, 0, false)
);
both_sides!(fly_avoids_vital_throw, reach(FLY, VITAL_THROW, 0, 0, false));
both_sides!(dig_avoids_vital_throw, reach(DIG, VITAL_THROW, 0, 0, false));
both_sides!(
    fly_allows_gust,
    reach(FLY, GUST, 0, 0, true),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(gust_can_miss_during_fly, reach(FLY, GUST, -1, 255, false));
both_sides!(
    dig_avoids_gust,
    reach(DIG, GUST, 0, 0, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    fly_allows_thunder,
    reach(FLY, THUNDER, 0, 0, true),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    thunder_can_miss_during_fly,
    reach(FLY, THUNDER, -1, 255, false)
);
both_sides!(
    dig_avoids_thunder,
    reach(DIG, THUNDER, 0, 0, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    fly_allows_twister,
    reach(FLY, TWISTER, 0, 0, true),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    twister_can_miss_during_fly,
    reach(FLY, TWISTER, -1, 255, false)
);
both_sides!(
    dig_avoids_twister,
    reach(DIG, TWISTER, 0, 0, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    fly_avoids_earthquake,
    reach(FLY, EARTHQUAKE, 0, 0, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    dig_allows_earthquake,
    reach(DIG, EARTHQUAKE, 0, 0, true),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    earthquake_can_miss_during_dig,
    reach(DIG, EARTHQUAKE, -1, 255, false)
);
both_sides!(
    fly_avoids_magnitude,
    reach(FLY, MAGNITUDE, 0, 0, false),
    ignore_both =
        "Core reverses Fly and Dig. Gen3 skips the Magnitude command. See docs/regressions.md."
);
both_sides!(
    dig_allows_magnitude,
    reach(DIG, MAGNITUDE, 0, 0, true),
    ignore_both =
        "Core reverses Fly and Dig. Gen3 skips the Magnitude command. See docs/regressions.md."
);
both_sides!(
    magnitude_can_miss_during_dig,
    reach(DIG, MAGNITUDE, -1, 255, false),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

gen3_only! {
    both_sides!(fly_avoids_aerial_ace, reach(FLY, AERIAL_ACE, 0, 0, false));
    both_sides!(
        fly_avoids_magical_leaf,
        reach(FLY, MAGICAL_LEAF, 0, 0, false)
    );
    both_sides!(
        fly_avoids_shadow_punch,
        reach(FLY, SHADOW_PUNCH, 0, 0, false)
    );
    both_sides!(
        fly_allows_sky_uppercut,
        reach(FLY, SKY_UPPERCUT, 0, 0, true),
        ignore_both = "The Gen3 airborne list omits Sky Uppercut. See docs/regressions.md."
    );
    both_sides!(dig_avoids_aerial_ace, reach(DIG, AERIAL_ACE, 0, 0, false));
    both_sides!(
        dig_avoids_magical_leaf,
        reach(DIG, MAGICAL_LEAF, 0, 0, false)
    );
    both_sides!(
        dig_avoids_shadow_punch,
        reach(DIG, SHADOW_PUNCH, 0, 0, false)
    );
    both_sides!(
        dig_avoids_sky_uppercut,
        reach(DIG, SKY_UPPERCUT, 0, 0, false)
    );
    both_sides!(
        dive_avoids_tackle,
        reach(DIVE, TACKLE, 0, 0, false),
        ignore_both = "Dive has no underwater protection on Gen3. See docs/regressions.md."
    );
    both_sides!(
        dive_avoids_swift,
        reach(DIVE, SWIFT, 0, 0, false),
        ignore_both = "Dive has no underwater protection on Gen3. See docs/regressions.md."
    );
    both_sides!(
        dive_avoids_thunder,
        reach(DIVE, THUNDER, 0, 0, false),
        ignore_both = "Dive has no underwater protection on Gen3. See docs/regressions.md."
    );
    both_sides!(
        dive_avoids_earthquake,
        reach(DIVE, EARTHQUAKE, 0, 0, false),
        ignore_both = "Dive has no underwater protection on Gen3. See docs/regressions.md."
    );
    both_sides!(
        dive_avoids_gust,
        reach(DIVE, GUST, 0, 0, false),
        ignore_both = "Dive has no underwater protection on Gen3. See docs/regressions.md."
    );
    both_sides!(dive_allows_surf, reach(DIVE, SURF, 0, 0, true));
    both_sides!(dive_allows_whirlpool, reach(DIVE, WHIRLPOOL, 0, 0, true));
    both_sides!(
        bounce_avoids_tackle,
        reach(BOUNCE, TACKLE, 0, 0, false),
        ignore_both =
            "Bounce resolves in one turn without going airborne. See docs/regressions.md."
    );
    both_sides!(
        bounce_avoids_swift,
        reach(BOUNCE, SWIFT, 0, 0, false),
        ignore_both =
            "Bounce resolves in one turn without going airborne. See docs/regressions.md."
    );
    both_sides!(bounce_allows_thunder, reach(BOUNCE, THUNDER, 0, 0, true));
    both_sides!(bounce_allows_gust, reach(BOUNCE, GUST, 0, 0, true));
    both_sides!(bounce_allows_twister, reach(BOUNCE, TWISTER, 0, 0, true));
    both_sides!(
        bounce_allows_sky_uppercut,
        reach(BOUNCE, SKY_UPPERCUT, 0, 0, true)
    );
}

fn rain(side: Side, setup: Move, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [RAIN_DANCE, THUNDER]),
        mon(MEW, [SPLASH, setup]),
    )?;
    play(&mut b, side, RAIN_DANCE, SPLASH)?;
    let t = play(test_roll(&mut b, 255), side, THUNDER, setup)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(
    rain_lets_thunder_hit_during_fly,
    rain(FLY, true),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(
    rain_does_not_reach_a_digging_target,
    rain(DIG, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);

fn lock(side: Side, aim: Move, hidden: Move, movement: Move, expected: bool) -> Result<()> {
    let user = mon(SNORLAX, [aim, movement]);
    let mut b = battle(side, user, mon(MEW, [SPLASH, hidden]))?;
    let aimed = play(&mut b, side, aim, SPLASH)?;
    assert_eq!(aimed.after.active(side.other()).locked_on(), aim != SPLASH);
    let t = play(&mut b, side, movement, hidden)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.hits_by(side).count(), usize::from(expected));
    Ok(())
}
both_sides!(
    lock_on_before_tackle_during_fly,
    lock(LOCK_ON, FLY, TACKLE, true)
);
both_sides!(
    mind_reader_before_tackle_during_fly,
    lock(MIND_READER, FLY, TACKLE, true)
);
both_sides!(
    splash_before_tackle_during_fly,
    lock(SPLASH, FLY, TACKLE, false)
);
both_sides!(
    lock_on_before_tackle_during_dig,
    lock(LOCK_ON, DIG, TACKLE, true)
);
both_sides!(
    mind_reader_before_tackle_during_dig,
    lock(MIND_READER, DIG, TACKLE, true)
);
both_sides!(
    splash_before_tackle_during_dig,
    lock(SPLASH, DIG, TACKLE, false)
);

fn whirlwind(side: Side, setup: Move, slot: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [WHIRLWIND]),
        [mon(MEW, [setup]), mon(EEVEE, [SPLASH])],
    )?;
    let t = play(&mut b, side, WHIRLWIND, setup)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side.other()).slot, slot);
    Ok(())
}
both_sides!(
    whirlwind_can_reach_fly_only_on_core,
    whirlwind(FLY, if crate::GEN == 2 { 2 } else { 1 }),
    ignore_core = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);
both_sides!(whirlwind_reaches_a_visible_target, whirlwind(SPLASH, 2));
both_sides!(
    whirlwind_misses_a_digging_target,
    whirlwind(DIG, 1),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);

both_sides!(visible_target_takes_gust, reach(SPLASH, GUST, 0, 0, true));

both_sides!(
    visible_target_takes_thunder,
    reach(SPLASH, THUNDER, 0, 0, true)
);

both_sides!(
    visible_target_takes_twister,
    reach(SPLASH, TWISTER, 0, 0, true)
);

both_sides!(
    visible_target_takes_earthquake,
    reach(SPLASH, EARTHQUAKE, 0, 0, true)
);

both_sides!(
    visible_target_takes_magnitude,
    reach(SPLASH, MAGNITUDE, 0, 0, true),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    visible_target_takes_fissure,
    reach(SPLASH, FISSURE, 0, 0, true)
);

both_sides!(
    visible_target_takes_tackle,
    reach(SPLASH, TACKLE, 0, 0, true)
);

both_sides!(visible_target_takes_swift, reach(SPLASH, SWIFT, 0, 0, true));

both_sides!(
    visible_target_avoids_inaccurate_gust,
    reach(SPLASH, GUST, -1, 255, false)
);

both_sides!(
    visible_target_avoids_inaccurate_thunder,
    reach(SPLASH, THUNDER, -1, 255, false)
);

both_sides!(
    visible_target_avoids_inaccurate_twister,
    reach(SPLASH, TWISTER, -1, 255, false)
);

both_sides!(
    visible_target_avoids_inaccurate_earthquake,
    reach(SPLASH, EARTHQUAKE, -1, 255, false)
);

both_sides!(
    visible_target_avoids_inaccurate_magnitude,
    reach(SPLASH, MAGNITUDE, -1, 255, false),
    ignore_gen3 = "Magnitude fails to run its power command on Gen3. See docs/regressions.md."
);

both_sides!(
    fissure_during_fly,
    reach(FLY, FISSURE, 0, 0, false),
    ignore_both = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);

both_sides!(
    fissure_during_dig,
    reach(DIG, FISSURE, 0, 0, crate::GEN == 2),
    ignore_core = "Fly and Dig use the opposite reach lists. See docs/regressions.md."
);

gen3_only! {
    both_sides!(
        visible_target_takes_sky_uppercut,
        reach(SPLASH, SKY_UPPERCUT, 0, 0, true)
    );
}

both_sides!(rain_lets_thunder_hit_a_visible_target, rain(HARDEN, true));
