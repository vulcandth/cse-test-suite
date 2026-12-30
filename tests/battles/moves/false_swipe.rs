use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(FALSE_SWIPE, types::NORMAL, 40, Some(40), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(FALSE_SWIPE, types::NORMAL, Physical(40), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(FALSE_SWIPE, types::NORMAL, Physical(40), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(FALSE_SWIPE, types::NORMAL)
}
