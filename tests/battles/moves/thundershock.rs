use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(THUNDERSHOCK, types::ELECTRIC, 30, Some(40), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(THUNDERSHOCK, types::ELECTRIC, Special(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(THUNDERSHOCK, types::ELECTRIC, Special(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(THUNDERSHOCK, types::ELECTRIC)
}
