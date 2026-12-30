use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MEGA_PUNCH, types::NORMAL, 20, Some(80), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(MEGA_PUNCH, types::NORMAL, Physical(80), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(MEGA_PUNCH, types::NORMAL, Physical(80), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(MEGA_PUNCH, types::NORMAL)
}
