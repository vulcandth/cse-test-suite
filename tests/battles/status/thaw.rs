use super::*;

fn target(side: Side, movement: Move, thaw: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SPLASH]).status(Freeze),
        mon(MEW, [movement]).level(35),
    )?;
    let t = play(frozen(&mut b, side, 255), side, SPLASH, movement)?;
    assert_eq!(t.first, side.other());
    assert!(t.hits[0].damage() > 0);
    assert_eq!(
        t.after_first.active(side).status,
        if thaw { Healthy } else { Freeze }
    );
    assert_eq!(
        t.after.active(side).pp(SPLASH),
        t.before.active(side).pp(SPLASH) - u8::from(thaw)
    );
    Ok(())
}

fn user(side: Side, movement: Move, defender: Move, thaw: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).status(Freeze),
        mon(SNORLAX, [defender]),
    )?;
    let t = play(frozen(&mut b, side, 255), side, movement, defender)?;
    let cured = thaw && (defender == SPLASH || crate::GEN == 3);
    assert_eq!(
        t.after.active(side).status,
        if cured { Healthy } else { Freeze }
    );
    assert_eq!(
        t.hits_by(side).count(),
        usize::from(thaw && defender == SPLASH)
    );
    assert_eq!(
        t.after.active(side).pp(movement),
        t.before.active(side).pp(movement) - u8::from(thaw)
    );
    Ok(())
}

both_sides!(fire_punch_against_a_frozen_target, target(FIRE_PUNCH, true));
both_sides!(
    frozen_user_chooses_fire_punch_against_splash,
    user(FIRE_PUNCH, SPLASH, false)
);
both_sides!(
    frozen_user_chooses_fire_punch_against_protect,
    user(FIRE_PUNCH, PROTECT, false)
);

both_sides!(ember_against_a_frozen_target, target(EMBER, true));
both_sides!(
    frozen_user_chooses_ember_against_splash,
    user(EMBER, SPLASH, false)
);
both_sides!(
    frozen_user_chooses_ember_against_protect,
    user(EMBER, PROTECT, false)
);

both_sides!(
    flamethrower_against_a_frozen_target,
    target(FLAMETHROWER, true)
);

both_sides!(
    fire_spin_against_a_frozen_target,
    target(FIRE_SPIN, crate::GEN == 3),
    ignore_gen3 = "Fire Spin uses the Core thaw rule. See docs/regressions.md."
);

both_sides!(fire_blast_against_a_frozen_target, target(FIRE_BLAST, true));

both_sides!(
    sacred_fire_against_a_frozen_target,
    target(SACRED_FIRE, true)
);
both_sides!(
    frozen_user_chooses_sacred_fire_against_splash,
    user(SACRED_FIRE, SPLASH, true)
);
both_sides!(
    frozen_user_chooses_sacred_fire_against_protect,
    user(SACRED_FIRE, PROTECT, true),
    ignore_gen3 = "Defrost runs only after a successful hit. See docs/regressions.md."
);

both_sides!(
    flame_wheel_against_a_frozen_target,
    target(FLAME_WHEEL, true)
);
both_sides!(
    frozen_user_chooses_flame_wheel_against_splash,
    user(FLAME_WHEEL, SPLASH, true)
);
both_sides!(
    frozen_user_chooses_flame_wheel_against_protect,
    user(FLAME_WHEEL, PROTECT, true),
    ignore_gen3 = "Defrost runs only after a successful hit. See docs/regressions.md."
);

both_sides!(water_gun_against_a_frozen_target, target(WATER_GUN, false));
both_sides!(
    frozen_user_chooses_water_gun_against_splash,
    user(WATER_GUN, SPLASH, false)
);
both_sides!(
    frozen_user_chooses_water_gun_against_protect,
    user(WATER_GUN, PROTECT, false)
);

both_sides!(tackle_against_a_frozen_target, target(TACKLE, false));
both_sides!(
    frozen_user_chooses_tackle_against_splash,
    user(TACKLE, SPLASH, false)
);
both_sides!(
    frozen_user_chooses_tackle_against_protect,
    user(TACKLE, PROTECT, false)
);

gen3_only! {
    both_sides!(
        overheat_against_a_frozen_target,
        target(OVERHEAT, true),
        ignore_both = "The Gen3 Fire attack omits thawing. See docs/regressions.md."
    );
    both_sides!(blaze_kick_against_a_frozen_target, target(BLAZE_KICK, true));
    both_sides!(heat_wave_against_a_frozen_target, target(HEAT_WAVE, true));
    both_sides!(
        eruption_against_a_frozen_target,
        target(ERUPTION, true),
        ignore_both = "The Gen3 Fire attack omits thawing. See docs/regressions.md."
    );
}

fn misses(side: Side, movement: Move, roll: u8, hit: bool) -> Result<()> {
    let mut b = crate::support::sides::builder(
        side,
        mon(MEW, [movement]).status(Freeze),
        mon(SNORLAX, [SPLASH]),
    )
    .stage(side, Accuracy, -1)
    .start()?;
    let t = play(b.accuracy_roll(side, roll), side, movement, SPLASH)?;
    assert_eq!(
        t.after.active(side).status,
        if hit || crate::GEN == 3 {
            Healthy
        } else {
            Freeze
        }
    );
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(sacred_fire_thaws_on_hit, misses(SACRED_FIRE, 0, true));
both_sides!(
    sacred_fire_miss_thaws_only_on_gen3,
    misses(SACRED_FIRE, 255, false),
    ignore_gen3 = "Defrost runs only after a successful hit. See docs/regressions.md."
);
both_sides!(flame_wheel_thaws_on_hit, misses(FLAME_WHEEL, 0, true));
both_sides!(
    flame_wheel_miss_thaws_only_on_gen3,
    misses(FLAME_WHEEL, 255, false),
    ignore_gen3 = "Defrost runs only after a successful hit. See docs/regressions.md."
);
