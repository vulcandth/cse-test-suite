use crate::support::attacks::{Physical, check_critical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(CROSS_CHOP, types::FIGHTING, 5, Some(100), Some(80))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CROSS_CHOP, types::FIGHTING, Physical(100), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CROSS_CHOP, types::FIGHTING, Physical(100), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CROSS_CHOP, types::FIGHTING)
}

both_sides!(
    critical_hit_on_roll_zero,
    check_critical(CROSS_CHOP, 0, true)
);
both_sides!(
    ordinary_hit_on_roll_255,
    check_critical(CROSS_CHOP, 255, false)
);
