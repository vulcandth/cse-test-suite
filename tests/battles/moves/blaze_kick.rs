use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BLAZE_KICK, types::FIRE, 10, Some(85), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BLAZE_KICK, types::FIRE, Special(85), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BLAZE_KICK, types::FIRE, Special(85), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(BLAZE_KICK, types::FIRE)
}
