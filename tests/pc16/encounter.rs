//! Encounter selection must allocate a current ID for the wild species
//! and leave the party data intact, even at a collection boundary.
use crate::{
    pc16::{Table, collect, item_index},
    support::{encounter::*, prelude::*},
};
use cse_test_suite::Emulator;

fn fill(b: &mut Emulator, table: Table, remaining: u8) -> Result<()> {
    let cap = table.capacity() - remaining;
    table.allocate(b, 0x1200, cap - table.used(b)?)?;
    assert_eq!(table.used(b)?, cap);
    Ok(())
}

#[derive(Clone, Copy)]
enum Pressure {
    Free(u8),
    Reused,
}

fn pressure(b: &mut Emulator, target: Species, setting: Pressure) -> Result<()> {
    let t = Table::Pokemon;
    match setting {
        Pressure::Free(n) => fill(b, t, n)?,
        Pressure::Reused => {
            let old = t.id(b, target.id())?;
            t.allocate(b, 0x1300, t.recent())?;
            collect(b)?;
            assert_eq!(t.entry(b, old)?, 0);
            // Repopulate the freed slot and require a fresh lookup.
            fill(b, t, 0)?;
            assert!(t.entry(b, old)? >= 0x1200);
        }
    }
    Ok(())
}

fn choose(map: (u8, u8), slot: usize, target: Species, level: u8, setting: Pressure) -> Result<()> {
    let mut b = field(
        [
            mon(MEW, [PSYCHIC_M]).item(item::BERRY),
            mon(SNORLAX, [REST]).item(item::METAL_COAT),
        ],
        map,
    )?;
    let lead = b.party_member(Player, 1)?;
    let reserve = b.party_member(Player, 2)?;
    pressure(&mut b, target, setting)?;
    let step = grass(&mut b, slot, &[], 0)?;
    assert_eq!(step.target, Some((target, level)));
    let id = b.byte("wTempWildMonSpecies")?;
    assert_eq!(Table::Pokemon.index(&mut b, id)?, target.id());
    assert_eq!(b.party_member(Player, 1)?, lead);
    assert_eq!(b.party_member(Player, 2)?, reserve);
    Ok(())
}

macro_rules! slots {
    ($name:ident,$map:ident,$n:literal,$species:ident,$level:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn last_free_id() -> Result<()> {
                choose($map, $n, $species, $level, Pressure::Free(1))
            }

            #[test]
            fn full_table() -> Result<()> {
                choose($map, $n, $species, $level, Pressure::Free(0))
            }

            #[test]
            fn old_id_reassigned() -> Result<()> {
                choose($map, $n, $species, $level, Pressure::Reused)
            }
        }
    };
}

slots!(pidgey, ROUTE_29, 1, PIDGEY, 2);
slots!(sentret, ROUTE_29, 4, SENTRET, 3);
slots!(hoppip, ROUTE_29, 7, HOPPIP, 3);
slots!(rattata, ROUTE_38, 1, RATTATA, 16);
slots!(magnemite, ROUTE_38, 3, MAGNEMITE, 16);
slots!(miltank, ROUTE_38, 7, MILTANK, 13);

fn held(slot: u8, held: Item, full: bool) -> Result<()> {
    let mut team = vec![mon(MEW, [SPLASH]); 6];
    team[usize::from(slot - 1)] = mon(MEW, [SPLASH]).item(held);
    let mut b = field(team, ROUTE_29)?;
    // Compare against this holder on the same build without table pressure.
    let before = first(&mut b, 0)?;
    assert!(before.rate.is_some());
    let t = Table::Item;
    let id = b.byte(&format!("wPartyMon{slot}Item"))?;
    let key = item_index(held);
    assert_ne!(u16::from(id), key);
    let old = t.id(&mut b, 0x1100)?;
    if full {
        fill(&mut b, t, 0)?;
        t.id(&mut b, 0x2100)?;
    } else {
        t.allocate(&mut b, 0x1000, t.recent())?;
        collect(&mut b)?;
    }
    assert_ne!(t.entry(&b, old)?, 0x1100);
    let step = first(&mut b, 0)?;
    assert_eq!(step.target, Some((PIDGEY, 2)));
    assert_eq!(t.entry(&b, id)?, key);
    assert_eq!(b.party_member(Player, slot)?.item, held);
    assert_eq!(step, before);
    Ok(())
}

macro_rules! holder {
    ($name:ident,$slot:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn tag_after_collection() -> Result<()> {
                held($slot, item::CLEANSE_TAG, false)
            }

            #[test]
            fn tag_with_a_full_table() -> Result<()> {
                held($slot, item::CLEANSE_TAG, true)
            }

            #[test]
            fn berry_with_a_full_table() -> Result<()> {
                held($slot, item::BERRY, true)
            }
        }
    };
}
holder!(first_slot, 1);
holder!(middle_slot, 3);
holder!(last_slot, 6);

gen3_only! {
    mod attraction;
}
