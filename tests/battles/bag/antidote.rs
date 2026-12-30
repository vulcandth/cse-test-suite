use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn cures_poison() -> Result<()> {
    bag::cure(item::ANTIDOTE, Status::Poison)
}

#[test]
fn cannot_cure_burn() -> Result<()> {
    bag::wrong_status(item::ANTIDOTE, Status::Burn)
}

#[test]
fn cures_bad_poison() -> Result<()> {
    bag::cure(item::ANTIDOTE, Status::Toxic)
}
