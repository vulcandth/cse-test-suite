use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BRICK_BREAK, types::FIGHTING, 15, Some(75), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BRICK_BREAK, types::FIGHTING, Physical(75), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BRICK_BREAK, types::FIGHTING, Physical(75), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(BRICK_BREAK, types::FIGHTING)
}
