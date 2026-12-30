use crate::support::attacks::{Physical, check_power, protected};
use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(BOUNCE, types::FLYING, 5, Some(85), Some(85))
}

#[test]
#[ignore = "Gen3 Bounce hits on the charging turn"]
fn damage_at_the_highest_roll() -> Result<()> {
    check_power(BOUNCE, types::FLYING, Physical(85), 15)
}

#[test]
#[ignore = "Gen3 Bounce hits on the charging turn"]
fn damage_at_the_lowest_roll() -> Result<()> {
    check_power(BOUNCE, types::FLYING, Physical(85), 0)
}

#[test]
#[ignore = "Gen3 Bounce hits on the charging turn"]
fn protect_prevents_damage() -> Result<()> {
    protected(BOUNCE, types::FLYING)
}
