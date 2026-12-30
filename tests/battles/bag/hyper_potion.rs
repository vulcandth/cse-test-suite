use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_200_hp() -> Result<()> {
    bag::heal(item::HYPER_POTION, 200)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::HYPER_POTION)
}
