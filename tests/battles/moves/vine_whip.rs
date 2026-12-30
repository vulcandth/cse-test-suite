use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(VINE_WHIP, types::GRASS, 10, Some(35), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(VINE_WHIP, types::GRASS, Special(35), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(VINE_WHIP, types::GRASS, Special(35), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(VINE_WHIP, types::GRASS)
}
