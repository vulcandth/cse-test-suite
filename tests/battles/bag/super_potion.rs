use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_50_hp() -> Result<()> {
    bag::heal(item::SUPER_POTION, 50)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::SUPER_POTION)
}
