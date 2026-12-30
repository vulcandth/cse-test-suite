use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BONE_RUSH, types::GROUND, 10, Some(25), Some(80))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BONE_RUSH, types::GROUND, Physical(25), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BONE_RUSH, types::GROUND, Physical(25), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(BONE_RUSH, types::GROUND)
}
