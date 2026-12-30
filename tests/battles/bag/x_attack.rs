use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn raises_attack_by_one() -> Result<()> {
    bag::stat(item::X_ATTACK, Attack, 1)
}

#[test]
fn sp_attack_does_not_change() -> Result<()> {
    bag::stat(item::X_ATTACK, SpAttack, 0)
}
