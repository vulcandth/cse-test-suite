use super::*;

fn category(side: Side, attack: Move, reply: Move, returns: bool) -> Result<()> {
    let mut b = battle(side, mon(LAPRAS, [reply]), mon(MEW, [attack]).level(35))?;
    let t = play(&mut b, side, reply, attack)?;
    assert_eq!(t.hits_by(side.other()).count(), 1);
    response(&t, side, attack, reply, returns);
    Ok(())
}
both_sides!(counter_returns_tackle, category(TACKLE, COUNTER, true));
both_sides!(
    mirror_coat_rejects_tackle,
    category(TACKLE, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_karate_chop,
    category(KARATE_CHOP, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_karate_chop,
    category(KARATE_CHOP, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_wing_attack,
    category(WING_ATTACK, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_wing_attack,
    category(WING_ATTACK, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_poison_sting,
    category(POISON_STING, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_poison_sting,
    category(POISON_STING, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_earthquake,
    category(EARTHQUAKE, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_earthquake,
    category(EARTHQUAKE, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_rock_throw,
    category(ROCK_THROW, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_rock_throw,
    category(ROCK_THROW, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_leech_life,
    category(LEECH_LIFE, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_leech_life,
    category(LEECH_LIFE, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_shadow_ball,
    category(SHADOW_BALL, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_shadow_ball,
    category(SHADOW_BALL, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_steel_wing,
    category(STEEL_WING, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_steel_wing,
    category(STEEL_WING, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_seismic_toss,
    category(SEISMIC_TOSS, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_seismic_toss,
    category(SEISMIC_TOSS, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_night_shade,
    category(NIGHT_SHADE, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_night_shade,
    category(NIGHT_SHADE, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_sonicboom,
    category(SONICBOOM, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_sonicboom,
    category(SONICBOOM, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_super_fang,
    category(SUPER_FANG, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_super_fang,
    category(SUPER_FANG, MIRROR_COAT, false)
);
both_sides!(
    counter_returns_hidden_power,
    category(HIDDEN_POWER, COUNTER, true)
);
both_sides!(
    mirror_coat_rejects_hidden_power,
    category(HIDDEN_POWER, MIRROR_COAT, false)
);
both_sides!(counter_rejects_bite, category(BITE, COUNTER, false));
both_sides!(mirror_coat_returns_bite, category(BITE, MIRROR_COAT, true));
both_sides!(
    counter_rejects_water_gun,
    category(WATER_GUN, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_water_gun,
    category(WATER_GUN, MIRROR_COAT, true)
);
both_sides!(counter_rejects_ember, category(EMBER, COUNTER, false));
both_sides!(
    mirror_coat_returns_ember,
    category(EMBER, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_vine_whip,
    category(VINE_WHIP, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_vine_whip,
    category(VINE_WHIP, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_thundershock,
    category(THUNDERSHOCK, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_thundershock,
    category(THUNDERSHOCK, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_confusion,
    category(CONFUSION, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_confusion,
    category(CONFUSION, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_powder_snow,
    category(POWDER_SNOW, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_powder_snow,
    category(POWDER_SNOW, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_dragonbreath,
    category(DRAGONBREATH, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_dragonbreath,
    category(DRAGONBREATH, MIRROR_COAT, true)
);
both_sides!(
    counter_rejects_dragon_rage,
    category(DRAGON_RAGE, COUNTER, false)
);
both_sides!(
    mirror_coat_returns_dragon_rage,
    category(DRAGON_RAGE, MIRROR_COAT, true)
);
both_sides!(counter_rejects_psywave, category(PSYWAVE, COUNTER, false));
both_sides!(
    mirror_coat_returns_psywave,
    category(PSYWAVE, MIRROR_COAT, true)
);
both_sides!(counter_handles_beat_up, category(BEAT_UP, COUNTER, false));
both_sides!(
    mirror_coat_handles_beat_up,
    category(BEAT_UP, MIRROR_COAT, crate::GEN == 2),
    ignore_gen3 = "The Gen3 Beat Up ruling needs confirmation. See docs/regressions.md."
);

fn false_swipe(side: Side, hp: u16) -> Result<()> {
    let mut b = battle(side, mon(LAPRAS, [COUNTER]).hp(hp), mon(MEW, [FALSE_SWIPE]))?;
    let t = play(&mut b, side, COUNTER, FALSE_SWIPE)?;
    assert_eq!(t.hits[0].hp_after, 1);
    check(&t, side, COUNTER, 2 * (hp - 1));
    Ok(())
}
both_sides!(false_swipe_at_one_hp, false_swipe(1));
both_sides!(false_swipe_at_two_hp, false_swipe(2));
both_sides!(false_swipe_at_three_hp, false_swipe(3));

fn no_attack(side: Side, attack: Move, reply: Move) -> Result<()> {
    let mut b = battle(side, mon(LAPRAS, [reply]), mon(MEW, [attack]))?;
    let t = play(&mut b, side, reply, attack)?;
    assert!(t.hits.is_empty());
    check(&t, side, reply, 0);
    Ok(())
}
both_sides!(counter_fails_after_growl, no_attack(GROWL, COUNTER));
both_sides!(counter_fails_after_splash, no_attack(SPLASH, COUNTER));
both_sides!(counter_fails_after_recover, no_attack(RECOVER, COUNTER));
both_sides!(
    counter_fails_after_thunder_wave,
    no_attack(THUNDER_WAVE, COUNTER)
);
both_sides!(mirror_coat_fails_after_growl, no_attack(GROWL, MIRROR_COAT));
both_sides!(
    mirror_coat_fails_after_splash,
    no_attack(SPLASH, MIRROR_COAT)
);
both_sides!(
    mirror_coat_fails_after_recover,
    no_attack(RECOVER, MIRROR_COAT)
);
both_sides!(
    mirror_coat_fails_after_thunder_wave,
    no_attack(THUNDER_WAVE, MIRROR_COAT)
);
