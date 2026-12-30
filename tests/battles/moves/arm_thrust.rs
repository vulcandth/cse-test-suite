use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ARM_THRUST, types::FIGHTING, 20, Some(15), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ARM_THRUST, types::FIGHTING, Physical(15), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ARM_THRUST, types::FIGHTING, Physical(15), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(ARM_THRUST, types::FIGHTING)
}
