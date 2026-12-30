use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SHADOW_PUNCH, types::GHOST, 20, Some(60), None)
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SHADOW_PUNCH, types::GHOST, Physical(60), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SHADOW_PUNCH, types::GHOST, Physical(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SHADOW_PUNCH, types::GHOST)
}
