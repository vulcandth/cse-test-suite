use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SKULL_BASH, types::NORMAL, 15, Some(100), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SKULL_BASH, types::NORMAL, Physical(100), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SKULL_BASH, types::NORMAL, Physical(100), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SKULL_BASH, types::NORMAL)
}
