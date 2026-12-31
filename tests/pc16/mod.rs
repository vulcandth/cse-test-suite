//! PC16 translates permanent 16-bit indexes to temporary one-byte IDs.
//! Use the public entry points of the game in both directions. The battle
//! harness normally reads tables directly and cannot serve as this oracle.
use crate::{GEN, PROFILE};
use cse_test_suite::{Emulator, Result, Side::Player};
use cse_test_suite::{item, moves, species};
use vibe_emu_core::debug::Register::{AF, BC, DE, HL};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    Pokemon,
    Move,
    Item,
}
use Table::{Item, Move, Pokemon};

fn item_index(item: cse_test_suite::Item) -> u16 {
    item.index(GEN == 3).unwrap()
}

fn machine() -> Result<Emulator> {
    let mut gb = Emulator::new(PROFILE, Player)?;
    gb.set("hSRAMBank", 0xff)?;
    Ok(gb)
}
impl Table {
    fn label(self, field: &str) -> String {
        format!("w{self:?}IndexTable{field}")
    }
    fn capacity(self) -> u8 {
        if self == Move { 230 } else { 100 }
    }
    fn recent(self) -> u8 {
        if self == Move { 16 } else { 8 }
    }
    fn locks(self) -> u8 {
        if self == Move { 18 } else { 30 }
    }
    fn used(self, b: &Emulator) -> Result<u8> {
        b.byte(&self.label("UsedSlots"))
    }
    fn id(self, b: &mut Emulator, index: u16) -> Result<u8> {
        let cpu = b.call_with(&format!("Get{self:?}IDFromIndex"), &[(HL, index)])?;
        Ok(cpu.a)
    }
    fn index(self, b: &mut Emulator, id: u8) -> Result<u16> {
        let cpu = b.call_with(
            &format!("Get{self:?}IndexFromID"),
            &[(AF, u16::from(id) << 8)],
        )?;
        Ok(u16::from_be_bytes([cpu.h, cpu.l]))
    }
    // A free slot is visible in RAM. Passing a freed ID to the reader
    // has no defined result, so inspect the slot directly after collection.
    fn entry(self, b: &Emulator, id: u8) -> Result<u16> {
        assert!((1..=self.capacity()).contains(&id));
        let label = self.label("Entries");
        let i = usize::from(id - 1) * 2;
        let bytes = match self {
            Move => b.read::<460>(&label)?[i..i + 2].try_into().unwrap(),
            Pokemon | Item => b.read::<200>(&label)?[i..i + 2].try_into().unwrap(),
        };
        Ok(u16::from_le_bytes(bytes))
    }
    fn lock(self, b: &mut Emulator, slot: u8, id: u8) -> Result<()> {
        let cpu = b.call_with(
            &format!("Lock{self:?}ID"),
            &[(AF, u16::from(id) << 8), (HL, u16::from(slot))],
        )?;
        assert_eq!(cpu.a, id);
        Ok(())
    }
    fn locked(self, b: &mut Emulator, slot: u8) -> Result<u8> {
        let cpu = b.call_with(
            &format!("GetLocked{self:?}ID"),
            &[(AF, u16::from(slot) << 8)],
        )?;
        Ok(cpu.a)
    }
    fn allocate(self, b: &mut Emulator, start: u16, count: u8) -> Result<Vec<u8>> {
        (start..start + u16::from(count))
            .map(|value| self.id(b, value))
            .collect()
    }
}

fn collect(b: &mut Emulator) -> Result<()> {
    b.call("ForceGarbageCollection")?;
    Ok(())
}

mod box_rules;
mod breeding;
mod buffer;
mod capacity;
mod collection;
mod conversion;
mod database;
mod deposits;
mod encounter;
mod hall_of_fame;
mod inventory;
mod link;
mod machines;
mod mail;
mod mart;
mod release;
mod rewards;
mod roots;
mod save;
mod scripts;
mod stones;
mod storage;
mod tower;
mod trade;
mod whirlpool;
mod withdrawal;

mod contest;
