use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SKY_UPPERCUT, types::FIGHTING, 15, Some(85), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SKY_UPPERCUT, types::FIGHTING, Physical(85), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SKY_UPPERCUT, types::FIGHTING, Physical(85), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SKY_UPPERCUT, types::FIGHTING)
}
