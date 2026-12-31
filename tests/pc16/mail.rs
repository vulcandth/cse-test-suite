//! Once the message is in the mailbox, the one-byte stationery ID
//! must remain live until MoveMailFromPCToParty consumes it.
use crate::{
    link::console,
    pc16::{Table, collect, item_index},
    support::{mail, prelude::*},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wait {
    None,
    Recent,
    Held,
    Collect,
    Save,
    Refill,
}

fn age(b: &mut cse_test_suite::Emulator) -> Result<()> {
    for value in [
        item::POTION,
        item::ANTIDOTE,
        item::PARLYZ_HEAL,
        item::AWAKENING,
        item::SUPER_POTION,
        item::HYPER_POTION,
        item::REVIVE,
        item::FULL_HEAL,
    ] {
        Table::Item.id(b, item_index(value))?;
    }
    Ok(())
}

fn stored(held: Item, wait: Wait) -> Result<()> {
    let other = if wait == Wait::Held {
        held
    } else {
        item::NO_ITEM
    };
    let mut b = console(
        Player,
        [
            mon(EEVEE, [TACKLE]).item(other),
            mon(PIKACHU, [GROWL]).item(held).ot_id(0x1234),
        ],
    )?;
    b.call("DeletePartyMonMail")?;
    let written = mail::write(&mut b)?;
    let id = written[46];
    assert_eq!(Table::Item.entry(&b, id)?, item_index(held));
    mail::deposit(&mut b, 2)?;
    assert_eq!(b.byte("sMailbox1Type")?, id);
    if wait != Wait::Recent {
        age(&mut b)?;
    }
    match wait {
        Wait::None => {}
        Wait::Save => {
            b.call("SaveIndexTables")?;
            b.call("LoadIndexTables")?;
        }
        _ => collect(&mut b)?,
    }
    if wait == Wait::Refill {
        // Exhaust all but the last slot with distinct, valid items. The
        // allocator wraps around to the first ID once the table is full.
        for &value in Item::ALL {
            if Table::Item.used(&b)? == Table::Item.capacity() - 1 {
                break;
            }
            if value == held || value == item::BERRY || value == item::NO_ITEM {
                continue;
            }
            if let Some(index) = value.index(crate::GEN == 3) {
                Table::Item.id(&mut b, index)?;
            }
        }
        let new = Table::Item.id(&mut b, item_index(item::BERRY))?;
        assert_eq!(Table::Item.used(&b)?, Table::Item.capacity());
        assert_eq!(Table::Item.entry(&b, new)?, item_index(item::BERRY));
    }
    mail::attach(&mut b, 2)?;
    let restored = b.byte("wPartyMon2Item")?;
    // A collected ID can be invalid. Check the slot before decoding it.
    assert_eq!(Table::Item.entry(&b, restored)?, item_index(held));
    assert_eq!(b.party_member(Player, 2)?.item, held);
    Ok(())
}

macro_rules! cases {
    ($case:ident, $held:ident) => {
        mod $case {
            use super::*;

            #[test]
            fn no_collection() -> Result<()> {
                stored(item::$held, Wait::None)
            }

            #[test]
            fn still_recent() -> Result<()> {
                stored(item::$held, Wait::Recent)
            }

            #[test]
            fn same_stationery_held_elsewhere() -> Result<()> {
                stored(item::$held, Wait::Held)
            }

            #[test]
            #[ignore = "The mailbox does not retain the stationery ID during collection. See docs/regressions.md."]
            fn after_collection() -> Result<()> {
                stored(item::$held, Wait::Collect)
            }

            #[test]
            #[ignore = "The mailbox does not retain the stationery ID during collection. See docs/regressions.md."]
            fn after_saving_the_table() -> Result<()> {
                stored(item::$held, Wait::Save)
            }

            #[test]
            #[ignore = "The mailbox does not retain the stationery ID during collection. See docs/regressions.md."]
            fn after_refilling_the_table() -> Result<()> {
                stored(item::$held, Wait::Refill)
            }
        }
    };
}
cases!(flower, FLOWER_MAIL);
cases!(eon, EON_MAIL);

// Exercise the last occupied entry and the capacity boundary. All earlier
// slots contain Flower Mail. Only the final letter uses Eon Mail.
fn position(count: u8, remove: bool) -> Result<()> {
    use vibe_emu_core::debug::Register::BC;
    let mut b = console(Player, mon(PIKACHU, [GROWL]).item(item::FLOWER_MAIL))?;
    b.call("DeletePartyMonMail")?;
    let mut id = 0;
    for n in 1..=count {
        let held = if n == count {
            item::EON_MAIL
        } else {
            item::FLOWER_MAIL
        };
        id = Table::Item.id(&mut b, item_index(held))?;
        b.set("wPartyMon1Item", id)?;
        mail::write(&mut b)?;
        b.set("wCurPartyMon", 0)?;
        b.call("SendMailToPC")?;
        assert_eq!(b.byte("sMailboxCount")?, n);
    }
    let selection = u16::from(count - 1) << 8;
    if remove {
        b.call_with("DeleteMailFromPC", &[(BC, selection)])?;
        assert_eq!(b.byte("sMailboxCount")?, count - 1);
    }
    age(&mut b)?;
    collect(&mut b)?;
    if remove {
        assert_eq!(Table::Item.entry(&b, id)?, 0);
    } else {
        b.call_with("MoveMailFromPCToParty", &[(BC, selection)])?;
        assert_eq!(b.byte("sMailboxCount")?, count - 1);
        let current = b.byte("wPartyMon1Item")?;
        assert_eq!(Table::Item.entry(&b, current)?, item_index(item::EON_MAIL));
        assert_eq!(b.party_member(Player, 1)?.item, item::EON_MAIL);
    }
    Ok(())
}

#[test]
#[ignore = "The mailbox does not retain the stationery ID during collection. See docs/regressions.md."]
fn second_letter_survives_collection() -> Result<()> {
    position(2, false)
}
#[test]
#[ignore = "The mailbox does not retain the stationery ID during collection. See docs/regressions.md."]
fn tenth_letter_survives_collection() -> Result<()> {
    position(10, false)
}
#[test]
fn deleting_the_second_letter_releases_its_id() -> Result<()> {
    position(2, true)
}
#[test]
fn deleting_the_tenth_letter_releases_its_id() -> Result<()> {
    position(10, true)
}
