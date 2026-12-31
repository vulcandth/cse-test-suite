//! Only real item indexes. The game collects during FarReadMart itself.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum First {
    New,
    Old,
    Protected,
}

fn read(shop: u8, free: u8, first: First) -> Result<Emulator> {
    let entries = catalog::entries(shop);
    let t = Table::Item;
    let mut b = machine()?;
    if first != First::New {
        // Look up the first listing well before the others. Looking it up
        // again in the shop will find an existing ID rather than allocate one.
        let old = t.id(&mut b, item_index(entries[0].0))?;
        if first == First::Protected {
            b.set("wCurItem", old)?;
        }
    }
    for &item in Item::ALL {
        if t.used(&b)? == t.capacity() - free {
            break;
        }
        if item != NO_ITEM
            && !entries.iter().any(|&(listed, _)| listed == item)
            && let Some(index) = item.index(GEN == 3)
        {
            t.id(&mut b, index)?;
        }
    }
    assert_eq!(t.used(&b)?, t.capacity() - free);
    load(&mut b, shop)?;
    Ok(b)
}

fn ten(shop: u8, free: u8, first: First) -> Result<()> {
    let entries = catalog::entries(shop);
    let b = read(shop, free, first)?;
    let ids = items(&b, entries.len())?;
    if first == First::New {
        // A discarded ID is invalid input to the game's lookup routine.
        assert_eq!(Table::Item.entry(&b, ids[0])?, item_index(POKE_BALL));
    }
    stock(&b, entries)
}

macro_rules! large {
    ($name:ident, $shop:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn room_for_all_ten() -> Result<()> {
                ten($shop, 10, First::New)
            }

            gen3_regression! {
                "Item collection loses an active shop listing. See docs/regressions.md.",
                #[test]
                fn collect_on_the_tenth_entry() -> Result<()> {
                    ten($shop, 9, First::New)
                }
            }

            #[test]
            fn collect_on_the_ninth_entry() -> Result<()> {
                ten($shop, 8, First::New)
            }

            #[test]
            fn reuse_the_first_id_without_collection() -> Result<()> {
                ten($shop, 9, First::Old)
            }

            gen3_regression! {
                "Item collection loses an active shop listing. See docs/regressions.md.",
                #[test]
                fn reuse_the_first_id_then_collect_on_the_tenth_entry() -> Result<()> {
                    ten($shop, 8, First::Old)
                }
            }

            #[test]
            fn current_item_keeps_the_first_id() -> Result<()> {
                ten($shop, 8, First::Protected)
            }
        }
    };
}

large!(violet, 2);
large!(ecruteak, 14);
large!(celadon, 24);

fn small(shop: u8, first: First) -> Result<()> {
    let b = read(shop, 0, first)?;
    stock(&b, catalog::entries(shop))
}

macro_rules! full {
    ($name:ident, $shop:literal) => {
        mod $name {
            use super::*;

            #[test]
            fn allocate_the_first_id() -> Result<()> {
                small($shop, First::New)
            }

            gen3_regression! {
                "Item collection loses an active shop listing. See docs/regressions.md.",
                #[test]
                fn reuse_the_first_id() -> Result<()> {
                    small($shop, First::Old)
                }
            }

            #[test]
            fn keep_the_first_id_in_use() -> Result<()> {
                small($shop, First::Protected)
            }
        }
    };
}

full!(cherrygrove, 0);
full!(cherrygrove_dex, 1);
full!(default_mart, 255);
