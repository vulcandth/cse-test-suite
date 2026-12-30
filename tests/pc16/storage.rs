//! Inputs to Bill's PC, shared by the buffer, database and withdrawal tests.
use super::*;
use cse_test_suite::{Item as Held, Move as Attack, Species};

pub(super) const EGG: u8 = 0xfd;
pub(super) const CARRY: u8 = 0x10;
pub(super) const ZERO: u8 = 0x80;
pub(super) const NICK: [u8; 11] = [
    0x80, 0x81, 0x82, 0x7f, 0xa4, 0xa5, 0x50, 0x00, 0x50, 0x50, 0x50,
];
pub(super) const TRAINER: [u8; 8] = [0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x50];

#[derive(Clone, Copy)]
pub(super) struct Record {
    pub species: Species,
    pub item: Held,
    pub moves: [Attack; 4],
    pub ups: [u8; 4],
    pub happiness: u8,
    pub egg: bool,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            species: species::EEVEE,
            item: item::LEFTOVERS,
            moves: [moves::POUND, moves::FLY, moves::PSYCHIC_M, moves::BEAT_UP],
            ups: [0, 1, 2, 3],
            happiness: 173,
            egg: false,
        }
    }
}

impl Record {
    pub fn prepare(self, b: &mut Emulator) -> Result<()> {
        let mon = Pokemon.id(b, self.species.id())?;
        let held = Item.id(b, item_index(self.item))?;
        b.set("wBufferMonSpecies", mon)?;
        b.set("wBufferMonAltSpecies", if self.egg { EGG } else { mon })?;
        b.set("wBufferMonItem", held)?;
        let mut ids = [0; 4];
        for (id, attack) in ids.iter_mut().zip(self.moves) {
            *id = Move.id(b, attack.id())?;
        }
        b.write("wBufferMonMoves", &ids)?;
        b.write("wBufferMonPP", &self.ups.map(|v| v << 6))?;
        b.put_word("wBufferMonID", 0x2b14)?;
        b.write("wBufferMonExp", &[1, 0xe8, 0x48])?;
        if GEN == 2 {
            b.write("wBufferMonDVs", &[0xad, 0x7c])?;
            b.write("wBufferMonCaughtData", &[0x41, 0x83])?;
        } else {
            b.write("wBufferMonIVs", &[0xad, 0x7c, 0x38, 0x12])?;
            b.write("wBufferMonPersonality", &[0x11, 1])?;
            b.write("wBufferMonCaughtData", &[0x41, 0x83, 3])?;
        }
        b.set("wBufferMonLevel", 50)?;
        b.set("wBufferMonHappiness", self.happiness)?;
        b.set("wBufferMonPokerusStatus", 0x12)?;
        b.set("wBufferMonStatus", 8)?;
        b.put_word("wBufferMonHP", 1)?;
        b.write("wBufferMonNickname", &NICK)?;
        b.write("wBufferMonOT", &TRAINER)?;
        Ok(())
    }
    pub fn check_indexes(self, b: &mut Emulator) -> Result<()> {
        let mon = b.byte("wBufferMonSpecies")?;
        assert_eq!(Pokemon.index(b, mon)?, self.species.id());
        assert_eq!(
            b.byte("wBufferMonAltSpecies")?,
            if self.egg { EGG } else { mon }
        );
        let held = b.byte("wBufferMonItem")?;
        assert_eq!(Item.index(b, held)?, item_index(self.item));
        for (id, expected) in b.read::<4>("wBufferMonMoves")?.into_iter().zip(self.moves) {
            assert_eq!(Move.index(b, id)?, expected.id());
        }
        Ok(())
    }
    pub fn check_pp(self, b: &Emulator) -> Result<()> {
        let pp = b.read::<4>("wBufferMonPP")?;
        assert_eq!(pp.map(|v| v >> 6), self.ups);
        for ((value, attack), ups) in pp.into_iter().zip(self.moves).zip(self.ups) {
            let base = match attack {
                moves::POUND => 35,
                moves::FLY => 15,
                moves::BEAT_UP | moves::SWALLOW | moves::HEAT_WAVE | moves::PSYCHIC_M => 10,
                moves::WATER_PULSE => 20,
                moves::PSYCHO_BOOST => 5,
                moves::NO_MOVE => 0,
                _ => unreachable!(),
            };
            assert_eq!(value & 63, base + base / 5 * ups, "{attack:?}");
        }
        Ok(())
    }
    pub fn decode(self) -> Result<Emulator> {
        let mut b = machine()?;
        self.prepare(&mut b)?;
        b.call("EncodeBufferMon")?;
        let cpu = b.call("DecodeBufferMon")?;
        assert_eq!(cpu.f & (ZERO | CARRY), 0);
        Ok(b)
    }
}

// The active and backup metadata each contain 15 entries of 33 bytes.
// Initialize both copies: the storage allocator consults both.
pub(super) fn empty_boxes() -> Result<Emulator> {
    let mut b = machine()?;
    b.write("sBackupNewBox1", &[0; 15 * 33])?;
    b.call("InitializeBoxes")?;
    assert_eq!(b.byte("hSRAMBank")?, 0xff);
    Ok(b)
}

pub(super) fn pair(a: u8, b: u8) -> u16 {
    u16::from_be_bytes([a, b])
}
pub(super) fn swap(b: &mut Emulator, src: u16, dst: u16) -> Result<u8> {
    let cpu = b.call_with("SwapStorageBoxSlots", &[(DE, src), (BC, dst)])?;
    assert_eq!(b.byte("hSRAMBank")?, 0xff);
    Ok(cpu.a)
}

pub(super) const LAST: u8 = if GEN == 2 { 160 } else { 157 };
pub(super) fn stored(
    b: &mut Emulator,
    record: Record,
    bank: u8,
    entry: u8,
    cell: u16,
) -> Result<()> {
    record.prepare(b)?;
    let pointer = pair(bank, entry);
    b.call_with("AddStorageMon", &[(DE, pointer)])?;
    b.call_with("SetStorageBoxPointer", &[(BC, cell), (DE, pointer)])?;
    assert_eq!(b.byte("hSRAMBank")?, 0xff);
    Ok(())
}
