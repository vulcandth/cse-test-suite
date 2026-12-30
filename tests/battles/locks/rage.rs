use super::*;

fn strikes(side: Side, action: Move, movement: Move, hits: usize) -> Result<()> {
    let user = mon(MEW, [RAGE, SPLASH]);
    let foe = mon(SNORLAX, [movement, SPLASH]).level(35);
    let mut b = battle(side, [user, reserve()], foe)?;
    if movement == FURY_SWIPES {
        b.roll_for("BattleCommand_EndLoop.not_triple_kick", 3)
            .roll_for("BattleCommand_EndLoop.not_triple_kick", 3);
    }
    let t = play(&mut b, side, action, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits_by(side.other()).count(), hits);
    assert_eq!(t.after_first.active(side).raging(), action == RAGE);
    let count = if action == RAGE { hits } else { 0 };
    assert_eq!(
        t.after.active(side).stage(Attack),
        if crate::GEN == 2 { 0 } else { count as i8 }
    );
    assert_eq!(
        t.messages
            .as_slice()
            .iter()
            .filter(|s| s.contains("RageBuilding"))
            .count(),
        count
    );
    free(&b, side)?;
    if crate::GEN == 2 && action == RAGE {
        let damage = t.hits_by(side).next().unwrap().damage();
        let next = play(&mut b, side, RAGE, SPLASH)?;
        assert_eq!(next.hits[0].damage(), damage * (1 + hits as u16));
    }
    Ok(())
}
both_sides!(
    tackle_after_rage,
    strikes(RAGE, TACKLE, 1),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(tackle_after_splash, strikes(SPLASH, TACKLE, 1));
both_sides!(
    double_kick_after_rage,
    strikes(RAGE, DOUBLE_KICK, 2),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(double_kick_after_splash, strikes(SPLASH, DOUBLE_KICK, 2));
both_sides!(
    bonemerang_after_rage,
    strikes(RAGE, BONEMERANG, 2),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(bonemerang_after_splash, strikes(SPLASH, BONEMERANG, 2));
both_sides!(
    fury_swipes_after_rage,
    strikes(RAGE, FURY_SWIPES, 5),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(fury_swipes_after_splash, strikes(SPLASH, FURY_SWIPES, 5));

fn order(side: Side, first: Move, next: Move, attack: Move, stages: i8) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [RAGE, SPLASH]),
        mon(EEVEE, [QUICK_ATTACK, TACKLE, SPLASH]),
    )?;
    let start = play(&mut b, side, first, SPLASH)?;
    assert_eq!(start.after.active(side).raging(), first == RAGE);
    let t = play(&mut b, side, next, attack)?;
    assert_eq!(
        t.first,
        if attack == QUICK_ATTACK {
            side.other()
        } else {
            side
        }
    );
    assert_eq!(
        t.after.active(side).stage(Attack),
        if crate::GEN == 2 { 0 } else { stages }
    );
    assert_eq!(t.after.active(side).raging(), next == RAGE);
    Ok(())
}

both_sides!(
    quick_attack_before_splash,
    order(RAGE, SPLASH, QUICK_ATTACK, 1),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(
    tackle_after_splash_gives_no_boost,
    order(RAGE, SPLASH, TACKLE, 0)
);
both_sides!(
    quick_attack_before_first_rage_gives_no_boost,
    order(SPLASH, RAGE, QUICK_ATTACK, 0)
);
both_sides!(
    quick_attack_before_second_rage,
    order(RAGE, RAGE, QUICK_ATTACK, 1),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);
both_sides!(
    tackle_after_first_rage,
    order(SPLASH, RAGE, TACKLE, 1),
    ignore_gen3 = "Rage does not raise the Attack stage. See docs/regressions.md."
);

fn blocked(side: Side, defense: Move, expected: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [RAGE]), mon(SNORLAX, [PROTECT, SPLASH]))?;
    let t = play(&mut b, side, RAGE, defense)?;
    assert_eq!(t.hits.len(), usize::from(defense != PROTECT));
    assert_eq!(t.after.active(side).raging(), expected);
    Ok(())
}

both_sides!(rage_after_protect, blocked(PROTECT, false));
both_sides!(rage_without_protect, blocked(SPLASH, true));

core_only! {
    fn chain(side: Side, next: Move, expected: u16) -> Result<()> {
        let mut b = battle(
            side,
            mon(MEW, [RAGE, SPLASH]).level(35),
            mon(SNORLAX, [TACKLE, SPLASH]),
        )?;
        let t = play(&mut b, side, RAGE, TACKLE)?;
        let first = t.hits_by(side).next().unwrap().damage();
        let t = play(&mut b, side, next, TACKLE)?;
        if next == RAGE {
            assert_eq!(t.hits_by(side).next().unwrap().damage(), first * 2);
        }
        let third = play(&mut b, side, RAGE, SPLASH)?;
        assert_eq!(third.hits[0].damage(), first * expected);
        Ok(())
    }
    both_sides!(twice_hit_triples_damage, chain(RAGE, 3));
    both_sides!(another_move_resets_the_multiplier, chain(SPLASH, 1));
    fn interrupted(side: Side, next: Move, expected: u16) -> Result<()> {
        let mut b = battle(
            side,
            mon(MEW, [RAGE, SPLASH]).level(35),
            mon(SNORLAX, [TACKLE, PROTECT, SPLASH]),
        )?;
        let t = play(&mut b, side, RAGE, TACKLE)?;
        let first = t.hits_by(side).next().unwrap().damage();
        let blocked = play(&mut b, side, next, PROTECT)?;
        assert!(blocked.hits.is_empty());
        let last = play(&mut b, side, RAGE, SPLASH)?;
        assert_eq!(last.hits[0].damage(), first * expected);
        Ok(())
    }
    both_sides!(
        blocked_second_rage_preserves_the_multiplier,
        interrupted(RAGE, 2)
    );
    both_sides!(
        splash_during_protect_loses_the_multiplier,
        interrupted(SPLASH, 1)
    );
}
