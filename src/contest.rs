//! Bug-Catching Contest. Keep the officer's party separate from the
//! single active competitor and the one retained catch.
use crate::{
    Battle, BattleBuilder, Emulator, Member, Mon, Result, Team, WildKind, emulator::RETURN,
};
use anyhow::{Context, ensure};
use vibe_emu_core::debug::Register;

mod judging;
pub use judging::Judging;

#[derive(Debug, Clone)]
pub(crate) struct Contest {
    pub balls: u8,
    pub previous: Option<Mon>,
    with_officer: usize,
}
impl Default for Contest {
    fn default() -> Self {
        Self {
            balls: 20,
            previous: None,
            with_officer: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContestResult {
    Party,
    Boxed,
    NoCatch,
}

impl<const GEN: u8> BattleBuilder<GEN> {
    /// Start or resume a contest encounter with this many Park Balls.
    pub fn contest(mut self, balls: u8) -> Self {
        self.contest.balls = balls;
        self.wild_kind(WildKind::Contest)
    }
    pub fn previous_entry(mut self, member: Mon) -> Self {
        self.contest.previous = Some(member);
        self
    }
    /// Add reserves before the officer takes them out of the active party.
    pub fn leave_with_officer(mut self, reserves: impl Into<Team>) -> Self {
        let members = reserves.into().0;
        self.contest.with_officer += members.len();
        self.teams[0].0.extend(members);
        self
    }
    pub(crate) fn validate_contest(&self) -> Result<()> {
        if self.kind == WildKind::Contest {
            ensure!(
                self.teams[0].0.len() == 1 + self.contest.with_officer,
                "a contest requires one player member"
            );
            ensure!(
                (1..=20).contains(&self.contest.balls),
                "a contest requires 1 to 20 Park Balls"
            );
            if let Some(m) = &self.contest.previous {
                Team::from(m.clone())
                    .validate()
                    .context("invalid previous entry")?;
            }
        } else {
            ensure!(
                self.contest.previous.is_none() && self.contest.with_officer == 0,
                "the officer and previous entry require a contest"
            );
        }
        Ok(())
    }
}
impl<const GEN: u8> Battle<GEN> {
    pub fn park_balls(&self) -> Result<u8> {
        self.emu.byte("wParkBallsRemaining")
    }
    pub fn contest_entry(&self) -> Result<Option<Member>> {
        if self.emu.byte("wContestMonSpecies")? == 0 {
            Ok(None)
        } else {
            Member::read(&self.emu, "wContestMon").map(Some)
        }
    }
    pub fn keep_entry(&mut self) -> &mut Self {
        self.choices.contest_choice.push_back(false);
        self
    }
    pub fn replace_entry(&mut self) -> &mut Self {
        self.choices.contest_choice.push_back(true);
        self
    }
    /// Run the party handoff from the end of the results script. Skip the
    /// rankings and prizes and decline the nickname prompt.
    pub fn claim_entry(&mut self) -> Result<ContestResult> {
        ensure!(self.finished, "finish the encounter first");
        let count = self.contest_party.take().context("no pending contest")?;
        let b = &mut self.emu;
        if count > 1 {
            b.call("ContestReturnMons")?;
        }
        ensure!(
            b.byte("wPartyCount")? as usize == count,
            "officer returned the wrong party size"
        );
        let nickname = b.rom.symbol("GiveANickname_YesNo")?.breakpoint()?;
        let sp = b.begin("CheckPartyFullAfterContest")?;
        if b.until(&[nickname, RETURN])? == nickname {
            b.reg(Register::AF, 0x10); // carry means No
            b.skip_display_call();
            ensure!(
                b.until(&[nickname, RETURN])? == RETURN,
                "repeated nickname prompt"
            );
        }
        ensure!(b.gb.inspect().cpu().sp == sp, "unbalanced contest handoff");
        Ok(match b.byte("wScriptVar")? {
            0 => ContestResult::Party,
            1 => ContestResult::Boxed,
            2 => ContestResult::NoCatch,
            v => anyhow::bail!("unexpected contest result {v}"),
        })
    }
}

impl Emulator {
    /// Follow the gate's party-count check and its VAR_BOXSPACE branch.
    /// Stop before the officer asks for a decision.
    pub fn contest_gate(&mut self, route: u8) -> Result<bool> {
        let (start, enter, full) = match route {
            35 => (
                "Route35NationalParkGate_LeaveTheRestBehind",
                "Route35NationalParkGate_LessThanFullParty",
                "Route35NationalParkGate_NoRoomInBox",
            ),
            36 => (
                "Route36OfficerScriptContest.LeaveMonsWithOfficer",
                "Route36OfficerScriptContest.ContinueLeavingMons",
                "Route36OfficerScriptContest.BoxFull",
            ),
            _ => anyhow::bail!("unknown contest gate"),
        };
        let outcome = self.run_script(start, &[enter, full], 4, |_| {
            anyhow::bail!("unexpected judge at gate")
        })?;
        Ok(outcome == 0)
    }

    fn run_script(
        &mut self,
        start: &str,
        destinations: &[&str],
        limit: usize,
        mut judge_contest: impl FnMut(&mut Self) -> Result<()>,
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
        let judge = self.rom.symbol("BugContestJudging")?.breakpoint()?;
        hooks.push(judge);
        for label in [
            "MapTextbox",
            "Script_waitbutton",
            "Script_promptbutton",
            "Script_opentext",
            "WaitSFX",
            "PlaySFX",
        ] {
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
                if bp == judge {
                    judge_contest(self)?;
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

impl<const GEN: u8> Battle<GEN> {
    /// Supply only the judge's placing (1 to 3, or 4 for a consolation
    /// prize). Execute the actual reward commands before the handoff.
    pub fn contest_prize(&mut self, place: u8) -> Result<()> {
        ensure!(
            self.finished && self.contest_party.is_some(),
            "no completed contest"
        );
        ensure!((1..=4).contains(&place), "invalid contest placing");
        self.emu.run_script(
            "BugContestResultsScript",
            &["BugContestResults_FinishUp"],
            70,
            |emu| emu.set("wScriptVar", place),
        )?;
        Ok(())
    }
}
