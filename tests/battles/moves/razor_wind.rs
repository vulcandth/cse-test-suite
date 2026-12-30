use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(
        RAZOR_WIND,
        types::NORMAL,
        10,
        Some(80),
        Some(if crate::GEN == 2 { 75 } else { 100 }),
    )
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(RAZOR_WIND, types::NORMAL, Physical(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(RAZOR_WIND, types::NORMAL, Physical(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(RAZOR_WIND, types::NORMAL)
}
