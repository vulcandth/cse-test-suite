//! Day Care step checks and the Egg offer outside the building.
use crate::{Emulator, Result, emulator::RETURN};
use anyhow::ensure;
use vibe_emu_core::debug::Register;

impl Emulator {
    /// Advance one Day Care step that is due to check for an Egg. Replace
    /// only the final eligibility draw. Core also rolls a new wait time.
    pub fn day_care_roll(&mut self, roll: u8) -> Result<()> {
        let (decision, draw) = if self.gen3 {
            ensure!(roll < 100, "Gen3 Egg roll must be below 100");
            ("DayCareStep.got_odds", "RandomRange")
        } else {
            ("DayCareStep.okay", "Random")
        };
        let decision = self.rom.symbol(decision)?.breakpoint()?;
        let draw = self.rom.symbol(draw)?.breakpoint()?;
        let sp = self.begin("DayCareStep")?;
        ensure!(
            self.until(&[decision, RETURN])? == decision,
            "no Day Care check on this step"
        );
        ensure!(self.until(&[draw, RETURN])? == draw, "missing Egg roll");
        if self.gen3 {
            ensure!(
                self.gb.inspect().cpu().a == 100,
                "unexpected Egg roll range"
            );
        }
        let address = self.resume_caller()?;
        let mut next = [0];
        self.gb.inspect().read(address, &mut next);
        ensure!(next == [0xb8], "expected cp b after the Egg roll");
        self.reg(Register::AF, u16::from(roll) << 8);
        self.until(&[RETURN])?;
        ensure!(
            self.gb.inspect().cpu().sp == sp,
            "unbalanced Day Care stack"
        );
        Ok(())
    }

    /// Answer the offer on Route 34. Run the script through the Egg flag
    /// update or its full-party exit. Stop before the man walks away.
    pub fn day_care_offer(&mut self, accept: bool) -> Result<()> {
        // Face right to reach the labelled branch before the walk.
        self.set("wPlayerDirection", 0x0c)?;
        self.set("hLastTalked", 0)?;
        let mut asked = false;
        self.run_map_script(
            "DayCareManScript_Outside",
            &[
                "DayCareManScript_Outside.end_fail",
                "DayCareManScript_Outside.walk_around_player",
            ],
            10,
            "YesNoBox",
            &["Script_closetext", "PrintText", "DelayFrames"],
            |b| {
                ensure!(!asked, "repeated Egg prompt");
                asked = true;
                b.reg(Register::AF, if accept { 0 } else { 0x10 });
                Ok(())
            },
        )?;
        ensure!(asked, "missing Egg prompt");
        Ok(())
    }
}
