use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HORN_ATTACK, types::NORMAL, 25, Some(65), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(HORN_ATTACK, types::NORMAL, Physical(65), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(HORN_ATTACK, types::NORMAL, Physical(65), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(HORN_ATTACK, types::NORMAL)
}
