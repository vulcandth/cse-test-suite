use crate::support::prelude::*;

pub(crate) fn stock(player: Mon, supply: Item) -> Result<Battle> {
    Battle::builder(player, mon(SNORLAX, [SPLASH]))
        .bag([(supply, 1)])
        .start()
}

/// Use the item once. The player must have no more of this item.
pub(crate) fn apply(player: Mon, supply: Item) -> Result<Battle> {
    let mut b = stock(player, supply)?;
    assert_eq!(b.quantity(supply)?, 1);
    b.turn(use_item(supply), SPLASH)?;
    assert_eq!(b.quantity(supply)?, 0);
    Ok(b)
}

/// After a refusal the player can select a move in the same turn.
pub(crate) fn refused(player: Mon, supply: Item) -> Result<Battle> {
    let mut b = stock(player, supply)?;
    let t = b.expect_refusal(use_item(supply)).turn(SPLASH, SPLASH)?;
    assert_eq!(b.quantity(supply)?, 1);
    assert_eq!(t.before.player.pp(SPLASH) - t.after.player.pp(SPLASH), 1);
    Ok(b)
}

pub(crate) fn heal(supply: Item, amount: u16) -> Result<()> {
    let b = apply(mon(SNORLAX, [SPLASH]).level(100).hp(10), supply)?;
    assert_eq!(b.player().hp, 10 + amount);
    Ok(())
}

pub(crate) fn full_hp(supply: Item) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]), supply)?;
    assert_eq!(b.player().hp, b.player().max_hp);
    Ok(())
}

pub(crate) fn cure(supply: Item, status: Status) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]).status(status), supply)?;
    assert_eq!(b.player().status, Status::Healthy);
    Ok(())
}

pub(crate) fn wrong_status(supply: Item, status: Status) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]).status(status), supply)?;
    assert_eq!(b.player().status, status);
    Ok(())
}

pub(crate) fn revive(supply: Item, divisor: u16) -> Result<Battle> {
    let mut b = Battle::builder(
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH])],
        mon(MEW, [DRAGON_RAGE, SPLASH]),
    )
    .bag([(supply, 1)])
    .start()?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert!(b.party(Player, 1)?.fainted());
    b.turn(use_item(supply).on(1), SPLASH)?;
    let member = b.party(Player, 1)?;
    assert_eq!(member.hp, member.max_hp / divisor);
    assert_eq!(b.quantity(supply)?, 0);
    Ok(b)
}

pub(crate) fn conscious(supply: Item) -> Result<()> {
    let b = refused(mon(MEW, [SPLASH]).hp(1), supply)?;
    assert_eq!(b.player().hp, 1);
    Ok(())
}

/// The active member and reserve have identical moves and PP. Switch the
/// target of the item to distinguish a party update from the battle copy.
fn pp_battle(supply: Item) -> Result<Battle> {
    let member = mon(MEW, [GROWL, TACKLE, SPLASH, LEER])
        .pp(GROWL, 2)
        .pp(TACKLE, 3)
        .pp(SPLASH, 4)
        .pp(LEER, 5);
    Battle::builder([member.clone(), member], mon(SNORLAX, [SPLASH]))
        .bag([(supply, 1)])
        .start()
}

fn apply_pp(b: &mut Battle, supply: Item, selected: Option<Move>, slot: u8) -> Result<()> {
    if let Some(movement) = selected {
        b.choose_move(movement);
    }
    b.turn(use_item(supply).on(slot), SPLASH)?;
    assert_eq!(b.quantity(supply)?, 0);
    Ok(())
}

pub(crate) fn restore_pp(supply: Item, selected: Option<Move>) -> Result<Battle> {
    let mut b = pp_battle(supply)?;
    apply_pp(&mut b, supply, selected, 1)?;
    Ok(b)
}

fn inherited_data(b: &Battle) -> Result<Vec<u8>> {
    // Core stores two DV bytes. Gen3 stores four IV bytes followed
    // by two personality bytes, including the nature and form.
    if crate::GEN == 2 {
        Ok(b.emulator().read::<2>("wBattleMonDVs")?.to_vec())
    } else {
        Ok(b.emulator().read::<6>("wBattleMonIVs")?.to_vec())
    }
}

pub(crate) fn pp_target(
    supply: Item,
    selected: Option<Move>,
    slot: u8,
    restored: u8,
) -> Result<()> {
    let mut b = pp_battle(supply)?;
    let before = inherited_data(&b)?;
    apply_pp(&mut b, supply, selected, slot)?;
    assert_eq!(b.party(Player, slot)?.pp(TACKLE), restored);
    assert_eq!(b.party(Player, 3 - slot)?.pp(TACKLE), 3);
    if slot == 2 {
        assert_eq!(b.player().pp(TACKLE), 3);
    }
    assert_eq!(inherited_data(&b)?, before);
    Ok(())
}
pub(crate) fn stat(supply: Item, stat: Stat, expected: i8) -> Result<()> {
    let b = apply(mon(MEW, [SPLASH]), supply)?;
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}
