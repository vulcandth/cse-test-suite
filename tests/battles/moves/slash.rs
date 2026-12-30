use crate::support::attacks::{Physical, check_critical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(SLASH, types::NORMAL, 20, Some(70), Some(100))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(SLASH, types::NORMAL, Physical(70), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(SLASH, types::NORMAL, Physical(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(SLASH, types::NORMAL)
}

both_sides!(critical_hit_on_roll_zero, check_critical(SLASH, 0, true));
both_sides!(ordinary_hit_on_roll_255, check_critical(SLASH, 255, false));
