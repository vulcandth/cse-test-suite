use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FLAMETHROWER, types::FIRE, 15, Some(95), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FLAMETHROWER, types::FIRE, Special(95), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FLAMETHROWER, types::FIRE, Special(95), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FLAMETHROWER, types::FIRE)
}
