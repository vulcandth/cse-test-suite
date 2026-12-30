use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SKY_ATTACK, types::FLYING, 5, Some(140), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SKY_ATTACK, types::FLYING, Physical(140), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SKY_ATTACK, types::FLYING, Physical(140), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SKY_ATTACK, types::FLYING)
}
