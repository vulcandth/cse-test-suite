use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(OCTAZOOKA, types::WATER, 10, Some(65), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(OCTAZOOKA, types::WATER, Special(65), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(OCTAZOOKA, types::WATER, Special(65), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(OCTAZOOKA, types::WATER)
}
