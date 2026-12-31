//! Scripts pass 16-bit indexes, while a Bag or PC operation takes an ID.
//! Verify the saved bytes independently of CheckItem.
use super::{
    Emulator, GEN, HL, PROFILE, Result, Table, collect, item_index, machine,
    scripts::{command, with_byte},
};
use cse_test_suite::{Item, Rom, item::*};

mod capacity;
mod pc;
mod stacks;
mod teaching;

fn empty() -> Result<Emulator> {
    let mut b = machine()?;
    for pocket in ["wNumItems", "wNumBalls", "wNumKeyItems", "wNumPCItems"] {
        b.write(pocket, &[0, 0xff])?;
    }
    if GEN == 3 {
        b.write("wNumBerries", &[0, 0xff])?;
    }
    // Give the first real item a temporary ID unrelated to its bag index.
    Table::Item.allocate(&mut b, 0x1100, 33)?;
    Ok(b)
}

fn give(b: &mut Emulator, index: u16, n: u8) -> Result<bool> {
    Ok(with_byte(b, "Script_giveitem", index, n)? == 1)
}

fn check(b: &mut Emulator, index: u16) -> Result<bool> {
    Ok(command(b, "Script_checkitem", &index.to_le_bytes())? == 1)
}

fn take(b: &mut Emulator, index: u16, n: u8) -> Result<bool> {
    Ok(with_byte(b, "Script_takeitem", index, n)? == 1)
}

fn recycle(b: &mut Emulator, id: u8) -> Result<()> {
    let t = Table::Item;
    b.set("wCurItem", 0)?;
    b.set("wScriptVar", 0)?;
    b.set("wNamedObjectIndex", 0)?;
    t.allocate(b, 0x1300, t.recent())?;
    collect(b)?;
    assert_eq!(t.entry(b, id)?, 0);
    // Fill every free slot with a different index, including this one.
    t.allocate(b, 0x1400, t.capacity() - t.used(b)?)?;
    assert!(t.entry(b, id)? >= 0x1400);
    Ok(())
}

fn literal(kind: Item, pocket: &str, via_var: bool) -> Result<()> {
    let mut b = empty()?;
    let index = item_index(kind);
    assert!(!check(&mut b, index)?);
    let id = b.byte("wCurItem")?;
    assert_eq!(Table::Item.entry(&b, id)?, index);
    assert_ne!(id, index as u8);
    let operand = if via_var {
        b.set("wScriptVar", id)?;
        0xffff
    } else {
        index
    };
    let is_key = pocket == "wNumKeyItems";
    let quantity = if is_key { 1 } else { 4 };
    assert!(give(&mut b, operand, quantity)?);
    assert_eq!(b.byte("wCurItem")?, id);
    let [hi, lo] = index.to_be_bytes();
    let record = match pocket {
        "wNumItems" => vec![1, hi, lo, quantity, 0xff],
        "wNumKeyItems" => vec![1, lo, 0xff],
        _ => vec![1, lo, quantity, 0xff],
    };
    assert_eq!(&b.read::<5>(pocket)?[..record.len()], record.as_slice());
    recycle(&mut b, id)?;
    assert!(check(&mut b, index)?);
    assert_eq!(b.item_from_id(b.byte("wCurItem")?)?, kind);
    if !is_key {
        assert!(!take(&mut b, index, quantity + 1)?);
        assert_eq!(&b.read::<5>(pocket)?[..record.len()], record.as_slice());
    }
    assert!(take(&mut b, index, quantity)?);
    assert_eq!(b.read::<2>(pocket)?, [0, 0xff]);
    assert!(!check(&mut b, index)?);
    assert!(!take(&mut b, index, 1)?);
    Ok(())
}

macro_rules! pockets {
    ($($name:ident: $item:ident, $field:expr);+ $(;)?) => {$(
        mod $name {
            use super::*;

            #[test]
            fn literal_index() -> Result<()> {
                literal($item, $field, false)
            }

            #[test]
            fn item_from_mem() -> Result<()> {
                literal($item, $field, true)
            }
        }
    )+};
}

const BERRIES: &str = if GEN == 2 { "wNumItems" } else { "wNumBerries" };

pockets! {
    potion: POTION, "wNumItems";
    full_restore: FULL_RESTORE, "wNumItems";
    sacred_ash: SACRED_ASH, "wNumItems";
    bicycle: BICYCLE, "wNumKeyItems";
    coin_case: COIN_CASE, "wNumKeyItems";
    old_rod: OLD_ROD, "wNumKeyItems";
    blue_card: BLUE_CARD, "wNumKeyItems";
    rainbow_wing: RAINBOW_WING, "wNumKeyItems";
    master_ball: MASTER_BALL, "wNumBalls";
    poke_ball: POKE_BALL, "wNumBalls";
    friend_ball: FRIEND_BALL, "wNumBalls";
    park_ball: PARK_BALL, "wNumBalls";
    red_apricorn: RED_APRICORN, BERRIES;
    mysteryberry: MYSTERYBERRY, BERRIES;
    berry: BERRY, BERRIES;
    gold_berry: GOLD_BERRY, BERRIES;
}

gen3_only! {
    pockets! {
        net_ball: NET_BALL, "wNumBalls";
        dive_ball: DIVE_BALL, "wNumBalls";
        premier_ball: PREMIER_BALL, "wNumBalls";
        luxury_ball: LUXURY_BALL, "wNumBalls";
    }
}
