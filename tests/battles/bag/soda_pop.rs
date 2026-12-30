use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_60_hp() -> Result<()> {
    bag::heal(item::SODA_POP, 60)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::SODA_POP)
}
