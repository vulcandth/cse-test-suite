use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(NEEDLE_ARM, types::GRASS, 15, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(NEEDLE_ARM, types::GRASS, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(NEEDLE_ARM, types::GRASS, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(NEEDLE_ARM, types::GRASS)
}
