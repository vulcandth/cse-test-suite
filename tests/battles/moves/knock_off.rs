use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(KNOCK_OFF, types::DARK, 20, Some(20), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(KNOCK_OFF, types::DARK, Special(20), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(KNOCK_OFF, types::DARK, Special(20), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(KNOCK_OFF, types::DARK)
}
