//! In Gen3 each battle position remembers its own last consumed item.
use super::*;

fn used(b: &Battle, side: Side) -> Result<Item> {
    let label = if side == Player {
        "wPlayerUsedItem"
    } else {
        "wEnemyUsedItem"
    };
    match b.emulator().byte(label)? {
        0 => Ok(NO_ITEM),
        id => b.emulator().item_from_id(id),
    }
}

fn both_consumed(side: Side) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, RECYCLE]).hp(65).item(BERRY);
    let foe = mon(EEVEE, [SPLASH, RECYCLE]).hp(65).item(GOLD_BERRY);
    let mut b = battle(side, user, foe)?;
    play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(used(&b, side)?, BERRY);
    assert_eq!(used(&b, side.other())?, GOLD_BERRY);
    recycle(&mut b, side)?;
    held(&b, side, BERRY)?;
    assert_eq!(used(&b, side)?, NO_ITEM);
    assert_eq!(used(&b, side.other())?, GOLD_BERRY);
    recycle(&mut b, side.other())?;
    held(&b, side.other(), GOLD_BERRY)?;
    assert_eq!(used(&b, side.other())?, NO_ITEM);
    Ok(())
}
both_sides!(each_side_recovers_its_own_berry, both_consumed());

fn another_holder(side: Side, second: Item, expected: Item) -> Result<()> {
    let lead = mon(EEVEE, [SPLASH, RECYCLE]).hp(65).item(BERRY);
    let next = mon(EEVEE, [SPLASH, RECYCLE]).hp(65).item(second);
    let mut b = battle(side, [lead, next], mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, SPLASH, SPLASH)?;
    play(&mut b, side, switch(2), SPLASH)?;
    if second == EVERSTONE {
        recycle(&mut b, side)?;
        held(&b, side, EVERSTONE)?;
    }
    assert_eq!(used(&b, side)?, expected);
    play(&mut b, side, switch(1), SPLASH)?;
    recycle(&mut b, side)?;
    held(&b, side, expected)?;
    assert_eq!(used(&b, side)?, NO_ITEM);
    play(&mut b, side, switch(2), SPLASH)?;
    recycle(&mut b, side)?;
    held(
        &b,
        side,
        if second == EVERSTONE {
            EVERSTONE
        } else {
            NO_ITEM
        },
    )?;
    assert_eq!(b.party(side, 1)?.item, expected);
    Ok(())
}
both_sides!(
    last_consumption_replaces_the_first,
    another_holder(GOLD_BERRY, GOLD_BERRY)
);
both_sides!(
    a_full_slot_keeps_the_item_available,
    another_holder(EVERSTONE, BERRY)
);
both_sides!(
    one_consumption_cannot_restore_two_items,
    another_holder(NO_ITEM, BERRY)
);

fn pp(side: Side, start: u8) -> Result<()> {
    let user = mon(MEW, [TACKLE, RECYCLE])
        .pp(TACKLE, start)
        .item(item::MYSTERYBERRY);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, TACKLE, SPLASH)?;
    let ate = start == 1;
    assert_eq!(
        used(&b, side)?,
        if ate { item::MYSTERYBERRY } else { NO_ITEM }
    );
    let t = recycle(&mut b, side)?;
    held(&b, side, item::MYSTERYBERRY)?;
    assert_eq!(t.after.active(side).pp(TACKLE), if ate { 5 } else { 1 });
    assert_eq!(used(&b, side)?, NO_ITEM);
    Ok(())
}
both_sides!(mysteryberry_returns_after_restoring_pp, pp(1));
both_sides!(one_remaining_pp_keeps_the_original_berry, pp(2));

fn cure(side: Side, attack: Move) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, RECYCLE]).item(item::PSNCUREBERRY);
    let mut b = battle(side, user, mon(MEW, [POISONPOWDER, SPLASH]))?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.after.active(side).status, Status::Healthy);
    let expected = if attack == POISONPOWDER {
        item::PSNCUREBERRY
    } else {
        NO_ITEM
    };
    assert_eq!(used(&b, side)?, expected);
    recycle(&mut b, side)?;
    held(&b, side, item::PSNCUREBERRY)?;
    assert_eq!(used(&b, side)?, NO_ITEM);
    Ok(())
}
both_sides!(reclaim_a_poison_cure, cure(POISONPOWDER));
both_sides!(a_healthy_holder_has_no_consumption, cure(SPLASH));

fn catch(size: usize, movement: Move, expected: Item) -> Result<()> {
    let mut b = Battle::builder(
        vec![mon(MEW, [SPLASH]); size],
        mon(EEVEE, [SPLASH, RECYCLE]).hp(65).item(BERRY),
    )
    .wild()
    .bag([(item::MASTER_BALL, 1), (BERRY, 3)])
    .start()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(used(&b, Opponent)?, BERRY);
    let t = b.turn(SPLASH, movement)?;
    assert_eq!(t.after.opponent.item, expected);
    let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    b.finish()?;
    let caught = if size == 6 {
        b.boxed(1, 1)?.expect("boxed Eevee").member
    } else {
        b.party(Player, 6)?
    };
    assert_eq!(caught.species, EEVEE);
    assert_eq!(caught.item, expected);
    assert_eq!(b.quantity(BERRY)?, 3);
    Ok(())
}

#[test]
fn wild_recovery_reaches_the_party() -> Result<()> {
    catch(5, RECYCLE, BERRY)
}
#[test]
fn a_consumed_berry_stays_used_in_the_party() -> Result<()> {
    catch(5, SPLASH, NO_ITEM)
}
#[test]
fn wild_recovery_reaches_the_box() -> Result<()> {
    catch(6, RECYCLE, BERRY)
}
#[test]
fn a_consumed_berry_stays_used_in_the_box() -> Result<()> {
    catch(6, SPLASH, NO_ITEM)
}
