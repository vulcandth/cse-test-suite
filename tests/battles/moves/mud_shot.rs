use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MUD_SHOT, types::GROUND, 15, Some(55), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(MUD_SHOT, types::GROUND, Physical(55), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(MUD_SHOT, types::GROUND, Physical(55), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(MUD_SHOT, types::GROUND)
}
