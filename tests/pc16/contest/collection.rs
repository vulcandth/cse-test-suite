//! The officer changes the visible count and masks the second species.
//! Neither action should release the IDs in the five reserves.
use crate::{
    pc16::{Table, collect, item_index},
    support::prelude::*,
};
use cse_test_suite::Emulator;

type Record = (Species, Item, &'static [Move]);
const RESERVES: [Record; 5] = [
    (
        PIKACHU,
        item::LIGHT_BALL,
        &[THUNDERSHOCK, GROWL, QUICK_ATTACK, THUNDER],
    ),
    (GENGAR, item::LEFTOVERS, &[SHADOW_BALL]),
    (SNORLAX, item::MINT_BERRY, &[REST]),
    (ONIX, item::METAL_COAT, &[EARTHQUAKE]),
    (
        LUGIA,
        item::MYSTIC_WATER,
        &[AEROBLAST, PSYCHIC_M, HYDRO_PUMP, RECOVER],
    ),
];
const ENTRY: Record = (
    PARAS,
    item::TINYMUSHROOM,
    &[SCRATCH, STUN_SPORE, LEECH_LIFE, SPORE],
);

fn member((kind, held, moves): Record) -> Mon {
    mon(kind, moves).item(held)
}

fn roster() -> Result<Emulator> {
    Battle::builder(mon(MEW, [SPLASH]), mon(CATERPIE, [TACKLE]))
        .contest(20)
        .leave_with_officer(RESERVES.map(member))
        .previous_entry(member(ENTRY).level(16))
        .roster()
}

// Evict an unreferenced marker from the recent ring alongside the real
// records. Check the marker has actually been freed before decoding IDs.
fn sweep(b: &mut Emulator, t: Table, pressure: bool) -> Result<()> {
    let marker = t.id(b, 0x1100)?;
    if pressure {
        let free = t.capacity() - t.used(b)?;
        t.allocate(b, 0x1200, free)?;
        assert_eq!(t.used(b)?, t.capacity());
        let fresh = t.id(b, 0x2200)?;
        assert_eq!(t.index(b, fresh)?, 0x2200);
        // Refill the table to force every freed slot back into use.
        let free = t.capacity() - t.used(b)?;
        t.allocate(b, 0x2300, free)?;
        assert_eq!(t.used(b)?, t.capacity());
        assert!(t.entry(b, marker)? >= 0x2200);
    } else {
        t.allocate(b, 0x1200, t.recent())?;
        collect(b)?;
        assert_eq!(t.entry(b, marker)?, 0);
    }
    Ok(())
}

fn verify(b: &mut Emulator, t: Table, id: u8, expected: u16) -> Result<()> {
    assert_eq!(t.entry(b, id)?, expected);
    assert_eq!(t.index(b, id)?, expected);
    Ok(())
}

fn record(b: &mut Emulator, t: Table, prefix: &str, (kind, held, moves): Record) -> Result<()> {
    match t {
        Table::Pokemon => {
            let id = b.byte(&format!("{prefix}Species"))?;
            verify(b, t, id, kind.id())?;
        }
        Table::Item => {
            let id = b.byte(&format!("{prefix}Item"))?;
            verify(b, t, id, item_index(held))?;
        }
        Table::Move => {
            let ids = b.read::<4>(&format!("{prefix}Moves"))?;
            for (i, id) in ids.into_iter().enumerate() {
                if let Some(movement) = moves.get(i) {
                    verify(b, t, id, movement.id())?;
                } else {
                    assert_eq!(id, 0);
                }
            }
        }
    }
    Ok(())
}

fn returned(t: Table, pressure: bool) -> Result<()> {
    let mut b = roster()?;
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.read::<2>("wPartySpecies")?[1], 0xff);
    sweep(&mut b, t, pressure)?;
    b.call("ContestReturnMons")?;
    assert_eq!(b.byte("wPartyCount")?, 6);
    let species = b.read::<7>("wPartySpecies")?;
    assert_eq!(species[6], 0xff);
    for (i, expected) in RESERVES.into_iter().enumerate() {
        let prefix = format!("wPartyMon{}", i + 2);
        assert_eq!(b.byte(&format!("{prefix}Species"))?, species[i + 1]);
        record(&mut b, t, &prefix, expected)?;
    }
    Ok(())
}

fn retained(t: Table, pressure: bool) -> Result<()> {
    let mut b = roster()?;
    sweep(&mut b, t, pressure)?;
    record(&mut b, t, "wContestMon", ENTRY)
}

fn winners(pressure: bool) -> Result<()> {
    let mut b = roster()?;
    b.select_contestants(&[0, 25, 100, 200, 225])?;
    let result = b.judge_contest(&[0; 10])?;
    assert_eq!(result.place, 0);
    sweep(&mut b, Table::Pokemon, pressure)?;
    for (rank, species) in [
        ("First", PINSIR),
        ("Second", SCYTHER),
        ("Third", BUTTERFREE),
    ] {
        let id = b.byte(&format!("wBugContest{rank}PlaceMon"))?;
        verify(&mut b, Table::Pokemon, id, species.id())?;
    }
    Ok(())
}

macro_rules! cases {
    ($mode:ident, $pressure:literal) => {
        mod $mode {
            use super::*;
            #[test]
            fn hidden_species() -> Result<()> {
                returned(Table::Pokemon, $pressure)
            }
            #[test]
            fn hidden_moves() -> Result<()> {
                returned(Table::Move, $pressure)
            }
            #[test]
            fn hidden_items() -> Result<()> {
                returned(Table::Item, $pressure)
            }
            #[test]
            fn entry_species() -> Result<()> {
                retained(Table::Pokemon, $pressure)
            }
            #[test]
            fn entry_moves() -> Result<()> {
                retained(Table::Move, $pressure)
            }
            #[test]
            fn entry_item() -> Result<()> {
                retained(Table::Item, $pressure)
            }
            #[test]
            fn podium_species() -> Result<()> {
                winners($pressure)
            }
        }
    };
}
cases!(forced, false);
cases!(reallocation, true);
