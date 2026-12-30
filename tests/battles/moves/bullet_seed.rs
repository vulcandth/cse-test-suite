use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BULLET_SEED, types::GRASS, 30, Some(10), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BULLET_SEED, types::GRASS, Special(10), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BULLET_SEED, types::GRASS, Special(10), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(BULLET_SEED, types::GRASS)
}
