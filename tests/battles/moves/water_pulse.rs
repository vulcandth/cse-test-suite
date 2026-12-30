use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(WATER_PULSE, types::WATER, 20, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(WATER_PULSE, types::WATER, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(WATER_PULSE, types::WATER, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(WATER_PULSE, types::WATER)
}
