use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SUPERPOWER, types::FIGHTING, 5, Some(120), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SUPERPOWER, types::FIGHTING, Physical(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SUPERPOWER, types::FIGHTING, Physical(120), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SUPERPOWER, types::FIGHTING)
}
