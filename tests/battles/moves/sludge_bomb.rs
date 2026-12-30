use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SLUDGE_BOMB, types::POISON, 10, Some(90), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SLUDGE_BOMB, types::POISON, Physical(90), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SLUDGE_BOMB, types::POISON, Physical(90), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SLUDGE_BOMB, types::POISON)
}
