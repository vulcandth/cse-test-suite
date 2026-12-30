//! Follow one complete pass through CSE's BattleTurn. The fixture supplies
//! menu choices and random bytes. The game executes the move scripts.
use crate::{Emulator, Messages, Move, Outcome, Side, State, emulator::RETURN};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::{debug::Register, gameboy::Breakpoint};

mod actions;
mod choices;
mod hits;

pub use actions::Action;
pub(crate) use choices::Choices;
pub use choices::{AccuracyCheck, RandomCheck};
pub use hits::{Hit, Survival};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveOrder {
    pub tie_roll: Option<u8>,
}

/// This record contains the results of one turn. Subsequent turns do not change these snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    /// The opponent decision at the start of combat. An early exit can prevent this decision.
    pub opponent_action: Option<Action>,
    pub accuracy_checks: Vec<AccuracyCheck>,
    /// Each BattleRandom result with the routine that requested it.
    pub random_checks: Vec<RandomCheck>,
    pub hits: Vec<Hit>,
    /// The game displays these messages in this turn.
    pub messages: crate::Messages,
    /// A successful escape or a capture can skip the priority comparison.
    pub order: Option<MoveOrder>,
    pub first: Side,
    pub before: State,
    /// This snapshot shows the state before the second action or at the end of the battle.
    pub after_first: State,
    /// This snapshot shows the state before the effects at the end of the turn.
    /// If a move ends the battle, this field contains the final state.
    pub before_residual: State,
    pub after: State,
}

impl Turn {
    /// Read only the strikes from one side.
    pub fn hits_by(&self, side: Side) -> impl Iterator<Item = &Hit> {
        self.hits.iter().filter(move |hit| hit.user == side)
    }
}

fn side(emu: &Emulator) -> Result<Side> {
    match emu.byte("hBattleTurn")? {
        0 => Ok(Side::Player),
        1 => Ok(Side::Opponent),
        n => bail!("unknown turn flag {n}"),
    }
}
fn current_move(emu: &Emulator) -> Result<(Side, Move)> {
    let user = side(emu)?;
    let id = emu.byte(&user.var("MoveStructAnimation"))?;
    let movement = Move::from_id(emu.index("Move", id)?).context("unknown active move")?;
    Ok((user, movement))
}

// The first group consists only of presentation routines. None of these
// hooks decide damage, effectiveness, order, status or side effects.
const DISPLAY: &[&str] = &[
    "SafeLoadTempTilemapToTilemap",
    "UpdateBattleHuds",
    "UpdateHPBarBattleHuds",
    "RefreshBattleHuds",
    "ClearSprites",
    "DelayFrame",
    "DelayFrames",
    "EmptyBattleTextbox",
    "PlayClickSFX",
    "PlaySFX",
    "WaitSFX",
    "WaitBGMap",
    "WaitBGMap2",
    "AnimateHPBar",
    "LoadTilemapToTempTilemap",
    "PlayBattleAnim",
    "UpdateSprites",
    "PlayCry",
    "PlayDamageAnim",
    "_DisappearUser",
    "GetBattleMonBackpic",
    "GetEnemyMonFrontpic",
    "DropEnemySub",
    "DropPlayerSub",
    "Request2bpp",
    "Request1bpp",
    "_AppearUserLowerSub",
    "_AppearUserRaiseSub",
    "ApplyTilemap",
];
const EVENTS: &[&str] = &[
    "BattleTurn",
    "BattleMenu",
    "MoveSelectionScreen",
    "AIChooseMove",
    "AI_SwitchOrTryItem",
    "StdBattleTextbox",
    "BattleTextbox",
    "BattleRandom",
    "Battle_PlayerFirst",
    "Battle_EnemyFirst",
    "DoPlayerTurn",
    "DoEnemyTurn",
    "BattleCommand_ApplyDamage.damage",
    "BattleCommand_ApplyDamage.done_damage",
    "HandleBetweenTurnEffects",
    "ResidualDamage",
    "HandleEnemyMonFaint",
    "HandlePlayerMonFaint",
];

