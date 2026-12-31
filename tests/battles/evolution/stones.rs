//! The party screen and the field item handler read the evolution list independently.
use super::*;
use cse_test_suite::Emulator;
use item::{
    EVERSTONE, FIRE_STONE, LEAF_STONE, MOON_STONE, POTION, SUN_STONE, THUNDERSTONE, WATER_STONE,
};

const STONES: [Item; 6] = [
    MOON_STONE,
    THUNDERSTONE,
    FIRE_STONE,
    WATER_STONE,
    LEAF_STONE,
    SUN_STONE,
];

fn party(team: impl Into<Team>, stone: Item) -> Result<Emulator> {
    Battle::builder(team, target())
        .bag([(POTION, 3), (stone, 2), (item::ANTIDOTE, 1)])
        .roster()
}

fn stock(b: &Emulator, stone: Item, count: u16) -> Result<()> {
    assert_eq!(b.bag_quantity(stone)?, count);
    assert_eq!(b.bag_quantity(POTION)?, 3);
    assert_eq!(b.bag_quantity(item::ANTIDOTE)?, 1);
    Ok(())
}

fn apply(from: Species, stone: Item, to: Species, held: Item) -> Result<()> {
    let member = mon(from, [TACKLE])
        .level(40)
        .item(held)
        .pp(TACKLE, 9)
        .ot_id(0x1234);
    let mut b = party(member, stone)?;
    let before = b.party_member(Player, 1)?;
    assert!(!b.caught(to)?);
    let evolves = held != EVERSTONE;
    assert_eq!(b.use_stone(stone, 1)?, evolves);
    stock(&b, stone, if evolves { 1 } else { 2 })?;
    let after = b.party_member(Player, 1)?;
    assert_eq!(b.word("wPartyMon1ID")?, 0x1234);
    assert_eq!(b.seen(to)?, evolves);
    assert_eq!(b.caught(to)?, evolves);
    if evolves {
        assert_eq!(after.species, to);
        assert_eq!(b.species_at("wPartySpecies")?, to);
        assert_eq!(after.item, held);
        assert_eq!(after.level, 40);
        assert_eq!(after.hp, after.max_hp);
        assert_eq!(after.moves[0], TACKLE);
        assert_eq!(after.remaining_pp[0], 9);
    } else {
        assert_eq!(before, after);
    }
    Ok(())
}

fn menu(species: Species, expected: &[Item]) -> Result<()> {
    let mut b = Battle::builder(mon(species, [TACKLE]), target())
        .bag(STONES.map(|s| (s, 1)))
        .roster()?;
    let mut accepted = Vec::new();
    for stone in STONES {
        let label = b.stone_labels(stone)?;
        assert_ne!(label, [None], "blank row for {species:?} with {stone:?}");
        if label == [Some(true)] {
            accepted.push(stone);
        }
        assert_eq!(b.bag_quantity(stone)?, 1);
    }
    assert_eq!(accepted, expected);
    Ok(())
}

fn incompatible(species: Species, valid: &[Item]) -> Result<()> {
    for stone in STONES.into_iter().filter(|s| !valid.contains(s)) {
        let mut b = party(mon(species, [TACKLE]), stone)?;
        let before = b.party_member(Player, 1)?;
        assert!(!b.use_stone(stone, 1)?, "{species:?} with {stone:?}");
        assert_eq!(b.party_member(Player, 1)?, before);
        stock(&b, stone, 2)?;
    }
    Ok(())
}

