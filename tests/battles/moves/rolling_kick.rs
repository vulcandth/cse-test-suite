use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(ROLLING_KICK, types::FIGHTING, 15, Some(60), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(ROLLING_KICK, types::FIGHTING, Physical(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(ROLLING_KICK, types::FIGHTING, Physical(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(ROLLING_KICK, types::FIGHTING)
}
