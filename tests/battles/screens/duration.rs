use super::*;

fn reset(side: Side, movement: Move, other: Move, expected: i8) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [movement, SPLASH]),
        mon(SNORLAX, [SPLASH, HAZE]),
    )
    .stage(side, Attack, 2)
    .start()?;
    play(&mut b, side, movement, SPLASH)?;
    let t = play(&mut b, side, SPLASH, other)?;
    let a = t.after.active(side);
    assert_eq!(a.stage(Attack), expected);
    assert_eq!(screen(a, movement), if movement == MIST { 1 } else { 3 });
    Ok(())
}

fn expiry(side: Side, movement: Move, turn: u8) -> Result<()> {
    let message = match movement {
        REFLECT => "BattleText_MonsReflectFaded",
        LIGHT_SCREEN => "BattleText_MonsLightScreenFell",
        SAFEGUARD => "BattleText_SafeguardFaded",
        _ => unreachable!(),
    };
    let mut b = battle(side, mon(MEW, [movement, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    for i in 1..=turn {
        let t = play(&mut b, side, if i == 1 { movement } else { SPLASH }, SPLASH)?;
        assert_eq!(screen(t.before_residual.active(side), movement), 6 - i);
        assert_eq!(screen(t.after.active(side), movement), 5 - i);
        assert_eq!(screen(t.after.active(side.other()), movement), 0);
        assert_eq!(t.messages.contains(message), i == 5);
    }
    Ok(())
}
fn repeat(side: Side, movement: Move, again: u8, left: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, movement, SPLASH)?;
    for _ in 2..again {
        play(&mut b, side, SPLASH, SPLASH)?;
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(
        t.after.active(side).pp(movement) + 1,
        t.before.active(side).pp(movement)
    );
    assert_eq!(screen(t.after.active(side), movement), left);
    assert_eq!(t.messages.contains("ButItFailedText"), again <= 5);
    Ok(())
}
fn entry(side: Side, movement: Move, own: bool) -> Result<()> {
    let user = [mon(MEW, [movement, SPLASH]), mon(EEVEE, [SPLASH])];
    let foe = [mon(SNORLAX, [SPLASH]), mon(CHANSEY, [SPLASH])];
    let mut b = battle(side, user, foe)?;
    play(&mut b, side, movement, SPLASH)?;
    let t = if own {
        play(&mut b, side, switch(2), SPLASH)?
    } else {
        play(&mut b, side, SPLASH, switch(2))?
    };
    assert_eq!(
        t.after.active(if own { side } else { side.other() }).slot,
        2
    );
    let left = if movement != MIST {
        3
    } else if own && crate::GEN == 2 {
        0
    } else {
        1
    };
    assert_eq!(screen(t.after.active(side), movement), left);
    assert_eq!(screen(t.after.active(side.other()), movement), 0);
    Ok(())
}
both_sides!(haze_keeps_reflect, reset(REFLECT, HAZE, 0));
both_sides!(
    splash_keeps_reflect_and_the_attack_boost,
    reset(REFLECT, SPLASH, 2)
);
both_sides!(switch_user_during_reflect, entry(REFLECT, true));
both_sides!(switch_foe_during_reflect, entry(REFLECT, false));
both_sides!(one_turn_remains_before_reflect_expires, expiry(REFLECT, 4));
both_sides!(reflect_expires_with_a_message, expiry(REFLECT, 5));
both_sides!(reflect_repeated_on_turn_2, repeat(REFLECT, 2, 3));
both_sides!(reflect_repeated_on_turn_5, repeat(REFLECT, 5, 0));
both_sides!(reflect_repeated_on_turn_6, repeat(REFLECT, 6, 4));
both_sides!(haze_keeps_light_screen, reset(LIGHT_SCREEN, HAZE, 0));
both_sides!(
    splash_keeps_light_screen_and_the_attack_boost,
    reset(LIGHT_SCREEN, SPLASH, 2)
);
both_sides!(switch_user_during_light_screen, entry(LIGHT_SCREEN, true));
both_sides!(switch_foe_during_light_screen, entry(LIGHT_SCREEN, false));
both_sides!(
    one_turn_remains_before_light_screen_expires,
    expiry(LIGHT_SCREEN, 4)
);
both_sides!(light_screen_expires_with_a_message, expiry(LIGHT_SCREEN, 5));
both_sides!(light_screen_repeated_on_turn_2, repeat(LIGHT_SCREEN, 2, 3));
both_sides!(light_screen_repeated_on_turn_5, repeat(LIGHT_SCREEN, 5, 0));
both_sides!(light_screen_repeated_on_turn_6, repeat(LIGHT_SCREEN, 6, 4));
both_sides!(haze_keeps_safeguard, reset(SAFEGUARD, HAZE, 0));
both_sides!(
    splash_keeps_safeguard_and_the_attack_boost,
    reset(SAFEGUARD, SPLASH, 2)
);
both_sides!(switch_user_during_safeguard, entry(SAFEGUARD, true));
both_sides!(switch_foe_during_safeguard, entry(SAFEGUARD, false));
both_sides!(
    one_turn_remains_before_safeguard_expires,
    expiry(SAFEGUARD, 4)
);
both_sides!(safeguard_expires_with_a_message, expiry(SAFEGUARD, 5));
both_sides!(safeguard_repeated_on_turn_2, repeat(SAFEGUARD, 2, 3));
both_sides!(safeguard_repeated_on_turn_5, repeat(SAFEGUARD, 5, 0));
both_sides!(safeguard_repeated_on_turn_6, repeat(SAFEGUARD, 6, 4));
both_sides!(haze_keeps_mist, reset(MIST, HAZE, 0));
both_sides!(
    splash_keeps_mist_and_the_attack_boost,
    reset(MIST, SPLASH, 2)
);
both_sides!(
    switch_user_during_mist,
    entry(MIST, true),
    ignore_gen3 = "Mist leaves with its user on Gen3. See docs/regressions.md."
);
both_sides!(switch_foe_during_mist, entry(MIST, false));
