use super::*;
fn drop(
    side: Side,
    setup: Move,
    movement: Move,
    stat: Stat,
    delta: i8,
    damaging: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [MIST, SPLASH]),
        mon(SNORLAX, [movement, SPLASH]).level(30),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    // Crystal checks the Defense drop twice. CSE removed the later check.
    if movement == ACID {
        b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0);
    }
    let t = play(
        b.optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255)
            .optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0),
        side,
        SPLASH,
        movement,
    )?;
    assert_eq!(t.hits.len(), usize::from(damaging));
    assert_eq!(t.before.active(side).mist, u8::from(setup == MIST));
    assert_eq!(
        t.after.active(side).stage(stat),
        if setup == MIST { 0 } else { delta }
    );
    assert_eq!(t.after.active(side.other()).stage(stat), 0);
    Ok(())
}

fn own(side: Side, move_used: Move, change: i8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [MIST, CURSE, SPLASH]),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, MIST, SPLASH)?;
    let t = play(&mut b, side, move_used, SPLASH)?;
    assert_eq!(t.after.active(side).mist, 1);
    assert_eq!(t.after.active(side).stage(Speed), change);
    Ok(())
}

fn separate(side: Side, first: Move, second: Move, turn: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [MIST, SAFEGUARD, SPLASH]),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, first, SPLASH)?;
    play(&mut b, side, second, SPLASH)?;
    for _ in 3..=turn {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let a = b.state().active(side);
    assert_eq!(
        a.safeguard,
        (5 + u8::from(second == SAFEGUARD)).saturating_sub(turn)
    );
    assert_eq!(
        a.mist,
        u8::from(crate::GEN == 2 || turn < 5 + u8::from(second == MIST))
    );
    Ok(())
}

