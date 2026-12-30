use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MACH_PUNCH, types::FIGHTING, 30, Some(40), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(MACH_PUNCH, types::FIGHTING, Physical(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(MACH_PUNCH, types::FIGHTING, Physical(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(MACH_PUNCH, types::FIGHTING)
}
