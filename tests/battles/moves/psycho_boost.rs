use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PSYCHO_BOOST, types::PSYCHIC_TYPE, 5, Some(140), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(PSYCHO_BOOST, types::PSYCHIC_TYPE, Special(140), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(PSYCHO_BOOST, types::PSYCHIC_TYPE, Special(140), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(PSYCHO_BOOST, types::PSYCHIC_TYPE)
}
