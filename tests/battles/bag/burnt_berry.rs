use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn cures_freeze() -> Result<()> {
    bag::cure(item::BURNT_BERRY, Status::Freeze)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::BURNT_BERRY, Status::Poison)
}
