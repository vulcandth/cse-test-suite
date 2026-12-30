//! Examine the actual trainer send-out path independently of BattleTurn.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Lead,
    Switch(u8),
    Replacement(u8),
    Forced(u8),
}

impl Emulator {
    /// Run DoBattle through both send-outs, or one subsequent opponent
    /// entry. Slots are one-based. Presentation calls alone are skipped.
    pub fn send_out(&mut self, entry: Entry) -> Result<()> {
        ensure!(self.byte("wBattleMode")? == 2, "trainer party required");
        let (call, slot) = match entry {
            Entry::Lead => ("DoBattle", 1),
            Entry::Switch(n) => ("EnemySwitch", n),
            Entry::Replacement(n) => ("EnemySwitch_SetMode", n),
            Entry::Forced(n) => ("ForceEnemySwitch", n),
        };
        let lead = entry == Entry::Lead;
        ensure!(
            (1..=self.byte("wOTPartyCount")?).contains(&slot),
            "missing opponent"
        );
        if !lead {
            if self.gen3 {
                self.set("wTotalBattleTurns", 1)?;
            } else {
                self.set("wBattleHasJustStarted", 0)?;
            }
            if self.byte("wLinkMode")? != 0 {
                // A peer has selected BATTLEACTION_SWITCH1 + (slot - 1).
                self.set("wBattleAction", 4 + slot - 1)?;
            }
            self.set("wEnemySwitchMonIndex", slot)?;
        }
        let stop = self.rom.symbol("BattleTurn")?.breakpoint()?;
        let mut points = vec![stop, RETURN];
        let calls = [
            "PrintText",
            "BattleTextbox",
            "StdBattleTextbox",
            "PlayMusic",
        ];
        for label in DISPLAY.iter().chain(calls.iter()) {
            points.push(self.rom.symbol(label)?.breakpoint()?);
        }
        let sp = self.begin(call)?;
        for _ in 0..500 {
            let point = self
                .until(&points)
                .with_context(|| format!("running {call}"))?;
            if point == stop || point == RETURN {
                ensure!((point == stop) == lead, "unexpected exit from {call}");
                ensure!(
                    self.gb.inspect().cpu().sp == if lead { sp - 2 } else { sp },
                    "unbalanced {call} stack"
                );
                if lead {
                    self.reg(Register::SP, sp);
                }
                ensure!(
                    self.byte("wCurOTMon")? == slot - 1,
                    "wrong slot after {call}"
                );
                return Ok(());
            }
            self.skip_display_call();
        }
        bail!("send-out did not finish")
    }
}
