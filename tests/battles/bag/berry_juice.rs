use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_20_hp() -> Result<()> {
    bag::heal(item::BERRY_JUICE, 20)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::BERRY_JUICE)
}
