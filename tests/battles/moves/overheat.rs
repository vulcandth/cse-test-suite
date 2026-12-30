use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(OVERHEAT, types::FIRE, 5, Some(140), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(OVERHEAT, types::FIRE, Special(140), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(OVERHEAT, types::FIRE, Special(140), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(OVERHEAT, types::FIRE)
}
