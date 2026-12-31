//! The PC stores both index bytes, even for items that use one in the Bag.
use super::*;

pub(super) fn access(
    b: &mut Emulator,
    routine: &str,
    index: u16,
    quantity: u8,
    slot: u8,
) -> Result<bool> {
    let id = Table::Item.id(b, index)?;
    b.set("wCurItem", id)?;
    b.set("wItemQuantityChange", quantity)?;
    b.set("wCurItemQuantity", slot)?;
    let pc = Rom::configured(PROFILE)?.symbol("wNumPCItems")?.address;
    Ok(b.call_with(routine, &[(HL, pc)])?.f & 0x10 != 0)
}

fn has(b: &mut Emulator, index: u16) -> Result<bool> {
    access(b, "CheckItem", index, 1, 0xff)
}

fn put(b: &mut Emulator, index: u16, n: u8) -> Result<()> {
    assert!(access(b, "ReceiveItem", index, n, 0xff)?);
    Ok(())
}

fn entries(b: &Emulator, slots: &[(u16, u8)]) -> Result<()> {
    let mut expected = vec![slots.len() as u8];
    for &(index, n) in slots {
        expected.extend_from_slice(&index.to_be_bytes());
        expected.push(n);
    }
    expected.push(0xff);
    assert_eq!(&b.read::<152>("wNumPCItems")?[..expected.len()], expected);
    Ok(())
}

fn pair(first: u16, second: u16, reverse: bool, select: bool) -> Result<()> {
    assert_ne!(first, second);
    assert_eq!(first as u8, second as u8);
    let (a, b) = if reverse {
        (second, first)
    } else {
        (first, second)
    };
    let mut game = empty()?;
    put(&mut game, a, 2)?;
    assert!(has(&mut game, a)?);
    assert!(!has(&mut game, b)?);
    put(&mut game, b, 5)?;
    let id = game.byte("wCurItem")?;
    put(&mut game, a, 1)?;
    entries(&game, &[(a, 3), (b, 5)])?;
    recycle(&mut game, id)?;
    assert!(has(&mut game, b)?);
    // Select the other entry, or request a search from the start.
    let slot = if select { 0 } else { 0xff };
    assert!(access(&mut game, "TossItem", b, 5, slot)?);
    entries(&game, &[(a, 3)])?;
    assert!(!has(&mut game, b)?);
    assert!(has(&mut game, a)?);
    assert!(access(&mut game, "TossItem", a, 3, 0)?);
    entries(&game, &[])
}

macro_rules! collision {
    ($name:ident, $first:expr, $second:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn search_across_pages() -> Result<()> {
                pair($first, $second, false, false)
            }

            #[test]
            fn search_in_reverse_order() -> Result<()> {
                pair($first, $second, true, false)
            }

            #[test]
            fn selected_slot_has_the_same_low_byte() -> Result<()> {
                pair($first, $second, false, true)
            }

            #[test]
            fn selected_slot_on_the_other_page() -> Result<()> {
                pair($first, $second, true, true)
            }
        }
    };
}

const TM01: u16 = if GEN == 2 { 0x300 } else { 0x400 };
collision!(potion_and_tm14, item_index(POTION), TM01 + 13);
collision!(great_ball_and_tm03, item_index(GREAT_BALL), TM01 + 2);
collision!(master_ball_and_tm01, item_index(MASTER_BALL), TM01);
collision!(
    awakening_and_ball,
    item_index(AWAKENING),
    item_index(if GEN == 2 { FAST_BALL } else { NEST_BALL })
);
collision!(
    full_restore_and_ball,
    item_index(FULL_RESTORE),
    item_index(if GEN == 2 { MOON_BALL } else { TIMER_BALL })
);
gen3_only! {
    collision!(apricorn_and_tm01, item_index(RED_APRICORN), TM01);
    collision!(berry_and_tm16, item_index(BERRY), TM01 + 15);
    collision!(potion_and_miracleberry, item_index(POTION), item_index(MIRACLEBERRY));
}

#[test]
fn deleting_the_first_entry_preserves_the_next_two_pages() -> Result<()> {
    let mut b = empty()?;
    let first = item_index(POKE_BALL);
    let second = item_index(ANTIDOTE);
    let third = TM01 + 3;
    put(&mut b, first, 1)?;
    put(&mut b, second, 4)?;
    put(&mut b, third, 2)?;
    assert!(access(&mut b, "TossItem", first, 1, 0)?);
    entries(&b, &[(second, 4), (third, 2)])
}

#[test]
fn the_bag_and_pc_keep_separate_quantities() -> Result<()> {
    let mut b = empty()?;
    let index = item_index(POKE_BALL);
    put(&mut b, index, 30)?;
    assert!(!check(&mut b, index)?);
    assert!(give(&mut b, index, 12)?);
    assert!(access(&mut b, "TossItem", index, 5, 0)?);
    entries(&b, &[(index, 25)])?;
    assert_eq!(b.read::<4>("wNumBalls")?, [1, index as u8, 12, 0xff]);
    assert!(take(&mut b, index, 12)?);
    entries(&b, &[(index, 25)])
}
