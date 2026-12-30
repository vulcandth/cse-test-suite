use super::*;

pub(super) fn rate(movement: Move) -> u16 {
    if crate::GEN == 3 && matches!(movement, DOUBLE_EDGE | VOLT_TACKLE) {
        3
    } else {
        4
    }
}
fn knockout(side: Side, movement: Move, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).hp(100),
        mon(EEVEE, [SPLASH]).level(20).hp(hp),
    )?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), hp);
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(100 - t.after.active(side).hp, (hp / rate(movement)).max(1));
    t.messages.assert_contains("RecoilText");
    Ok(())
}
fn direct(side: Side, movement: Move, crit: bool) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]).level(35), mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.critical_roll(side, if crit { 0 } else { 255 }),
        side,
        movement,
        SPLASH,
    )?;
    let h = t.hits[0];
    assert_eq!(h.critical, crit);
    assert!(h.hp_after > 0);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(
        t.before.active(side).hp - t.after.active(side).hp,
        h.damage() / rate(movement)
    );
    Ok(())
}
fn blocked(side: Side, movement: Move, target: Species, action: Move, roll: u8) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]), mon(target, [action]))?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        movement,
        action,
    )?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
    assert!(!t.messages.contains("RecoilText"));
    Ok(())
}
both_sides!(take_down_last_1_hp, knockout(TAKE_DOWN, 1));
both_sides!(take_down_last_3_hp, knockout(TAKE_DOWN, 3));
both_sides!(take_down_last_4_hp, knockout(TAKE_DOWN, 4));
both_sides!(take_down_last_6_hp, knockout(TAKE_DOWN, 6));
both_sides!(take_down_last_7_hp, knockout(TAKE_DOWN, 7));
both_sides!(take_down_last_8_hp, knockout(TAKE_DOWN, 8));
both_sides!(take_down_last_11_hp, knockout(TAKE_DOWN, 11));
both_sides!(take_down_last_12_hp, knockout(TAKE_DOWN, 12));
both_sides!(take_down_last_13_hp, knockout(TAKE_DOWN, 13));
both_sides!(take_down_last_20_hp, knockout(TAKE_DOWN, 20));
both_sides!(take_down_ordinary, direct(TAKE_DOWN, false));
both_sides!(take_down_critical, direct(TAKE_DOWN, true));
both_sides!(take_down_protected, blocked(TAKE_DOWN, EEVEE, PROTECT, 0));
both_sides!(take_down_immune, blocked(TAKE_DOWN, GASTLY, SPLASH, 0));
both_sides!(take_down_miss, blocked(TAKE_DOWN, EEVEE, SPLASH, 255));
both_sides!(submission_last_1_hp, knockout(SUBMISSION, 1));
both_sides!(submission_last_3_hp, knockout(SUBMISSION, 3));
both_sides!(submission_last_4_hp, knockout(SUBMISSION, 4));
both_sides!(submission_last_6_hp, knockout(SUBMISSION, 6));
both_sides!(submission_last_7_hp, knockout(SUBMISSION, 7));
both_sides!(submission_last_8_hp, knockout(SUBMISSION, 8));
both_sides!(submission_last_11_hp, knockout(SUBMISSION, 11));
both_sides!(submission_last_12_hp, knockout(SUBMISSION, 12));
both_sides!(submission_last_13_hp, knockout(SUBMISSION, 13));
both_sides!(submission_last_20_hp, knockout(SUBMISSION, 20));
both_sides!(submission_ordinary, direct(SUBMISSION, false));
both_sides!(submission_critical, direct(SUBMISSION, true));
both_sides!(submission_protected, blocked(SUBMISSION, EEVEE, PROTECT, 0));
both_sides!(submission_immune, blocked(SUBMISSION, GASTLY, SPLASH, 0));
both_sides!(submission_miss, blocked(SUBMISSION, EEVEE, SPLASH, 255));
both_sides!(double_edge_last_1_hp, knockout(DOUBLE_EDGE, 1));
both_sides!(double_edge_last_3_hp, knockout(DOUBLE_EDGE, 3));
both_sides!(double_edge_last_4_hp, knockout(DOUBLE_EDGE, 4));
both_sides!(
    double_edge_last_6_hp,
    knockout(DOUBLE_EDGE, 6),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_last_7_hp,
    knockout(DOUBLE_EDGE, 7),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(double_edge_last_8_hp, knockout(DOUBLE_EDGE, 8));
both_sides!(
    double_edge_last_11_hp,
    knockout(DOUBLE_EDGE, 11),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_last_12_hp,
    knockout(DOUBLE_EDGE, 12),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_last_13_hp,
    knockout(DOUBLE_EDGE, 13),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_last_20_hp,
    knockout(DOUBLE_EDGE, 20),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_ordinary,
    direct(DOUBLE_EDGE, false),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_critical,
    direct(DOUBLE_EDGE, true),
    ignore_gen3 = "Gen3 Double-Edge uses one quarter. See docs/regressions.md."
);
both_sides!(
    double_edge_protected,
    blocked(DOUBLE_EDGE, EEVEE, PROTECT, 0)
);
both_sides!(double_edge_immune, blocked(DOUBLE_EDGE, GASTLY, SPLASH, 0));
gen3_only! {
    both_sides!(
        volt_tackle_last_1_hp,
        knockout(VOLT_TACKLE, 1),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_3_hp,
        knockout(VOLT_TACKLE, 3),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_4_hp,
        knockout(VOLT_TACKLE, 4),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_6_hp,
        knockout(VOLT_TACKLE, 6),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_7_hp,
        knockout(VOLT_TACKLE, 7),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_8_hp,
        knockout(VOLT_TACKLE, 8),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_11_hp,
        knockout(VOLT_TACKLE, 11),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_12_hp,
        knockout(VOLT_TACKLE, 12),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_13_hp,
        knockout(VOLT_TACKLE, 13),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_last_20_hp,
        knockout(VOLT_TACKLE, 20),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_ordinary,
        direct(VOLT_TACKLE, false),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_critical,
        direct(VOLT_TACKLE, true),
        ignore_both = "Volt Tackle has no recoil. See docs/regressions.md."
    );
    both_sides!(
        volt_tackle_protected,
        blocked(VOLT_TACKLE, EEVEE, PROTECT, 0)
    );
    both_sides!(
        volt_tackle_immune,
        blocked(VOLT_TACKLE, SANDSHREW, SPLASH, 0)
    );
}
