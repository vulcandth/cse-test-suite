//! The same scenario can run on either CSE branch. Each integration target
//! supplies the generation once in its prelude.
use crate::{
    Action, Turn,
    turn::{self, Choices},
};
use crate::{Active, Emulator, Member, Outcome, Result, Side, Stat, State, Team, setup, state};
use anyhow::ensure;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum BattleStyle {
    #[default]
    Set,
    Switch,
}

/// World clock period used by time-dependent moves.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TimeOfDay {
    #[default]
    Morning,
    Day,
    Night,
    Evening,
}

/// CSE battle types shared by both branches.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WildKind {
    #[default]
    Normal,
    Fish = 4,
    Roaming = 5,
    Contest = 6,
    ForceShiny = 7,
    Tree = 8,
    Trap = 9,
    ForceItem = 10,
    Celebi = 11,
    Suicune = 12,
}

#[derive(Debug, Clone)]
pub struct BattleBuilder<const GEN: u8> {
    seed: Option<u32>,
    pub(crate) bag: Vec<(crate::Item, u8)>,
    pub(crate) teams: [Team; 2],
    pub(crate) stages: Vec<(Side, Stat, i8)>,
    pub(crate) wild: bool,
    pub(crate) kind: WildKind,
    pub(crate) style: BattleStyle,
    pub(crate) time: TimeOfDay,
    pub(crate) trainer: Option<crate::Trainer>,
    pub(crate) reward: u8,
    pub(crate) money: u32,
    pub(crate) mom: (u32, u8),
    pub(crate) goldenrod: bool,
    pub(crate) tower: bool,
    pub(crate) pokedex: bool,
    pub(crate) unown: Vec<u8>,
    pub(crate) surfing: Option<crate::Species>,
    pub(crate) storage: Option<(u8, u16)>,
    pub(crate) contest: crate::contest::Contest,
    pub(crate) elapsed_turns: u8,
    pub(crate) registered: Vec<crate::Species>,
}
impl<const GEN: u8> BattleBuilder<GEN> {
    /// Supply a repeatable stream for BattleRandom calls without an explicit choice.
    /// Omitting this keeps the usual non-critical, maximum-damage fixture defaults.
    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = Some(seed);
        self
    }
    pub fn stage(mut self, side: Side, stat: Stat, value: i8) -> Self {
        self.stages.push((side, stat, value));
        self
    }
    pub fn bag(mut self, items: impl IntoIterator<Item = (crate::Item, u8)>) -> Self {
        self.bag.extend(items);
        self
    }
    /// Set the time before the first turn. The default is morning.
    pub fn time_of_day(mut self, time: TimeOfDay) -> Self {
        self.time = time;
        self
    }
    pub fn style(mut self, style: BattleStyle) -> Self {
        self.style = style;
        self
    }
    pub fn wild_kind(mut self, kind: WildKind) -> Self {
        self.kind = kind;
        self.wild()
    }
    pub fn wild(mut self) -> Self {
        self.wild = true;
        self
    }
    /// Use this class's move scoring, switching policy and two item slots.
    /// Without a class the fixture keeps Falkner's AI and an empty inventory.
    pub fn trainer(mut self, class: crate::Trainer) -> Self {
        self.trainer = Some(class);
        self
    }
    /// The trainer's base reward byte, before level and payout multipliers.
    pub fn trainer_reward(mut self, base: u8) -> Self {
        self.reward = base;
        self
    }
    pub fn wallet(mut self, money: u32) -> Self {
        self.money = money;
        self
    }
    /// Savings on hand and the number of quarters to send home.
    pub fn savings(mut self, money: u32, quarters: u8) -> Self {
        self.mom = (money, quarters);
        self
    }
    /// Give the player the Pokédex before entering battle.
    pub fn pokedex(mut self) -> Self {
        self.pokedex = true;
        self
    }
    /// Register one or more previous catches with the game's flag routine.
    pub fn registered(mut self, species: impl IntoIterator<Item = crate::Species>) -> Self {
        self.registered.extend(species);
        self
    }
    /// Prior Unown catches, in order. A is 1 and Z is 26.
    pub fn unown_forms(mut self, forms: impl IntoIterator<Item = u8>) -> Self {
        self.unown.extend(forms);
        self
    }
    /// The opposing lead has been caught before.
    pub fn caught_before(mut self) -> Self {
        if let Some(mon) = self.teams[1].0.first() {
            self.registered.push(mon.species);
        }
        self
    }
    /// Enter a battle while riding a surfing Pokémon.
    pub fn surfing_on(mut self, species: crate::Species) -> Self {
        self.surfing = Some(species);
        self
    }
    /// Start at the end of this many turns. This sets only the battle
    /// clock, e.g. for a very late Timer Ball, without replaying moves.
    pub fn elapsed_turns(mut self, count: u8) -> Self {
        self.elapsed_turns = count;
        self
    }
    pub fn visited_goldenrod(mut self) -> Self {
        self.goldenrod = true;
        self
    }
    /// Use Battle Tower rules with the supplied trainer teams.
    pub fn tower(mut self) -> Self {
        self.tower = true;
        self
    }
    /// Select a one-based box. Fill the first `occupied` slots, counting
    /// from Box 1, with copies of the lead before the encounter.
    pub fn storage(mut self, current_box: u8, occupied: u16) -> Self {
        self.storage = Some((current_box, occupied));
        self
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            !self.wild || self.trainer.is_none(),
            "wild opponents have no trainer class"
        );
        ensure!(!self.wild || !self.tower, "Battle Tower requires a trainer");
        ensure!(
            !self.wild || self.teams[1].0.len() == 1,
            "wild battles need one target"
        );
        self.validate_contest()?;
        for team in &self.teams {
            team.validate()?;
        }
        Ok(())
    }
    /// Stop with both parties in memory before either lead enters. Useful for
    /// testing the ROM's own send-out code, including malformed results that
    /// would be rejected by `State`.
    pub fn roster(self) -> Result<Emulator> {
        self.validate()?;
        setup::roster(&self)
    }
    /// Start with the specified leads already active. Use `roster` followed
    /// by `Emulator::send_out` to test the opening itself.
    pub fn start(self) -> Result<Battle<GEN>> {
        self.validate()?;
        let emu = setup::start(&self)?;
        let state = State::read(&emu, Outcome::InProgress, u32::from(self.elapsed_turns))?;
        Ok(Battle {
            emu,
            state,
            finished: false,
            contest_party: (self.kind == WildKind::Contest).then_some(self.teams[0].0.len()),
            choices: Choices {
                seed: self.seed,
                ..Choices::default()
            },
        })
    }
}

