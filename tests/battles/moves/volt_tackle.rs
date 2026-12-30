use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(VOLT_TACKLE, types::ELECTRIC, 15, Some(120), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(VOLT_TACKLE, types::ELECTRIC, Special(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(VOLT_TACKLE, types::ELECTRIC, Special(120), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(VOLT_TACKLE, types::ELECTRIC)
}