macro_rules! family {
    ($name:ident, $from:ident, $($label:ident: $stone:ident => $to:ident),+ $(,)?) => {
        mod $name {
            use super::*;

            gen3_regression! {
                "The menu accepts every stone after reading an item evolution. See docs/regressions.md.",
                #[test]
                fn menu_choices() -> Result<()> {
                    menu($from, &[$($stone),+])
                }
            }

            #[test]
            fn other_stones_have_no_effect() -> Result<()> {
                incompatible($from, &[$($stone),+])
            }

            $(
                mod $label {
                    use super::*;

                    #[test]
                    fn the_menu_offers_the_stone() -> Result<()> {
                        let mut b = party(mon($from, [TACKLE]), $stone)?;
                        assert_eq!(b.stone_labels($stone)?, [Some(true)]);
                        stock(&b, $stone, 2)
                    }

                    #[test]
                    fn one_stone_evolves_the_selected_member() -> Result<()> {
                        apply($from, $stone, $to, item::BERRY)
                    }

                    #[test]
                    fn everstone_blocks_the_item() -> Result<()> {
                        apply($from, $stone, $to, EVERSTONE)
                    }
                }
            )+
        }
    };
}

// Keep multiple choices in the same order as STONES.
family!(pikachu, PIKACHU, raichu: THUNDERSTONE => RAICHU);
family!(nidorina, NIDORINA, nidoqueen: MOON_STONE => NIDOQUEEN);
family!(nidorino, NIDORINO, nidoking: MOON_STONE => NIDOKING);
family!(clefairy, CLEFAIRY, clefable: MOON_STONE => CLEFABLE);
family!(vulpix, VULPIX, ninetales: FIRE_STONE => NINETALES);
family!(jigglypuff, JIGGLYPUFF, wigglytuff: MOON_STONE => WIGGLYTUFF);
family!(gloom, GLOOM, vileplume: LEAF_STONE => VILEPLUME, bellossom: SUN_STONE => BELLOSSOM);
family!(growlithe, GROWLITHE, arcanine: FIRE_STONE => ARCANINE);
family!(poliwhirl, POLIWHIRL, poliwrath: WATER_STONE => POLIWRATH);
family!(weepinbell, WEEPINBELL, victreebel: LEAF_STONE => VICTREEBEL);
family!(shellder, SHELLDER, cloyster: WATER_STONE => CLOYSTER);
family!(exeggcute, EXEGGCUTE, exeggutor: LEAF_STONE => EXEGGUTOR);
family!(staryu, STARYU, starmie: WATER_STONE => STARMIE);
family!(eevee, EEVEE, jolteon: THUNDERSTONE => JOLTEON, flareon: FIRE_STONE => FLAREON, vaporeon: WATER_STONE => VAPOREON);
family!(sunkern, SUNKERN, sunflora: SUN_STONE => SUNFLORA);
gen3_only! {
    family!(lombre, LOMBRE, ludicolo: WATER_STONE => LUDICOLO);
    family!(nuzleaf, NUZLEAF, shiftry: LEAF_STONE => SHIFTRY);
    family!(skitty, SKITTY, delcatty: MOON_STONE => DELCATTY);
}

