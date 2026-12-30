use super::*;

fn before_hit(side: Side, barrier: Move, attack: Move, first: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [barrier]), mon(SNORLAX, [attack]))
        .stage(side, Speed, if first { 0 } else { -6 })
        .start()?;
    let mut control = battle(side, mon(MEW, [SPLASH]), mon(SNORLAX, [attack]))?;
    let full = play(&mut control, side, SPLASH, attack)?.hits[0].damage();
    let t = play(&mut b, side, barrier, attack)?;
    assert_eq!(t.first == side, first);
    assert_eq!(
        screen(t.after_first.active(side), barrier),
        if first { 5 } else { 0 }
    );
    assert_eq!(t.hits[0].damage() < full, first);
    Ok(())
}

fn before_status(side: Side, first: bool, expected: Status) -> Result<()> {
    let mut b = builder(side, mon(MEW, [SAFEGUARD]), mon(SNORLAX, [TOXIC]))
        .stage(side, Speed, if first { 0 } else { -6 })
        .start()?;
    let t = play(&mut b, side, SAFEGUARD, TOXIC)?;
    assert_eq!(t.first == side, first);
    assert_eq!(t.after.active(side).safeguard, 4);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn self_status(side: Side, movement: Move, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SAFEGUARD, REST, SPLASH])
            .status(Status::Burn)
            .hp(80),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, SAFEGUARD, SPLASH)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.before.active(side).status, Status::Burn);
    assert_eq!(t.after.active(side).safeguard, 3);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}
fn swagger(side: Side, roll: u8, raised: i8) -> Result<()> {
    let mut b = battle(side, mon(EEVEE, [SAFEGUARD]), mon(SNORLAX, [SWAGGER]))?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        SAFEGUARD,
        SWAGGER,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).stage(Attack), raised);
    assert!(!t.after.active(side).confused());
    Ok(())
}

both_sides!(
    reflect_protects_before_a_slower_tackle,
    before_hit(REFLECT, TACKLE, true)
);
both_sides!(
    a_faster_tackle_hits_before_reflect,
    before_hit(REFLECT, TACKLE, false)
);
both_sides!(
    light_screen_protects_before_a_slower_water_gun,
    before_hit(LIGHT_SCREEN, WATER_GUN, true)
);
both_sides!(
    a_faster_water_gun_hits_before_light_screen,
    before_hit(LIGHT_SCREEN, WATER_GUN, false)
);
both_sides!(
    safeguard_stops_a_slower_toxic,
    before_status(true, Status::Healthy)
);
both_sides!(
    safeguard_cannot_cure_a_faster_toxic,
    before_status(false, Status::Toxic)
);
both_sides!(
    safeguard_allows_rest_to_replace_burn,
    self_status(REST, Status::Sleep(3))
);
both_sides!(
    safeguard_keeps_a_previous_burn,
    self_status(SPLASH, Status::Burn)
);
both_sides!(safeguard_allows_swagger_to_raise_attack, swagger(0, 2));
both_sides!(a_missed_swagger_cannot_raise_attack, swagger(255, 0));
