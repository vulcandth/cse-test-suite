use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(STEEL_WING, types::STEEL, 25, Some(70), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(STEEL_WING, types::STEEL, Physical(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(STEEL_WING, types::STEEL, Physical(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(STEEL_WING, types::STEEL)
}
