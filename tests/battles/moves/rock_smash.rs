use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ROCK_SMASH, types::FIGHTING, 15, Some(20), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ROCK_SMASH, types::FIGHTING, Physical(20), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ROCK_SMASH, types::FIGHTING, Physical(20), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(ROCK_SMASH, types::FIGHTING)
}
