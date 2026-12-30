use super::*;
use crate::support::sides::builder;

// Mew at level 50 has equal Attack and Defense. Neutral self-damage
// is floor(22 * 40 / 50) + 2 = 19 before any Gen3 variation.
fn sample(
    mut b: Battle,
    side: Side,
    setup: Move,
    action: Move,
    roll: u8,
    variation: u8,
) -> Result<u16> {
    play(b.roll_for(CONFUSE, 3), side, setup, CONFUSE_RAY)?;
    let t = play(
        b.rolls([roll])
            .optional_roll_for("BattleCommand_DamageVariation.loop", variation),
        side,
        action,
        SPLASH,
    )?;
    assert_eq!(t.first, side);
    assert_eq!(t.messages.has("HurtItselfText"), roll < 128);
    Ok(t.before.active(side).hp - t.after_first.active(side).hp)
}
fn stage(side: Side, own: bool, stat: Stat, n: i8, expected: u16) -> Result<()> {
    let b = builder(
        side,
        mon(MEW, [SPLASH]),
        mon(SNORLAX, [CONFUSE_RAY, SPLASH]),
    )
    .stage(if own { side } else { side.other() }, stat, n)
    .start()?;
    assert_eq!(sample(b, side, SPLASH, SPLASH, 0, 255)?, expected);
    Ok(())
}
both_sides!(
    neutral_stages,
    stage(true, Attack, 0, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_2_attack,
    stage(true, Attack, 2, 37),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_plus_2_attack,
    stage(false, Attack, 2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_2_attack,
    stage(true, Attack, -2, 10),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_minus_2_attack,
    stage(false, Attack, -2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_6_attack,
    stage(true, Attack, 6, 72),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_plus_6_attack,
    stage(false, Attack, 6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_6_attack,
    stage(true, Attack, -6, 6),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_minus_6_attack,
    stage(false, Attack, -6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_2_defense,
    stage(true, Defense, 2, 10),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_plus_2_defense,
    stage(false, Defense, 2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_2_defense,
    stage(true, Defense, -2, 37),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_minus_2_defense,
    stage(false, Defense, -2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_6_defense,
    stage(true, Defense, 6, 6),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_plus_6_defense,
    stage(false, Defense, 6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_6_defense,
    stage(true, Defense, -6, 72),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    other_member_minus_6_defense,
    stage(false, Defense, -6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_2_special_attack,
    stage(true, SpAttack, 2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_2_special_attack,
    stage(true, SpAttack, -2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_6_special_attack,
    stage(true, SpAttack, 6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_6_special_attack,
    stage(true, SpAttack, -6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_2_special_defense,
    stage(true, SpDefense, 2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_2_special_defense,
    stage(true, SpDefense, -2, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    plus_6_special_defense,
    stage(true, SpDefense, 6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

both_sides!(
    minus_6_special_defense,
    stage(true, SpDefense, -6, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

fn loss(side: Side, user: Mon, action: Move, variation: u8, expected: u16) -> Result<()> {
    let b = battle(side, user, mon(SNORLAX, [CONFUSE_RAY, SPLASH]))?;
    assert_eq!(sample(b, side, SPLASH, action, 0, variation)?, expected);
    Ok(())
}
both_sides!(
    burn_reduces_self_damage,
    loss(mon(MEW, [SPLASH]).status(Burn), SPLASH, 255, 10),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    poison_damage_is_separate,
    loss(mon(MEW, [SPLASH]).status(Poison), SPLASH, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    no_psychic_type_bonus,
    loss(mon(MEW, [SPLASH, PSYCHIC_M]), PSYCHIC_M, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    no_normal_type_bonus,
    loss(mon(TAUROS, [SPLASH, TACKLE]), TACKLE, 255, 20),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    low_damage_roll_applies_only_on_gen3,
    loss(
        mon(MEW, [SPLASH]),
        SPLASH,
        179,
        if crate::GEN == 2 { 19 } else { 16 }
    ),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    maximum_damage_roll,
    loss(mon(MEW, [SPLASH]), SPLASH, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);

// CSE deliberately excludes Explosion's defense halving and
// type-specific held bonuses from self-damage.
both_sides!(
    explosion_preserves_defense,
    loss(mon(MEW, [SPLASH, EXPLOSION]), EXPLOSION, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    selfdestruct_preserves_defense,
    loss(mon(MEW, [SPLASH, SELFDESTRUCT]), SELFDESTRUCT, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    pink_bow_cannot_boost_a_normal_choice,
    loss(
        mon(MEW, [SPLASH, TACKLE]).item(item::PINK_BOW),
        TACKLE,
        255,
        19
    ),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    ordinary_normal_choice,
    loss(mon(MEW, [SPLASH, TACKLE]), TACKLE, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    mystic_water_cannot_boost_a_water_choice,
    loss(
        mon(MEW, [SPLASH, WATER_GUN]).item(item::MYSTIC_WATER),
        WATER_GUN,
        255,
        19
    ),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    ordinary_water_choice,
    loss(mon(MEW, [SPLASH, WATER_GUN]), WATER_GUN, 255, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    cubone_without_a_club,
    loss(mon(CUBONE, [SPLASH]), SPLASH, 255, 12),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
core_only! {
    both_sides!(
        thick_club_does_not_raise_confusion_damage,
        loss(
            mon(CUBONE, [SPLASH]).item(item::THICK_CLUB),
            SPLASH,
            255,
            12
        )
    );
}
gen3_only! {
    both_sides!(
        thick_club_boosts_cubones_attack,
        loss(
            mon(CUBONE, [SPLASH]).item(item::THICK_CLUB),
            SPLASH,
            255,
            23
        ),
        ignore_both =
            "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
    );
}
fn barrier(side: Side, setup: Move, roll: u8, damage: u16) -> Result<()> {
    let b = battle(
        side,
        mon(MEW, [setup, SPLASH]),
        mon(SNORLAX, [CONFUSE_RAY, SPLASH]),
    )?;
    assert_eq!(sample(b, side, setup, SPLASH, roll, 255)?, damage);
    Ok(())
}
both_sides!(
    reflect_reduces_self_damage_only_on_core,
    barrier(REFLECT, 0, if crate::GEN == 2 { 10 } else { 19 }),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(reflect_no_self_damage_on_128, barrier(REFLECT, 128, 0));
both_sides!(
    light_screen_allows_self_damage,
    barrier(LIGHT_SCREEN, 0, 19),
    ignore_gen3 = "Gen3 reads the low Attack byte from the wrong address. See docs/regressions.md."
);
both_sides!(
    light_screen_no_self_damage_on_128,
    barrier(LIGHT_SCREEN, 128, 0)
);

fn no_self_hit(side: Side, species: Species, item: Item, stat: Stat, n: i8) -> Result<()> {
    let b = builder(
        side,
        mon(species, [SPLASH]).item(item),
        mon(SNORLAX, [CONFUSE_RAY, SPLASH]),
    )
    .stage(side, stat, n)
    .start()?;
    assert_eq!(sample(b, side, SPLASH, SPLASH, 128, 255)?, 0);
    Ok(())
}
both_sides!(
    neutral_move_on_128,
    no_self_hit(MEW, item::NO_ITEM, Attack, 0)
);
both_sides!(
    boosted_attack_on_128,
    no_self_hit(MEW, item::NO_ITEM, Attack, 2)
);
both_sides!(
    lowered_attack_on_128,
    no_self_hit(MEW, item::NO_ITEM, Attack, -2)
);
both_sides!(
    boosted_defense_on_128,
    no_self_hit(MEW, item::NO_ITEM, Defense, 2)
);
both_sides!(
    lowered_defense_on_128,
    no_self_hit(MEW, item::NO_ITEM, Defense, -2)
);
both_sides!(
    cubone_with_a_club_on_128,
    no_self_hit(CUBONE, item::THICK_CLUB, Attack, 0)
);
both_sides!(
    cubone_without_a_club_on_128,
    no_self_hit(CUBONE, item::NO_ITEM, Attack, 0)
);
both_sides!(tauros_on_128, no_self_hit(TAUROS, item::NO_ITEM, Attack, 0));