fn expiry(side: Side, turn: u8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [MIST, SPLASH]),
        mon(SNORLAX, [GROWL, SPLASH]),
    )?;
    play(&mut b, side, MIST, SPLASH)?;
    for _ in 2..turn {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let t = play(
        b.optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255),
        side,
        SPLASH,
        GROWL,
    )?;
    let guarded = crate::GEN == 2 || turn <= 5;
    assert_eq!(
        t.after.active(side).stage(Attack),
        if guarded { 0 } else { -1 }
    );
    assert_eq!(
        t.after.active(side).mist,
        u8::from(crate::GEN == 2 || turn < 5)
    );
    Ok(())
}
both_sides!(mist_permits_a_speed_drop_from_curse, own(CURSE, -1));
both_sides!(mist_and_splash_leave_speed_unchanged, own(SPLASH, 0));
both_sides!(
    safeguard_does_not_refresh_mist,
    separate(MIST, SAFEGUARD, 5),
    ignore_gen3 = "Gen3 Mist stays beyond turn five. See docs/regressions.md."
);
both_sides!(
    mist_does_not_refresh_safeguard,
    separate(SAFEGUARD, MIST, 5)
);
both_sides!(
    the_second_mist_expires_a_turn_later,
    separate(SAFEGUARD, MIST, 6),
    ignore_gen3 = "Gen3 Mist stays beyond turn five. See docs/regressions.md."
);
both_sides!(
    the_second_safeguard_expires_a_turn_later,
    separate(MIST, SAFEGUARD, 6),
    ignore_gen3 = "Gen3 Mist stays beyond turn five. See docs/regressions.md."
);
both_sides!(growl_on_turn_four, expiry(4));
both_sides!(
    growl_on_turn_five,
    expiry(5),
    ignore_gen3 = "Gen3 Mist stays beyond turn five. See docs/regressions.md."
);
both_sides!(
    growl_on_turn_six,
    expiry(6),
    ignore_gen3 = "Gen3 Mist stays beyond turn five. See docs/regressions.md."
);
both_sides!(
    mist_stops_the_drop_from_growl,
    drop(MIST, GROWL, Attack, -1, false)
);
both_sides!(
    growl_lowers_the_stat_without_mist,
    drop(SPLASH, GROWL, Attack, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_tail_whip,
    drop(MIST, TAIL_WHIP, Defense, -1, false)
);
both_sides!(
    tail_whip_lowers_the_stat_without_mist,
    drop(SPLASH, TAIL_WHIP, Defense, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_leer,
    drop(MIST, LEER, Defense, -1, false)
);
both_sides!(
    leer_lowers_the_stat_without_mist,
    drop(SPLASH, LEER, Defense, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_screech,
    drop(MIST, SCREECH, Defense, -2, false)
);
both_sides!(
    screech_lowers_the_stat_without_mist,
    drop(SPLASH, SCREECH, Defense, -2, false)
);
both_sides!(
    mist_stops_the_drop_from_charm,
    drop(MIST, CHARM, Attack, -2, false)
);
both_sides!(
    charm_lowers_the_stat_without_mist,
    drop(SPLASH, CHARM, Attack, -2, false)
);
both_sides!(
    mist_stops_the_drop_from_string_shot,
    drop(MIST, STRING_SHOT, Speed, -1, false)
);
both_sides!(
    string_shot_lowers_the_stat_without_mist,
    drop(SPLASH, STRING_SHOT, Speed, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_scary_face,
    drop(MIST, SCARY_FACE, Speed, -2, false)
);
both_sides!(
    scary_face_lowers_the_stat_without_mist,
    drop(SPLASH, SCARY_FACE, Speed, -2, false)
);
both_sides!(
    mist_stops_the_drop_from_flash,
    drop(MIST, FLASH, Accuracy, -1, false)
);
both_sides!(
    flash_lowers_the_stat_without_mist,
    drop(SPLASH, FLASH, Accuracy, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_sand_attack,
    drop(MIST, SAND_ATTACK, Accuracy, -1, false)
);
both_sides!(
    sand_attack_lowers_the_stat_without_mist,
    drop(SPLASH, SAND_ATTACK, Accuracy, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_smokescreen,
    drop(MIST, SMOKESCREEN, Accuracy, -1, false)
);
both_sides!(
    smokescreen_lowers_the_stat_without_mist,
    drop(SPLASH, SMOKESCREEN, Accuracy, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_kinesis,
    drop(MIST, KINESIS, Accuracy, -1, false)
);
both_sides!(
    kinesis_lowers_the_stat_without_mist,
    drop(SPLASH, KINESIS, Accuracy, -1, false)
);
both_sides!(
    mist_stops_the_drop_from_cotton_spore,
    drop(MIST, COTTON_SPORE, Speed, -2, false)
);
both_sides!(
    cotton_spore_lowers_the_stat_without_mist,
    drop(SPLASH, COTTON_SPORE, Speed, -2, false)
);
both_sides!(
    mist_stops_the_drop_from_mud_slap,
    drop(MIST, MUD_SLAP, Accuracy, -1, true)
);
both_sides!(
    mud_slap_lowers_the_stat_without_mist,
    drop(SPLASH, MUD_SLAP, Accuracy, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_icy_wind,
    drop(MIST, ICY_WIND, Speed, -1, true)
);
both_sides!(
    icy_wind_lowers_the_stat_without_mist,
    drop(SPLASH, ICY_WIND, Speed, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_shadow_ball,
    drop(MIST, SHADOW_BALL, SpDefense, -1, true)
);
both_sides!(
    shadow_ball_lowers_the_stat_without_mist,
    drop(SPLASH, SHADOW_BALL, SpDefense, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_psychic,
    drop(MIST, PSYCHIC_M, SpDefense, -1, true)
);
both_sides!(
    psychic_lowers_the_stat_without_mist,
    drop(SPLASH, PSYCHIC_M, SpDefense, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_aurora_beam,
    drop(MIST, AURORA_BEAM, Attack, -1, true)
);
both_sides!(
    aurora_beam_lowers_the_stat_without_mist,
    drop(SPLASH, AURORA_BEAM, Attack, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_bubblebeam,
    drop(MIST, BUBBLEBEAM, Speed, -1, true)
);
both_sides!(
    bubblebeam_lowers_the_stat_without_mist,
    drop(SPLASH, BUBBLEBEAM, Speed, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_acid,
    drop(MIST, ACID, Defense, -1, true)
);
both_sides!(
    acid_lowers_the_stat_without_mist,
    drop(SPLASH, ACID, Defense, -1, true)
);
both_sides!(
    mist_stops_the_drop_from_crunch,
    drop(MIST, CRUNCH, SpDefense, -1, true)
);
both_sides!(
    crunch_lowers_the_stat_without_mist,
    drop(SPLASH, CRUNCH, SpDefense, -1, true)
);

// Repeat the same Growl as the replacement arrives or stays on the field.
fn team(side: Side, setup: Move, change: bool) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [MIST, SPLASH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [GROWL, SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    b.optional_roll_for("BattleCommand_StatDown.ComputerMiss", 255);
    let t = if change {
        play(&mut b, side, switch(2), GROWL)?
    } else {
        play(&mut b, side, SPLASH, GROWL)?
    };
    let a = t.after.active(side);
    assert_eq!(a.slot, if change { 2 } else { 1 });
    let guarded = setup == MIST && (!change || crate::GEN == 3);
    assert_eq!(a.stage(Attack), if guarded { 0 } else { -1 });
    Ok(())
}
both_sides!(
    mist_against_growl_on_entry,
    team(MIST, true),
    ignore_gen3 = "Gen3 Mist fails to protect the replacement. See docs/regressions.md."
);
both_sides!(growl_on_entry_without_mist, team(SPLASH, true));
both_sides!(mist_against_growl_without_switching, team(MIST, false));
both_sides!(growl_without_mist_or_switching, team(SPLASH, false));
