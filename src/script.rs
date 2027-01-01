//! Run map commands with the game’s own script interpreter.
use crate::{Emulator, Result, emulator::RETURN};
use anyhow::{Context, ensure};

impl Emulator {
    // Execute the map script one command at a time. Skip the display calls
    // and let the caller supply the decision at the selected routine.
    pub(crate) fn run_map_script(
        &mut self,
        start: &str,
        destinations: &[&str],
        limit: usize,
        decision: &str,
        display: &[&str],
        mut respond: impl FnMut(&mut Self) -> Result<()>,
    ) -> Result<usize> {
        let first = self.rom.symbol(start)?;
        let end = destinations
            .iter()
            .map(|s| self.rom.symbol(s))
            .collect::<Result<Vec<_>>>()?;
        self.set("wScriptBank", first.bank.try_into()?)?;
        self.write("wScriptPos", &first.address.to_le_bytes())?;
        self.set("wScriptStackSize", 0)?;
        let mut hooks = vec![RETURN];
        let decision = self.rom.symbol(decision)?.breakpoint()?;
        hooks.push(decision);
        for label in [
            "MapTextbox",
            "Script_waitbutton",
            "Script_promptbutton",
            "Script_opentext",
            "WaitSFX",
            "PlaySFX",
        ]
        .into_iter()
        .chain(display.iter().copied())
        {
            hooks.push(self.rom.symbol(label)?.breakpoint()?);
        }
        for _ in 0..limit {
            let sp = self.begin("RunScriptCommand")?;
            for n in 0..64 {
                ensure!(n < 63, "script command did not return");
                let bp = self
                    .until(&hooks)
                    .with_context(|| format!("running {start}"))?;
                if bp == RETURN {
                    break;
                }
                if bp == decision {
                    respond(self)?;
                }
                self.skip_display_call();
            }
            ensure!(self.gb.inspect().cpu().sp == sp, "unbalanced script stack");
            let address = u16::from_le_bytes(self.read("wScriptPos")?);
            let bank = u16::from(self.byte("wScriptBank")?);
            if let Some(i) = end
                .iter()
                .position(|s| s.bank == bank && s.address == address)
            {
                return Ok(i);
            }
        }
        anyhow::bail!("{start} did not reach {destinations:?}")
    }
}
