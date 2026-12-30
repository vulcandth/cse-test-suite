use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ICE_BALL, types::ICE, 20, Some(30), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ICE_BALL, types::ICE, Special(30), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ICE_BALL, types::ICE, Special(30), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(ICE_BALL, types::ICE)
}
