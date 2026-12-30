use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(VITAL_THROW, types::FIGHTING, 10, Some(70), None)
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(VITAL_THROW, types::FIGHTING, Physical(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(VITAL_THROW, types::FIGHTING, Physical(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(VITAL_THROW, types::FIGHTING)
}
