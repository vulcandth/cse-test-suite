use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PETAL_DANCE, types::GRASS, 20, Some(70), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(PETAL_DANCE, types::GRASS, Special(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(PETAL_DANCE, types::GRASS, Special(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(PETAL_DANCE, types::GRASS)
}
