use super::*;
use item::{LIGHT_BALL, LUCKY_PUNCH, NO_ITEM, STICK, THICK_CLUB};

// The defender is always the same level 50 Machop, even when the model
// is a different species. The item stays on the user across Transform.
fn hit(
    side: Side,
    original: Species,
    model: Species,
    supply: Item,
    movement: Move,
    roll: u8,
) -> Result<Turn> {
    // Keep Mew at 115 Attack and Special Attack. The item cap tests
    // separately cover doubled stats in the 232–254 range.
    let target = mon(model, [SPLASH, movement]);
    let target = if model == MEW {
        if crate::GEN == 2 {
            target.dvs([0, 10, 10, 10, 10, 10])
        } else {
            target.ivs([20; 6])
        }
    } else {
        target
    };
    let mut b = battle(
        side,
        mon(original, [TRANSFORM, SPLASH, movement]).item(supply),
        [target, mon(MACHOP, [SPLASH])],
    )?;
    let copied = original != model;
    let t = play(
        &mut b,
        side,
        if copied { TRANSFORM } else { SPLASH },
        SPLASH,
    )?;
    assert_eq!(t.after.active(side).transformed(), copied);
    assert_eq!(t.after.active(side).species, model);
    assert_eq!(b.party(side, 1)?.species, original);
    held(&b, side, supply)?;
    b.critical_roll(side, roll).damage_roll(side, 255);
    let t = play(&mut b, side, movement, switch(2))?;
    assert_eq!(t.after_first.active(side.other()).species, MACHOP);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, movement);
    Ok(t)
}

