use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ROCK_SLIDE, types::ROCK, 10, Some(75), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ROCK_SLIDE, types::ROCK, Physical(75), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ROCK_SLIDE, types::ROCK, Physical(75), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(ROCK_SLIDE, types::ROCK)
}
