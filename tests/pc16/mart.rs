//! Read the lists used by the Buy menu. The cart still resolves each
//! item and formats its price. No purchase or menu input is simulated.
use super::{BC, DE, Emulator, GEN, PROFILE, Result, Table, item_index, machine};
use cse_test_suite::{Item, Rom, item::*};

mod catalog;
mod collection;
mod sales;

fn pointer(b: &mut Emulator, bank: u16, address: u16) -> Result<()> {
    b.call_with("LoadMartPointer", &[(BC, bank << 8), (DE, address)])?;
    Ok(())
}

fn load(b: &mut Emulator, shop: u8) -> Result<()> {
    let cpu = b.call_with("GetMart", &[(DE, u16::from(shop))])?;
    pointer(b, u16::from(cpu.b), u16::from_be_bytes([cpu.d, cpu.e]))?;
    b.call("FarReadMart")?;
    Ok(())
}

fn items(b: &Emulator, n: usize) -> Result<Vec<u8>> {
    let ids = b.read::<15>("wCurMartItems")?;
    assert_eq!(usize::from(b.byte("wCurMartCount")?), n);
    assert_eq!(ids[n], 0xff);
    Ok(ids[..n].to_vec())
}

fn price(b: &Emulator, slot: usize) -> Result<u32> {
    let mut value = 0;
    for byte in b.read::<3>(&format!("wMartItem{}BCD", slot + 1))? {
        assert!(byte >> 4 <= 9 && byte & 15 <= 9, "invalid BCD {byte:#04x}");
        value = value * 100 + u32::from(byte >> 4) * 10 + u32::from(byte & 15);
    }
    Ok(value)
}

fn stock(b: &Emulator, expected: &[(Item, u32)]) -> Result<()> {
    let ids = items(b, expected.len())?;
    for (i, id) in ids.into_iter().enumerate() {
        let actual = (b.item_from_id(id)?, price(b, i)?);
        assert_eq!(actual, expected[i], "stock entry {}", i + 1);
    }
    Ok(())
}
