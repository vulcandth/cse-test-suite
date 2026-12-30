use crate::support::{
    prelude::*,
    sides::{both_sides, builder, play},
};

// Equal 120 combat stats and neutral, non-STAB 80 power moves. Use the
// highest variation roll. Truncate the adjusted stat before computing damage.
fn damage(
    attacker: Side,
    movement: Move,
    user: bool,
    stat: Stat,
    stage: i8,
    expected: u16,
) -> Result<()> {
    let actor = mon(MEW, [movement]);
    let target = mon(MEW, [SPLASH]);
    let side = if user { attacker } else { attacker.other() };
    let mut b = builder(attacker, actor, target)
        .stage(side, stat, stage)
        .start()?;
    let t = play(b.damage_roll(attacker, 255), attacker, movement, SPLASH)?;
    assert_eq!(t.before.active(side).stage(stat), stage);
    assert_eq!(t.hits.len(), 1);
    let hit = t.hits[0];
    assert!(!hit.critical && hit.hp_after > 0);
    assert_eq!(hit.target, attacker.other());
    assert_eq!(hit.damage(), expected);
    Ok(())
}

macro_rules! damage_at {
    ($name:ident,$stage:expr,$offense:expr,$defense:expr $(,$reason:literal)?) => {
        mod $name {
            use super::*;
            both_sides!(attack, damage(STRENGTH, true, Attack, $stage, $offense));
            both_sides!(
                special_attack,
                damage(WATERFALL, true, SpAttack, $stage, $offense)
            );
            both_sides!(defense, damage(STRENGTH, false, Defense, $stage, $defense) $(,ignore_gen3=$reason)?);
            both_sides!(
                special_defense,
                damage(WATERFALL, false, SpDefense, $stage, $defense) $(,ignore_gen3=$reason)?
            );
        }
    };
}
damage_at!(minus_six, -6, 10, 142);
damage_at!(
    minus_five,
    -5,
    11,
    if crate::GEN == 2 { 130 } else { 126 },
    "Gen3 rounds the Defense multiplier before applying it. See docs/regressions.md."
);
damage_at!(
    minus_four,
    -4,
    13,
    if crate::GEN == 2 { 110 } else { 107 },
    "Gen3 rounds the Defense multiplier before applying it. See docs/regressions.md."
);
damage_at!(minus_three, -3, 16, 90);
damage_at!(minus_two, -2, 19, 72);
damage_at!(
    minus_one,
    -1,
    25,
    if crate::GEN == 2 { 55 } else { 54 },
    "Gen3 rounds the Defense multiplier before applying it. See docs/regressions.md."
);
damage_at!(neutral, 0, 37, 37);
damage_at!(plus_one, 1, 54, 25);
damage_at!(plus_two, 2, 72, 19);
damage_at!(plus_three, 3, 90, 16);
damage_at!(plus_four, 4, 107, 13);
damage_at!(plus_five, 5, 125, 12);
damage_at!(plus_six, 6, 142, 10);
both_sides!(
    attack_does_not_boost_a_special_move,
    damage(WATERFALL, true, Attack, 6, 37)
);
both_sides!(
    special_attack_does_not_boost_a_physical_move,
    damage(STRENGTH, true, SpAttack, 6, 37)
);
both_sides!(
    defense_does_not_weaken_a_special_move,
    damage(WATERFALL, false, Defense, 6, 37)
);
both_sides!(
    special_defense_does_not_weaken_a_physical_move,
    damage(STRENGTH, false, SpDefense, 6, 37)
);
both_sides!(
    the_target_attack_stage_has_no_effect,
    damage(STRENGTH, false, Attack, 6, 37)
);
both_sides!(
    the_user_defense_stage_has_no_effect,
    damage(STRENGTH, true, Defense, -6, 37)
);
