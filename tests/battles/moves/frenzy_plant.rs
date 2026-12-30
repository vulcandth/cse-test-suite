use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FRENZY_PLANT, types::GRASS, 5, Some(150), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FRENZY_PLANT, types::GRASS, Special(150), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FRENZY_PLANT, types::GRASS, Special(150), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FRENZY_PLANT, types::GRASS)
}
