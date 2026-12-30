use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SPIKE_CANNON, types::NORMAL, 15, Some(20), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SPIKE_CANNON, types::NORMAL, Physical(20), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SPIKE_CANNON, types::NORMAL, Physical(20), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SPIKE_CANNON, types::NORMAL)
}
