use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn raises_defense_by_one() -> Result<()> {
    bag::stat(item::X_DEFEND, Defense, 1)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_DEFEND, Attack, 0)
}
