//! Daytime encounters on Johto maps. Keep the slot choices independent of
//! changes in the rate, including the opposite order of the two branches.
use super::prelude::*;
use cse_test_suite::{Emulator, Encounter};

pub(crate) const ROUTE_29: (u8, u8) = (24, 3);
gen3_only! {
    pub(crate) const ROUTE_36: (u8, u8) = (10, 3);
    pub(crate) const ROUTE_37: (u8, u8) = (10, 4);
}
pub(crate) const ROUTE_38: (u8, u8) = (1, 12);
pub(crate) const CHERRYGROVE: (u8, u8) = (26, 3);

pub(crate) fn field(team: impl Into<Team>, map: (u8, u8)) -> Result<Emulator> {
    // Supply party records before choosing any wild opponent.
    let mut b = Battle::builder(team, mon(MAGIKARP, [SPLASH]))
        .wild()
        .roster()?;
    b.set("wMapGroup", map.0)?;
    b.set("wMapNumber", map.1)?;
    b.set("wTimeOfDay", 1)?;
    if map == CHERRYGROVE {
        b.set("wPlayerTileCollision", 0x29)?;
    }
    b.call("LoadWildMonData")?;
    Ok(b)
}

// On Core the encounter check happens before choosing a slot. Supply just
// the threshold roll if it fails. A successful check skips roamers on 255.
pub(crate) fn grass(b: &mut Emulator, slot: usize, ability: &[u8], roll: u8) -> Result<Encounter> {
    if crate::GEN == 2 {
        assert!(ability.is_empty());
        let starts = [0, 30, 60, 80, 90, 95, 99];
        return b.try_wild_encounter(&[roll, 255, starts[slot - 1]]);
    }
    // Gen3 visits each eligible slot in turn. Draw outside its weight
    // to leave the previous selection alone. Zero accepts a new slot.
    let mut draws = vec![255, 0, 30, 20, 10, 5, 4, 1];
    draws[slot] = 0;
    draws.extend_from_slice(ability);
    draws.push(roll);
    b.try_wild_encounter(&draws)
}

pub(crate) fn first(b: &mut Emulator, roll: u8) -> Result<Encounter> {
    grass(b, 1, &[], roll)
}
