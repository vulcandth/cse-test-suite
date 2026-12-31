//! Exercise the actual entrant draw and the judging special. Only the
//! random bytes and presentation are supplied by the fixture.
use super::*;
use crate::Species;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Judging {
    /// The script receives 1, 2, 3, or 0 for a consolation prize.
    pub place: u8,
    /// Winner ID (1 is the player), species and score in descending order.
    pub podium: [(u8, Species, u16); 3],
}

impl Emulator {
    fn contest_draws(&mut self, label: &str, rolls: &[u8]) -> Result<()> {
        let random = self.rom.symbol("Random")?.breakpoint()?;
        let text = self.rom.symbol("PrintText")?.breakpoint()?;
        let sp = self.begin(label)?;
        let mut rolls = rolls.iter();
        for _ in 0..64 {
            let hit = self.until(&[random, text, RETURN])?;
            if hit == RETURN {
                ensure!(
                    self.gb.inspect().cpu().sp == sp,
                    "unbalanced stack in {label}"
                );
                ensure!(rolls.len() == 0, "{} unused rolls in {label}", rolls.len());
                return Ok(());
            }
            if hit == random {
                let byte = rolls
                    .next()
                    .with_context(|| format!("missing roll in {label}"))?;
                let flags = self.gb.inspect().cpu().f;
                self.reg(Register::AF, u16::from_be_bytes([*byte, flags]));
            }
            self.skip_display_call();
        }
        anyhow::bail!("{label} failed to finish")
    }

    /// Five distinct draws exclude five of the ten NPCs. Read back the
    /// contestant IDs from the flags using the same query as the judge.
    pub fn select_contestants(&mut self, rolls: &[u8]) -> Result<Vec<u8>> {
        self.contest_draws("SelectRandomBugContestContestants", rolls)?;
        let mut selected = Vec::new();
        for index in 0..10u8 {
            let cpu = self.call_with(
                "CheckBugContestContestantFlag",
                &[(Register::AF, u16::from(index) << 8)],
            )?;
            if cpu.f & 0x80 != 0 {
                selected.push(index + 2);
            }
        }
        Ok(selected)
    }

    /// Run scoring, the AI entries, ranking and the final script result.
    pub fn judge_contest(&mut self, rolls: &[u8]) -> Result<Judging> {
        self.contest_draws("BugContestJudging", rolls)?;
        let winner = |rank: &str| -> Result<_> {
            let name = format!("wBugContest{rank}Place");
            Ok((
                self.byte(&format!("{name}WinnerID"))?,
                self.species_at(&format!("{name}Mon"))?,
                self.word(&format!("{name}Score"))?,
            ))
        };
        Ok(Judging {
            place: self.byte("wScriptVar")?,
            podium: [winner("First")?, winner("Second")?, winner("Third")?],
        })
    }
}

impl<const GEN: u8> Battle<GEN> {
    /// Draw the five NPCs and run the results script through the prize.
    /// The judge scores the catch retained by the completed battle.
    pub fn contest_results(&mut self, entrants: &[u8], scores: &[u8]) -> Result<Judging> {
        ensure!(
            self.finished && self.contest_party.is_some(),
            "no completed contest"
        );
        self.emu.select_contestants(entrants)?;
        let mut result = None;
        self.emu.run_script(
            "BugContestResultsScript",
            &["BugContestResults_FinishUp"],
            70,
            |emu| {
                ensure!(result.is_none(), "repeated contest judging");
                result = Some(emu.judge_contest(scores)?);
                Ok(())
            },
        )?;
        result.context("contest judging did not run")
    }
}
