use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(MEGA_KICK, types::NORMAL, 5, Some(120), Some(75))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(MEGA_KICK, types::NORMAL, Physical(120), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(MEGA_KICK, types::NORMAL, Physical(120), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(MEGA_KICK, types::NORMAL)
}
