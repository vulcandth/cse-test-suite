//! Run the Colosseum exit, including the per-opponent and total record,
//! then reload the party that was saved at reception.
use super::{LinkBattle, Register};
use crate::emulator::RETURN;
use crate::{Emulator, Outcome, Result, Side};
use anyhow::{Context, ensure};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkScore {
    pub wins: u16,
    pub losses: u16,
    pub draws: u16,
}

fn read(b: &Emulator, prefix: &str) -> Result<LinkScore> {
    Ok(LinkScore {
        wins: b.word(&format!("{prefix}Wins"))?,
        losses: b.word(&format!("{prefix}Losses"))?,
        draws: b.word(&format!("{prefix}Draws"))?,
    })
}

impl LinkBattle {
    pub fn score(&self, console: Side) -> Result<LinkScore> {
        read(self.emulator(console), "sLinkBattle")
    }
    pub fn record(&self, console: Side) -> Result<(u16, LinkScore)> {
        let b = self.emulator(console);
        Ok((
            b.word("sLinkBattleRecord1ID")?,
            read(b, "sLinkBattleRecord1")?,
        ))
    }
    pub fn finish(&mut self) -> Result<()> {
        ensure!(!self.finished, "link battle already finished");
        ensure!(
            self.states.iter().all(|s| s.outcome != Outcome::InProgress),
            "link battle still in progress"
        );
        for b in &mut self.club.units {
            let mut ends = vec![RETURN];
            for label in [
                "_ShowLinkBattleParticipants",
                "ReadAndPrintLinkBattleRecord",
                "DelayFrames",
                "WaitPressAorB_BlinkCursor",
                "ClearTilemap",
                "WaitSFX",
                "PlaceString",
            ] {
                ends.push(b.rom.symbol(label)?.breakpoint()?);
            }
            let delay = b.rom.symbol("DelayFrames")?.breakpoint()?;
            let sp = b.begin("ExitBattle")?;
            for n in 0..256 {
                ensure!(n < 255, "link exit did not return");
                let p = b.until(&ends).context("exiting link battle")?;
                if p == RETURN {
                    break;
                }
                if p == delay {
                    // Shorten long pauses to a frame. ExitBattle opens
                    // SRAM just after the last of these VBlanks.
                    let bc = u16::from_be_bytes([b.gb.inspect().cpu().b, 1]);
                    b.reg(Register::BC, bc);
                    b.gb.step();
                    continue;
                }
                b.skip_display_call();
            }
            ensure!(b.gb.inspect().cpu().sp == sp, "unbalanced link exit");
            b.call("LoadPokemonData")?;
        }
        self.finished = true;
        Ok(())
    }
}
