//! A Bag entry keeps its permanent index after a temporary item ID disappears.
use crate::{
    pc16::{Table, collect, item_index},
    support::prelude::*,
};

#[derive(Clone, Copy)]
enum Pressure {
    None,
    Collected,
    Reused,
    Full,
}

fn evolve(from: Species, stone: Item, to: Species, pressure: Pressure) -> Result<()> {
    let mut b = Battle::builder(
        [
            mon(MEW, [PSYCHIC_M]),
            mon(from, [GROWL, TACKLE]).item(item::BERRY),
        ],
        mon(MAGIKARP, [SPLASH]),
    )
    .bag([(stone, 1), (item::POTION, 3)])
    .roster()?;
    let first = b.party_member(Player, 1)?;
    let initial = Table::Item.id(&mut b, item_index(stone))?;
    let original = b.party_member(Player, 2)?;
    if matches!(pressure, Pressure::Collected | Pressure::Reused) {
        Table::Item.allocate(&mut b, 0x1500, Table::Item.recent())?;
        collect(&mut b)?;
        assert_eq!(Table::Item.entry(&b, initial)?, 0);
        if matches!(pressure, Pressure::Reused) {
            for &other in Item::ALL {
                if let Some(key) = other.index(crate::GEN == 3)
                    && other != stone
                    && other != item::NO_ITEM
                    && Table::Item.id(&mut b, key)? == initial
                {
                    break;
                }
            }
            let now = Table::Item.entry(&b, initial)?;
            assert_ne!(now, 0);
            assert_ne!(now, item_index(stone));
        }
    } else if matches!(pressure, Pressure::Full) {
        for t in [Table::Pokemon, Table::Move, Table::Item] {
            let free = t.capacity() - t.used(&b)?;
            t.allocate(&mut b, 0x1500, free)?;
            assert_eq!(t.used(&b)?, t.capacity());
        }
    }

    assert_eq!(b.stone_labels(stone)?, [Some(false), Some(true)]);
    let selected = b.byte("wCurItem")?;
    assert_eq!(Table::Item.index(&mut b, selected)?, item_index(stone));
    assert_eq!(b.bag_quantity(stone)?, 1);
    assert!(b.use_stone(stone, 2)?);
    assert_eq!(b.bag_quantity(stone)?, 0);
    assert_eq!(b.bag_quantity(item::POTION)?, 3);
    collect(&mut b)?;
    assert_eq!(b.party_member(Player, 1)?, first);
    let after = b.party_member(Player, 2)?;
    assert_eq!(after.species, to);
    assert_eq!(after.moves, original.moves);
    assert_eq!(after.item, item::BERRY);
    let id = b.byte("wPartyMon2Species")?;
    assert_eq!(Table::Pokemon.index(&mut b, id)?, to.id());
    let id = b.byte("wPartyMon2Item")?;
    assert_eq!(Table::Item.index(&mut b, id)?, item_index(item::BERRY));
    let ids = b.read::<2>("wPartyMon2Moves")?;
    for (id, movement) in ids.into_iter().zip(original.moves) {
        assert_eq!(Table::Move.index(&mut b, id)?, movement.id());
    }
    Ok(())
}

macro_rules! route {
    ($case:ident, $from:ident, $stone:ident, $to:ident) => {
        mod $case {
            use super::*;

            #[test]
            fn no_collection() -> Result<()> {
                evolve($from, item::$stone, $to, Pressure::None)
            }

            #[test]
            fn after_collection() -> Result<()> {
                evolve($from, item::$stone, $to, Pressure::Collected)
            }

            #[test]
            fn after_reusing_the_stone_id() -> Result<()> {
                evolve($from, item::$stone, $to, Pressure::Reused)
            }

            #[test]
            fn with_full_tables() -> Result<()> {
                evolve($from, item::$stone, $to, Pressure::Full)
            }
        }
    };
}

route!(eevee, EEVEE, FIRE_STONE, FLAREON);
route!(gloom, GLOOM, SUN_STONE, BELLOSSOM);
route!(poliwhirl, POLIWHIRL, WATER_STONE, POLIWRATH);
route!(pikachu, PIKACHU, THUNDERSTONE, RAICHU);
route!(weepinbell, WEEPINBELL, LEAF_STONE, VICTREEBEL);
route!(clefairy, CLEFAIRY, MOON_STONE, CLEFABLE);
gen3_only! {
    route!(lombre, LOMBRE, WATER_STONE, LUDICOLO);
    route!(nuzleaf, NUZLEAF, LEAF_STONE, SHIFTRY);
    route!(skitty, SKITTY, MOON_STONE, DELCATTY);
}
