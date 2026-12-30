use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

// Use one byte on either side of the documented critical boundary.
// Focus Energy and high-critical moves trade rank bonuses in Gen3.
fn hit(side: Side, attack: Move, focus: bool, lens: bool, roll: u8, expected: bool) -> Result<()> {
    let item = if lens {
        item::SCOPE_LENS
    } else {
        item::NO_ITEM
    };
    let mut b = battle(
        side,
        mon(MEW, [attack, FOCUS_ENERGY, SPLASH])
            .level(36)
            .item(item),
        mon(SNORLAX, [SPLASH]),
    )?;
    if focus {
        play(&mut b, side, FOCUS_ENERGY, SPLASH)?;
        assert!(b.state().active(side).focused());
    }
    let action = if matches!(attack, RAZOR_WIND | SKY_ATTACK) {
        let charge = play(&mut b, side, attack, SPLASH)?;
        assert!(charge.after.active(side).charging());
        Continue
    } else {
        attack.into()
    };
    let t = play(b.critical_roll(side, roll), side, action, SPLASH)?;
    let hit = t.hits_by(side).next().expect("expected a hit");
    assert_eq!(hit.movement, attack);
    assert_eq!(hit.critical, expected);
    assert_eq!(t.messages.contains("CriticalHit"), expected);
    Ok(())
}

const BASE: u8 = if crate::GEN == 2 { 17 } else { 16 };
const HIGH: u8 = if crate::GEN == 2 { 64 } else { 32 };
const FOCUS: u8 = if crate::GEN == 2 { 32 } else { 64 };

