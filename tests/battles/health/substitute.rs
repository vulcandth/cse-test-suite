use super::*;
mod payment;

fn drain(side: Side, movement: Move, level: u8, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement, SPLASH]).level(level).hp(10),
        mon(EEVEE, [SUBSTITUTE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    let covered = setup == SUBSTITUTE;
    let hit = !covered || crate::GEN == 3;
    assert_eq!(t.hits.len(), usize::from(hit));
    if !hit {
        assert_eq!(t.after.active(side.other()).substitute_hp, 32);
        assert_eq!(t.after.active(side).hp, 10);
        return Ok(());
    }
    let h = t.hits[0];
    assert_eq!(h.hit_substitute, covered);
    let damage = if covered {
        h.substitute_damage()
    } else {
        h.damage()
    };
    assert!(damage > 1);
    if covered {
        assert_eq!(h.substitute_after == 0, level == 100);
        assert_eq!(h.damage(), 0);
    }
    let expected = (10 + damage / 2).min(t.before.active(side).max_hp);
    assert_eq!(t.after.active(side).hp, expected);
    Ok(())
}
fn recoil(side: Side, movement: Move, level: u8, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        if movement == STRUGGLE {
            mon(MEW, [SPLASH]).level(level).pp(SPLASH, 1)
        } else {
            mon(MEW, [movement, SPLASH]).level(level)
        },
        mon(SNORLAX, [SUBSTITUTE, SPLASH]),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    if movement == STRUGGLE {
        assert_eq!(b.fight_menu(side)?.actions, [Action::Move(STRUGGLE)]);
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    let h = t.hits[0];
    let covered = setup == SUBSTITUTE;
    assert_eq!(h.hit_substitute, covered);
    let damage = if covered {
        assert_eq!(h.damage(), 0);
        assert_eq!(h.substitute_after == 0, level == 100);
        h.substitute_damage()
    } else {
        h.damage()
    };
    let cost = if covered && crate::GEN == 2 {
        1
    } else {
        (damage / super::recoil::rate(movement)).max(1)
    };
    assert_eq!(t.before.active(side).hp - t.after.active(side).hp, cost);
    Ok(())
}

both_sides!(
    absorb_on_partial,
    drain(ABSORB, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(absorb_without_substitute_at_25, drain(ABSORB, 25, SPLASH));
both_sides!(
    absorb_on_break,
    drain(ABSORB, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(absorb_without_substitute_at_100, drain(ABSORB, 100, SPLASH));
both_sides!(
    mega_drain_on_partial,
    drain(MEGA_DRAIN, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    mega_drain_without_substitute_at_25,
    drain(MEGA_DRAIN, 25, SPLASH)
);
both_sides!(
    mega_drain_on_break,
    drain(MEGA_DRAIN, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    mega_drain_without_substitute_at_100,
    drain(MEGA_DRAIN, 100, SPLASH)
);
both_sides!(
    giga_drain_on_partial,
    drain(GIGA_DRAIN, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    giga_drain_without_substitute_at_25,
    drain(GIGA_DRAIN, 25, SPLASH)
);
both_sides!(
    giga_drain_on_break,
    drain(GIGA_DRAIN, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    giga_drain_without_substitute_at_100,
    drain(GIGA_DRAIN, 100, SPLASH)
);
both_sides!(
    leech_life_on_partial,
    drain(LEECH_LIFE, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    leech_life_without_substitute_at_25,
    drain(LEECH_LIFE, 25, SPLASH)
);
both_sides!(
    leech_life_on_break,
    drain(LEECH_LIFE, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 rejects draining moves against a substitute. See docs/regressions.md."
);
both_sides!(
    leech_life_without_substitute_at_100,
    drain(LEECH_LIFE, 100, SPLASH)
);
both_sides!(
    take_down_on_partial,
    recoil(TAKE_DOWN, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    take_down_on_break,
    recoil(TAKE_DOWN, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    submission_on_partial,
    recoil(SUBMISSION, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    submission_on_break,
    recoil(SUBMISSION, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    double_edge_on_partial,
    recoil(DOUBLE_EDGE, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    double_edge_on_break,
    recoil(DOUBLE_EDGE, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);

fn dream(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, DREAM_EATER]).hp(20),
        mon(EEVEE, [SUBSTITUTE, REST, SPLASH]).hp(110),
    )?;
    play(&mut b, side, SPLASH, setup)?;
    let rest = play(&mut b, side, SPLASH, REST)?;
    assert_eq!(rest.after.active(side.other()).status, Status::Sleep(3));
    let t = play(&mut b, side, DREAM_EATER, SPLASH)?;
    let hit = setup == SPLASH;
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.active(side).hp > 20, hit);
    assert_eq!(
        t.after.active(side.other()).substitute_hp,
        if hit { 0 } else { 32 }
    );
    Ok(())
}
both_sides!(dream_eater_stopped_by_a_substitute, dream(SUBSTITUTE));
both_sides!(dream_eater_without_a_substitute, dream(SPLASH));
both_sides!(
    take_down_without_substitute_at_25,
    recoil(TAKE_DOWN, 25, SPLASH)
);
both_sides!(
    take_down_without_substitute_at_100,
    recoil(TAKE_DOWN, 100, SPLASH)
);
both_sides!(
    submission_without_substitute_at_25,
    recoil(SUBMISSION, 25, SPLASH)
);
both_sides!(
    submission_without_substitute_at_100,
    recoil(SUBMISSION, 100, SPLASH)
);
both_sides!(
    double_edge_without_substitute_at_25,
    recoil(DOUBLE_EDGE, 25, SPLASH),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_without_substitute_at_100,
    recoil(DOUBLE_EDGE, 100, SPLASH),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    struggle_on_partial,
    recoil(STRUGGLE, 25, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    struggle_without_substitute_at_25,
    recoil(STRUGGLE, 25, SPLASH)
);
both_sides!(
    struggle_on_break,
    recoil(STRUGGLE, 100, SUBSTITUTE),
    ignore_gen3 = "Gen3 recoil against a substitute is always one HP. See docs/regressions.md."
);
both_sides!(
    struggle_without_substitute_at_100,
    recoil(STRUGGLE, 100, SPLASH)
);
