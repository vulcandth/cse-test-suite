use crate::support::{
    prelude::*,
    sides::{both_sides, builder, held, play},
};

use item::{LIGHT_BALL, NO_ITEM, THICK_CLUB};

// Pikachu's base Special Attack and Cubone's base Attack are both 50.
// Use an IV of 30 for the same stats as a DV of 15. Leave the target at
// maximum HP so even a spurious boost to 999 cannot truncate damage on KO.
fn check(side: Side, species: Species, level: u8, supply: Item, unboosted: u16) -> Result<()> {
    staged(side, species, level, supply, unboosted, 0)
}

fn staged(
    side: Side,
    species: Species,
    level: u8,
    supply: Item,
    unboosted: u16,
    stage: i8,
) -> Result<()> {
    let movement = if species == PIKACHU { WATER_GUN } else { POUND };
    let setup = mon(species, [movement]).level(level).item(supply);
    let user = if crate::GEN == 3 {
        setup.ivs([30; 6])
    } else {
        setup
    };
    let stat = if species == PIKACHU { SpAttack } else { Attack };
    let mut b = builder(side, user, mon(MEW, [SPLASH]).level(100))
        .stage(side, stat, stage)
        .start()?;
    let t = play(
        b.critical_roll(side, 255).damage_roll(side, 255),
        side,
        movement,
        SPLASH,
    )?;
    let user = t.before.active(side);
    let target = t.before.active(side.other());
    let (offense, defense) = if species == PIKACHU {
        (user.sp_attack, target.sp_defense)
    } else {
        (user.attack, target.defense)
    };
    assert_eq!(offense, unboosted);
    held(&b, side, supply)?;
    let mut power = if supply == NO_ITEM {
        unboosted
    } else {
        (2 * unboosted).min(999)
    };
    let mut guard = defense;
    if power > 255 || guard > 255 {
        power /= 4;
        guard /= 4;
    }
    let expected =
        (2 * u32::from(level) / 5 + 2) * 40 * u32::from(power) / u32::from(guard) / 50 + 2;
    assert_eq!(t.hits.len(), 1);
    assert!(!t.hits[0].critical);
    assert!(t.hits[0].hp_after > 0);
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

both_sides!(pikachu_at_115_no_item, check(PIKACHU, 85, NO_ITEM, 115));
both_sides!(
    pikachu_at_115_light_ball,
    check(PIKACHU, 85, LIGHT_BALL, 115)
);
both_sides!(pikachu_at_116_no_item, check(PIKACHU, 86, NO_ITEM, 116));
both_sides!(
    pikachu_at_116_light_ball,
    check(PIKACHU, 86, LIGHT_BALL, 116),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_120_no_item, check(PIKACHU, 89, NO_ITEM, 120));
both_sides!(
    pikachu_at_120_light_ball,
    check(PIKACHU, 89, LIGHT_BALL, 120),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_127_no_item, check(PIKACHU, 94, NO_ITEM, 127));
both_sides!(
    pikachu_at_127_light_ball,
    check(PIKACHU, 94, LIGHT_BALL, 127),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_128_no_item, check(PIKACHU, 95, NO_ITEM, 128));
both_sides!(
    pikachu_at_128_light_ball,
    check(PIKACHU, 95, LIGHT_BALL, 128)
);
both_sides!(cubone_at_115_no_item, check(CUBONE, 85, NO_ITEM, 115));
both_sides!(cubone_at_115_thick_club, check(CUBONE, 85, THICK_CLUB, 115));
both_sides!(cubone_at_116_no_item, check(CUBONE, 86, NO_ITEM, 116));
both_sides!(
    cubone_at_116_thick_club,
    check(CUBONE, 86, THICK_CLUB, 116),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_120_no_item, check(CUBONE, 89, NO_ITEM, 120));
both_sides!(
    cubone_at_120_thick_club,
    check(CUBONE, 89, THICK_CLUB, 120),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_127_no_item, check(CUBONE, 94, NO_ITEM, 127));
both_sides!(
    cubone_at_127_thick_club,
    check(CUBONE, 94, THICK_CLUB, 127),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_128_no_item, check(CUBONE, 95, NO_ITEM, 128));
both_sides!(cubone_at_128_thick_club, check(CUBONE, 95, THICK_CLUB, 128));
both_sides!(marowak_at_115_no_item, check(MAROWAK, 58, NO_ITEM, 115));
both_sides!(
    marowak_at_115_thick_club,
    check(MAROWAK, 58, THICK_CLUB, 115)
);
both_sides!(marowak_at_117_no_item, check(MAROWAK, 59, NO_ITEM, 117));
both_sides!(
    marowak_at_117_thick_club,
    check(MAROWAK, 59, THICK_CLUB, 117),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(marowak_at_120_no_item, check(MAROWAK, 61, NO_ITEM, 120));
both_sides!(
    marowak_at_120_thick_club,
    check(MAROWAK, 61, THICK_CLUB, 120),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(marowak_at_126_no_item, check(MAROWAK, 64, NO_ITEM, 126));
both_sides!(
    marowak_at_126_thick_club,
    check(MAROWAK, 64, THICK_CLUB, 126),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(marowak_at_128_no_item, check(MAROWAK, 65, NO_ITEM, 128));
both_sides!(
    marowak_at_128_thick_club,
    check(MAROWAK, 65, THICK_CLUB, 128)
);

// A doubled stat just below 512 or 768 hits the same low-byte boundary.
// Also check the real ceiling with +6, where the intended cap is 999.
both_sides!(pikachu_at_240_no_item, staged(PIKACHU, 89, NO_ITEM, 240, 2));
both_sides!(
    pikachu_at_240_light_ball,
    staged(PIKACHU, 89, LIGHT_BALL, 240, 2)
);
both_sides!(pikachu_at_244_no_item, staged(PIKACHU, 90, NO_ITEM, 244, 2));
both_sides!(
    pikachu_at_244_light_ball,
    staged(PIKACHU, 90, LIGHT_BALL, 244, 2),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_254_no_item, staged(PIKACHU, 94, NO_ITEM, 254, 2));
both_sides!(
    pikachu_at_254_light_ball,
    staged(PIKACHU, 94, LIGHT_BALL, 254, 2),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_256_no_item, staged(PIKACHU, 95, NO_ITEM, 256, 2));
both_sides!(
    pikachu_at_256_light_ball,
    staged(PIKACHU, 95, LIGHT_BALL, 256, 2)
);
both_sides!(pikachu_at_369_no_item, staged(PIKACHU, 91, NO_ITEM, 369, 4));
both_sides!(
    pikachu_at_369_light_ball,
    staged(PIKACHU, 91, LIGHT_BALL, 369, 4)
);
both_sides!(pikachu_at_372_no_item, staged(PIKACHU, 92, NO_ITEM, 372, 4));
both_sides!(
    pikachu_at_372_light_ball,
    staged(PIKACHU, 92, LIGHT_BALL, 372, 4),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_381_no_item, staged(PIKACHU, 94, NO_ITEM, 381, 4));
both_sides!(
    pikachu_at_381_light_ball,
    staged(PIKACHU, 94, LIGHT_BALL, 381, 4),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(pikachu_at_384_no_item, staged(PIKACHU, 95, NO_ITEM, 384, 4));
both_sides!(
    pikachu_at_384_light_ball,
    staged(PIKACHU, 95, LIGHT_BALL, 384, 4)
);
both_sides!(pikachu_at_496_no_item, staged(PIKACHU, 92, NO_ITEM, 496, 6));
both_sides!(
    pikachu_at_496_light_ball,
    staged(PIKACHU, 92, LIGHT_BALL, 496, 6)
);
both_sides!(pikachu_at_500_no_item, staged(PIKACHU, 93, NO_ITEM, 500, 6));
both_sides!(
    pikachu_at_500_light_ball,
    staged(PIKACHU, 93, LIGHT_BALL, 500, 6)
);
both_sides!(pikachu_at_512_no_item, staged(PIKACHU, 95, NO_ITEM, 512, 6));
both_sides!(
    pikachu_at_512_light_ball,
    staged(PIKACHU, 95, LIGHT_BALL, 512, 6)
);
both_sides!(cubone_at_240_no_item, staged(CUBONE, 89, NO_ITEM, 240, 2));
both_sides!(
    cubone_at_240_thick_club,
    staged(CUBONE, 89, THICK_CLUB, 240, 2)
);
both_sides!(cubone_at_244_no_item, staged(CUBONE, 90, NO_ITEM, 244, 2));
both_sides!(
    cubone_at_244_thick_club,
    staged(CUBONE, 90, THICK_CLUB, 244, 2),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_254_no_item, staged(CUBONE, 94, NO_ITEM, 254, 2));
both_sides!(
    cubone_at_254_thick_club,
    staged(CUBONE, 94, THICK_CLUB, 254, 2),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_256_no_item, staged(CUBONE, 95, NO_ITEM, 256, 2));
both_sides!(
    cubone_at_256_thick_club,
    staged(CUBONE, 95, THICK_CLUB, 256, 2)
);
both_sides!(cubone_at_369_no_item, staged(CUBONE, 91, NO_ITEM, 369, 4));
both_sides!(
    cubone_at_369_thick_club,
    staged(CUBONE, 91, THICK_CLUB, 369, 4)
);
both_sides!(cubone_at_372_no_item, staged(CUBONE, 92, NO_ITEM, 372, 4));
both_sides!(
    cubone_at_372_thick_club,
    staged(CUBONE, 92, THICK_CLUB, 372, 4),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_381_no_item, staged(CUBONE, 94, NO_ITEM, 381, 4));
both_sides!(
    cubone_at_381_thick_club,
    staged(CUBONE, 94, THICK_CLUB, 381, 4),
    ignore_both = "The stat cap compares the low byte too early. See docs/regressions.md."
);
both_sides!(cubone_at_384_no_item, staged(CUBONE, 95, NO_ITEM, 384, 4));
both_sides!(
    cubone_at_384_thick_club,
    staged(CUBONE, 95, THICK_CLUB, 384, 4)
);
both_sides!(cubone_at_496_no_item, staged(CUBONE, 92, NO_ITEM, 496, 6));
both_sides!(
    cubone_at_496_thick_club,
    staged(CUBONE, 92, THICK_CLUB, 496, 6)
);
both_sides!(cubone_at_500_no_item, staged(CUBONE, 93, NO_ITEM, 500, 6));
both_sides!(
    cubone_at_500_thick_club,
    staged(CUBONE, 93, THICK_CLUB, 500, 6)
);
both_sides!(cubone_at_512_no_item, staged(CUBONE, 95, NO_ITEM, 512, 6));
both_sides!(
    cubone_at_512_thick_club,
    staged(CUBONE, 95, THICK_CLUB, 512, 6)
);
