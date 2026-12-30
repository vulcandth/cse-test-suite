use super::*;

fn mark(side: Side, movement: Move, change: Action, expected: bool) -> Result<()> {
    let user = mon(MEW, [SPLASH, BATON_PASS, MINIMIZE, DEFENSE_CURL]);
    let mut b = battle(
        side,
        [user.clone(), user],
        mon(SNORLAX, [FORESIGHT, SPLASH]),
    )?;
    let marked = |m: &Active| match movement {
        FORESIGHT => m.identified(),
        MINIMIZE => m.minimized(),
        DEFENSE_CURL => m.curled(),
        _ => unreachable!(),
    };
    let t = if movement == FORESIGHT {
        play(&mut b, side, SPLASH, FORESIGHT)?
    } else {
        play(&mut b, side, movement, SPLASH)?
    };
    assert!(marked(t.after.active(side)));
    let t = play(&mut b, side, change, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.slot, 2);
    if movement != FORESIGHT {
        let stat = if movement == MINIMIZE {
            Evasion
        } else {
            Defense
        };
        assert_eq!(active.stage(stat), i8::from(change == BATON_PASS.into()));
    }
    assert_eq!(marked(active), expected);
    Ok(())
}

both_sides!(
    a_switch_removes_identification,
    mark(FORESIGHT, switch(2), false)
);
both_sides!(a_switch_ends_minimize, mark(MINIMIZE, switch(2), false));
both_sides!(
    a_switch_ends_the_rollout_bonus,
    mark(DEFENSE_CURL, switch(2), false)
);
core_only! {
    both_sides!(identification_after_baton_pass, mark(FORESIGHT,BATON_PASS.into(),crate::GEN==2));
}
gen3_only! {
    both_sides!(identification_after_baton_pass, mark(FORESIGHT,BATON_PASS.into(),crate::GEN==2), ignore_both = "Gen3 carries the Core flag across Baton Pass. See docs/regressions.md.");
}
core_only! {
    both_sides!(minimize_after_baton_pass, mark(MINIMIZE,BATON_PASS.into(),crate::GEN==2));
}
gen3_only! {
    both_sides!(minimize_after_baton_pass, mark(MINIMIZE,BATON_PASS.into(),crate::GEN==2), ignore_both = "Gen3 carries the Core flag across Baton Pass. See docs/regressions.md.");
}
core_only! {
    both_sides!(defense_curl_after_baton_pass, mark(DEFENSE_CURL,BATON_PASS.into(),crate::GEN==2));
}
gen3_only! {
    both_sides!(defense_curl_after_baton_pass, mark(DEFENSE_CURL,BATON_PASS.into(),crate::GEN==2), ignore_both = "Gen3 carries the Core flag across Baton Pass. See docs/regressions.md.");
}

fn attraction(side: Side, change: Action, expected: bool) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, BATON_PASS]);
    let female = if crate::GEN == 2 {
        user.dvs([7, 0, 15, 15, 15, 15])
    } else {
        user.female(true)
    };
    let male = mon(EEVEE, [SPLASH, BATON_PASS]);
    let caster = mon(SNORLAX, [ATTRACT, SPLASH]);
    let mut b = if side == Opponent && crate::GEN == 3 {
        battle(side, [male.clone(), male], caster.female(true))?
    } else {
        battle(side, [female.clone(), female], caster)?
    };
    let t = play(&mut b, side, SPLASH, ATTRACT)?;
    assert!(t.after.active(side).attracted());
    b.optional_rolls([0]);
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(
        t.after.active(side).slot,
        if change == SPLASH.into() { 1 } else { 2 }
    );
    assert_eq!(t.after.active(side).attracted(), expected);
    Ok(())
}

both_sides!(attraction_ends_on_a_switch, attraction(switch(2), false));
both_sides!(
    attraction_ends_on_baton_pass,
    attraction(BATON_PASS.into(), false)
);
both_sides!(
    attraction_stays_without_a_switch,
    attraction(SPLASH.into(), true)
);
