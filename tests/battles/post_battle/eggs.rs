use super::*;

fn reserve(as_egg: bool) -> Mon {
    if as_egg {
        egg(TOGEPI, [GROWL])
    } else {
        mon(TOGEPI, [GROWL])
    }
}

fn revive(item: Item, as_egg: bool) -> Result<()> {
    let mut b = Battle::builder([lead(), reserve(as_egg).hp(0)], target())
        .bag([(item, 1)])
        .start()?;
    let action = use_item(item).on(2);
    if as_egg {
        b.expect_refusal(action).turn(SPLASH, SPLASH)?;
    } else {
        b.turn(action, SPLASH)?;
    }
    let p = b.party(Player, 2)?;
    assert_eq!(p.is_egg, as_egg);
    assert_eq!(p.can_battle(), !as_egg);
    assert_eq!(b.quantity(item)?, u16::from(as_egg));
    Ok(())
}
fn replace(as_egg: bool, slot: u8) -> Result<()> {
    let mut b = Battle::new(
        [lead().hp(1), reserve(as_egg), mon(EEVEE, [GROWL])],
        mon(MEW, [QUICK_ATTACK]),
    )?;
    b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(b.player().slot, slot);
    Ok(())
}
fn lose(as_egg: bool, expected: Outcome) -> Result<()> {
    let mut b = Battle::new([lead().hp(1), reserve(as_egg)], mon(MEW, [QUICK_ATTACK]))?;
    let t = b.turn(SPLASH, QUICK_ATTACK)?;
    assert_eq!(t.after.outcome, expected);
    Ok(())
}
#[test]
fn an_egg_cannot_switch_in() -> Result<()> {
    let b = Battle::new([lead(), reserve(true)], target())?;
    let e = b.check_action(Player, switch(2)).unwrap_err();
    assert!(e.to_string().contains("egg"));
    Ok(())
}
#[test]
fn a_hatched_member_can_switch_in() -> Result<()> {
    let mut b = Battle::new([lead(), reserve(false)], target())?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn replacement_skips_the_egg() -> Result<()> {
    replace(true, 3)
}

#[test]
fn replacement_uses_the_hatched_member() -> Result<()> {
    replace(false, 2)
}

#[test]
fn an_egg_cannot_prevent_defeat() -> Result<()> {
    lose(true, Outcome::Lost)
}

#[test]
fn a_hatched_member_prevents_defeat() -> Result<()> {
    lose(false, Outcome::InProgress)
}

#[test]
fn revive_cannot_heal_an_egg() -> Result<()> {
    revive(item::REVIVE, true)
}

#[test]
fn revive_can_heal_a_fainted_member() -> Result<()> {
    revive(item::REVIVE, false)
}

#[test]
fn max_revive_cannot_heal_an_egg() -> Result<()> {
    revive(item::MAX_REVIVE, true)
}

#[test]
fn max_revive_can_heal_a_fainted_member() -> Result<()> {
    revive(item::MAX_REVIVE, false)
}

#[test]
fn revival_herb_cannot_heal_an_egg() -> Result<()> {
    revive(item::REVIVAL_HERB, true)
}

#[test]
fn revival_herb_can_heal_a_fainted_member() -> Result<()> {
    revive(item::REVIVAL_HERB, false)
}
