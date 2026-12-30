use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FURY_SWIPES, types::NORMAL, 15, Some(18), Some(80))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FURY_SWIPES, types::NORMAL, Physical(18), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FURY_SWIPES, types::NORMAL, Physical(18), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FURY_SWIPES, types::NORMAL)
}
