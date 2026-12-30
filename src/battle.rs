//! The same scenario can run on either CSE branch. Each integration target
//! supplies the generation once in its prelude.
use crate::{
    Action, Turn,
    turn::{self, Choices},
};
use crate::{Active, Emulator, Member, Outcome, Result, Side, Stat, State, Team, setup, state};
use anyhow::ensure;

#[derive(Debug)]
pub struct BattleBuilder<const GEN: u8> {
    pub(crate) teams: [Team; 2],
    pub(crate) stages: Vec<(Side, Stat, i8)>,
    pub(crate) wild: bool,
}
impl<const GEN: u8> BattleBuilder<GEN> {
    pub fn stage(mut self, side: Side, stat: Stat, value: i8) -> Self {
        self.stages.push((side, stat, value));
        self
    }
    pub fn wild(mut self) -> Self {
        self.wild = true;
        self
    }
    pub fn start(self) -> Result<Battle<GEN>> {
        ensure!(
            !self.wild || self.teams[1].0.len() == 1,
            "wild battles need one target"
        );
        for team in &self.teams {
            team.validate()?;
        }
        let emu = setup::start(&self)?;
        let state = State::read(&emu, Outcome::InProgress, 0)?;
        Ok(Battle {
            emu,
            state,
            choices: Choices::default(),
        })
    }
}

pub struct Battle<const GEN: u8> {
    choices: Choices,
    pub(crate) emu: Emulator,
    pub(crate) state: State,
}

impl<const GEN: u8> Battle<GEN> {
    pub fn turn(&mut self, player: impl Into<Action>, opponent: impl Into<Action>) -> Result<Turn> {
        let turn = turn::execute(
            &mut self.emu,
            self.state,
            player.into(),
            opponent.into(),
            std::mem::take(&mut self.choices),
        )?;
        self.state = turn.after;
        Ok(turn)
    }
    pub fn accuracy_roll(&mut self, side: Side, byte: u8) -> &mut Self {
        self.choices.accuracy[side as usize].push_back(byte);
        self
    }
    pub fn critical_roll(&mut self, side: Side, byte: u8) -> &mut Self {
        self.choices.critical[side as usize].push_back(byte);
        self
    }
    pub fn damage_roll(&mut self, side: Side, byte: u8) -> &mut Self {
        self.choices.variation[side as usize].push_back(byte);
        self
    }
    pub fn effect_roll(&mut self, side: Side, byte: u8) -> &mut Self {
        self.choices.effects[side as usize].push_back(byte);
        self
    }
    pub fn speed_tie_roll(&mut self, byte: u8) -> &mut Self {
        self.choices.ties.push_back(byte);
        self
    }
    pub fn rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.rolls.extend(bytes);
        self
    }
    pub fn optional_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.optional.extend(bytes);
        self
    }
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> BattleBuilder<GEN> {
        BattleBuilder {
            teams: [player.into(), opponent.into()],
            stages: Vec::new(),
            wild: false,
        }
    }
    pub fn new(player: impl Into<Team>, opponent: impl Into<Team>) -> Result<Self> {
        Self::builder(player, opponent).start()
    }
    pub fn wild(player: impl Into<Team>, opponent: crate::Mon) -> Result<Self> {
        Self::builder(player, opponent).wild().start()
    }
    pub fn player(&self) -> &Active {
        &self.state.player
    }
    pub fn opponent(&self) -> &Active {
        &self.state.opponent
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn party(&self, side: Side, slot: u8) -> Result<Member> {
        state::party(&self.emu, side, slot)
    }
    pub fn experience(&self, side: Side, slot: u8) -> Result<u32> {
        let [hi, mid, lo] = self.emu.read(&self.party_label(side, slot, "Exp")?)?;
        Ok(u32::from_be_bytes([0, hi, mid, lo]))
    }
    pub fn evs(&self, side: Side, slot: u8) -> Result<[u8; 6]> {
        self.emu.read(&self.party_label(side, slot, "EVs")?)
    }
    pub fn happiness(&self, side: Side, slot: u8) -> Result<u8> {
        self.emu.byte(&self.party_label(side, slot, "Happiness")?)
    }
    fn party_label(&self, side: Side, slot: u8, field: &str) -> Result<String> {
        self.party(side, slot)?;
        Ok(format!("{}Mon{slot}{field}", side.names().2))
    }
    pub fn emulator(&self) -> &Emulator {
        &self.emu
    }
}
