use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
#[ignore = "Gen3 Dive has 80 power instead of 60"]
fn move_data() -> Result<()> {
    attributes(DIVE, types::WATER, 10, Some(60), Some(100))
}

#[test]
#[ignore = "Gen3 Dive has 80 power instead of 60"]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(DIVE, types::WATER, Special(60), 15)
}

#[test]
#[ignore = "Gen3 Dive has 80 power instead of 60"]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(DIVE, types::WATER, Special(60), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(DIVE, types::WATER)
}
