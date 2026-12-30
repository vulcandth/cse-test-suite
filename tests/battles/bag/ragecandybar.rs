use crate::support::bag;
use crate::support::prelude::*;

#[test]
fn restores_20_hp() -> Result<()> {
    bag::heal(item::RAGECANDYBAR, 20)
}

#[test]
fn stays_in_the_bag_at_full_hp() -> Result<()> {
    bag::full_hp(item::RAGECANDYBAR)
}

#[test]
fn friendship_stays_the_same() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(10).happiness(70), item::RAGECANDYBAR)?;
    assert_eq!(b.happiness(Player, 1)?, 70);
    Ok(())
}

#[test]
fn stops_at_maximum_hp() -> Result<()> {
    let b = bag::apply(mon(MEW, [SPLASH]).hp(174), item::RAGECANDYBAR)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}
