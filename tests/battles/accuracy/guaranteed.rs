use super::*;

fn always(side: Side, movement: Move, guard: bool) -> Result<()> {
    let mut b = builder(side, mon(SNORLAX, [movement]), mon(MEW, [SPLASH, PROTECT]))
        .stage(side, Accuracy, -6)
        .stage(side.other(), Evasion, 6)
        .start()?;
    let t = play(
        test_roll(&mut b, 255),
        side,
        movement,
        if guard { PROTECT } else { SPLASH },
    )?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.hits_by(side).count(), usize::from(!guard));
    Ok(())
}

both_sides!(swift_ignores_both_stages, always(SWIFT, false));
both_sides!(swift_respects_protect, always(SWIFT, true));
both_sides!(
    faint_attack_ignores_both_stages,
    always(FAINT_ATTACK, false)
);
both_sides!(faint_attack_respects_protect, always(FAINT_ATTACK, true));
both_sides!(vital_throw_ignores_both_stages, always(VITAL_THROW, false));
both_sides!(vital_throw_respects_protect, always(VITAL_THROW, true));
gen3_only! {
    both_sides!(aerial_ace_ignores_both_stages, always(AERIAL_ACE, false));
    both_sides!(aerial_ace_respects_protect, always(AERIAL_ACE, true));
    both_sides!(
        magical_leaf_ignores_both_stages,
        always(MAGICAL_LEAF, false)
    );
    both_sides!(magical_leaf_respects_protect, always(MAGICAL_LEAF, true));
    both_sides!(
        shadow_punch_ignores_both_stages,
        always(SHADOW_PUNCH, false)
    );
    both_sides!(shadow_punch_respects_protect, always(SHADOW_PUNCH, true));
}

fn lock(side: Side, setup: Move, first_hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [LOCK_ON, MIND_READER, SPLASH, TACKLE]),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(test_roll(&mut b, 255), side, TACKLE, SPLASH)?;
    assert_eq!(t.hits_by(side).count(), usize::from(first_hit));
    let next = play(b.accuracy_roll(side, 255), side, TACKLE, SPLASH)?;
    assert_eq!(next.hits_by(side).count(), 0);
    Ok(())
}

both_sides!(lock_on_guarantees_one_attack, lock(LOCK_ON, true));
both_sides!(mind_reader_guarantees_one_attack, lock(MIND_READER, true));
both_sides!(splash_guarantees_nothing, lock(SPLASH, false));
