//! The game owns both the 16-bit database in SRAM and its short-lived
//! ID tables. Decode on a fresh machine so reading a box cannot mutate
//! the current party, ID tables, scratch space or random stream.
use crate::{Emulator, Member, Side};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::debug::{Region, Register};

const BOXES: u8 = 15;
const SLOTS: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxedMon {
    pub member: Member,
    pub pokerus: u8,
    /// Two bytes on Core (padded with zero) and three on Gen3.
    pub caught_data: [u8; 3],
    pub nickname: [u8; 11],
}

impl std::ops::Deref for BoxedMon {
    type Target = Member;
    fn deref(&self) -> &Member {
        &self.member
    }
}

pub(crate) fn initialize(emu: &mut Emulator, number: u8, count: u16) -> Result<()> {
    ensure!(
        (1..=BOXES).contains(&number),
        "box number must be 1 through 15"
    );
    ensure!(
        count <= u16::from(BOXES) * u16::from(SLOTS),
        "storage exceeds 300 slots"
    );
    if emu.rom.crystal.is_some() {
        ensure!(
            number == 1 && count == 0,
            "original Crystal uses a different box format"
        );
        emu.set("sBoxCount", 0)?;
        emu.set("sBoxSpecies", 0xff)?;
        return Ok(());
    }
    emu.set("hSRAMBank", 0xff)?;
    emu.write("sBackupNewBox1", &[0; 15 * 33])?;
    emu.call("InitializeBoxes")?;
    emu.set("wCurBox", number - 1)?;
    if count == 0 {
        return Ok(());
    }
    // Select an existing party member as the source for the occupied slots.
    emu.call_with("GetStorageBoxMon", &[(Register::BC, 1)])?;
    let per_bank = if emu.gen3 { 157 } else { 160 };
    for i in 0..count {
        let pointer = ((1 + i / per_bank) << 8) | (1 + i % per_bank);
        let cell = ((1 + i / u16::from(SLOTS)) << 8) | (1 + i % u16::from(SLOTS));
        emu.call_with("AddStorageMon", &[(Register::DE, pointer)])?;
        emu.call_with(
            "SetStorageBoxPointer",
            &[(Register::BC, cell), (Register::DE, pointer)],
        )?;
    }
    emu.call("FlushStorageSystem")?;
    Ok(())
}

pub(crate) fn read(emu: &Emulator, number: u8, slot: u8) -> Result<Option<BoxedMon>> {
    ensure!(
        emu.rom.crystal.is_none(),
        "original Crystal uses a different box format"
    );
    ensure!(
        (1..=BOXES).contains(&number),
        "box number must be 1 through 15"
    );
    ensure!((1..=SLOTS).contains(&slot), "box slot must be 1 through 20");
    let mut copy = Emulator::new(if emu.gen3 { "gen3" } else { "core" }, Side::Player)?;
    for bank in 1..=3 {
        let region = Region::CartridgeRam(bank);
        let memory = emu.gb.inspect();
        let ram = memory.region(region).context("missing PC storage")?;
        copy.gb.edit().write_region(region, 0, ram)?;
    }
    copy.set("hSRAMBank", 0xff)?;
    // Rebuild the allocation bitmap from both sets of box pointers.
    copy.call("FlushStorageSystem")?;
    let cell = u16::from_be_bytes([number, slot]);
    let flags = copy
        .call_with("GetStorageBoxMon", &[(Register::BC, cell)])?
        .f;
    ensure!(flags & 0x10 == 0, "box checksum failure at {number}/{slot}");
    if flags & 0x80 != 0 {
        return Ok(None);
    }
    let mut caught = copy.read::<3>("wBufferMonCaughtData")?;
    if !copy.gen3 {
        caught[2] = 0;
    }
    Ok(Some(BoxedMon {
        member: Member::read(&copy, "wBufferMon")?,
        pokerus: copy.byte("wBufferMonPokerusStatus")?,
        caught_data: caught,
        nickname: copy.read("wBufferMonNickname")?,
    }))
}

impl Emulator {
    /// Leave a chosen number of destinations for a catch. Original
    /// Crystal can only deposit to the current box. Its gate reads the
    /// count there. CSE can use all fifteen boxes.
    pub fn free_box_slots(&mut self, remaining: u16) -> Result<()> {
        if self.rom.crystal.is_some() {
            ensure!(
                remaining <= u16::from(SLOTS),
                "only one active box in Crystal"
            );
            let n = SLOTS - remaining as u8;
            let mut species = vec![self.byte("wPartyMon1Species")?; usize::from(n)];
            species.push(0xff);
            self.set("sBoxCount", n)?;
            return self.write("sBoxSpecies", &species);
        }
        let count = (u16::from(BOXES) * u16::from(SLOTS))
            .checked_sub(remaining)
            .context("more than 300 free slots")?;
        initialize(self, 1, count)
    }
}
