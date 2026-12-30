use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(EMBER, types::FIRE, 25, Some(40), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(EMBER, types::FIRE, Special(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(EMBER, types::FIRE, Special(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(EMBER, types::FIRE)
}
