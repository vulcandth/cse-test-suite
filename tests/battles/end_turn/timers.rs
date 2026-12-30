use super::*;

fn count(user: &Active, screen: Move) -> u8 {
    match screen {
        REFLECT => user.reflect,
        LIGHT_SCREEN => user.light_screen,
        SAFEGUARD => user.safeguard,
        _ => unreachable!(),
    }
}
// Set two independent effects either together on opposite sides or a turn apart.
fn overlap(side: Side, first: Move, second: Move, same: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [first, second, SPLASH]),
        mon(EEVEE, [second, SPLASH]),
    )?;
    let other = if same { side } else { side.other() };
    for n in 1..=6u8 {
        let action = match n {
            1 => first,
            2 if same => second,
            _ => SPLASH,
        };
        let t = play(
            &mut b,
            side,
            action,
            if !same && n == 1 { second } else { SPLASH },
        )?;
        assert_eq!(count(t.after.active(side), first), 5u8.saturating_sub(n));
        let expected = if same && n == 1 {
            0
        } else {
            (5 + u8::from(same)).saturating_sub(n)
        };
        assert_eq!(count(t.after.active(other), second), expected);
    }
    Ok(())
}
both_sides!(
    reflect_ends_before_light_screen,
    overlap(REFLECT, LIGHT_SCREEN, true)
);
both_sides!(
    reflect_ends_with_opposing_light_screen,
    overlap(REFLECT, LIGHT_SCREEN, false)
);
both_sides!(
    reflect_ends_before_safeguard,
    overlap(REFLECT, SAFEGUARD, true)
);
both_sides!(
    reflect_ends_with_opposing_safeguard,
    overlap(REFLECT, SAFEGUARD, false)
);
both_sides!(
    light_screen_ends_before_reflect,
    overlap(LIGHT_SCREEN, REFLECT, true)
);
both_sides!(
    light_screen_ends_with_opposing_reflect,
    overlap(LIGHT_SCREEN, REFLECT, false)
);
both_sides!(
    light_screen_ends_before_safeguard,
    overlap(LIGHT_SCREEN, SAFEGUARD, true)
);
both_sides!(
    light_screen_ends_with_opposing_safeguard,
    overlap(LIGHT_SCREEN, SAFEGUARD, false)
);
both_sides!(
    safeguard_ends_before_reflect,
    overlap(SAFEGUARD, REFLECT, true)
);
both_sides!(
    safeguard_ends_with_opposing_reflect,
    overlap(SAFEGUARD, REFLECT, false)
);
both_sides!(
    safeguard_ends_before_light_screen,
    overlap(SAFEGUARD, LIGHT_SCREEN, true)
);
both_sides!(
    safeguard_ends_with_opposing_light_screen,
    overlap(SAFEGUARD, LIGHT_SCREEN, false)
);
