use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DRAGONBREATH, types::DRAGON, 20, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DRAGONBREATH, types::DRAGON, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DRAGONBREATH, types::DRAGON, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DRAGONBREATH, types::DRAGON)
}
