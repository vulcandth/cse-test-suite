use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn raises_sp_attack_by_one() -> Result<()> {
    bag::stat(item::X_SPECIAL, SpAttack, 1)
}

#[test]
fn attack_does_not_change() -> Result<()> {
    bag::stat(item::X_SPECIAL, Attack, 0)
}
