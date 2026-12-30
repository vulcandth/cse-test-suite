use super::*;
fn verify(b: &mut Battle, side: Side, attack: Move, locked: bool) -> Result<()> {
    let user = b.state().active(side);
    assert_eq!(user.pp(attack), 0);
    assert_eq!(user.recharging(), locked);
    if locked {
        check_lock(b, side)?;
        let t = play(b, side, Continue, SPLASH)?;
        t.messages.assert_has("MustRechargeText");
        assert!(t.hits.is_empty());
        assert_eq!(t.after.active(side).pp(attack), 0);
        assert_eq!(
            t.after.active(side).pp(SPLASH),
            t.before.active(side).pp(SPLASH)
        );
    }
    free(b, side)
}

fn hit(side: Side, attack: Move, other: Move, roll: u8, success: bool) -> Result<()> {
    let lead = mon(MEW, [attack, SPLASH]).pp(attack, 1);
    let mut b = battle(side, [lead, reserve()], mon(SNORLAX, [PROTECT, SPLASH]))?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        attack,
        other,
    )?;
    assert_eq!(t.hits_by(side).count(), usize::from(success));
    verify(&mut b, side, attack, success)
}

fn drop(side: Side, attack: Move, success: bool) -> Result<()> {
    let lead = mon(MEW, [attack, SPLASH]).pp(attack, 1);
    let targets = [mon(EEVEE, [SPLASH]).hp(1), mon(SNORLAX, [SPLASH])];
    let mut b = battle(side, [lead, reserve()], targets)?;
    let t = play(
        b.accuracy_roll(side, if success { 0 } else { 255 }),
        side,
        attack,
        SPLASH,
    )?;
    assert_eq!(
        t.after.active(side.other()).slot,
        if success { 2 } else { 1 }
    );
    verify(&mut b, side, attack, success)
}

fn shield(side: Side, attack: Move, success: bool) -> Result<()> {
    let lead = mon(MEW, [attack, SPLASH]).pp(attack, 1);
    let mut b = battle(side, [lead, reserve()], mon(EEVEE, [SUBSTITUTE, SPLASH]))?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(
        b.accuracy_roll(side, if success { 0 } else { 255 }),
        side,
        attack,
        SPLASH,
    )?;
    let target = t.after.active(side.other());
    assert_eq!(target.behind_substitute(), !success);
    assert_eq!(t.before.active(side.other()).hp, target.hp);
    verify(&mut b, side, attack, success)
}

both_sides!(
    hyper_beam_requires_one_recharge_turn,
    hit(HYPER_BEAM, SPLASH, 0, true)
);
both_sides!(
    hyper_beam_miss_needs_no_recharge,
    hit(HYPER_BEAM, SPLASH, 255, false)
);
both_sides!(
    hyper_beam_blocked_by_protect,
    hit(HYPER_BEAM, PROTECT, 0, false)
);
both_sides!(
    hyper_beam_needs_recharge_after_a_knockout,
    drop(HYPER_BEAM, true)
);
both_sides!(
    hyper_beam_miss_leaves_a_one_hp_target_in_battle,
    drop(HYPER_BEAM, false)
);
both_sides!(
    hyper_beam_needs_recharge_after_breaking_a_substitute,
    shield(HYPER_BEAM, true)
);
both_sides!(
    hyper_beam_needs_no_recharge_after_missing_a_substitute,
    shield(HYPER_BEAM, false)
);

gen3_only! {
    both_sides!(
        blast_burn_requires_one_recharge_turn,
        hit(BLAST_BURN, SPLASH, 0, true)
    );
    both_sides!(
        blast_burn_miss_needs_no_recharge,
        hit(BLAST_BURN, SPLASH, 255, false)
    );
    both_sides!(
        blast_burn_blocked_by_protect,
        hit(BLAST_BURN, PROTECT, 0, false)
    );
    both_sides!(
        blast_burn_needs_recharge_after_a_knockout,
        drop(BLAST_BURN, true)
    );
    both_sides!(
        blast_burn_miss_leaves_a_one_hp_target_in_battle,
        drop(BLAST_BURN, false)
    );
    both_sides!(
        blast_burn_needs_recharge_after_breaking_a_substitute,
        shield(BLAST_BURN, true)
    );
    both_sides!(
        blast_burn_needs_no_recharge_after_missing_a_substitute,
        shield(BLAST_BURN, false)
    );
    both_sides!(
        hydro_cannon_requires_one_recharge_turn,
        hit(HYDRO_CANNON, SPLASH, 0, true)
    );
    both_sides!(
        hydro_cannon_miss_needs_no_recharge,
        hit(HYDRO_CANNON, SPLASH, 255, false)
    );
    both_sides!(
        hydro_cannon_blocked_by_protect,
        hit(HYDRO_CANNON, PROTECT, 0, false)
    );
    both_sides!(
        hydro_cannon_needs_recharge_after_a_knockout,
        drop(HYDRO_CANNON, true)
    );
    both_sides!(
        hydro_cannon_miss_leaves_a_one_hp_target_in_battle,
        drop(HYDRO_CANNON, false)
    );
    both_sides!(
        hydro_cannon_needs_recharge_after_breaking_a_substitute,
        shield(HYDRO_CANNON, true)
    );
    both_sides!(
        hydro_cannon_needs_no_recharge_after_missing_a_substitute,
        shield(HYDRO_CANNON, false)
    );
    both_sides!(
        frenzy_plant_requires_one_recharge_turn,
        hit(FRENZY_PLANT, SPLASH, 0, true)
    );
    both_sides!(
        frenzy_plant_miss_needs_no_recharge,
        hit(FRENZY_PLANT, SPLASH, 255, false)
    );
    both_sides!(
        frenzy_plant_blocked_by_protect,
        hit(FRENZY_PLANT, PROTECT, 0, false)
    );
    both_sides!(
        frenzy_plant_needs_recharge_after_a_knockout,
        drop(FRENZY_PLANT, true)
    );
    both_sides!(
        frenzy_plant_miss_leaves_a_one_hp_target_in_battle,
        drop(FRENZY_PLANT, false)
    );
    both_sides!(
        frenzy_plant_needs_recharge_after_breaking_a_substitute,
        shield(FRENZY_PLANT, true)
    );
    both_sides!(
        frenzy_plant_needs_no_recharge_after_missing_a_substitute,
        shield(FRENZY_PLANT, false)
    );
}
