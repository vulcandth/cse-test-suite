use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PSYCHIC_M, types::PSYCHIC_TYPE, 10, Some(90), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(PSYCHIC_M, types::PSYCHIC_TYPE, Special(90), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(PSYCHIC_M, types::PSYCHIC_TYPE, Special(90), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(PSYCHIC_M, types::PSYCHIC_TYPE)
}
