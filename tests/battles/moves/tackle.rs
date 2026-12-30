use crate::support::attacks::{Physical, check_critical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;
use crate::support::sides::both_sides;

#[test]
fn move_data() -> Result<()> {
    attributes(TACKLE, types::NORMAL, 35, Some(35), Some(95))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(TACKLE, types::NORMAL, Physical(35), 15)
}

#[test]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(TACKLE, types::NORMAL, Physical(35), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(TACKLE, types::NORMAL)
}

both_sides!(critical_hit_on_roll_zero, check_critical(TACKLE, 0, true));
both_sides!(ordinary_hit_on_roll_255, check_critical(TACKLE, 255, false));
