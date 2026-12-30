use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(AURORA_BEAM, types::ICE, 20, Some(65), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(AURORA_BEAM, types::ICE, Special(65), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(AURORA_BEAM, types::ICE, Special(65), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(AURORA_BEAM, types::ICE)
}
