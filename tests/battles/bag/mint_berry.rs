use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn cures_sleep() -> Result<()> {
    bag::cure(item::MINT_BERRY, Status::Sleep(3))
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::MINT_BERRY, Status::Poison)
}
