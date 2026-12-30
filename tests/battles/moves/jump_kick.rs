use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(JUMP_KICK, types::FIGHTING, 25, Some(70), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(JUMP_KICK, types::FIGHTING, Physical(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(JUMP_KICK, types::FIGHTING, Physical(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(JUMP_KICK, types::FIGHTING)
}
