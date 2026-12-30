use crate::support::attacks::{Special, check_critical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(CRABHAMMER, types::WATER, 10, Some(90), Some(85))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(CRABHAMMER, types::WATER, Special(90), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(CRABHAMMER, types::WATER, Special(90), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(CRABHAMMER, types::WATER)
}

both_sides!(
    critical_hit_on_roll_zero,
    check_critical(CRABHAMMER, 0, true)
);
both_sides!(
    ordinary_hit_on_roll_255,
    check_critical(CRABHAMMER, 255, false)
);
