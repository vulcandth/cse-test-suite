use super::*;
use item::{METAL_POWDER, NO_ITEM};

// Both hits are neutral against Machop and have no same-type bonus.
// The attacker and transformed defender use the same five stats.
fn defense(side: Side, original: Species, supply: Item, movement: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(original, [TRANSFORM]).item(supply),
        mon(MACHOP, [SPLASH, movement]),
    )?;
    let first = play(&mut b, side, TRANSFORM, SPLASH)?;
    assert_eq!(first.after.active(side).species, MACHOP);
    assert_eq!(b.party(side, 1)?.species, original);
    held(&b, side, supply)?;
    b.critical_roll(side.other(), 255)
        .damage_roll(side.other(), 255);
    let t = play(&mut b, side, SPLASH, movement)?;
    let attacker = t.before.active(side.other());
    let holder = t.before.active(side);
    let (offense, defense) = match movement {
        POUND => (attacker.attack, holder.defense),
        WATER_GUN => (attacker.sp_attack, holder.sp_defense),
        _ => unreachable!(),
    };
    let boost = crate::GEN == 2 && original == DITTO && supply == METAL_POWDER;
    let defense = if boost { defense * 3 / 2 } else { defense };
    let expected = 22 * 40 * u32::from(offense) / u32::from(defense) / 50 + 2;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn speed(side: Side, choice: Move, model: Species, faster: bool) -> Result<()> {
    let mut b = battle(
        side,
        mon(DITTO, [TRANSFORM, SPLASH]),
        [mon(model, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    play(&mut b, side, choice, SPLASH)?;
    play(&mut b, side, SPLASH, switch(2))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_ne!(t.before.player.speed, t.before.opponent.speed);
    assert_eq!(t.first, if faster { side } else { side.other() });
    Ok(())
}

both_sides!(
    copying_jolteon_overtakes_eevee,
    speed(TRANSFORM, JOLTEON, true)
);
both_sides!(ditto_stays_slower_than_eevee, speed(SPLASH, JOLTEON, false));
both_sides!(
    copying_snorlax_stays_slower_than_eevee,
    speed(TRANSFORM, SNORLAX, false)
);
both_sides!(
    mew_as_machop_against_pound_no_item,
    defense(MEW, NO_ITEM, POUND)
);
both_sides!(
    mew_as_machop_against_pound_metal_powder,
    defense(MEW, METAL_POWDER, POUND)
);
both_sides!(
    ditto_as_machop_against_pound_no_item,
    defense(DITTO, NO_ITEM, POUND)
);
both_sides!(
    ditto_as_machop_against_pound_metal_powder,
    defense(DITTO, METAL_POWDER, POUND),
    ignore_both = "Metal Powder combines both damage stats. See docs/regressions.md."
);
both_sides!(
    mew_as_machop_against_water_gun_no_item,
    defense(MEW, NO_ITEM, WATER_GUN)
);
both_sides!(
    mew_as_machop_against_water_gun_metal_powder,
    defense(MEW, METAL_POWDER, WATER_GUN)
);
both_sides!(
    ditto_as_machop_against_water_gun_no_item,
    defense(DITTO, NO_ITEM, WATER_GUN)
);
both_sides!(
    ditto_as_machop_against_water_gun_metal_powder,
    defense(DITTO, METAL_POWDER, WATER_GUN),
    ignore_both = "Metal Powder combines both damage stats. See docs/regressions.md."
);
