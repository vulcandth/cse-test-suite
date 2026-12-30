use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CONFUSION, types::PSYCHIC_TYPE, 25, Some(50), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CONFUSION, types::PSYCHIC_TYPE, Special(50), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CONFUSION, types::PSYCHIC_TYPE, Special(50), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CONFUSION, types::PSYCHIC_TYPE)
}
