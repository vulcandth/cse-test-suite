use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_80_hp() -> Result<()> {
    bag::heal(item::LEMONADE, 80)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::LEMONADE)
}
