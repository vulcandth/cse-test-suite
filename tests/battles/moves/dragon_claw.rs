use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DRAGON_CLAW, types::DRAGON, 15, Some(80), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DRAGON_CLAW, types::DRAGON, Special(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DRAGON_CLAW, types::DRAGON, Special(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DRAGON_CLAW, types::DRAGON)
}
