use super::*;

// Gen3's ability numbers differ from the GBA values. Compare each slot
// against the two abilities of that species in CSE's base data.
fn slot(species: Species, second: bool, expected: u8) -> Result<()> {
    let mut b = team(species, second, 20, ROUTE_29)?;
    // Vary both adjacent fields while keeping the ability bit untouched.
    let base = b.byte("wPartyMon1Personality")? & 0x60;
    let scratch = b.read::<6>("wBaseStats")?;
    let current = b.byte("wCurSpecies")?;
    for extra in [0, 0x80, 24, 0x80 | 24] {
        b.set("wPartyMon1Personality", base | extra)?;
        let before = b.read::<2>("wPartyMon1Personality")?;
        assert_eq!(ability(&mut b)?, expected);
        assert_eq!(b.byte("wCurSpecies")?, current);
        assert_eq!(b.read::<6>("wBaseStats")?, scratch);
        assert_eq!(b.read::<2>("wPartyMon1Personality")?, before);
    }
    Ok(())
}

macro_rules! slots {
    ($($name:ident: $species:ident, $first:literal, $second:literal);+ $(;)?) => {$(
        mod $name {
            use super::*;

            #[test]
            fn primary() -> Result<()> {
                slot($species, false, $first)
            }

            #[test]
            fn secondary() -> Result<()> {
                slot($species, true, $second)
            }
        }
    )+};
}

slots! {
    diglett: DIGLETT, 25, 1;
    trapinch: TRAPINCH, 41, 1;
    staryu: STARYU, 75, 70;
    grimer: GRIMER, 76, 51;
    torkoal: TORKOAL, 35, 35;
    growlithe: GROWLITHE, 71, 61;
    mightyena: MIGHTYENA, 71, 71;
    pidgey: PIDGEY, 40, 40;
    pikachu: PIKACHU, 57, 57;
    magnemite: MAGNEMITE, 3, 31;
    nosepass: NOSEPASS, 3, 31;
    vulpix: VULPIX, 61, 61;
    mewtwo: MEWTWO, 73, 73;
    togepi: TOGEPI, 13, 59;
    mankey: MANKEY, 43, 43;
    delibird: DELIBIRD, 43, 13;
}

fn lead(species: Species, egg: bool, expected: u8) -> Result<()> {
    // Roster setup needs a battle-ready lead. Put an Egg
    // first only after setup. The second slot can always battle.
    let mut b = team(species, false, 1, ROUTE_29)?;
    b.put_word("wPartyMon1HP", 0)?;
    if egg {
        b.set("wPartySpecies", 0xfd)?;
        b.set("wPartyMon1IsEgg", b.byte("wPartyMon1IsEgg")? | 0x40)?;
    }
    let first = b.party_member(Player, 1)?;
    assert_eq!(first.species, species);
    assert_eq!(first.is_egg, egg);
    assert!(b.party_member(Player, 2)?.can_battle());
    assert_eq!(ability(&mut b)?, expected);
    Ok(())
}

macro_rules! field_lead {
    ($name:ident,$mon:ident,$ability:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn fainting_preserves_the_ability() -> Result<()> {
                lead($mon, false, $ability)
            }

            #[test]
            #[ignore = "An Egg supplies its species’ field ability. See docs/regressions.md."]
            fn an_egg_has_no_field_ability() -> Result<()> {
                lead($mon, true, 0)
            }
        }
    };
}

field_lead!(illuminate, STARYU, 75);
field_lead!(static_lead, PIKACHU, 57);
field_lead!(hustle, TOGEPI, 13);
field_lead!(white_smoke, TORKOAL, 35);
