use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FURY_ATTACK, types::NORMAL, 20, Some(15), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FURY_ATTACK, types::NORMAL, Physical(15), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FURY_ATTACK, types::NORMAL, Physical(15), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FURY_ATTACK, types::NORMAL)
}
