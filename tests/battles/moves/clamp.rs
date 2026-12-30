use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CLAMP, types::WATER, 10, Some(35), Some(75))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CLAMP, types::WATER, Special(35), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CLAMP, types::WATER, Special(35), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CLAMP, types::WATER)
}
