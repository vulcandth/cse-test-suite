use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FURY_CUTTER, types::BUG, 20, Some(10), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FURY_CUTTER, types::BUG, Physical(10), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FURY_CUTTER, types::BUG, Physical(10), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FURY_CUTTER, types::BUG)
}
