use crate::support::attacks::{Special, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(HYDRO_CANNON, types::WATER, 5, Some(150), Some(90))
}

#[test]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(HYDRO_CANNON, types::WATER, Special(150), 15)
}

#[test]
#[ignore = "Gen3 uses 217/255 at the minimum damage roll"]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(HYDRO_CANNON, types::WATER, Special(150), 0)
}

#[test]
fn protect_prevents_damage() -> Result<()> {
    protected(HYDRO_CANNON, types::WATER)
}
