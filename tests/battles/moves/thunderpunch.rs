use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(THUNDERPUNCH, types::ELECTRIC, 15, Some(75), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(THUNDERPUNCH, types::ELECTRIC, Special(75), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(THUNDERPUNCH, types::ELECTRIC, Special(75), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(THUNDERPUNCH, types::ELECTRIC)
}
