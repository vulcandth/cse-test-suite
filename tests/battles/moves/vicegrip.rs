use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(VICEGRIP, types::NORMAL, 30, Some(55), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(VICEGRIP, types::NORMAL, Physical(55), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(VICEGRIP, types::NORMAL, Physical(55), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(VICEGRIP, types::NORMAL)
}
