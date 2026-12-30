use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};

fn condition(
    side: Side,
    setup: Move,
    movement: Move,
    status: Status,
    confuse: bool,
    damaging: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SAFEGUARD, SPLASH]),
        mon(SNORLAX, [movement, SPLASH]).level(30),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    b.optional_roll_for("BattleCommand_EffectChance.got_move_chance", 0)
        .optional_roll_for("BattleCommand_SleepTarget.random_loop", 1)
        .optional_roll_for("BattleCommand_FinishConfusingTarget.got_confuse_count", 0)
        .optional_roll_for(
            if side == Player {
                "HandleDefrost.do_player_turn"
            } else {
                "HandleDefrost.do_enemy_turn"
            },
            255,
        );
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side);
    assert_eq!(t.hits.len(), usize::from(damaging));
    let a = t.after.active(side);
    let guarded = setup == SAFEGUARD;
    assert_eq!(a.safeguard, if guarded { 3 } else { 0 });
    assert_eq!(a.status, if guarded { Healthy } else { status });
    assert_eq!(a.confused(), !guarded && confuse);
    if movement == SWAGGER {
        assert_eq!(a.stage(Attack), 2);
    }
    Ok(())
}
fn report(side: Side, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [SAFEGUARD, SPLASH]),
        mon(SNORLAX, [POISONPOWDER, SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, SPLASH, POISONPOWDER)?;
    assert_eq!(
        t.messages.contains("SafeguardProtectText"),
        setup == SAFEGUARD
    );
    Ok(())
}
both_sides!(safeguard_announces_the_blocked_poison, report(SAFEGUARD));
both_sides!(no_protection_message_without_safeguard, report(SPLASH));
both_sides!(
    safeguard_blocks_the_status_from_toxic,
    condition(SAFEGUARD, TOXIC, Toxic, false, false)
);
both_sides!(
    toxic_works_without_safeguard,
    condition(SPLASH, TOXIC, Toxic, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_poisonpowder,
    condition(SAFEGUARD, POISONPOWDER, Poison, false, false)
);
both_sides!(
    poisonpowder_works_without_safeguard,
    condition(SPLASH, POISONPOWDER, Poison, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_poison_gas,
    condition(SAFEGUARD, POISON_GAS, Poison, false, false)
);
both_sides!(
    poison_gas_works_without_safeguard,
    condition(SPLASH, POISON_GAS, Poison, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_thunder_wave,
    condition(SAFEGUARD, THUNDER_WAVE, Paralysis, false, false)
);
both_sides!(
    thunder_wave_works_without_safeguard,
    condition(SPLASH, THUNDER_WAVE, Paralysis, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_glare,
    condition(SAFEGUARD, GLARE, Paralysis, false, false)
);
both_sides!(
    glare_works_without_safeguard,
    condition(SPLASH, GLARE, Paralysis, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_stun_spore,
    condition(SAFEGUARD, STUN_SPORE, Paralysis, false, false)
);
both_sides!(
    stun_spore_works_without_safeguard,
    condition(SPLASH, STUN_SPORE, Paralysis, false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_spore,
    condition(SAFEGUARD, SPORE, Sleep(2), false, false)
);
both_sides!(
    spore_works_without_safeguard,
    condition(SPLASH, SPORE, Sleep(2), false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_sing,
    condition(SAFEGUARD, SING, Sleep(2), false, false)
);
both_sides!(
    sing_works_without_safeguard,
    condition(SPLASH, SING, Sleep(2), false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_sleep_powder,
    condition(SAFEGUARD, SLEEP_POWDER, Sleep(2), false, false)
);
both_sides!(
    sleep_powder_works_without_safeguard,
    condition(SPLASH, SLEEP_POWDER, Sleep(2), false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_hypnosis,
    condition(SAFEGUARD, HYPNOSIS, Sleep(2), false, false)
);
both_sides!(
    hypnosis_works_without_safeguard,
    condition(SPLASH, HYPNOSIS, Sleep(2), false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_lovely_kiss,
    condition(SAFEGUARD, LOVELY_KISS, Sleep(2), false, false)
);
both_sides!(
    lovely_kiss_works_without_safeguard,
    condition(SPLASH, LOVELY_KISS, Sleep(2), false, false)
);
both_sides!(
    safeguard_blocks_the_status_from_confuse_ray,
    condition(SAFEGUARD, CONFUSE_RAY, Healthy, true, false)
);
both_sides!(
    confuse_ray_works_without_safeguard,
    condition(SPLASH, CONFUSE_RAY, Healthy, true, false)
);
both_sides!(
    safeguard_blocks_the_status_from_swagger,
    condition(SAFEGUARD, SWAGGER, Healthy, true, false)
);
both_sides!(
    swagger_works_without_safeguard,
    condition(SPLASH, SWAGGER, Healthy, true, false)
);
both_sides!(
    safeguard_blocks_the_status_from_supersonic,
    condition(SAFEGUARD, SUPERSONIC, Healthy, true, false)
);
both_sides!(
    supersonic_works_without_safeguard,
    condition(SPLASH, SUPERSONIC, Healthy, true, false)
);
both_sides!(
    safeguard_blocks_the_status_from_sweet_kiss,
    condition(SAFEGUARD, SWEET_KISS, Healthy, true, false)
);
both_sides!(
    sweet_kiss_works_without_safeguard,
    condition(SPLASH, SWEET_KISS, Healthy, true, false)
);
both_sides!(
    safeguard_blocks_the_status_from_ember,
    condition(SAFEGUARD, EMBER, Burn, false, true)
);
both_sides!(
    ember_works_without_safeguard,
    condition(SPLASH, EMBER, Burn, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_flamethrower,
    condition(SAFEGUARD, FLAMETHROWER, Burn, false, true)
);
both_sides!(
    flamethrower_works_without_safeguard,
    condition(SPLASH, FLAMETHROWER, Burn, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_fire_punch,
    condition(SAFEGUARD, FIRE_PUNCH, Burn, false, true)
);
both_sides!(
    fire_punch_works_without_safeguard,
    condition(SPLASH, FIRE_PUNCH, Burn, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_poison_sting,
    condition(SAFEGUARD, POISON_STING, Poison, false, true)
);
both_sides!(
    poison_sting_works_without_safeguard,
    condition(SPLASH, POISON_STING, Poison, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_sludge,
    condition(SAFEGUARD, SLUDGE, Poison, false, true)
);
both_sides!(
    sludge_works_without_safeguard,
    condition(SPLASH, SLUDGE, Poison, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_sludge_bomb,
    condition(SAFEGUARD, SLUDGE_BOMB, Poison, false, true)
);
both_sides!(
    sludge_bomb_works_without_safeguard,
    condition(SPLASH, SLUDGE_BOMB, Poison, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_ice_beam,
    condition(SAFEGUARD, ICE_BEAM, Freeze, false, true)
);
both_sides!(
    ice_beam_works_without_safeguard,
    condition(SPLASH, ICE_BEAM, Freeze, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_ice_punch,
    condition(SAFEGUARD, ICE_PUNCH, Freeze, false, true)
);
both_sides!(
    ice_punch_works_without_safeguard,
    condition(SPLASH, ICE_PUNCH, Freeze, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_blizzard,
    condition(SAFEGUARD, BLIZZARD, Freeze, false, true)
);
both_sides!(
    blizzard_works_without_safeguard,
    condition(SPLASH, BLIZZARD, Freeze, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_thunderbolt,
    condition(SAFEGUARD, THUNDERBOLT, Paralysis, false, true)
);
both_sides!(
    thunderbolt_works_without_safeguard,
    condition(SPLASH, THUNDERBOLT, Paralysis, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_thunderpunch,
    condition(SAFEGUARD, THUNDERPUNCH, Paralysis, false, true)
);
both_sides!(
    thunderpunch_works_without_safeguard,
    condition(SPLASH, THUNDERPUNCH, Paralysis, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_body_slam,
    condition(SAFEGUARD, BODY_SLAM, Paralysis, false, true)
);
both_sides!(
    body_slam_works_without_safeguard,
    condition(SPLASH, BODY_SLAM, Paralysis, false, true)
);
both_sides!(
    safeguard_blocks_the_status_from_confusion,
    condition(SAFEGUARD, CONFUSION, Healthy, true, true)
);
both_sides!(
    confusion_works_without_safeguard,
    condition(SPLASH, CONFUSION, Healthy, true, true)
);
both_sides!(
    safeguard_blocks_the_status_from_psybeam,
    condition(SAFEGUARD, PSYBEAM, Healthy, true, true)
);
both_sides!(
    psybeam_works_without_safeguard,
    condition(SPLASH, PSYBEAM, Healthy, true, true)
);
both_sides!(
    safeguard_blocks_the_status_from_dizzy_punch,
    condition(SAFEGUARD, DIZZY_PUNCH, Healthy, true, true)
);
both_sides!(
    dizzy_punch_works_without_safeguard,
    condition(SPLASH, DIZZY_PUNCH, Healthy, true, true)
);
gen3_only! {
    both_sides!(
        safeguard_blocks_the_status_from_will_o_wisp,
        condition(SAFEGUARD, WILL_O_WISP, Burn, false, false)
    );
    both_sides!(
        will_o_wisp_works_without_safeguard,
        condition(SPLASH, WILL_O_WISP, Burn, false, false),
        ignore_both = "Will-O-Wisp poisons the unprotected target. See docs/regressions.md."
    );
    both_sides!(
        safeguard_blocks_the_status_from_water_pulse,
        condition(SAFEGUARD, WATER_PULSE, Healthy, true, true)
    );
    both_sides!(
        water_pulse_works_without_safeguard,
        condition(SPLASH, WATER_PULSE, Healthy, true, true)
    );
}