both_sides!(
    ordinary_last_critical,
    hit(TACKLE, false, false, BASE - 1, true)
);
both_sides!(
    ordinary_first_ordinary,
    hit(TACKLE, false, false, BASE, false),
    ignore_gen3 =
        "Ordinary attacks still have a 17 in 256 critical chance. See docs/regressions.md."
);
both_sides!(
    scope_lens_last_critical,
    hit(TACKLE, false, true, 32 - 1, true)
);
both_sides!(
    scope_lens_first_ordinary,
    hit(TACKLE, false, true, 32, false)
);
both_sides!(
    focus_energy_last_critical,
    hit(TACKLE, true, false, FOCUS - 1, true),
    ignore_gen3 = "Focus Energy adds one critical rank. See docs/regressions.md."
);
both_sides!(
    focus_energy_first_ordinary,
    hit(TACKLE, true, false, FOCUS, false)
);
both_sides!(
    focus_and_lens_below_rank_three,
    hit(
        TACKLE,
        true,
        true,
        if crate::GEN == 2 { 63 } else { 83 },
        true
    ),
    ignore_gen3 = "Focus Energy adds one critical rank. See docs/regressions.md."
);
both_sides!(
    focus_and_lens_above_rank_three,
    hit(
        TACKLE,
        true,
        true,
        if crate::GEN == 2 { 64 } else { 86 },
        false
    )
);
both_sides!(
    focus_and_slash_below_rank_three,
    hit(SLASH, true, false, 83, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    focus_and_slash_above_rank_three,
    hit(SLASH, true, false, 86, false)
);
both_sides!(
    focus_lens_and_slash_last_critical,
    hit(SLASH, true, true, 128 - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    focus_lens_and_slash_first_ordinary,
    hit(SLASH, true, true, 128, false)
);

both_sides!(
    karate_chop_at_low_roll,
    hit(KARATE_CHOP, false, false, 0, true)
);
both_sides!(
    karate_chop_last_critical,
    hit(KARATE_CHOP, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    karate_chop_first_ordinary,
    hit(KARATE_CHOP, false, false, HIGH, false)
);

both_sides!(
    razor_leaf_at_low_roll,
    hit(RAZOR_LEAF, false, false, 0, true)
);
both_sides!(
    razor_leaf_last_critical,
    hit(RAZOR_LEAF, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    razor_leaf_first_ordinary,
    hit(RAZOR_LEAF, false, false, HIGH, false)
);

both_sides!(
    crabhammer_at_low_roll,
    hit(CRABHAMMER, false, false, 0, true)
);
both_sides!(
    crabhammer_last_critical,
    hit(CRABHAMMER, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    crabhammer_first_ordinary,
    hit(CRABHAMMER, false, false, HIGH, false)
);

both_sides!(slash_at_low_roll, hit(SLASH, false, false, 0, true));
both_sides!(
    slash_last_critical,
    hit(SLASH, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(slash_first_ordinary, hit(SLASH, false, false, HIGH, false));

both_sides!(aeroblast_at_low_roll, hit(AEROBLAST, false, false, 0, true));
both_sides!(
    aeroblast_last_critical,
    hit(AEROBLAST, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    aeroblast_first_ordinary,
    hit(AEROBLAST, false, false, HIGH, false)
);

both_sides!(
    cross_chop_at_low_roll,
    hit(CROSS_CHOP, false, false, 0, true)
);
both_sides!(
    cross_chop_last_critical,
    hit(CROSS_CHOP, false, false, HIGH - 1, true),
    ignore_both = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    cross_chop_first_ordinary,
    hit(CROSS_CHOP, false, false, HIGH, false)
);

both_sides!(
    razor_wind_at_low_roll,
    hit(RAZOR_WIND, false, false, 0, true)
);
both_sides!(
    razor_wind_last_critical,
    hit(
        RAZOR_WIND,
        false,
        false,
        (if crate::GEN == 2 { HIGH } else { BASE }) - 1,
        true
    ),
    ignore_core = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    razor_wind_first_ordinary,
    hit(
        RAZOR_WIND,
        false,
        false,
        if crate::GEN == 2 { HIGH } else { BASE },
        false
    ),
    ignore_gen3 =
        "Ordinary attacks still have a 17 in 256 critical chance. See docs/regressions.md."
);

both_sides!(
    sky_attack_at_low_roll,
    hit(SKY_ATTACK, false, false, 0, true)
);
both_sides!(
    sky_attack_last_critical,
    hit(
        SKY_ATTACK,
        false,
        false,
        (if crate::GEN == 3 { HIGH } else { BASE }) - 1,
        true
    ),
    ignore_gen3 = "High-critical moves lose their move index. See docs/regressions.md."
);
both_sides!(
    sky_attack_first_ordinary,
    hit(
        SKY_ATTACK,
        false,
        false,
        if crate::GEN == 3 { HIGH } else { BASE },
        false
    )
);

gen3_only! {
    both_sides!(blaze_kick_at_low_roll, hit(BLAZE_KICK,false,false,0,true));
    both_sides!(blaze_kick_last_critical, hit(BLAZE_KICK,false,false,HIGH-1,true), ignore_both = "High-critical moves lose their move index. See docs/regressions.md.");
    both_sides!(blaze_kick_first_ordinary, hit(BLAZE_KICK,false,false,HIGH,false));
}

gen3_only! {
    both_sides!(air_cutter_at_low_roll, hit(AIR_CUTTER,false,false,0,true));
    both_sides!(air_cutter_last_critical, hit(AIR_CUTTER,false,false,HIGH-1,true), ignore_both = "High-critical moves lose their move index. See docs/regressions.md.");
    both_sides!(air_cutter_first_ordinary, hit(AIR_CUTTER,false,false,HIGH,false));
}

gen3_only! {
    both_sides!(poison_tail_at_low_roll, hit(POISON_TAIL,false,false,0,true));
    both_sides!(poison_tail_last_critical, hit(POISON_TAIL,false,false,HIGH-1,true), ignore_both = "High-critical moves lose their move index. See docs/regressions.md.");
    both_sides!(poison_tail_first_ordinary, hit(POISON_TAIL,false,false,HIGH,false));
}

gen3_only! {
    both_sides!(leaf_blade_at_low_roll, hit(LEAF_BLADE,false,false,0,true));
    both_sides!(leaf_blade_last_critical, hit(LEAF_BLADE,false,false,HIGH-1,true), ignore_both = "High-critical moves lose their move index. See docs/regressions.md.");
    both_sides!(leaf_blade_first_ordinary, hit(LEAF_BLADE,false,false,HIGH,false));
}

// Keep the attack and other bonuses fixed while changing only the roll.
both_sides!(
    no_bonus_is_ordinary_on_roll_17,
    hit(TACKLE, false, false, 17, false)
);
both_sides!(
    razor_wind_is_ordinary_on_roll_64,
    hit(RAZOR_WIND, false, false, 64, false)
);
both_sides!(focus_energy_on_roll_31, hit(TACKLE, true, false, 31, true));
both_sides!(focus_and_lens_on_roll_63, hit(TACKLE, true, true, 63, true));
both_sides!(
    focus_and_slash_on_roll_31,
    hit(SLASH, true, false, 31, true)
);
both_sides!(
    focus_lens_and_slash_on_roll_63,
    hit(SLASH, true, true, 63, true)
);
