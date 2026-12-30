use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn cures_paralysis() -> Result<()> {
    bag::cure(item::PRZCUREBERRY, Status::Paralysis)
}

#[test]
fn cannot_cure_poison() -> Result<()> {
    bag::wrong_status(item::PRZCUREBERRY, Status::Poison)
}
