//! Choose a species on the map before the battle engine has an opponent.
use crate::support::{encounter::*, prelude::*};

mod repel;
mod tag;

fn slot(n: usize, target: Species, level: u8) -> Result<()> {
    let mut b = field(mon(MEW, [SPLASH]), ROUTE_29)?;
    assert_eq!(b.byte("wDayEncounterRate")?, 25);
    let step = grass(&mut b, n, &[], 24)?;
    assert_eq!(step.target, Some((target, level)));
    assert_eq!(step.rate, Some(25));
    assert_eq!(b.species_at("wTempWildMonSpecies")?, target);
    Ok(())
}

macro_rules! entries {
    ($($name:ident: $slot:literal, $species:ident, $level:literal);+ $(;)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            slot($slot, $species, $level)
        }
    )+};
}

entries! {
    first_pidgey: 1, PIDGEY, 2;
    sentret: 2, SENTRET, 2;
    second_pidgey: 3, PIDGEY, 3;
    second_sentret: 4, SENTRET, 3;
    rattata: 5, RATTATA, 2;
    hoppip: 6, HOPPIP, 3;
    last_hoppip: 7, HOPPIP, 3;
}

fn misses(music: u8, rate: u8) -> Result<()> {
    let mut b = field(mon(MEW, [SPLASH]), ROUTE_29)?;
    b.set("wMapMusic", music)?;
    let a = first(&mut b, rate - 1)?;
    assert_eq!(a.target, Some((PIDGEY, 2)));
    assert_eq!(a.rate, Some(rate));
    let next = if crate::GEN == 2 {
        b.try_wild_encounter(&[rate])?
    } else {
        first(&mut b, rate)?
    };
    assert_eq!(next.rate, Some(rate));
    assert_eq!(next.target, None);
    assert_eq!(b.byte("wTempWildMonSpecies")?, 0);
    assert_eq!(b.byte("wBattleType")?, 0);
    Ok(())
}

#[test]
fn the_first_failing_byte_clears_the_previous_selection() -> Result<()> {
    misses(0, 25)
}

#[test]
fn pokemon_march_doubles_the_rate() -> Result<()> {
    misses(0x51, 50)
}

#[test]
fn pokemon_lullaby_halves_the_rate() -> Result<()> {
    misses(0x50, 12)
}

fn water(slot: usize, roll: u8, species: Species, level: u8) -> Result<()> {
    let mut b = field(mon(MEW, [SPLASH]), CHERRYGROVE)?;
    let draws = if crate::GEN == 2 {
        vec![14, [0, 60, 90][slot - 1], roll]
    } else {
        let mut choices = vec![0, 30, 10, roll, 14];
        choices[slot - 1] = 0;
        choices
    };
    let step = b.try_wild_encounter(&draws)?;
    assert_eq!(step.target, Some((species, level)));
    assert_eq!(step.rate, Some(15));
    Ok(())
}

macro_rules! surf {
    ($($name:ident: $slot:literal, $roll:literal, $species:ident, $level:literal);+ $(;)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            water($slot, $roll, $species, $level)
        }
    )+};
}

surf! {
    first_tentacool: 1, 0, TENTACOOL, 20;
    lower_tentacool: 2, 0, TENTACOOL, 15;
    tentacruel: 3, 0, TENTACRUEL, 20;
    before_one_level: 1, 88, TENTACOOL, 20;
    one_level: 1, 89, TENTACOOL, 21;
    before_two_levels: 1, 164, TENTACOOL, 21;
    two_levels: 1, 165, TENTACOOL, 22;
    before_three_levels: 1, 215, TENTACOOL, 22;
    three_levels: 1, 216, TENTACOOL, 23;
    before_four_levels: 1, 241, TENTACOOL, 23;
    four_levels: 1, 242, TENTACOOL, 24;
    highest_level_in_the_last_slot: 3, 255, TENTACRUEL, 24;
}
