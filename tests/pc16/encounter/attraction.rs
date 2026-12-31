//! A type reroll can need a second species ID on the same step.
use super::*;

fn replace(lead: Species, map: (u8, u8), expected: Species, level: u8, free: u8) -> Result<()> {
    let mut b = field(mon(lead, [SPLASH]), map)?;
    let original = b.party_member(Player, 1)?;
    fill(&mut b, Table::Pokemon, free)?;
    let step = grass(&mut b, 1, &[0, 0], 0)?;
    assert_eq!(step.target, Some((expected, level)));
    let id = b.byte("wTempWildMonSpecies")?;
    assert_eq!(Table::Pokemon.index(&mut b, id)?, expected.id());
    assert_eq!(b.party_member(Player, 1)?, original);
    Ok(())
}

macro_rules! slots_left {
    ($name:ident,$n:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn flash_fire() -> Result<()> {
                replace(VULPIX, ROUTE_36, GROWLITHE, 5, $n)
            }

            #[test]
            fn magnet_pull() -> Result<()> {
                replace(NOSEPASS, ROUTE_38, MAGNEMITE, 16, $n)
            }

            #[test]
            fn static_lead() -> Result<()> {
                replace(PIKACHU, ROUTE_38, MAGNEMITE, 16, $n)
            }
        }
    };
}
slots_left!(room_for_both, 2);
slots_left!(room_for_one, 1);
slots_left!(full_table, 0);
