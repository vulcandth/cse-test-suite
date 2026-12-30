use super::*;

fn trap(side: Side, attack: Move, next: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH, PROTECT, FLY, DIG]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [attack, SPLASH]).level(20),
    )?;
    let t = play(
        b.roll_for("BattleCommand_TrapTarget.got_trap", 2),
        side,
        SPLASH,
        attack,
    )?;
    assert_eq!(t.after.active(side).wrap_turns, 4);
    let t = play(&mut b, side, next, SPLASH)?;
    let before = t.before_residual.active(side);
    assert_eq!(before.airborne(), next == FLY);
    assert_eq!(before.underground(), next == DIG);
    let after = t.after.active(side);
    assert_eq!(after.wrap_turns, 3);
    assert_eq!(before.hp - after.hp, after.max_hp / 16);
    Ok(())
}
fn refresh(side: Side, again: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [BIND, WRAP, SPLASH]).level(20),
    )?;
    play(
        b.roll_for("BattleCommand_TrapTarget.got_trap", 0),
        side,
        SPLASH,
        WRAP,
    )?;
    let t = play(&mut b, side, SPLASH, again)?;
    assert_eq!(t.after.active(side).wrap_turns, 1);
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).wrap_turns, 0);
    assert!(t.messages.contains("UserWasReleasedFromStringBuffer1"));
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    Ok(())
}
both_sides!(wrap_ticks_regular, trap(WRAP, SPLASH));
both_sides!(wrap_ticks_protect, trap(WRAP, PROTECT));
both_sides!(wrap_ticks_in_flight, trap(WRAP, FLY));
both_sides!(wrap_ticks_underground, trap(WRAP, DIG));
both_sides!(bind_ticks_regular, trap(BIND, SPLASH));
both_sides!(bind_ticks_protect, trap(BIND, PROTECT));
both_sides!(bind_ticks_in_flight, trap(BIND, FLY));
both_sides!(bind_ticks_underground, trap(BIND, DIG));
both_sides!(clamp_ticks_regular, trap(CLAMP, SPLASH));
both_sides!(clamp_ticks_protect, trap(CLAMP, PROTECT));
both_sides!(clamp_ticks_in_flight, trap(CLAMP, FLY));
both_sides!(clamp_ticks_underground, trap(CLAMP, DIG));
both_sides!(fire_spin_ticks_regular, trap(FIRE_SPIN, SPLASH));
both_sides!(fire_spin_ticks_protect, trap(FIRE_SPIN, PROTECT));
both_sides!(fire_spin_ticks_in_flight, trap(FIRE_SPIN, FLY));
both_sides!(fire_spin_ticks_underground, trap(FIRE_SPIN, DIG));
both_sides!(whirlpool_ticks_regular, trap(WHIRLPOOL, SPLASH));
both_sides!(whirlpool_ticks_protect, trap(WHIRLPOOL, PROTECT));
both_sides!(whirlpool_ticks_in_flight, trap(WHIRLPOOL, FLY));
both_sides!(whirlpool_ticks_underground, trap(WHIRLPOOL, DIG));
both_sides!(wrap_ends_without_renewal, refresh(SPLASH));
both_sides!(wrap_cannot_restart_wrap, refresh(WRAP));
both_sides!(bind_cannot_restart_wrap, refresh(BIND));
