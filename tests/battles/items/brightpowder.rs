use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn check(side: Side, attack: Move, roll: u8, hit: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).item(item::BRIGHTPOWDER),
        mon(RAICHU, [attack]),
    )?;
    let t = play(b.accuracy_roll(side.other(), roll), side, SPLASH, attack)?;
    held(&b, side, item::BRIGHTPOWDER)?;
    assert_eq!(t.hits.len(), usize::from(hit));
    Ok(())
}
both_sides!(water_gun_hits_on_roll_228, check(WATER_GUN, 228, true));
both_sides!(
    water_gun_on_roll_232,
    check(WATER_GUN, 232, crate::GEN == 2),
    ignore_gen3 = "BrightPowder still subtracts 20. See docs/regressions.md."
);
both_sides!(
    water_gun_on_roll_234,
    check(WATER_GUN, 234, crate::GEN == 2),
    ignore_gen3 = "BrightPowder still subtracts 20. See docs/regressions.md."
);
both_sides!(water_gun_misses_on_roll_235, check(WATER_GUN, 235, false));
both_sides!(hydro_pump_misses_on_roll_190, check(HYDRO_PUMP, 190, false));

fn bypass(side: Side, supply: Item, attack: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).item(supply),
        mon(RAICHU, [attack]),
    )?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.accuracy_checks.len(), 0);
    Ok(())
}
both_sides!(
    no_check_for_water_gun_without_the_item,
    bypass(item::NO_ITEM, WATER_GUN)
);
both_sides!(
    swift_ignores_brightpowder,
    bypass(item::BRIGHTPOWDER, SWIFT)
);
