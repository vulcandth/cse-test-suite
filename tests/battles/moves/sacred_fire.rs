use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SACRED_FIRE, types::FIRE, 5, Some(100), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SACRED_FIRE, types::FIRE, Special(100), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SACRED_FIRE, types::FIRE, Special(100), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SACRED_FIRE, types::FIRE)
}