pub(crate) fn execute(
    emu: &mut Emulator,
    before: State,
    player: Action,
    opponent: Action,
    mut choices: Choices,
) -> Result<Turn> {
    ensure!(
        before.outcome == Outcome::InProgress,
        "battle already ended"
    );
    let p = actions::selection(emu, &before, Side::Player, player)?;
    let e = actions::selection(emu, &before, Side::Opponent, opponent)?;
    if emu.byte("wBattleMode")? == 1 {
        choices.wild = e.map(|(slot, _)| slot);
    }
    let mut points = EVENTS
        .iter()
        .chain(DISPLAY)
        .map(|name| emu.rom.symbol(name)?.breakpoint())
        .collect::<Result<Vec<Breakpoint>>>()?;
    points.push(RETURN);
    let sp = emu.begin("BattleTurn")?;
    ensure!(emu.until(&points)? == points[0], "did not reach BattleTurn");
    emu.gb.step();
    let mut messages = Messages::default();
    let mut hits = hits::Hits::default();
    let mut first = None;
    let mut actions = 0;
    let mut after_first = None;
    let mut before_residual = None;
    let mut outcome = Outcome::InProgress;
    let number = before.turns + 1;
    let mut last = "";
    let mut caller = String::new();
    for count in 0..10000 {
        ensure!(
            count < 9999,
            "turn did not finish, last event {last} called from {caller}, rolls {:?}",
            choices.random.iter().rev().take(5).collect::<Vec<_>>()
        );
        let point = emu
            .until(&points)
            .with_context(|| format!("turn {number}, after {last}, rolls {:?}", choices.random))?;
        if point == RETURN {
            ensure!(
                emu.byte("wBattleEnded")? != 0 || emu.byte("wForcedSwitch")? != 0,
                "unexpected return from BattleTurn"
            );
            break;
        }
        let index = points
            .iter()
            .position(|&p| p == point)
            .context("unknown breakpoint")?;
        if index >= EVENTS.len() {
            last = DISPLAY[index - EVENTS.len()];
            if count > 9900 {
                caller = emu
                    .rom
                    .nearest(
                        emu.byte("hROMBank")?.into(),
                        emu.return_address().saturating_sub(1),
                    )
                    .to_string();
            }
            emu.skip_display_call();
            continue;
        }
        let name = EVENTS[index];
        last = name;
        let cpu = emu.gb.inspect().cpu();
        match name {
            "BattleTurn" => {
                ensure!(cpu.sp == sp - 2, "unbalanced turn stack");
                break;
            }
            "AIChooseMove" if opponent != Action::Auto => {
                if let Some((slot, id)) = e {
                    emu.set("wCurEnemyMoveNum", slot)?;
                    emu.set("wCurEnemyMove", id)?;
                }
                emu.skip_display_call();
            }
            "BattleMenu" | "MoveSelectionScreen" | "AI_SwitchOrTryItem" => {
                if name == "BattleMenu" {
                    emu.set("wBattlePlayerAction", 0)?;
                } else if name == "MoveSelectionScreen" {
                    let (slot, id) = p.context("no selection supplied for the player")?;
                    emu.set("wCurMoveNum", slot)?;
                    emu.set("wCurPlayerMove", id)?;
                }
                emu.reg(Register::AF, 0x80);
                emu.skip_display_call();
            }
            "StdBattleTextbox" | "BattleTextbox" => {
                let bank = if name == "StdBattleTextbox" {
                    emu.rom.symbol("BattleText")?.bank
                } else {
                    emu.byte("hROMBank")?.into()
                };
                messages.record(
                    emu.rom
                        .nearest(bank, u16::from_be_bytes([cpu.h, cpu.l]))
                        .to_string(),
                );
                emu.skip_display_call();
            }
            "BattleRandom" => {
                let roll = choices.random(emu)?;
                emu.reg(Register::AF, (u16::from(roll) << 8) | u16::from(cpu.f));
                emu.skip_display_call();
            }
            "Battle_PlayerFirst" | "Battle_EnemyFirst" => {
                first = Some(if name == "Battle_PlayerFirst" {
                    Side::Player
                } else {
                    Side::Opponent
                });
                emu.gb.step();
            }
            "DoPlayerTurn" | "DoEnemyTurn" => {
                if actions == 1 && after_first.is_none() {
                    after_first = Some(State::read(emu, Outcome::InProgress, number)?);
                }
                actions += 1;
                emu.gb.step();
            }
            "BattleCommand_ApplyDamage.damage" => {
                hits.begin(emu)?;
                emu.gb.step();
            }
            "BattleCommand_ApplyDamage.done_damage" => {
                hits.end(emu)?;
                emu.gb.step();
            }
            "ResidualDamage" => {
                if actions == 1 {
                    after_first = Some(State::read(emu, Outcome::InProgress, number)?);
                }
                emu.gb.step();
            }
            "HandleBetweenTurnEffects" => {
                before_residual = Some(State::read(emu, Outcome::InProgress, number)?);
                emu.gb.step();
            }
            "HandleEnemyMonFaint" | "HandlePlayerMonFaint" => {
                outcome = if name == "HandleEnemyMonFaint" {
                    Outcome::Won
                } else {
                    Outcome::Lost
                };
                break;
            }
            _ => {
                emu.gb.step();
            }
        }
    }
    emu.reg(Register::SP, sp);
    choices.finish()?;
    let after = State::read(emu, outcome, number)?;
    let before_residual = before_residual.unwrap_or(after);
    Ok(Turn {
        before,
        number,
        opponent_action: Some(opponent),
        after,
        accuracy_checks: choices.checks,
        random_checks: choices.random,
        hits: hits.finish()?,
        messages,
        order: first.map(|_| MoveOrder {
            tie_roll: choices.tie,
        }),
        first: first.context("no move order")?,
        after_first: after_first.unwrap_or(before_residual),
        before_residual,
    })
}