mod no_stone {
    use super::*;
    // Six members at a time exercises the bottom row as well as the first.
    fn all(stone: Item) -> Result<()> {
        let species: Vec<_> = Species::ALL
            .iter()
            .copied()
            .filter(|s| {
                s.id() >= 1
                    && s.id() <= if crate::GEN == 2 { 251 } else { 386 }
                    && !matches!(
                        s,
                        PIKACHU
                            | NIDORINA
                            | NIDORINO
                            | CLEFAIRY
                            | VULPIX
                            | JIGGLYPUFF
                            | GLOOM
                            | GROWLITHE
                            | POLIWHIRL
                            | WEEPINBELL
                            | SHELLDER
                            | EXEGGCUTE
                            | STARYU
                            | EEVEE
                            | SUNKERN
                            | LOMBRE
                            | NUZLEAF
                            | SKITTY
                    )
            })
            .collect();
        assert_eq!(species.len(), if crate::GEN == 2 { 236 } else { 368 });
        for group in species.chunks(6) {
            let party: Vec<_> = group.iter().map(|&s| mon(s, [TACKLE])).collect();
            let mut b = super::party(party, stone)?;
            assert_eq!(
                b.stone_labels(stone)?,
                vec![Some(false); group.len()],
                "{group:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn moon_stone() -> Result<()> {
        all(MOON_STONE)
    }
    #[test]
    fn thunderstone() -> Result<()> {
        all(THUNDERSTONE)
    }
    #[test]
    fn fire_stone() -> Result<()> {
        all(FIRE_STONE)
    }
    #[test]
    fn water_stone() -> Result<()> {
        all(WATER_STONE)
    }
    #[test]
    fn leaf_stone() -> Result<()> {
        all(LEAF_STONE)
    }
    #[test]
    fn sun_stone() -> Result<()> {
        all(SUN_STONE)
    }
}

fn six() -> Result<Emulator> {
    party(
        [
            mon(EEVEE, [TACKLE]),
            egg(EEVEE, [TACKLE]),
            mon(CHARMANDER, [GROWL]),
            mon(MAGIKARP, [SPLASH]),
            mon(MEW, [SPLASH]),
            mon(VULPIX, [EMBER]),
        ],
        FIRE_STONE,
    )
}

#[test]
fn an_egg_has_a_blank_row() -> Result<()> {
    let mut b = six()?;
    assert_eq!(
        b.stone_labels(FIRE_STONE)?,
        [
            Some(true),
            None,
            Some(false),
            Some(false),
            Some(false),
            Some(true)
        ]
    );
    Ok(())
}

#[test]
fn an_egg_cannot_use_the_stone() -> Result<()> {
    let mut b = six()?;
    assert!(!b.use_stone(FIRE_STONE, 2)?);
    assert!(b.party_member(Player, 2)?.is_egg);
    stock(&b, FIRE_STONE, 2)
}

#[test]
fn a_second_use_can_target_another_slot() -> Result<()> {
    let mut b = six()?;
    assert!(b.use_stone(FIRE_STONE, 6)?);
    assert_eq!(b.party_member(Player, 6)?.species, NINETALES);
    assert_eq!(b.party_member(Player, 1)?.species, EEVEE);
    assert_eq!(
        b.stone_labels(FIRE_STONE)?,
        [
            Some(true),
            None,
            Some(false),
            Some(false),
            Some(false),
            Some(false)
        ]
    );
    stock(&b, FIRE_STONE, 1)?;
    assert!(b.use_stone(FIRE_STONE, 1)?);
    assert_eq!(b.party_member(Player, 1)?.species, FLAREON);
    assert_eq!(b.party_member(Player, 6)?.species, NINETALES);
    stock(&b, FIRE_STONE, 0)
}

#[test]
fn a_spent_stack_cannot_evolve_a_second_member() -> Result<()> {
    let mut b = Battle::builder([mon(VULPIX, [EMBER]), mon(EEVEE, [TACKLE])], target())
        .bag([(FIRE_STONE, 1)])
        .roster()?;
    assert!(b.use_stone(FIRE_STONE, 1)?);
    assert_eq!(b.bag_quantity(FIRE_STONE)?, 0);
    assert!(b.use_stone(FIRE_STONE, 2).is_err());
    assert_eq!(b.party_member(Player, 2)?.species, EEVEE);
    Ok(())
}

#[test]
fn an_empty_slot_is_rejected_before_using_the_stone() -> Result<()> {
    let mut b = party(mon(EEVEE, [TACKLE]), FIRE_STONE)?;
    assert!(b.use_stone(FIRE_STONE, 2).is_err());
    stock(&b, FIRE_STONE, 2)?;
    assert_eq!(b.party_member(Player, 1)?.species, EEVEE);
    Ok(())
}

#[test]
fn a_potion_cannot_open_the_stone_menu() -> Result<()> {
    let mut b = party(mon(EEVEE, [TACKLE]), FIRE_STONE)?;
    assert!(b.stone_labels(POTION).is_err());
    assert!(b.use_stone(POTION, 1).is_err());
    stock(&b, FIRE_STONE, 2)
}
