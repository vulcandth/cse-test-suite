use super::*;

fn freeze(side: Side, setup: Move, target: Species, status: Status, guard: bool) -> Result<()> {
    let user = mon(MEW, [setup, ICE_BEAM]).level(35);
    let mut b = battle(side, user, mon(target, [SPLASH, SAFEGUARD]).status(status))?;
    play(&mut b, side, setup, if guard { SAFEGUARD } else { SPLASH })?;
    let t = play(
        b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0),
        side,
        ICE_BEAM,
        SPLASH,
    )?;
    assert_eq!(t.before.weather, condition(setup));
    assert_eq!(t.before.active(side.other()).safeguard != 0, guard);
    assert_eq!(t.hits_by(side).count(), 1);
    assert_eq!(t.after.active(side.other()).status, status);
    Ok(())
}
fn thaw(side: Side, setup: Move, roll: u8, expected: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(SNORLAX, [SPLASH]).status(Status::Freeze),
        mon(MEW, [setup]),
    )?;
    let t = play(b.rolls([roll]), side, SPLASH, setup)?;
    assert_eq!(t.before_residual.weather, condition(setup));
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}
both_sides!(
    ice_type_is_immune_in_sun,
    freeze(SUNNY_DAY, LAPRAS, Status::Healthy, false)
);
both_sides!(
    ice_beam_keeps_poison_in_sun,
    freeze(SUNNY_DAY, SNORLAX, Status::Poison, false)
);
both_sides!(
    ice_beam_keeps_burn_in_sun,
    freeze(SUNNY_DAY, SNORLAX, Status::Burn, false)
);
both_sides!(
    safeguard_blocks_freeze_in_sun,
    freeze(SUNNY_DAY, SNORLAX, Status::Healthy, true)
);
both_sides!(
    sun_natural_thaw_on_255,
    thaw(SUNNY_DAY, 255, Status::Freeze)
);
both_sides!(sun_natural_thaw_on_0, thaw(SUNNY_DAY, 0, Status::Healthy));
both_sides!(
    ice_type_is_immune_in_clear,
    freeze(SPLASH, LAPRAS, Status::Healthy, false)
);
both_sides!(
    ice_beam_keeps_poison_in_clear,
    freeze(SPLASH, SNORLAX, Status::Poison, false)
);
both_sides!(
    ice_beam_keeps_burn_in_clear,
    freeze(SPLASH, SNORLAX, Status::Burn, false)
);
both_sides!(
    safeguard_blocks_freeze_in_clear,
    freeze(SPLASH, SNORLAX, Status::Healthy, true)
);
both_sides!(clear_natural_thaw_on_255, thaw(SPLASH, 255, Status::Freeze));
both_sides!(clear_natural_thaw_on_0, thaw(SPLASH, 0, Status::Healthy));
