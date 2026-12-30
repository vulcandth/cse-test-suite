use super::*;

fn check(t: &Turn, side: Side, shield: Move) {
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).protected(), shield != ENDURE);
    assert_eq!(t.after_first.active(side).enduring(), shield == ENDURE);
}

fn status(side: Side, shield: Move, condition: Status) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [shield]).hp(1).status(condition),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = play(&mut b, side, shield, SPLASH)?;
    check(&t, side, shield);
    assert!(t.hits.is_empty());
    assert_eq!(
        t.after.active(side).hp,
        u16::from(condition == Status::Healthy)
    );
    Ok(())
}

fn weather(side: Side, shield: Move, attack: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [shield]).hp(1), mon(EEVEE, [attack]))?;
    let t = play(&mut b, side, shield, attack)?;
    check(&t, side, shield);
    assert!(t.hits.is_empty());
    assert_eq!(t.after.active(side).hp, u16::from(attack == SPLASH));
    Ok(())
}

fn prior(side: Side, shield: Move, movement: Move, denominator: u16) -> Result<()> {
    let source = if movement == CURSE { GASTLY } else { MAGIKARP };
    let mut b = battle(
        side,
        mon(MEW, [SPLASH, shield]),
        mon(source, [movement, SPLASH]).level(20),
    )?;
    let start = play(&mut b, side, SPLASH, movement)?;
    let a = start.after.active(side);
    match movement {
        CURSE => assert!(a.cursed()),
        LEECH_SEED => assert!(a.seeded()),
        _ => assert!(a.wrap_turns >= 2),
    }
    let t = play(&mut b, side, shield, SPLASH)?;
    check(&t, side, shield);
    assert!(t.hits.is_empty());
    assert_eq!(a.hp - t.after.active(side).hp, a.max_hp / denominator);
    Ok(())
}
both_sides!(protect_during_poison, status(PROTECT, Status::Poison));
both_sides!(detect_during_poison, status(DETECT, Status::Poison));
both_sides!(endure_during_poison, status(ENDURE, Status::Poison));
both_sides!(protect_during_toxic, status(PROTECT, Status::Toxic));
both_sides!(detect_during_toxic, status(DETECT, Status::Toxic));
both_sides!(endure_during_toxic, status(ENDURE, Status::Toxic));
both_sides!(protect_during_burn, status(PROTECT, Status::Burn));
both_sides!(detect_during_burn, status(DETECT, Status::Burn));
both_sides!(endure_during_burn, status(ENDURE, Status::Burn));
both_sides!(protect_during_healthy, status(PROTECT, Status::Healthy));
both_sides!(detect_during_healthy, status(DETECT, Status::Healthy));
both_sides!(endure_during_healthy, status(ENDURE, Status::Healthy));
both_sides!(protect_during_sandstorm, weather(PROTECT, SANDSTORM));
both_sides!(detect_during_sandstorm, weather(DETECT, SANDSTORM));
both_sides!(endure_during_sandstorm, weather(ENDURE, SANDSTORM));
both_sides!(protect_during_splash, weather(PROTECT, SPLASH));
both_sides!(detect_during_splash, weather(DETECT, SPLASH));
both_sides!(endure_during_splash, weather(ENDURE, SPLASH));
both_sides!(protect_during_leech_seed, prior(PROTECT, LEECH_SEED, 8));
both_sides!(detect_during_leech_seed, prior(DETECT, LEECH_SEED, 8));
both_sides!(endure_during_leech_seed, prior(ENDURE, LEECH_SEED, 8));
both_sides!(protect_during_curse, prior(PROTECT, CURSE, 4));
both_sides!(detect_during_curse, prior(DETECT, CURSE, 4));
both_sides!(endure_during_curse, prior(ENDURE, CURSE, 4));
both_sides!(protect_during_wrap, prior(PROTECT, WRAP, 16));
both_sides!(detect_during_wrap, prior(DETECT, WRAP, 16));
both_sides!(endure_during_wrap, prior(ENDURE, WRAP, 16));
both_sides!(protect_during_fire_spin, prior(PROTECT, FIRE_SPIN, 16));
both_sides!(detect_during_fire_spin, prior(DETECT, FIRE_SPIN, 16));
both_sides!(endure_during_fire_spin, prior(ENDURE, FIRE_SPIN, 16));
both_sides!(protect_during_whirlpool, prior(PROTECT, WHIRLPOOL, 16));
both_sides!(detect_during_whirlpool, prior(DETECT, WHIRLPOOL, 16));
both_sides!(endure_during_whirlpool, prior(ENDURE, WHIRLPOOL, 16));
both_sides!(protect_during_clamp, prior(PROTECT, CLAMP, 16));
both_sides!(detect_during_clamp, prior(DETECT, CLAMP, 16));
both_sides!(endure_during_clamp, prior(ENDURE, CLAMP, 16));
both_sides!(protect_during_bind, prior(PROTECT, BIND, 16));
both_sides!(detect_during_bind, prior(DETECT, BIND, 16));
both_sides!(endure_during_bind, prior(ENDURE, BIND, 16));
gen3_only! {
    both_sides!(protect_during_hail, weather(PROTECT, HAIL));
    both_sides!(detect_during_hail, weather(DETECT, HAIL));
    both_sides!(endure_during_hail, weather(ENDURE, HAIL));
}
