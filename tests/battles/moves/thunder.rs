use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(THUNDER, types::ELECTRIC, 10, Some(120), Some(70))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(THUNDER, types::ELECTRIC, Special(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(THUNDER, types::ELECTRIC, Special(120), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(THUNDER, types::ELECTRIC)
}
