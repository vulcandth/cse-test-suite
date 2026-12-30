use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn raises_speed_by_one() -> Result<()> {
    bag::stat(item::X_SPEED, Speed, 1)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_SPEED, Attack, 0)
}
