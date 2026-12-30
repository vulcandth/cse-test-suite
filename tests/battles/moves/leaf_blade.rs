use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
#[ignore = "Gen3 Leaf Blade has 90 power instead of 70"]
fn move_data() -> Result<()> {
    attributes(LEAF_BLADE, types::GRASS, 15, Some(70), Some(100))
}

#[test]
#[ignore = "Gen3 Leaf Blade has 90 power instead of 70"]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(LEAF_BLADE, types::GRASS, Special(70), 15)
}

#[test]
#[ignore = "Gen3 Leaf Blade has 90 power instead of 70"]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(LEAF_BLADE, types::GRASS, Special(70), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(LEAF_BLADE, types::GRASS)
}
