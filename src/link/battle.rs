mod results;
use super::{CableClub, LinkRoom, Stage};
use crate::{
    Action, Emulator, Entry, Hit, Messages, Move, Outcome, Result, Side, State, emulator::RETURN,
    turn,
};
use anyhow::{Context, bail, ensure};
pub use results::LinkScore;
use vibe_emu_core::debug::Register;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkRandom {
    pub values: [u8; 10],
    pub index: u8,
}
impl LinkRandom {
    pub fn read(b: &Emulator) -> Result<Self> {
        Ok(Self {
            values: b.read("wLinkBattleRNs")?,
            index: b.byte("wLinkBattleRNCount")?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkAction {
    Move(u8),
    Switch(u8),
    Skip,
    Struggle,
    Forfeit,
}
impl LinkAction {
    fn decode(value: u8) -> Result<Self> {
        Ok(match value {
            0..=3 => Self::Move(value + 1),
            4..=9 => Self::Switch(value - 3),
            13 => Self::Skip,
            14 => Self::Struggle,
            15 => Self::Forfeit,
            _ => bail!("unknown link action {value}"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkExchange {
    pub sent: LinkAction,
    pub received: LinkAction,
}

#[derive(Debug)]
pub struct LinkView {
    pub before: State,
    pub after: State,
    pub hits: Vec<Hit>,
    pub messages: Messages,
    pub random: LinkRandom,
    pub rolls: Vec<u8>,
    pub exchanges: Vec<LinkExchange>,
}
pub struct LinkTurn {
    views: [LinkView; 2],
    pub bytes: Vec<super::LinkByte>,
}
impl LinkTurn {
    pub fn view(&self, side: Side) -> &LinkView {
        &self.views[side as usize]
    }
}
pub struct LinkBattle {
    club: CableClub,
    states: [State; 2],
    replacements: [Option<u8>; 2],
    finished: bool,
}

impl CableClub {
    /// Enter the Colosseum and keep the game's two send-outs intact.
    /// Use the raw active records to check each field before decoding the leads.
    pub fn send_out(&mut self) -> Result<()> {
        ensure!(
            self.stage == Stage::Received(LinkRoom::Colosseum),
            "exchange parties in the Colosseum first"
        );
        for b in &mut self.units {
            b.send_out(Entry::Lead)?;
        }
        self.stage = Stage::SentOut;
        Ok(())
    }

    /// Separate the linked turns from the send-out routine. Start with
    /// the received leads, exactly as a single-console trainer fixture does.
    pub fn battle(mut self, seed: Option<[u8; 10]>) -> Result<LinkBattle> {
        if let Some(values) = seed {
            ensure!(values.iter().all(|&v| v < 0xfd), "reserved link seed byte");
        }
        ensure!(
            self.enter(LinkRoom::Colosseum, LinkRoom::Colosseum)? == [true; 2],
            "Colosseum request refused"
        );
        self.exchange_seeded(seed)?;
        for b in &mut self.units {
            b.set("wCurBattleMon", 0)?;
            b.set("wCurPartyMon", 0)?;
            crate::setup::opponent(b, 1)?;
            crate::setup::init_leads(b)?;
            b.set("hBattleTurn", 0)?;
        }
        self.stage = Stage::SentOut;
        self.into_battle()
    }

    /// Continue from the two actual DoBattle send-outs.
    pub fn into_battle(self) -> Result<LinkBattle> {
        ensure!(self.stage == Stage::SentOut, "send out the leads first");
        let [a, b] = &self.units;
        let states = [
            State::read(a, Outcome::InProgress, 0)?,
            State::read(b, Outcome::InProgress, 0)?,
        ];
        Ok(LinkBattle {
            club: self,
            states,
            replacements: [None; 2],
            finished: false,
        })
    }
}

const EVENTS: &[&str] = &[
    "BattleTurn",
    "BattleMenu.loop",
    "MoveSelectionScreen",
    "PrintText",
    "StdBattleTextbox",
    "BattleTextbox",
    "BattleCommand_ApplyDamage.damage",
    "BattleCommand_ApplyDamage.done_damage",
    "BattleRandom",
    "PlaceWaitingText",
    "ForcePickPartyMonInBattle",
    "LinkBattleSendReceiveAction",
    "LinkBattleSendReceiveAction.acknowledge",
    "InitEnemyMon",
    "GetBaseData",
];

#[derive(Default)]
struct Trace {
    hits: turn::Hits,
    messages: Messages,
    rolls: Vec<u8>,
    menu: bool,
    started: bool,
    ended: bool,
    exchanges: Vec<LinkExchange>,
    sending: bool,
    incoming: Option<u8>,
}

impl LinkBattle {
    pub fn emulator(&self, side: Side) -> &Emulator {
        self.club.emulator(side)
    }
    pub fn state(&self, side: Side) -> &State {
        &self.states[side as usize]
    }
    pub fn party(&self, console: Side, side: Side, slot: u8) -> Result<crate::Member> {
        self.club.party(console, side, slot)
    }
    pub fn random(&self, side: Side) -> Result<LinkRandom> {
        LinkRandom::read(self.emulator(side))
    }
    pub fn replace(&mut self, console: Side, slot: u8) -> Result<&mut Self> {
        turn::reserve(self.emulator(console), Side::Player, slot)?;
        ensure!(
            self.replacements[console as usize].is_none(),
            "replacement already supplied"
        );
        self.replacements[console as usize] = Some(slot);
        Ok(self)
    }
    pub fn check_action(&self, console: Side, action: impl Into<Action>) -> Result<()> {
        self.choice(console, action.into()).map(|_| ())
    }
    fn choice(&self, console: Side, action: Action) -> Result<Option<(u8, u8)>> {
        ensure!(
            self.state(console).outcome == Outcome::InProgress,
            "link battle already ended"
        );
        if action == Action::Run {
            ensure!(
                !self.state(console).player.locked_in(),
                "locked into a move"
            );
            return Ok(None);
        }
        ensure!(
            matches!(
                action,
                Action::Move(_) | Action::Continue | Action::Switch(_)
            ),
            "invalid link action"
        );
        turn::selection(
            self.emulator(console),
            self.state(console),
            Side::Player,
            action,
        )
    }
    pub fn turn(
        &mut self,
        player: impl Into<Action>,
        opponent: impl Into<Action>,
    ) -> Result<LinkTurn> {
        self.turn_with_entry(player, opponent, |_, _, _| Ok(()))
    }

    /// Observe a newly received switch before the game applies status
    /// penalties or tests for a faint. The slot is one-based.
    pub fn turn_with_entry(
        &mut self,
        player: impl Into<Action>,
        opponent: impl Into<Action>,
        mut on_entry: impl FnMut(Side, u8, &Emulator) -> Result<()>,
    ) -> Result<LinkTurn> {
        let actions = [player.into(), opponent.into()];
        let selections = [
            self.choice(Side::Player, actions[0])?,
            self.choice(Side::Opponent, actions[1])?,
        ];
        let [a, b] = &mut self.club.units;
        let mut hooks = EVENTS
            .iter()
            .chain(turn::DISPLAY)
            .filter(|&&s| s != "DelayFrame")
            .map(|&name| {
                let actual = if name == "LinkBattleSendReceiveAction.acknowledge"
                    && a.rom.symbol(name).is_err()
                {
                    "_LinkBattleSendReceiveAction.acknowledge"
                } else {
                    name
                };
                a.rom.symbol(actual)?.breakpoint()
            })
            .collect::<Result<Vec<_>>>()?;
        hooks.push(RETURN);
        let sp = [a.begin("BattleTurn")?, b.begin("BattleTurn")?];
        let start = self.club.bytes.len();
        let mut log = [Trace::default(), Trace::default()];
        self.club.play("link turn", &hooks, 360, |i, emu, hit| {
            let trace = &mut log[i];
            if hit == RETURN {
                trace.ended = true;
                ensure!(emu.gb.inspect().cpu().sp == sp[i], "unbalanced return");
                return Ok(true);
            }
            let pos = hooks
                .iter()
                .position(|&h| h == hit)
                .context("unknown link event")?;
            match EVENTS.get(pos).copied().unwrap_or("") {
                "BattleTurn" => {
                    if trace.started {
                        ensure!(
                            emu.gb.inspect().cpu().sp == sp[i] - 2,
                            "unbalanced link turn"
                        );
                        emu.reg(Register::SP, sp[i]);
                        return Ok(true);
                    }
                    trace.started = true;
                    emu.gb.step();
                }
                "BattleMenu.loop" => {
                    ensure!(!trace.menu, "link action was refused");
                    trace.menu = true;
                    if actions[i] == Action::Run {
                        emu.jump("BattleMenu_Run")?;
                    } else if let Action::Switch(slot) = actions[i] {
                        emu.set("wCurPartyMon", slot - 1)?;
                        emu.jump("TryPlayerSwitch")?;
                    } else {
                        emu.set("wBattlePlayerAction", 0)?;
                        emu.jump("BattleMenu_Fight")?;
                    }
                }
                "MoveSelectionScreen" => {
                    if actions[i] == Action::Move(Move::STRUGGLE) && selections[i].is_none() {
                        emu.jump("CheckPlayerHasUsableMoves")?;
                    } else {
                        let (slot, id) = selections[i].context("missing link move")?;
                        emu.set("wCurMoveNum", slot)?;
                        emu.set("wCurPlayerMove", id)?;
                        emu.reg(Register::AF, 0x80);
                        emu.skip_display_call();
                    }
                }
                name @ ("StdBattleTextbox" | "BattleTextbox" | "PrintText") => {
                    turn::record_text(emu, name, &mut trace.messages, &mut Vec::new())?
                }
                "BattleCommand_ApplyDamage.damage" => {
                    trace.hits.begin(emu)?;
                    emu.gb.step();
                }
                "BattleCommand_ApplyDamage.done_damage" => {
                    trace.hits.end(emu)?;
                    emu.gb.step();
                }
                "BattleRandom" => {
                    let r = LinkRandom::read(emu)?;
                    trace.rolls.push(
                        *r.values
                            .get(r.index as usize)
                            .context("bad random cursor")?,
                    );
                    emu.gb.step();
                }
                "InitEnemyMon" => {
                    trace.incoming = Some(emu.byte("wCurPartyMon")? + 1);
                    emu.gb.step();
                }
                "GetBaseData" => {
                    // InitEnemyMon calls GetBaseData just after copying
                    // the party member through the last stored stat.
                    if let Some(slot) = trace.incoming.take() {
                        on_entry(crate::SIDES[i], slot, emu)?;
                        crate::Member::read(emu, "wEnemyMon").context("invalid received switch")?;
                    }
                    emu.gb.step();
                }
                "LinkBattleSendReceiveAction" => {
                    trace.sending = true;
                    emu.gb.step();
                }
                "LinkBattleSendReceiveAction.acknowledge" => {
                    if trace.sending {
                        trace.exchanges.push(LinkExchange {
                            sent: LinkAction::decode(emu.byte("wLinkBattleSentAction")?)?,
                            received: LinkAction::decode(emu.byte("wOtherPlayerLinkAction")?)?,
                        });
                        trace.sending = false;
                    }
                    emu.gb.step();
                }
                "ForcePickPartyMonInBattle" => {
                    let slot = self.replacements[i]
                        .take()
                        .context("unanswered link replacement")?;
                    emu.set("wCurPartyMon", slot - 1)?;
                    emu.reg(Register::AF, 0x80);
                    emu.skip_display_call();
                }
                _ => emu.skip_display_call(),
            }
            Ok(false)
        })?;
        ensure!(self.replacements == [None, None], "unused link replacement");
        if self.club.pending.is_some() {
            self.club.both("DelayFrame")?;
        }
        let mut view = |i: usize, trace: Trace| -> Result<LinkView> {
            let b = &self.club.units[i];
            let before = self.states[i];
            let outcome = if trace.ended {
                match b.byte("wBattleResult")? & 0xf {
                    0 => Outcome::Won,
                    1 => Outcome::Lost,
                    2 => Outcome::Draw,
                    n => bail!("bad link result {n}"),
                }
            } else {
                Outcome::InProgress
            };
            let after = State::read(b, outcome, before.turns + 1)?;
            self.states[i] = after;
            Ok(LinkView {
                before,
                after,
                hits: trace.hits.finish()?,
                messages: trace.messages,
                random: LinkRandom::read(b)?,
                rolls: trace.rolls,
                exchanges: trace.exchanges,
            })
        };
        let [left, right] = log;
        Ok(LinkTurn {
            views: [view(0, left)?, view(1, right)?],
            bytes: self.club.bytes[start..].to_vec(),
        })
    }
}
