use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PIN_MISSILE, types::BUG, 20, Some(14), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(PIN_MISSILE, types::BUG, Physical(14), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(PIN_MISSILE, types::BUG, Physical(14), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(PIN_MISSILE, types::BUG)
}
