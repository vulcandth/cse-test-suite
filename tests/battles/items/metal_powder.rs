use crate::support::{Damage, prelude::*};
use std::cmp::Ordering::{self, Equal, Less};

fn check(species: Species, attack: Move, expected: Ordering) -> Result<()> {
    Damage::new(
        mon(RAICHU, [attack]).level(41),
        mon(species, [SPLASH]),
        attack,
    )
    .compare(Opponent, item::METAL_POWDER, item::NO_ITEM, expected)
}

#[test]
fn reduces_physical_damage_for_ditto() -> Result<()> {
    check(DITTO, TACKLE, Less)
}
#[test]
fn no_physical_change_for_eevee() -> Result<()> {
    check(EEVEE, TACKLE, Equal)
}
gen3_regression! {
    "Metal Powder still affects special and transformed targets. See docs/regressions.md.",
    #[test]
    fn special_damage_is_reduced_only_on_core() -> Result<()> {
        check(DITTO, WATER_GUN, if crate::GEN == 2 { Less } else { Equal })
    }
}

gen3_regression! {
    "Metal Powder still affects special and transformed targets. See docs/regressions.md.",
    #[test]
    fn transformed_ditto_retains_the_boost_only_on_core() -> Result<()> {
        Damage::new(
            mon(RAICHU, [SPLASH, TACKLE]).level(41),
            mon(DITTO, [TRANSFORM]),
            TACKLE,
        )
        .after(SPLASH, TRANSFORM)
        .compare(
            Opponent,
            item::METAL_POWDER,
            item::NO_ITEM,
            if crate::GEN == 2 { Less } else { Equal },
        )
    }
}

use crate::support::sides::{battle, both_sides, held, play};

/// Exercise the complete damage calculation. An excessive reduction
/// can still satisfy the comparison with an unheld Ditto above.
fn exact(side: Side, attack: Move, supply: Item) -> Result<()> {
    let mut b = battle(
        side,
        mon(DITTO, [SPLASH]).item(supply),
        mon(RAICHU, [attack]).level(41),
    )?;
    let t = play(
        b.critical_roll(side.other(), 255)
            .damage_roll(side.other(), 255),
        side,
        SPLASH,
        attack,
    )?;
    let u = t.before.active(side.other());
    let d = t.before.active(side);
    let (power, offense, defense) = if attack == TACKLE {
        (35, u.attack, d.defense)
    } else {
        (40, u.sp_attack, d.sp_defense)
    };
    let mut defense = u32::from(defense);
    if supply == item::METAL_POWDER {
        if crate::GEN == 2 {
            defense = defense * 3 / 2;
        } else if attack == TACKLE {
            defense *= 2;
        }
    }
    let expected = (2 * u32::from(u.level) / 5 + 2) * power * u32::from(offense) / defense / 50 + 2;
    assert_eq!(t.hits.len(), 1);
    held(&b, side, supply)?;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}
both_sides!(
    tackle_with_metal_powder,
    exact(TACKLE, item::METAL_POWDER),
    ignore_both = "Metal Powder combines both damage stats. See docs/regressions.md."
);
both_sides!(tackle_without_metal_powder, exact(TACKLE, item::NO_ITEM));
both_sides!(
    water_gun_with_metal_powder,
    exact(WATER_GUN, item::METAL_POWDER),
    ignore_both = "Metal Powder combines both damage stats. See docs/regressions.md."
);
both_sides!(
    water_gun_without_metal_powder,
    exact(WATER_GUN, item::NO_ITEM)
);

fn after_transform(side: Side, supply: Item, expected: u16) -> Result<()> {
    let holder = mon(DITTO, [TRANSFORM]).item(supply);
    let mut b = battle(side, holder, mon(RAICHU, [SPLASH, TACKLE]).level(41))?;
    play(&mut b, side, TRANSFORM, SPLASH)?;
    assert!(b.state().active(side).transformed());
    let t = play(
        b.critical_roll(side.other(), 255)
            .damage_roll(side.other(), 255),
        side,
        SPLASH,
        TACKLE,
    )?;
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}
// Raichu at level 41 has 91 Attack and 62 Defense on both profiles.
// A transformed Ditto copies Defense. Only Core should apply 1.5x.
both_sides!(
    transformed_defense_with_powder,
    after_transform(item::METAL_POWDER, if crate::GEN == 2 { 14 } else { 20 }),
    ignore_both = "Metal Powder combines both damage stats. See docs/regressions.md."
);
both_sides!(
    transformed_defense_without_powder,
    after_transform(item::NO_ITEM, 20)
);
