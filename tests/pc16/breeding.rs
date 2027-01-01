//! Deposit two party members, let the game choose the parents and collect
//! the Egg. All species and moves are read through the active ID tables.
use super::{Emulator, GEN, Result};
use cse_test_suite::{Battle, Mon, Move, Species, mon, moves::*, species::*};

const WAITING: u8 = 1 << 5;
const HAS_EGG: u8 = 1 << 6;

fn mother(species: Species, moves: impl Into<Vec<Move>>) -> Mon {
    let m = mon(species, moves).ot_id(0x1122);
    if GEN == 2 {
        m.dvs([0; 6])
    } else {
        m.female(true)
    }
}

fn father(species: Species, moves: impl Into<Vec<Move>>) -> Mon {
    mon(species, moves).ot_id(0x2233)
}

fn deposit(first: Mon, second: Mon) -> Result<Emulator> {
    let mut b = Battle::<GEN>::builder(
        [first, second, mon(PIKACHU, [THUNDER_WAVE])],
        mon(MEW, [SPLASH]),
    )
    .roster()?;
    for receiver in ["Man", "Lady"] {
        b.set("wCurPartyMon", 0)?;
        b.call(&format!("DepositMonWithDayCare{receiver}"))?;
        b.set(&format!("wDayCare{receiver}"), 1)?;
    }
    assert_eq!(b.byte("wPartyCount")?, 1);
    assert_eq!(b.species_at("wPartyMon1Species")?, PIKACHU);
    Ok(b)
}

fn start(reverse: bool, mother: Mon, father: Mon) -> Result<Emulator> {
    let mut b = if reverse {
        deposit(father, mother)?
    } else {
        deposit(mother, father)?
    };
    b.call("DayCare_InitBreeding")?;
    assert!(!matches!(b.byte("wBreedingCompatibility")?, 0 | 255));
    assert!(b.byte("wStepsToEgg")? >= 150);
    // Advance to the final step of the first check. Let the Day Care
    // recheck the pair and set its Egg flag before asking for delivery.
    b.set("wStepsToEgg", 1)?;
    b.day_care_roll(0)?;
    assert_eq!(b.byte("wDayCareMan")? & (WAITING | HAS_EGG), HAS_EGG);
    Ok(b)
}

fn receive(b: &mut Emulator) -> Result<Species> {
    // Core generated the Egg at deposit. Gen3 generates it here.
    assert_eq!(b.call("DayCare_GiveEgg")?.f & 0x10, 0);
    assert_eq!(b.byte("wPartyCount")?, 2);
    let [lead, egg, end] = b.read::<3>("wPartySpecies")?;
    assert_eq!([lead, egg, end], [b.byte("wPartyMon1Species")?, 0xfd, 0xff]);
    assert_eq!(b.byte("wPartyMon2Level")?, 5);
    assert_eq!(b.word("wPartyMon2HP")?, 0);
    assert_eq!(b.byte("wPartyMon2Item")?, 0);
    assert_eq!(b.word("wPartyMon2ID")?, b.word("wPlayerID")?);
    assert_eq!(
        b.read::<4>("wPartyMon2Moves")?,
        b.read::<4>("wEggMonMoves")?
    );
    assert_eq!(b.read::<4>("wPartyMon2PP")?, b.read::<4>("wEggMonPP")?);
    let child = b.species_at("wPartyMon2Species")?;
    assert_eq!(child, b.species_at("wEggMonSpecies")?);
    Ok(child)
}

fn attacks(b: &Emulator) -> Result<Vec<Move>> {
    let ids = b.read::<4>("wPartyMon2Moves")?;
    let n = ids.iter().position(|&id| id == 0).unwrap_or(ids.len());
    assert!(ids[n..].iter().all(|&id| id == 0));
    ids[..n].iter().map(|&id| b.move_from_id(id)).collect()
}

// First and second refer to the deposit slot of the first argument.
// For two ordinary parents that is the mother's slot.
macro_rules! orders {
    ($name:ident, $check:ident($($arg:expr),* $(,)?) $(, ignore = $why:literal)? $(,)?) => {
        mod $name {
            use super::*;
            #[test]
            $(#[ignore = $why])?
            fn first() -> Result<()> { $check(false, $($arg),*) }
            #[test]
            $(#[ignore = $why])?
            fn second() -> Result<()> { $check(true, $($arg),*) }
        }
    };
    ($name:ident, $check:ident($($arg:expr),* $(,)?), ignore_gen3 = $why:literal $(,)?) => {
        core_only! { orders!($name, $check($($arg),*)); }
        gen3_only! { orders!($name, $check($($arg),*), ignore = $why); }
    };
}

mod collection;
mod compatibility;
mod family;
mod inheritance;
mod offer;
mod party;