fn damage(
    side: Side,
    original: Species,
    model: Species,
    supply: Item,
    movement: Move,
    doubled: bool,
) -> Result<()> {
    let t = hit(side, original, model, supply, movement, 255)?;
    let user = t.before.active(side);
    let target = t.after_first.active(side.other());
    let (power, offense, defense) = match movement {
        HEADBUTT => (70, user.attack, target.defense),
        WATER_GUN => (40, user.sp_attack, target.sp_defense),
        _ => unreachable!(),
    };
    assert!(!t.hits[0].critical);
    let factor = if doubled { 2 } else { 1 };
    let expected = 22 * power * factor * u32::from(offense) / u32::from(defense) / 50 + 2;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn critical(
    side: Side,
    original: Species,
    model: Species,
    supply: Item,
    expected: bool,
) -> Result<()> {
    // Stick and Lucky Punch check the active species even in original
    // Crystal. 37 fails at rank zero and succeeds at rank two.
    let t = hit(side, original, model, supply, HEADBUTT, 37)?;
    assert_eq!(t.hits[0].critical, expected);
    Ok(())
}

both_sides!(
    pikachu_using_water_gun,
    damage(PIKACHU, PIKACHU, LIGHT_BALL, WATER_GUN, true)
);
both_sides!(
    pikachu_using_headbutt,
    damage(PIKACHU, PIKACHU, LIGHT_BALL, HEADBUTT, false)
);
both_sides!(
    pikachu_without_an_item,
    damage(PIKACHU, PIKACHU, NO_ITEM, WATER_GUN, false)
);
both_sides!(
    mew_as_pikachu_using_water_gun,
    damage(MEW, PIKACHU, LIGHT_BALL, WATER_GUN, crate::GEN == 3),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    mew_as_pikachu_using_headbutt,
    damage(MEW, PIKACHU, LIGHT_BALL, HEADBUTT, false)
);
both_sides!(
    mew_as_pikachu_without_an_item,
    damage(MEW, PIKACHU, NO_ITEM, WATER_GUN, false)
);
both_sides!(
    pikachu_as_mew_using_water_gun,
    damage(PIKACHU, MEW, LIGHT_BALL, WATER_GUN, crate::GEN == 2),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    pikachu_as_mew_using_headbutt,
    damage(PIKACHU, MEW, LIGHT_BALL, HEADBUTT, false)
);
both_sides!(
    pikachu_as_mew_without_an_item,
    damage(PIKACHU, MEW, NO_ITEM, WATER_GUN, false)
);
both_sides!(
    cubone_using_water_gun,
    damage(CUBONE, CUBONE, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    cubone_using_headbutt,
    damage(CUBONE, CUBONE, THICK_CLUB, HEADBUTT, true)
);
both_sides!(
    cubone_without_an_item,
    damage(CUBONE, CUBONE, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    mew_as_cubone_using_water_gun,
    damage(MEW, CUBONE, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    mew_as_cubone_using_headbutt,
    damage(MEW, CUBONE, THICK_CLUB, HEADBUTT, crate::GEN == 3),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    mew_as_cubone_without_an_item,
    damage(MEW, CUBONE, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    cubone_as_mew_using_water_gun,
    damage(CUBONE, MEW, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    cubone_as_mew_using_headbutt,
    damage(CUBONE, MEW, THICK_CLUB, HEADBUTT, crate::GEN == 2),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    cubone_as_mew_without_an_item,
    damage(CUBONE, MEW, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    marowak_using_water_gun,
    damage(MAROWAK, MAROWAK, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    marowak_using_headbutt,
    damage(MAROWAK, MAROWAK, THICK_CLUB, HEADBUTT, true)
);
both_sides!(
    marowak_without_an_item,
    damage(MAROWAK, MAROWAK, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    mew_as_marowak_using_water_gun,
    damage(MEW, MAROWAK, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    mew_as_marowak_using_headbutt,
    damage(MEW, MAROWAK, THICK_CLUB, HEADBUTT, crate::GEN == 3),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    mew_as_marowak_without_an_item,
    damage(MEW, MAROWAK, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    marowak_as_mew_using_water_gun,
    damage(MAROWAK, MEW, THICK_CLUB, WATER_GUN, false)
);
both_sides!(
    marowak_as_mew_using_headbutt,
    damage(MAROWAK, MEW, THICK_CLUB, HEADBUTT, crate::GEN == 2),
    ignore_gen3 =
        "Gen3 checks the original species for Light Ball and Thick Club. See docs/regressions.md."
);
both_sides!(
    marowak_as_mew_without_an_item,
    damage(MAROWAK, MEW, NO_ITEM, HEADBUTT, false)
);
both_sides!(
    chansey_with_lucky_punch,
    critical(CHANSEY, CHANSEY, LUCKY_PUNCH, true)
);
both_sides!(
    chansey_without_an_item,
    critical(CHANSEY, CHANSEY, NO_ITEM, false)
);
both_sides!(
    mew_as_chansey_with_lucky_punch,
    critical(MEW, CHANSEY, LUCKY_PUNCH, true)
);
both_sides!(
    mew_as_chansey_without_an_item,
    critical(MEW, CHANSEY, NO_ITEM, false)
);
both_sides!(
    chansey_as_mew_with_lucky_punch,
    critical(CHANSEY, MEW, LUCKY_PUNCH, false)
);
both_sides!(
    chansey_as_mew_without_an_item,
    critical(CHANSEY, MEW, NO_ITEM, false)
);
both_sides!(
    farfetch_d_with_stick,
    critical(FARFETCH_D, FARFETCH_D, STICK, true)
);
both_sides!(
    farfetch_d_without_an_item,
    critical(FARFETCH_D, FARFETCH_D, NO_ITEM, false)
);
both_sides!(
    mew_as_farfetch_d_with_stick,
    critical(MEW, FARFETCH_D, STICK, true)
);
both_sides!(
    mew_as_farfetch_d_without_an_item,
    critical(MEW, FARFETCH_D, NO_ITEM, false)
);
both_sides!(
    farfetch_d_as_mew_with_stick,
    critical(FARFETCH_D, MEW, STICK, false)
);
both_sides!(
    farfetch_d_as_mew_without_an_item,
    critical(FARFETCH_D, MEW, NO_ITEM, false)
);
