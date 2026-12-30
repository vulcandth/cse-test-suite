use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HI_JUMP_KICK, types::FIGHTING, 20, Some(85), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(HI_JUMP_KICK, types::FIGHTING, Physical(85), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(HI_JUMP_KICK, types::FIGHTING, Physical(85), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(HI_JUMP_KICK, types::FIGHTING)
}
