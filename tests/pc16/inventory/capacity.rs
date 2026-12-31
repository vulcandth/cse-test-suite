//! With all slots occupied, accept an addition that fits an existing
//! stack. Reject the whole request when it would need one more slot.
use super::*;

#[test]
fn item_pocket_capacity() -> Result<()> {
    let mut b = empty()?;
    let mut count = 0;
    while count <= 40 && give(&mut b, item_index(POTION), 99)? {
        count += 1;
    }
    assert_eq!(b.byte("wNumItems")?, count);
    assert_eq!(count, 40);
    Ok(())
}

fn item_slots() -> Result<u8> {
    // The separate capacity test pins CSE to 40. Exercise the boundary on
    // the smaller PC16 pocket as well, using its allocated record space.
    let rom = Rom::configured(PROFILE)?;
    let bytes = rom.symbol("wNumKeyItems")?.address - rom.symbol("wNumItems")?.address;
    Ok(((bytes - 2) / 3).try_into()?)
}

fn full<const N: usize>(field: &str, limit: u8, kind: Item, other: Item, amount: u8) -> Result<()> {
    let mut b = empty()?;
    let index = item_index(kind);
    for _ in 1..limit {
        assert!(give(&mut b, index, 99)?);
    }
    assert!(give(&mut b, index, 98)?);
    assert_eq!(b.byte(field)?, limit);
    let mut expected = b.read::<N>(field)?;
    assert_eq!(expected[N - 2..], [98, 0xff]);
    assert!(!give(&mut b, item_index(other), 1)?);
    assert_eq!(b.read::<N>(field)?, expected);
    assert_eq!(give(&mut b, index, amount)?, amount == 1);
    if amount == 1 {
        expected[N - 2] = 99;
    }
    assert_eq!(b.read::<N>(field)?, expected);
    assert!(take(&mut b, index, 99)?);
    assert!(give(&mut b, item_index(other), 1)?);
    assert_eq!(b.byte(field)?, limit);
    assert!(check(&mut b, item_index(other))?);
    Ok(())
}

fn items(n: u8) -> Result<()> {
    match item_slots()? {
        20 => full::<62>("wNumItems", 20, POTION, ANTIDOTE, n),
        40 => full::<122>("wNumItems", 40, POTION, ANTIDOTE, n),
        count => panic!("unexpected pocket length {count}"),
    }
}

#[test]
fn fill_the_last_item_stack() -> Result<()> {
    items(1)
}

#[test]
fn leave_the_last_item_stack_alone() -> Result<()> {
    items(2)
}

#[test]
fn fill_the_last_ball_stack() -> Result<()> {
    full::<26>("wNumBalls", 12, POKE_BALL, GREAT_BALL, 1)
}

#[test]
fn leave_the_last_ball_stack_alone() -> Result<()> {
    full::<26>("wNumBalls", 12, POKE_BALL, GREAT_BALL, 2)
}

gen3_only! {
    #[test]
    fn fill_the_last_berry_stack() -> Result<()> {
        full::<36>("wNumBerries", 17, BERRY, GOLD_BERRY, 1)
    }

    #[test]
    fn leave_the_last_berry_stack_alone() -> Result<()> {
        full::<36>("wNumBerries", 17, BERRY, GOLD_BERRY, 2)
    }
}

fn computer(amount: u8) -> Result<()> {
    let mut b = empty()?;
    let index = item_index(POKE_BALL);
    for _ in 1..50 {
        assert!(pc::access(&mut b, "ReceiveItem", index, 99, 0xff)?);
    }
    assert!(pc::access(&mut b, "ReceiveItem", index, 98, 0xff)?);
    let mut expected = b.read::<152>("wNumPCItems")?;
    assert_eq!(expected[0], 50);
    assert_eq!(expected[148..], [2, 3, 98, 0xff]);
    assert!(!pc::access(
        &mut b,
        "ReceiveItem",
        item_index(POTION),
        1,
        0xff
    )?);
    assert_eq!(b.read::<152>("wNumPCItems")?, expected);
    assert_eq!(
        pc::access(&mut b, "ReceiveItem", index, amount, 0xff)?,
        amount == 1
    );
    if amount == 1 {
        expected[150] = 99;
    }
    assert_eq!(b.read::<152>("wNumPCItems")?, expected);
    assert_eq!(b.read::<2>("wNumBalls")?, [0, 0xff]);
    Ok(())
}

#[test]
fn fill_the_last_pc_stack() -> Result<()> {
    computer(1)
}

#[test]
fn leave_the_last_pc_stack_alone() -> Result<()> {
    computer(2)
}
