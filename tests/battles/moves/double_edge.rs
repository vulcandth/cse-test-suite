use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DOUBLE_EDGE, types::NORMAL, 15, Some(120), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DOUBLE_EDGE, types::NORMAL, Physical(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DOUBLE_EDGE, types::NORMAL, Physical(120), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DOUBLE_EDGE, types::NORMAL)
}
