use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DOUBLE_KICK, types::FIGHTING, 30, Some(30), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DOUBLE_KICK, types::FIGHTING, Physical(30), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DOUBLE_KICK, types::FIGHTING, Physical(30), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DOUBLE_KICK, types::FIGHTING)
}
