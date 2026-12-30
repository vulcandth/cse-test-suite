use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn cures_burn() -> Result<()> {
    bag::cure(item::ICE_BERRY, Status::Burn)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::ICE_BERRY, Status::Poison)
}
