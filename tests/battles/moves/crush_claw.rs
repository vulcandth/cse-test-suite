use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(CRUSH_CLAW, types::NORMAL, 10, Some(75), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CRUSH_CLAW, types::NORMAL, Physical(75), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CRUSH_CLAW, types::NORMAL, Physical(75), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CRUSH_CLAW, types::NORMAL)
}
