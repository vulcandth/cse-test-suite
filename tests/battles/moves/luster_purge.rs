use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(LUSTER_PURGE, types::PSYCHIC_TYPE, 5, Some(70), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(LUSTER_PURGE, types::PSYCHIC_TYPE, Special(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(LUSTER_PURGE, types::PSYCHIC_TYPE, Special(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(LUSTER_PURGE, types::PSYCHIC_TYPE)
}
