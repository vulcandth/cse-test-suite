use super::*;

fn pocket(kind: Item) -> &'static str {
    match kind {
        POKE_BALL | MASTER_BALL | GREAT_BALL => "wNumBalls",
        BERRY | GOLD_BERRY | RED_APRICORN => BERRIES,
        BICYCLE | OLD_ROD | RAINBOW_WING => "wNumKeyItems",
        _ => "wNumItems",
    }
}

fn stacks(b: &Emulator, kind: Item, counts: &[u8]) -> Result<()> {
    let index = item_index(kind);
    let field = pocket(kind);
    let mut raw = vec![counts.len() as u8];
    for &n in counts {
        if field == "wNumItems" {
            raw.push((index >> 8) as u8);
        }
        raw.extend_from_slice(&[index as u8, n]);
    }
    raw.push(0xff);
    assert_eq!(&b.read::<8>(field)?[..raw.len()], raw);
    Ok(())
}

fn overflow(kind: Item, add: u8) -> Result<()> {
    let mut b = empty()?;
    let index = item_index(kind);
    assert!(give(&mut b, index, 98)?);
    assert!(give(&mut b, index, add)?);
    if add == 1 {
        stacks(&b, kind, &[99])
    } else {
        stacks(&b, kind, &[99, add - 1])?;
        assert!(take(&mut b, index, 99)?);
        stacks(&b, kind, &[add - 1])
    }
}

fn selected(kind: Item, second: bool) -> Result<()> {
    let mut b = empty()?;
    let index = item_index(kind);
    assert!(give(&mut b, index, 99)?);
    assert!(give(&mut b, index, 3)?);
    b.set("wCurItemQuantity", u8::from(second))?;
    b.set("wItemQuantityChange", 2)?;
    let bag = Rom::configured(PROFILE)?.symbol("wNumItems")?.address;
    assert_ne!(b.call_with("TossItem", &[(HL, bag)])?.f & 0x10, 0);
    stacks(&b, kind, if second { &[99, 1] } else { &[97, 3] })?;
    // Refill the earlier stack before opening another.
    assert!(give(&mut b, index, 5)?);
    stacks(&b, kind, &[99, 6])
}

macro_rules! stacks {
    ($($name:ident: $kind:ident);+ $(;)?) => {$(
        mod $name {
            use super::*;

            #[test]
            fn exactly_ninety_nine() -> Result<()> {
                overflow($kind, 1)
            }

            #[test]
            fn one_over_the_limit() -> Result<()> {
                overflow($kind, 2)
            }

            #[test]
            fn receive_a_full_stack() -> Result<()> {
                overflow($kind, 99)
            }

            #[test]
            fn take_from_the_first_stack() -> Result<()> {
                selected($kind, false)
            }

            #[test]
            fn take_from_the_second_stack() -> Result<()> {
                selected($kind, true)
            }
        }
    )+};
}

stacks! {
    potion: POTION;
    full_restore: FULL_RESTORE;
    poke_ball: POKE_BALL;
    master_ball: MASTER_BALL;
    berry: BERRY;
    red_apricorn: RED_APRICORN;
}

fn remove(items: [Item; 3], position: usize) -> Result<()> {
    let mut b = empty()?;
    for kind in items {
        assert!(give(&mut b, item_index(kind), 1)?);
    }
    assert!(take(&mut b, item_index(items[position]), 1)?);
    let field = pocket(items[0]);
    let mut expected = vec![2];
    for (i, kind) in items.into_iter().enumerate() {
        let index = item_index(kind);
        assert_eq!(check(&mut b, index)?, i != position);
        if i != position {
            if field == "wNumItems" {
                expected.push((index >> 8) as u8);
            }
            expected.push(index as u8);
            if field != "wNumKeyItems" {
                expected.push(1);
            }
        }
    }
    expected.push(0xff);
    assert_eq!(&b.read::<8>(field)?[..expected.len()], expected);
    Ok(())
}

macro_rules! remove_from {
    ($name:ident, $items:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn first() -> Result<()> {
                remove($items, 0)
            }

            #[test]
            fn middle() -> Result<()> {
                remove($items, 1)
            }

            #[test]
            fn last() -> Result<()> {
                remove($items, 2)
            }
        }
    };
}

remove_from!(items, [POTION, ANTIDOTE, FULL_RESTORE]);
remove_from!(balls, [MASTER_BALL, POKE_BALL, GREAT_BALL]);
remove_from!(keys, [BICYCLE, OLD_ROD, RAINBOW_WING]);
remove_from!(berries, [RED_APRICORN, BERRY, GOLD_BERRY]);
