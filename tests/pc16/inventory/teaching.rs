use super::*;

fn machine_slot(number: u8, quantity: u8) -> Result<()> {
    let mut b = empty()?;
    let index = (if GEN == 2 { 0x300 } else { 0x400 }) + u16::from(number - 1);
    let i = usize::from(number - 1);
    let mut slots = b.read::<58>("wTMsHMs")?;
    assert!(!check(&mut b, index)?);
    assert!(give(&mut b, index, quantity)?);
    slots[i] = quantity;
    assert_eq!(b.read::<58>("wTMsHMs")?, slots);
    let id = b.byte("wCurItem")?;
    recycle(&mut b, id)?;
    assert!(check(&mut b, index)?);
    assert_eq!(Table::Item.entry(&b, b.byte("wCurItem")?)?, index);
    if quantity == 99 {
        assert!(!give(&mut b, index, 1)?);
    }
    assert!(!take(&mut b, index, quantity + 1)?);
    assert_eq!(b.read::<58>("wTMsHMs")?, slots);
    b.set("wTMHMPocketScrollPosition", 1)?;
    if quantity > 1 {
        assert!(take(&mut b, index, quantity - 1)?);
        assert_eq!(b.byte("wTMHMPocketScrollPosition")?, 1);
    }
    assert!(take(&mut b, index, 1)?);
    slots[i] = 0;
    assert_eq!(b.byte("wTMHMPocketScrollPosition")?, 0);
    assert_eq!(b.read::<58>("wTMsHMs")?, slots);
    assert!(!check(&mut b, index)?);
    Ok(())
}

macro_rules! cases {
    ($($name:ident: $n:literal, $q:literal);+ $(;)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            machine_slot($n,$q)
        }
    )+};
}

cases! {
    tm01: 1,99;
    tm02: 2,2;
    tm10: 10,99;
    tm25: 25,1;
    tm49: 49,2;
    tm50: 50,99;
    hm01: 51,1;
    hm06: 56,1;
    hm07: 57,1;
}

gen3_only! {
    cases! { hm08:58,1; }
}
