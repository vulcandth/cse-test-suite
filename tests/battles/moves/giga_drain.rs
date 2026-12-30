use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(GIGA_DRAIN, types::GRASS, 5, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(GIGA_DRAIN, types::GRASS, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(GIGA_DRAIN, types::GRASS, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(GIGA_DRAIN, types::GRASS)
}
