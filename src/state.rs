//! The test software records a snapshot before the first turn and after each turn.
use crate::{Emulator, Item, Move, Species, Status, Type};
use anyhow::{Context, Result, bail, ensure};
use std::ops::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Player,
    Opponent,
}

pub const SIDES: [Side; 2] = [Side::Player, Side::Opponent];

impl Side {
    pub fn mon(self, field: &str) -> String {
        format!("{}{field}", self.names().0)
    }
    pub fn var(self, field: &str) -> String {
        format!("{}{field}", self.names().1)
    }

    /// Get the other side of the battle.
    pub const fn other(self) -> Self {
        match self {
            Self::Player => Self::Opponent,
            Self::Opponent => Self::Player,
        }
    }

    pub(crate) fn names(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Player => ("wBattleMon", "wPlayer", "wParty"),
            Self::Opponent => ("wEnemyMon", "wEnemy", "wOTParty"),
        }
    }

    pub(crate) fn slot(self, emu: &Emulator) -> Result<u8> {
        let label = match self {
            Self::Player => "wCurBattleMon",
            Self::Opponent => "wCurOTMon",
        };
        let n = emu.byte(label)?;
        ensure!(n < 6, "invalid active index {n} in {label}");
        Ok(n + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    Attack,
    Defense,
    Speed,
    SpAttack,
    SpDefense,
    Accuracy,
    Evasion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Rain,
    Sun,
    Sandstorm,
    Hail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Won,
    Lost,
    /// This console reports a draw in a link battle.
    Draw,
    /// The player left the battle.
    Escaped,
    /// The wild target left the battle.
    Fled,
    /// The game ended the contest encounter after the last Park Ball.
    OutOfBalls,
    Caught,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Member {
    pub species: Species,
    pub form: u8,
    pub is_egg: bool,
    pub level: u8,
    pub item: Item,
    pub hp: u16,
    pub max_hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
    pub sp_attack: u16,
    pub sp_defense: u16,
    pub status: Status,
    pub moves: [Move; 4],
    pub happiness: u8,
    pub remaining_pp: [u8; 4],
    pub pp_up_counts: [u8; 4],
}

impl Member {
    pub(crate) fn read(emu: &Emulator, prefix: &str) -> Result<Self> {
        let byte = |name| emu.byte(&format!("{prefix}{name}"));
        let word = |name| emu.word(&format!("{prefix}{name}"));
        let form = if emu.gen3 { byte("Form")? } else { 1 };
        let species = emu.index("Pokemon", byte("Species")?)?;
        let item = emu.index("Item", byte("Item")?)?;
        let mut moves = [Move::NO_MOVE; 4];
        for (slot, id) in emu
            .read::<4>(&format!("{prefix}Moves"))?
            .into_iter()
            .enumerate()
        {
            moves[slot] = emu.move_from_id(id)?;
        }
        let pp = emu.read::<4>(&format!("{prefix}PP"))?;
        Ok(Self {
            species: Species::from_id(species)
                .with_context(|| format!("unknown species {species} in {prefix}"))?,
            form: form & 0x1f,
            is_egg: form & 0x40 != 0,
            level: byte("Level")?,
            item: Item::from_index(item, emu.gen3)
                .with_context(|| format!("unknown item {item} in {prefix}"))?,
            hp: word("HP")?,
            max_hp: word("MaxHP")?,
            attack: word("Attack")?,
            defense: word("Defense")?,
            speed: word("Speed")?,
            sp_attack: word("SpclAtk")?,
            sp_defense: word("SpclDef")?,
            status: Status::decode(byte("Status")?)?,
            moves,
            happiness: byte("Happiness")?,
            remaining_pp: pp.map(|byte| byte & 0x3f),
            pp_up_counts: pp.map(|byte| byte >> 6),
        })
    }

    pub fn fainted(&self) -> bool {
        !self.is_egg && self.hp == 0
    }

    /// Check whether this member is conscious and has hatched.
    pub fn can_battle(&self) -> bool {
        !self.is_egg && self.hp > 0
    }

    /// Get the available power points for a move.
    ///
    /// # Panics
    /// If the member does not have the move, this method causes a panic.
    #[track_caller]
    pub fn pp(&self, movement: Move) -> u8 {
        self.remaining_pp[self.move_index(movement)]
    }

    /// Get the number of PP Ups for a move.
    ///
    /// # Panics
    /// If the member does not have the move, this method causes a panic.
    #[track_caller]
    pub fn pp_ups(&self, movement: Move) -> u8 {
        self.pp_up_counts[self.move_index(movement)]
    }

    #[track_caller]
    fn move_index(&self, movement: Move) -> usize {
        self.moves
            .iter()
            .position(|&m| m == movement)
            .unwrap_or_else(|| panic!("{movement:?} is absent from {:?}", self.moves))
    }
}

// The game clears the substitute flag when the substitute breaks.
// Its HP field can still contain the value from before the last hit.
pub(crate) fn substitute_hp(emu: &Emulator, prefix: &str) -> Result<u16> {
    if emu.byte(&format!("{prefix}SubStatus4"))? & 0x10 == 0 {
        return Ok(0);
    }
    Ok(emu.byte(&format!("{prefix}SubstituteHP"))?.into())
}

/// This record contains the active member and the field data for that side.
/// Use `battle.player().hp` to read the hit points directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active {
    pub member: Member,
    /// The first party slot is 1.
    pub slot: u8,
    minimized: bool,
    pub types: [Type; 2],
    pub spikes: u8,
    pub reflect: u8,
    pub light_screen: u8,
    pub safeguard: u8,
    pub mist: u8,
    pub substitute_hp: u16,
    pub toxic_count: u8,
    pub confusion_turns: u8,
    pub encore_turns: u8,
    pub encored_move: Option<Move>,
    pub disable_turns: u8,
    pub disabled_move: Option<Move>,
    repeat_count: u8,
    /// Consecutive uses of Protect or Endure.
    pub protection_count: u8,
    pub perish_count: u8,
    /// End-of-turn checks until release. The last check deals no damage.
    pub wrap_turns: u8,
    pub turns_taken: u8,
    pub substatus: [u8; 5],
    stages: [i8; 7],
}

impl Deref for Active {
    type Target = Member;
    fn deref(&self) -> &Member {
        &self.member
    }
}

impl Active {
    /// The range is −6 to +6. A value of 0 is neutral.
    pub fn stage(&self, stat: Stat) -> i8 {
        self.stages[stat as usize]
    }
    pub fn cursed(&self) -> bool {
        self.substatus[0] & 2 != 0
    }
    pub fn identified(&self) -> bool {
        self.substatus[0] & 8 != 0
    }
    pub fn nightmare(&self) -> bool {
        self.substatus[0] & 1 != 0
    }
    pub fn minimized(&self) -> bool {
        self.minimized
    }
    /// Mean Look and Spider Web store the flag on the user of the move.
    pub fn mean_look(&self) -> bool {
        self.substatus[4] & 0x80 != 0
    }
    pub fn locked_in(&self) -> bool {
        self.charging()
            || self.recharging()
            || self.rampaging()
            || self.biding()
            || self.rolling_out()
    }
    pub fn biding(&self) -> bool {
        self.substatus[2] & 1 != 0
    }
    /// Remaining turns up to and including Bide's release.
    pub fn bide_turns(&self) -> u8 {
        if self.biding() { self.repeat_count } else { 0 }
    }
    pub fn locked_on(&self) -> bool {
        self.substatus[4] & 0x20 != 0
    }
    /// True while Destiny Bond can take the attacker down with this member.
    pub fn destiny_bond(&self) -> bool {
        self.substatus[4] & 0x40 != 0
    }
    pub fn confused(&self) -> bool {
        self.substatus[2] & 0x80 != 0
    }
    pub fn airborne(&self) -> bool {
        self.substatus[2] & 0x40 != 0
    }
    pub fn underground(&self) -> bool {
        self.substatus[2] & 0x20 != 0
    }
    /// Gen3 uses a separate underwater state on the first turn of Dive.
    pub fn diving(&self) -> bool {
        self.substatus[1] & 0x02 != 0
    }
    pub fn charging(&self) -> bool {
        self.substatus[2] & 0x10 != 0
    }
    pub fn recharging(&self) -> bool {
        self.substatus[3] & 0x20 != 0
    }
    /// True during a sequence of Thrash, Outrage, or Petal Dance.
    pub fn rampaging(&self) -> bool {
        self.substatus[2] & 2 != 0
    }
    /// Number of forced attacks that remain in a rampage.
    pub fn rampage_turns(&self) -> u8 {
        if self.rampaging() {
            self.repeat_count
        } else {
            0
        }
    }
    pub fn rolling_out(&self) -> bool {
        self.substatus[0] & 0x40 != 0
    }
    /// Number of hits in an active Rollout sequence. A completed sequence gives 0.
    pub fn rollout_hits(&self) -> u8 {
        if self.rolling_out() {
            self.repeat_count
        } else {
            0
        }
    }
    pub fn curled(&self) -> bool {
        self.substatus[1] & 0x1 != 0
    }
    pub fn raging(&self) -> bool {
        self.substatus[3] & 0x40 != 0
    }
    pub fn flinched(&self) -> bool {
        self.substatus[2] & 0x8 != 0
    }
    pub fn seeded(&self) -> bool {
        self.substatus[3] & 0x80 != 0
    }
    pub fn behind_substitute(&self) -> bool {
        self.substatus[3] & 0x10 != 0
    }
    pub fn focused(&self) -> bool {
        self.substatus[3] & 4 != 0
    }
    pub fn transformed(&self) -> bool {
        self.substatus[4] & 0x8 != 0
    }
    /// True while Protect can stop the other action.
    pub fn protected(&self) -> bool {
        self.substatus[0] & (1 << 2) != 0
    }
    /// True while Endure can prevent a knockout from a direct hit.
    pub fn enduring(&self) -> bool {
        self.substatus[0] & (1 << 5) != 0
    }
    pub fn attracted(&self) -> bool {
        self.substatus[0] & 0x80 != 0
    }

    fn read(emu: &Emulator, side: Side) -> Result<Self> {
        let (mon, prefix, _) = side.names();
        let byte = |name| emu.byte(&format!("{prefix}{name}"));
        let types = emu.read::<2>(&format!("{mon}Type1"))?;
        let screens = byte("Screens")?;
        let mut member = Member::read(emu, mon)?;
        let substatus = emu.read::<5>(&format!("{prefix}SubStatus1"))?;
        if member.status == Status::Poison && substatus[4] & 1 != 0 {
            member.status = Status::Toxic;
        }
        let encore = if substatus[4] & 16 != 0 {
            byte("EncoreCount")?
        } else {
            0
        };
        let disable = byte("DisableCount")? & 15;
        let affected = |count: u8, label: &str| -> Result<Option<Move>> {
            if count == 0 {
                return Ok(None);
            }
            let index = emu.index("Move", emu.byte(label)?)?;
            Ok(Some(Move::from_id(index).context("unknown affected move")?))
        };
        let (last, disabled) = match side {
            Side::Player => ("wLastPlayerMove", "wDisabledMove"),
            Side::Opponent => ("wLastEnemyMove", "wEnemyDisabledMove"),
        };
        // Struggle changes the last move without changing the slot Encore locked.
        // Older builds only expose the last move.
        let encored_move =
            if encore != 0 && emu.rom.symbol(&format!("{prefix}EncoreMoveNum")).is_ok() {
                let slot = usize::from(byte("EncoreMoveNum")?);
                Some(*member.moves.get(slot).context("invalid Encore slot")?)
            } else {
                affected(encore, last)?
            };
        // The game can keep an old count after the confusion flag clears.
        let confusion_turns = if substatus[2] & 0x80 == 0 {
            0
        } else {
            byte("ConfuseCount")?
        };
        let stages = emu.read::<7>(&format!("{prefix}StatLevels"))?;
        ensure!(
            stages.iter().all(|v| (1..=13).contains(v)),
            "invalid {side:?} stages {stages:?}"
        );
        Ok(Self {
            member,
            slot: side.slot(emu)?,
            minimized: byte("Minimized")? != 0,
            types: [
                Type::from_id(types[0]).context("unknown primary type")?,
                Type::from_id(types[1]).context("unknown secondary type")?,
            ],
            spikes: screens & if emu.gen3 { 3 } else { 1 },
            reflect: if screens & 16 != 0 {
                byte("ReflectCount")?
            } else {
                0
            },
            light_screen: if screens & 8 != 0 {
                byte("LightScreenCount")?
            } else {
                0
            },
            safeguard: if screens & 4 != 0 {
                byte("SafeguardCount")?
            } else {
                0
            },
            mist: (substatus[3] >> 1) & 1,
            substitute_hp: substitute_hp(emu, prefix)?,
            toxic_count: byte("ToxicCount")?,
            confusion_turns,
            encore_turns: encore,
            encored_move,
            disable_turns: disable,
            disabled_move: affected(disable, disabled)?,
            repeat_count: byte("RolloutCount")?,
            protection_count: byte("ProtectCount")?,
            perish_count: if substatus[0] & 16 != 0 {
                byte("PerishCount")?
            } else {
                0
            },
            wrap_turns: byte("WrapCount")?,
            turns_taken: byte("TurnsTaken")?,
            substatus,
            stages: stages.map(|v| v as i8 - 7),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub player: Active,
    pub opponent: Active,
    pub weather: Weather,
    pub weather_turns: u8,
    pub outcome: Outcome,
    /// Number of completed turns recorded by the harness.
    pub turns: u32,
}

impl State {
    pub(crate) fn read(emu: &Emulator, outcome: Outcome, turns: u32) -> Result<Self> {
        Ok(Self {
            player: Active::read(emu, Side::Player)?,
            opponent: Active::read(emu, Side::Opponent)?,
            weather: match emu.byte("wBattleWeather")? {
                0 => Weather::Clear,
                1 => Weather::Rain,
                2 => Weather::Sun,
                3 => Weather::Sandstorm,
                4 => Weather::Hail,
                n => bail!("unknown weather {n}"),
            },
            weather_turns: emu.byte("wWeatherCount")?,
            outcome,
            turns,
        })
    }

    pub fn active(&self, side: Side) -> &Active {
        match side {
            Side::Player => &self.player,
            Side::Opponent => &self.opponent,
        }
    }
}

pub(crate) fn party(emu: &Emulator, side: Side, slot: u8) -> Result<Member> {
    let prefix = side.names().2;
    let count = emu.byte(&format!("{prefix}Count"))?;
    ensure!(
        (1..=count).contains(&slot),
        "{side:?} slot {slot} outside 1..={count}"
    );
    let mut member = Member::read(emu, &format!("{prefix}Mon{slot}"))?;
    if !emu.gen3 {
        member.is_egg = emu.read::<6>(&format!("{prefix}Species"))?[usize::from(slot - 1)] == 0xfd;
    }
    Ok(member)
}