pub struct Battle<const GEN: u8> {
    pub(crate) choices: Choices,
    pub(crate) finished: bool,
    pub(crate) contest_party: Option<usize>,
    pub(crate) emu: Emulator,
    pub(crate) state: State,
}

impl<const GEN: u8> Battle<GEN> {
    /// The opponent's two remaining class items, in their original slots.
    pub fn trainer_items(&self) -> Result<[crate::Item; 2]> {
        Ok([
            self.emu.trainer_item("wEnemyTrainerItem1")?,
            self.emu.trainer_item("wEnemyTrainerItem2")?,
        ])
    }
    /// Supply the slot draws used to break trainer ties or pick a wild move.
    pub fn ai_move_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.ai_moves.extend(bytes);
        self
    }
    /// Supply the decision bytes for an optional trainer switch.
    pub fn ai_switch_rolls(&mut self, bytes: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.ai_switches.extend(bytes);
        self
    }
    pub fn check_action(&self, side: Side, action: impl Into<Action>) -> Result<()> {
        ensure!(
            self.state.outcome == Outcome::InProgress,
            "battle already ended"
        );
        turn::selection(&self.emu, &self.state, side, action.into())?;
        Ok(())
    }
    pub fn fight_menu(&self, side: Side) -> Result<crate::FightMenu> {
        ensure!(
            self.state.outcome == Outcome::InProgress,
            "battle already ended"
        );
        Ok(crate::FightMenu::read(
            self.state.active(side),
            self.emu.gen3,
        ))
    }
    /// Validate both actions before consuming any queued choices. If either
    /// selection is invalid, the caller can correct it and try again.
    pub fn turn(&mut self, player: impl Into<Action>, opponent: impl Into<Action>) -> Result<Turn> {
        let turn = turn::execute(
            &mut self.emu,
            self.state,
            player.into(),
            opponent.into(),
            &mut self.choices,
        )?;
        self.choices.seed = turn.next_seed;
        self.state = turn.after;
        Ok(turn)
    }
    /// After the last turn, press B when this party slot tries to evolve.
    pub fn cancel_evolution(&mut self, slot: u8) -> &mut Self {
        self.choices.cancel_evolutions.push_back(slot);
        self
    }
    /// Set both bytes returned by the next overworld Random call in finish().
    pub fn after_roll(&mut self, add: u8, sub: u8) -> &mut Self {
        self.choices.after_rolls.push_back((add, sub));
        self
    }
    /// Resolve the trainer result and run ExitBattle once. Queue evolution
    /// and move learning choices after the final turn. The last turn's
    /// snapshots stay unchanged. Read the updated party with `party`.
    pub fn finish(&mut self) -> Result<crate::AfterBattle> {
        ensure!(
            self.state.outcome != Outcome::InProgress,
            "battle still in progress"
        );
        ensure!(!self.finished, "battle already finished");
        self.finished = true;
        turn::finish(
            &mut self.emu,
            self.state.outcome,
            std::mem::take(&mut self.choices),
        )
    }
    /// Choose a replacement after a faint or Baton Pass. Otherwise the
    /// first healthy reserve is selected when CSE asks for one.
    pub fn send_in(&mut self, side: Side, slot: u8) -> &mut Self {
        self.choices.replacements[side as usize].push_back(slot);
        self
    }
    /// Request a free switch when a trainer sends a replacement.
    pub fn switch_on_offer(&mut self, slot: u8) -> &mut Self {
        self.choices.offers.push_back(Some(slot));
        self
    }
    pub fn decline_switch(&mut self) -> &mut Self {
        self.choices.offers.push_back(None);
        self
    }
    pub fn use_next(&mut self, slot: u8) -> &mut Self {
        self.choices.use_next.push_back(true);
        self.send_in(Side::Player, slot)
    }
    pub fn escape_on_faint(&mut self) -> &mut Self {
        self.choices.use_next.push_back(false);
        self
    }
    /// Try Run before the selected action. Require a return to the menu.
    pub fn expect_run_refusal(&mut self) -> &mut Self {
        self.choices.run_refusal = true;
        self
    }
    /// Offer move indexes to Metronome in order. The game still checks the
    /// range, ban list and moveset. Unused candidates expire with the turn.
    /// Inspect `Turn::metronome_draws` to check which ones it sampled.
    pub fn metronome(&mut self, candidates: impl IntoIterator<Item = crate::Move>) -> &mut Self {
        for candidate in candidates {
            self.choices.metronome(&self.emu, candidate);
        }
        self
    }
    /// Script a specific call site without consuming bytes for unrelated rolls.
    pub fn roll_for(&mut self, caller: &'static str, byte: u8) -> &mut Self {
        self.choices.named.push_back((caller, byte));
        self
    }
    /// Supply a random byte only if the named call site is reached this turn.
    /// Explicit required choices take precedence.
    pub fn optional_roll_for(&mut self, caller: &'static str, byte: u8) -> &mut Self {
        self.choices.optional_named.push_back((caller, byte));
        self
    }
    /// Core's initial decision. Gen3 uses the shake checks instead.
    pub fn catch_roll(&mut self, byte: u8) -> &mut Self {
        self.choices.catches.push_back(byte);
        self
    }
    /// Supply the random bytes the game requests during a throw.
    /// Core only asks after a missed catch. Unspecified bytes use the seed or default to 255.
    pub fn shake_rolls(&mut self, rolls: impl IntoIterator<Item = u8>) -> &mut Self {
        self.choices.shakes.extend(rolls);
        self
    }
    pub fn escape_roll(&mut self, byte: u8) -> &mut Self {
        self.choices.escape.push_back(byte);
        self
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
            seed: None,
            bag: Vec::new(),
            teams: [player.into(), opponent.into()],
            stages: Vec::new(),
            wild: false,
            kind: WildKind::Normal,
            style: BattleStyle::Set,
            time: TimeOfDay::default(),
            trainer: None,
            reward: 0,
            money: 0,
            mom: (0, 0),
            goldenrod: false,
            tower: false,
            pokedex: false,
            unown: Vec::new(),
            surfing: None,
            storage: None,
            contest: crate::contest::Contest::default(),
            elapsed_turns: 0,
            registered: Vec::new(),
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
    pub fn quantity(&self, item: crate::Item) -> Result<u16> {
        crate::bag::quantity(&self.emu, item)
    }
    pub fn expect_refusal(&mut self, selection: crate::ItemUse) -> &mut Self {
        self.choices.refusals.push_back(selection);
        self
    }
    /// Answer the next full-moveset prompt. The cartridge handles HM
    /// protection, PP and the actual replacement. Queue multiple choices
    /// in the order the game offers them.
    pub fn replace_move(&mut self, forget: crate::Move, learn: crate::Move) -> &mut Self {
        self.choices.learning.push_back((learn, Some(forget)));
        self
    }
    /// Decline the named move and confirm that learning should stop.
    pub fn decline_move(&mut self, movement: crate::Move) -> &mut Self {
        self.choices.learning.push_back((movement, None));
        self
    }
    pub fn choose_move(&mut self, movement: crate::Move) -> &mut Self {
        self.choices.move_choices.push_back(movement);
        self
    }
    pub fn party(&self, side: Side, slot: u8) -> Result<Member> {
        state::party(&self.emu, side, slot)
    }
    /// Read a PC slot (both arguments one-based) without advancing the battle.
    pub fn boxed(&self, number: u8, slot: u8) -> Result<Option<crate::BoxedMon>> {
        crate::storage::read(&self.emu, number, slot)
    }
    pub fn money(&self) -> Result<u32> {
        turn::money(&self.emu, "wMoney")
    }
    pub fn savings(&self) -> Result<u32> {
        turn::money(&self.emu, "wMomsMoney")
    }
    pub fn pay_day_money(&self) -> Result<u32> {
        turn::money(&self.emu, "wPayDayMoney")
    }
    pub fn experience(&self, side: Side, slot: u8) -> Result<u32> {
        let [hi, mid, lo] = self.emu.read(&self.party_label(side, slot, "Exp")?)?;
        Ok(u32::from_be_bytes([0, hi, mid, lo]))
    }
    pub fn evs(&self, side: Side, slot: u8) -> Result<[u8; 6]> {
        self.emu.read(&self.party_label(side, slot, "EVs")?)
    }
    /// Compare training multipliers across the two formats. CSE awards
    /// six EVs. Original Crystal awards five 16-bit stat experience values,
    /// with Special shared between both special stats.
    pub fn training(&self, side: Side, slot: u8) -> Result<Vec<u16>> {
        if self.emu.rom.stat_exp {
            let label = self.party_label(side, slot, "HPExp")?;
            return Ok(self
                .emu
                .read::<10>(&label)?
                .as_chunks::<2>()
                .0
                .iter()
                .copied()
                .map(u16::from_be_bytes)
                .collect());
        }
        Ok(self.evs(side, slot)?.map(u16::from).to_vec())
    }
    pub fn seen(&self, species: crate::Species) -> Result<bool> {
        self.emu.seen(species)
    }
    pub fn caught(&self, species: crate::Species) -> Result<bool> {
        self.emu.caught(species)
    }
    /// Every occupied entry of the Unown Pokédex, in capture order.
    pub fn unown_dex(&self) -> Result<Vec<u8>> {
        let data = if GEN == 2 {
            self.emu.read::<26>("wUnownDex")?.to_vec()
        } else {
            self.emu.read::<28>("wUnownDex")?.to_vec()
        };
        Ok(data.into_iter().filter(|&form| form != 0).collect())
    }
    pub fn party_count(&self) -> Result<u8> {
        self.emu.byte("wPartyCount")
    }
    pub fn pokerus(&self, side: Side, slot: u8) -> Result<u8> {
        self.emu
            .byte(&self.party_label(side, slot, "PokerusStatus")?)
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

impl Emulator {
    /// Read the national number's bit, independently of CSE's RAM ID.
    fn dex_bit(&self, species: crate::Species, label: &str) -> Result<bool> {
        let bit = usize::from(species.id()) - 1;
        ensure!(
            self.gen3 || species.id() <= crate::dex::CORE_NUM_POKEMON,
            "species missing from Core"
        );
        let byte = if self.gen3 {
            self.read::<49>(label)?[bit / 8]
        } else {
            self.read::<32>(label)?[bit / 8]
        };
        Ok(byte & (1 << (bit % 8)) != 0)
    }
    pub fn seen(&self, species: crate::Species) -> Result<bool> {
        self.dex_bit(species, "wPokedexSeen")
    }
    pub fn caught(&self, species: crate::Species) -> Result<bool> {
        self.dex_bit(species, "wPokedexCaught")
    }
}
