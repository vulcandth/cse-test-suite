use crate::support::{
    prelude::*,
    sides::{battle, both_sides, play},
};

// Use hits against Mew at level 50, with both defenses at 120.
// A matching type adds half the damage once, dropping any fraction.
fn check(side: Side, user: Species, movement: Move, expected: u16) -> Result<()> {
    let mut b = battle(side, mon(user, [movement]), mon(MEW, [SPLASH]))?;
    let t = play(
        b.critical_roll(side, 255).damage_roll(side, 255),
        side,
        movement,
        SPLASH,
    )?;
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

// Eevee has Attack 75. A neutral 35-power Tackle deals 11 before STAB.
both_sides!(
    a_single_type_gives_the_bonus_only_once,
    check(EEVEE, TACKLE, 16)
);
// Dodrio has Attack 130. Drill Peck and Strength both have 80 power.
both_sides!(first_type_gives_the_bonus, check(DODRIO, STRENGTH, 60));
both_sides!(second_type_gives_the_bonus, check(DODRIO, DRILL_PECK, 60));
both_sides!(
    a_ghost_hit_is_super_effective_without_a_match,
    check(DODRIO, SHADOW_BALL, 80)
);
// Pidgeot has Special Attack 90. Water Gun deals 15.
both_sides!(unrelated_special_type, check(PIDGEOT, WATER_GUN, 15));

fn conversion(side: Side, convert: bool, attack: Move, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(PORYGON, [CONVERSION, WATER_GUN, TACKLE, SPLASH]),
        mon(SNORLAX, [SPLASH]),
    )?;
    play(
        &mut b,
        side,
        if convert { CONVERSION } else { SPLASH },
        SPLASH,
    )?;
    let t = play(
        b.critical_roll(side, 255).damage_roll(side, 255),
        side,
        attack,
        SPLASH,
    )?;
    assert_eq!(
        t.before.active(side).types[0],
        if convert { types::WATER } else { types::NORMAL }
    );
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}
// Porygon has 105 Special Attack and 80 Attack against 130 and 85.
both_sides!(
    conversion_gives_the_bonus_to_water,
    conversion(true, WATER_GUN, 24)
);
both_sides!(
    water_gun_before_conversion,
    conversion(false, WATER_GUN, 16)
);
both_sides!(
    conversion_removes_the_normal_bonus,
    conversion(true, TACKLE, 16)
);
both_sides!(tackle_before_conversion, conversion(false, TACKLE, 24));

// Gyarados has Attack 145. Drill Peck and Strength have identical
// power and effectiveness against Mew, but only Flying matches.
both_sides!(
    same_power_with_a_flying_match,
    check(GYARADOS, DRILL_PECK, 66)
);
both_sides!(
    same_power_without_a_normal_match,
    check(GYARADOS, STRENGTH, 44)
);
