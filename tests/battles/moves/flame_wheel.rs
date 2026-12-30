use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FLAME_WHEEL, types::FIRE, 25, Some(60), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FLAME_WHEEL, types::FIRE, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FLAME_WHEEL, types::FIRE, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FLAME_WHEEL, types::FIRE)
}
