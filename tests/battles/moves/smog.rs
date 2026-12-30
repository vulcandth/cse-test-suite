use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SMOG, types::POISON, 20, Some(20), Some(70))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SMOG, types::POISON, Physical(20), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SMOG, types::POISON, Physical(20), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SMOG, types::POISON)
}
