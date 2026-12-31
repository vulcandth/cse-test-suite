//! Run the game's overworld encounter check with a scripted byte per Random call.
use crate::{Emulator, RandomCheck, Species, emulator::RETURN};
use anyhow::{Context, Result, ensure};
use vibe_emu_core::debug::Register;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encounter {
    /// Species and level if this step started a battle.
    pub target: Option<(Species, u8)>,
    /// Threshold at the final encounter check. Some maps have no check.
    pub rate: Option<u8>,
    pub rolls: Vec<RandomCheck>,
}

impl Emulator {
    /// Set the map and time, then call LoadWildMonData before this check.
    /// Each byte supplies both random sources. RandomRange uses hRandomAdd.
    pub fn try_wild_encounter(&mut self, rolls: &[u8]) -> Result<Encounter> {
        let mut bytes = rolls.iter().copied();
        let random = self.rom.symbol("Random")?.breakpoint()?;
        let sp = self.begin("TryWildEncounter")?;
        let mut used = Vec::new();
        let mut rate = None;
        while self.until(&[random, RETURN])? == random {
            let cpu = self.gb.inspect().cpu();
            let bank = u16::from(self.byte("hROMBank")?);
            let caller = self
                .rom
                .nearest(bank, self.return_address().saturating_sub(1));
            if caller == "TryWildEncounter.EncounterRate" {
                rate = Some(cpu.b);
            }
            let roll = bytes
                .next()
                .with_context(|| format!("missing encounter roll at {caller} after {used:?}"))?;
            used.push(RandomCheck {
                caller: caller.into(),
                roll,
            });
            self.set("hRandomAdd", roll)?;
            self.set("hRandomSub", roll)?;
            self.reg(Register::AF, u16::from_be_bytes([roll, cpu.f]));
            self.skip_display_call();
        }
        let cpu = self.gb.inspect().cpu();
        ensure!(cpu.sp == sp, "unbalanced encounter stack");
        ensure!(
            bytes.next().is_none(),
            "unused encounter roll after {used:?}"
        );
        let target = if cpu.f & 0x80 != 0 {
            Some((
                self.species_at("wTempWildMonSpecies")?,
                self.byte("wCurPartyLevel")?,
            ))
        } else {
            ensure!(
                self.byte("wTempWildMonSpecies")? == 0,
                "stale species after a failed encounter"
            );
            None
        };
        Ok(Encounter {
            target,
            rate,
            rolls: used,
        })
    }
}
