//! Follow the game's stationery selection and stop before drawing the
//! chosen design. Portrait Mail uses wCurPartySpecies for the portrait.
use crate::{Emulator, Result, emulator::RETURN};
use anyhow::{Context, ensure};
use vibe_emu_core::debug::Register;

const DESIGNS: &[&str] = &[
    "LoadFlowerMailGFX",
    "LoadSurfMailGFX",
    "LoadLiteBlueMailGFX",
    "LoadPortraitMailGFX",
    "LoadLovelyMailGFX",
    "LoadEonMailGFX",
    "LoadMorphMailGFX",
    "LoadBlueSkyMailGFX",
    "LoadMusicMailGFX",
    "LoadMirageMailGFX",
];

impl Emulator {
    /// Return the selected drawing routine for a party member's letter.
    pub fn mail_design(&mut self, slot: u8) -> Result<&'static str> {
        ensure!(
            (1..=self.byte("wPartyCount")?).contains(&slot),
            "invalid mail slot"
        );
        let ptr = self.rom.symbol(&format!("sPartyMon{slot}Mail"))?.address;
        let mut stops = DESIGNS
            .iter()
            .map(|s| self.rom.symbol(s)?.breakpoint())
            .collect::<Result<Vec<_>>>()?;
        stops.push(RETURN);
        let sp = self.begin("ReadAnyMail.LoadGFX")?;
        self.reg(Register::DE, ptr);
        let hit = self.until(&stops)?;
        ensure!(
            hit != RETURN && self.gb.inspect().cpu().sp == sp - 4,
            "no mail design selected"
        );
        self.reg(Register::SP, sp);
        let index = stops
            .iter()
            .position(|&x| x == hit)
            .context("unknown mail design")?;
        Ok(DESIGNS[index])
    }
}
