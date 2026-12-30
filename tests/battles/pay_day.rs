//! Check the value scattered during the turn separately from what the
//! player picks up at battle exit.
use crate::support::prelude::*;

fn user(level: u8) -> Mon {
    mon(MEW, [PAY_DAY, TACKLE, SPLASH, DRAGON_RAGE]).level(level)
}
fn payment(side: Side, level: u8) -> u32 {
    match (crate::GEN, side) {
        (2, _) => 2 * u32::from(level),
        (3, Player) => 5 * u32::from(level),
        (3, Opponent) => 0,
        _ => unreachable!(),
    }
}
mod capture;
mod coins;
mod reward;
mod wallet;
