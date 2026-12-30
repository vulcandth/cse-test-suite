use super::*;

fn test(side: Side, setup: Move, roll: u8, success: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [WATER_GUN, SPLASH]),
        mon(SNORLAX, [setup, SPLASH]),
    )?;
    let first = play(&mut b, side, SPLASH, setup)?;
    assert_eq!(first.after.active(side.other()).stage(Evasion), 1);
    let t = play(b.accuracy_roll(side, roll), side, WATER_GUN, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(success));
    Ok(())
}
both_sides!(double_team_permits_roll_190, test(DOUBLE_TEAM, 190, true));
both_sides!(double_team_avoids_roll_191, test(DOUBLE_TEAM, 191, false));
both_sides!(minimize_permits_roll_190, test(MINIMIZE, 190, true));
both_sides!(minimize_avoids_roll_191, test(MINIMIZE, 191, false));

fn identify(side: Side, mark: Move, hit: bool) -> Result<()> {
    let user = mon(MEW, [FORESIGHT, WATER_GUN, SPLASH]);
    let mut b = builder(side, user, mon(SNORLAX, [SPLASH]))
        .stage(side.other(), Evasion, 4)
        .start()?;
    play(&mut b, side, mark, SPLASH)?;
    assert_eq!(
        b.state().active(side.other()).identified(),
        mark == FORESIGHT
    );
    let t = play(test_roll(&mut b, 250), side, WATER_GUN, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(
    foresight_ignores_positive_evasion,
    identify(FORESIGHT, true)
);
both_sides!(positive_evasion_without_foresight, identify(SPLASH, false));

// On Core a higher target stage suppresses both accuracy modifiers.
// Gen3 identification removes only the target's evasion stage.
fn identify_drop(side: Side, marked: bool, stage: i8, hit: bool) -> Result<()> {
    let mut b = builder(
        side,
        mon(MEW, [SPLASH, FORESIGHT, WATER_GUN]),
        mon(SNORLAX, [SPLASH]),
    )
    .stage(side, Accuracy, stage)
    .start()?;
    play(
        &mut b,
        side,
        if marked { FORESIGHT } else { SPLASH },
        SPLASH,
    )?;
    let t = play(test_roll(&mut b, 200), side, WATER_GUN, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}

both_sides!(
    accuracy_drop_on_an_identified_target,
    identify_drop(true, -1, crate::GEN == 2),
    ignore_gen3 = "Foresight applies the Core stage comparison on Gen3. See docs/regressions.md."
);
both_sides!(
    accuracy_drop_without_identification,
    identify_drop(false, -1, false)
);
both_sides!(
    identified_target_with_ordinary_accuracy,
    identify_drop(true, 0, true)
);

fn lowered(side: Side, mark: Move, evasion: i8, hit: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [mark, TACKLE]), mon(SNORLAX, [SPLASH]))
        .stage(side.other(), Evasion, evasion)
        .start()?;
    play(&mut b, side, mark, SPLASH)?;
    assert_eq!(
        b.state().active(side.other()).identified(),
        mark == FORESIGHT
    );
    let t = play(test_roll(&mut b, 250), side, TACKLE, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(hit));
    Ok(())
}
both_sides!(
    evasion_drop_on_an_identified_target,
    lowered(FORESIGHT, -1, crate::GEN == 2),
    ignore_gen3 = "Foresight applies the Core stage comparison on Gen3. See docs/regressions.md."
);
both_sides!(
    evasion_drop_without_identification,
    lowered(SPLASH, -1, true)
);
both_sides!(
    ordinary_evasion_on_an_identified_target,
    lowered(FORESIGHT, 0, false)
);
