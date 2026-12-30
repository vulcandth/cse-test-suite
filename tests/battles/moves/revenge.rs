use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(REVENGE, types::FIGHTING, 10, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(REVENGE, types::FIGHTING, Physical(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(REVENGE, types::FIGHTING, Physical(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(REVENGE, types::FIGHTING)
}
