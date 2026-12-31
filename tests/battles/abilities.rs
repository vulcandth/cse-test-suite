//! Gen3 field abilities. Use party data before a wild battle starts.
use crate::support::{encounter::*, prelude::*};
use cse_test_suite::Emulator;

mod attraction;
mod levels;
mod lookup;
mod rate;

fn team(species: Species, second: bool, level: u8, map: (u8, u8)) -> Result<Emulator> {
    let mut b = field(
        [
            mon(species, [SPLASH]).level(level),
            mon(MEW, [SPLASH]).level(20),
        ],
        map,
    )?;
    if second {
        let old = b.byte("wPartyMon1Personality")?;
        b.set("wPartyMon1Personality", old | 0x20)?;
    }
    Ok(b)
}

fn ability(b: &mut Emulator) -> Result<u8> {
    Ok(b.call("GetLeadAbility")?.a)
}
