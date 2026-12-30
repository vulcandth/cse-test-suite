use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(PECK, types::FLYING, 35, Some(35), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(PECK, types::FLYING, Physical(35), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(PECK, types::FLYING, Physical(35), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(PECK, types::FLYING)
}
