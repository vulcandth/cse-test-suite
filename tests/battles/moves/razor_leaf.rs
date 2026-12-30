use crate::support::attacks::{Special, check_critical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(RAZOR_LEAF, types::GRASS, 25, Some(55), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(RAZOR_LEAF, types::GRASS, Special(55), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(RAZOR_LEAF, types::GRASS, Special(55), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(RAZOR_LEAF, types::GRASS)
}

both_sides!(
    critical_hit_on_roll_zero,
    check_critical(RAZOR_LEAF, 0, true)
);
both_sides!(
    ordinary_hit_on_roll_255,
    check_critical(RAZOR_LEAF, 255, false)
);
