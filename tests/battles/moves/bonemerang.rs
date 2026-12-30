use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BONEMERANG, types::GROUND, 10, Some(50), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BONEMERANG, types::GROUND, Physical(50), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BONEMERANG, types::GROUND, Physical(50), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(BONEMERANG, types::GROUND)
}
