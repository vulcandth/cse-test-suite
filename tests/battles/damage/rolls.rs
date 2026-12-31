use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

// The offense of a level 100 Mew with default DVs or IVs is 235 or 236.
// Both attacks have 80 power. Neither matches Mew's type.
fn damage(side: Side, movement: Move, numerator: u8) -> Result<u16> {
    let mut b = battle(side, mon(MEW, [movement]).level(100), mon(MEW, [SPLASH]))?;
    let t = play(
        b.critical_roll(side, 255)
            .damage_roll(side, numerator.rotate_left(1)),
        side,
        movement,
        SPLASH,
    )?;
    let hit = t.hits_by(side).next().expect("damage roll requires a hit");
    assert!(hit.hp_after > 0);
    Ok(hit.damage())
}

core_only! {
    fn sample(side:Side,roll:u8,expected:u16)->Result<()>{
        assert_eq!(damage(side,STRENGTH,roll)?,expected);
        assert_eq!(damage(side,WATERFALL,roll)?,expected);
        Ok(())
    }
    both_sides!(roll_217, sample(217, 113));
    both_sides!(roll_218, sample(218, 113));
    both_sides!(roll_219, sample(219, 114));
    both_sides!(roll_220, sample(220, 114));
    both_sides!(roll_221, sample(221, 115));
    both_sides!(roll_222, sample(222, 115));
    both_sides!(roll_223, sample(223, 116));
    both_sides!(roll_224, sample(224, 116));
    both_sides!(roll_225, sample(225, 117));
    both_sides!(roll_226, sample(226, 117));
    both_sides!(roll_227, sample(227, 118));
    both_sides!(roll_228, sample(228, 118));
    both_sides!(roll_229, sample(229, 119));
    both_sides!(roll_230, sample(230, 119));
    both_sides!(roll_231, sample(231, 120));
    both_sides!(roll_232, sample(232, 121));
    both_sides!(roll_233, sample(233, 121));
    both_sides!(roll_234, sample(234, 122));
    both_sides!(roll_235, sample(235, 122));
    both_sides!(roll_236, sample(236, 123));
    both_sides!(roll_237, sample(237, 123));
    both_sides!(roll_238, sample(238, 124));
    both_sides!(roll_239, sample(239, 124));
    both_sides!(roll_240, sample(240, 125));
    both_sides!(roll_241, sample(241, 125));
    both_sides!(roll_242, sample(242, 126));
    both_sides!(roll_243, sample(243, 126));
    both_sides!(roll_244, sample(244, 127));
    both_sides!(roll_245, sample(245, 127));
    both_sides!(roll_246, sample(246, 128));
    both_sides!(roll_247, sample(247, 128));
    both_sides!(roll_248, sample(248, 129));
    both_sides!(roll_249, sample(249, 129));
    both_sides!(roll_250, sample(250, 130));
    both_sides!(roll_251, sample(251, 130));
    both_sides!(roll_252, sample(252, 131));
    both_sides!(roll_253, sample(253, 131));
    both_sides!(roll_254, sample(254, 132));
    both_sides!(roll_255, sample(255, 133));
}

gen3_only! {
    fn spread(side:Side,movement:Move)->Result<()> {
        use std::collections::{BTreeMap, BTreeSet};
        // Rotation permutes the 256 bytes, so the sweep covers every input.
        let mut counts = BTreeMap::new();
        for byte in 0..=255 {
            *counts.entry(damage(side, movement, byte)?).or_insert(0) += 1;
        }
        let losses: BTreeSet<u16> = counts.keys().copied().collect();
        let expected: BTreeSet<u16> = (85..=100).map(|pct| 134 * pct / 100).collect();
        assert_eq!(losses, expected);
        // At 134 base damage each of the sixteen percentages is distinct.
        assert!(counts.values().all(|&count| count == 16), "{counts:?}");
        Ok(())
    }

    both_sides!(physical_damage_values,spread(STRENGTH), ignore_both = "Variation still uses the Core damage roll. See docs/regressions.md.");
    both_sides!(special_damage_values,spread(WATERFALL), ignore_both = "Variation still uses the Core damage roll. See docs/regressions.md.");
}

fn maximum(side: Side, attack: Move) -> Result<()> {
    assert_eq!(
        damage(side, attack, 255)?,
        if crate::GEN == 2 { 133 } else { 134 }
    );
    Ok(())
}
both_sides!(maximum_physical_damage, maximum(STRENGTH));
both_sides!(maximum_special_damage, maximum(WATERFALL));
