use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FAINT_ATTACK, types::DARK, 20, Some(60), None)
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FAINT_ATTACK, types::DARK, Special(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FAINT_ATTACK, types::DARK, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FAINT_ATTACK, types::DARK)
}
