use super::*;

fn kick(side: Side, movement: Move, action: Move, roll: u8) -> Result<()> {
    // Use the same non-critical hit and damage roll as the miss.
    let ready = || {
        battle(
            side,
            mon(MEW, [movement]).level(35),
            mon(SNORLAX, [SPLASH, PROTECT, DETECT]),
        )
    };
    let mut control = ready()?;
    let hit = play(&mut control, side, movement, SPLASH)?;
    assert_eq!(hit.hits.len(), 1);
    let damage = hit.hits[0].damage();
    assert!(damage > 8);
    assert_eq!(hit.after.active(side).hp, hit.before.active(side).hp);
    let mut b = ready()?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        movement,
        action,
    )?;
    assert!(t.hits.is_empty());
    t.messages.assert_contains("CrashedText");
    assert_eq!(
        t.before.active(side).hp - t.after.active(side).hp,
        damage / if crate::GEN == 2 { 8 } else { 2 }
    );
    Ok(())
}

fn ghost(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [movement]).level(35), mon(GASTLY, [SPLASH]))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).hp, t.before.active(side).hp);
    assert!(!t.messages.contains("CrashedText"));
    Ok(())
}
fn minimum(side: Side, movement: Move, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement]).level(1).hp(hp),
        mon(SHUCKLE, [SPLASH]),
    )?;
    let t = play(b.accuracy_roll(side, 255), side, movement, SPLASH)?;
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).hp, hp - 1);
    Ok(())
}
both_sides!(
    jump_kick_into_miss,
    kick(JUMP_KICK, SPLASH, 255),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(
    jump_kick_into_protect,
    kick(JUMP_KICK, PROTECT, 0),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(
    jump_kick_into_detect,
    kick(JUMP_KICK, DETECT, 0),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(jump_kick_into_ghost, ghost(JUMP_KICK));
both_sides!(jump_kick_minimum_crash_at_1_hp, minimum(JUMP_KICK, 1));
both_sides!(jump_kick_minimum_crash_at_2_hp, minimum(JUMP_KICK, 2));
both_sides!(
    hi_jump_kick_into_miss,
    kick(HI_JUMP_KICK, SPLASH, 255),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(
    hi_jump_kick_into_protect,
    kick(HI_JUMP_KICK, PROTECT, 0),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(
    hi_jump_kick_into_detect,
    kick(HI_JUMP_KICK, DETECT, 0),
    ignore_gen3 = "Gen3 still uses one eighth for crash damage. See docs/regressions.md."
);
both_sides!(hi_jump_kick_into_ghost, ghost(HI_JUMP_KICK));
both_sides!(hi_jump_kick_minimum_crash_at_1_hp, minimum(HI_JUMP_KICK, 1));
both_sides!(hi_jump_kick_minimum_crash_at_2_hp, minimum(HI_JUMP_KICK, 2));
