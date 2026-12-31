use super::*;

fn restriction(user: &Active, effect: Move) -> (Option<Move>, u8) {
    match effect {
        ENCORE => (user.encored_move, user.encore_turns),
        DISABLE => (user.disabled_move, user.disable_turns),
        _ => unreachable!(),
    }
}

// The replacement knows the same move in the same slot. It has not used the move.
fn history(side: Side, movement: Move, effect: Move, reserve: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, movement]);
    let mut team = vec![user.clone()];
    if reserve {
        team.push(user);
    }
    let mut b = battle(side, team, mon(SNORLAX, [effect]))?;
    let t = play(&mut b, side, movement, effect)?;
    assert_eq!(t.first, side);
    let active = t.after.active(side);
    assert_eq!(active.slot, if reserve { 2 } else { 1 });
    // Gen III excludes Baton Pass from the last move even if the switch fails.
    let expected = if reserve || crate::GEN == 3 {
        None
    } else {
        Some(movement)
    };
    assert_eq!(restriction(active, effect).0, expected);
    Ok(())
}

fn recall(side: Side, effect: Move, choice: Action, retained: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, TACKLE]);
    let mut b = battle(side, [user.clone(), user], mon(SNORLAX, [SPLASH, effect]))?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, choice, effect)?;
    assert_eq!(
        restriction(t.after.active(side), effect).0,
        retained.then_some(SPLASH)
    );
    Ok(())
}

fn disable(side: Side, choice: Move, retained: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, BATON_PASS, TACKLE]);
    let mut b = battle(side, [user.clone(), user], mon(SNORLAX, [DISABLE, SPLASH]))?;
    b.accuracy_roll(side.other(), 0).rolls([5]);
    let t = play(&mut b, side, SPLASH, DISABLE)?;
    assert_eq!(t.after.active(side).disabled_move, Some(SPLASH));
    let t = play(&mut b, side, choice, SPLASH)?;
    assert_eq!(
        t.after.active(side).disabled_move,
        retained.then_some(SPLASH)
    );
    assert_eq!(b.check_action(side, SPLASH).is_err(), retained);
    Ok(())
}

both_sides!(
    encore_cannot_select_the_previous_members_baton_pass,
    history(BATON_PASS, ENCORE, true)
);
both_sides!(
    encore_after_baton_pass_without_a_reserve,
    history(BATON_PASS, ENCORE, false),
    ignore_gen3 = "Gen3 records a failed Baton Pass as the last move. See docs/regressions.md."
);
both_sides!(
    encore_cannot_select_the_previous_members_splash,
    recall(ENCORE, switch(2), false)
);
both_sides!(
    encore_can_select_splash_when_the_lead_stays,
    recall(ENCORE, SPLASH.into(), true)
);

both_sides!(
    disable_cannot_select_the_previous_members_baton_pass,
    history(BATON_PASS, DISABLE, true)
);
both_sides!(
    disable_after_baton_pass_without_a_reserve,
    history(BATON_PASS, DISABLE, false),
    ignore_gen3 = "Gen3 records a failed Baton Pass as the last move. See docs/regressions.md."
);
both_sides!(
    disable_cannot_select_the_previous_members_splash,
    recall(DISABLE, switch(2), false)
);
both_sides!(
    disable_can_select_splash_when_the_lead_stays,
    recall(DISABLE, SPLASH.into(), true)
);

both_sides!(
    baton_pass_removes_an_active_disable,
    disable(BATON_PASS, false)
);
both_sides!(tackle_keeps_an_active_disable, disable(TACKLE, true));

fn copy(side: Side, movement: Move, action: Move, reserve: bool, expected: Move) -> Result<()> {
    let mut team = vec![mon(MEW, [SPLASH, BATON_PASS])];
    if reserve {
        team.push(mon(EEVEE, [SPLASH]));
    }
    let mut b = battle(side, team, mon(SMEARGLE, [movement]))?;
    let t = play(&mut b, side, action, movement)?;
    assert_eq!(
        t.after.active(side).slot,
        if action == BATON_PASS && reserve {
            2
        } else {
            1
        }
    );
    assert_eq!(t.after.active(side.other()).moves[0], expected);
    Ok(())
}

both_sides!(
    sketch_copies_splash_if_the_user_stays,
    copy(SKETCH, SPLASH, true, SPLASH)
);
both_sides!(
    mimic_copies_splash_if_the_user_stays,
    copy(MIMIC, SPLASH, true, SPLASH)
);
both_sides!(
    sketch_after_baton_pass,
    copy(
        SKETCH,
        BATON_PASS,
        true,
        if crate::GEN == 2 { SKETCH } else { BATON_PASS }
    ),
    ignore_gen3 = "Gen3 clears the copy target on Baton Pass. See docs/regressions.md."
);
both_sides!(mimic_after_baton_pass, copy(MIMIC, BATON_PASS, true, MIMIC));

both_sides!(
    sketch_copies_baton_pass_without_a_reserve,
    copy(SKETCH, BATON_PASS, false, BATON_PASS)
);
both_sides!(
    mimic_after_baton_pass_without_a_reserve,
    copy(
        MIMIC,
        BATON_PASS,
        false,
        if crate::GEN == 2 { BATON_PASS } else { MIMIC }
    ),
    ignore_gen3 = "Gen3 records a failed Baton Pass as the last move. See docs/regressions.md."
);
