//! Follow one complete pass through CSE's BattleTurn. The fixture supplies
//! menu choices and random bytes. The game executes the move scripts.
use crate::{Emulator, Messages, Move, Outcome, Side, State, emulator::RETURN};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::{debug::Register, gameboy::Breakpoint};

mod actions;
mod after;
pub(crate) use actions::{reserve, selection};
pub use after::{AfterBattle, Evolution};
pub(crate) use after::{finish, money, stone_effect};
mod capture;
pub use capture::{Capture, ShakeCheck};
mod choices;
mod hits;
pub(crate) use hits::Hits;

pub use actions::{Action, switch};
mod menu;
pub(crate) use choices::Choices;
pub use choices::{AccuracyCheck, EscapeCheck, RandomCheck};
pub use hits::{Hit, Survival};
pub use menu::{FightMenu, MoveRestriction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveOrder {
    /// Signed priority tiers returned by the game's own comparison.
    priorities: [i8; 2],
    pub tie_roll: Option<u8>,
}

impl MoveOrder {
    pub fn priority(self, side: Side) -> i8 {
        self.priorities[side as usize]
    }
}

/// This record contains the results of one turn. Subsequent turns do not change these snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    /// The next opposing species at the moment CSE offers a free switch.
    pub switch_offer: Option<crate::Species>,
    /// The action the opponent chose, including a switch or item that replaced a move. An early exit can prevent this decision.
    pub opponent_action: Option<Action>,
    pub escape_checks: Vec<EscapeCheck>,
    /// The ball effect, if the player tried to capture a Pokémon.
    pub capture: Option<Capture>,
    pub accuracy_checks: Vec<AccuracyCheck>,
    /// Each BattleRandom result with the routine that requested it.
    pub random_checks: Vec<RandomCheck>,
    /// Metronome candidates in draw order, including rejected indexes.
    pub metronome_draws: Vec<u16>,
    /// Unscoped optional bytes actually consumed by this turn, in order.
    pub optional_rolls: Vec<u8>,
    pub(crate) next_seed: Option<u32>,
    pub hits: Vec<Hit>,
    /// The game displays these messages in this turn.
    pub messages: crate::Messages,
    /// Player party slot and move at each learning announcement.
    pub learned_moves: Vec<(u8, Move)>,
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
    let movement = emu.move_from_id(id).context("unknown active move")?;
    Ok((user, movement))
}

// The first group consists only of presentation routines. None of these
// hooks decide damage, effectiveness, order, status or side effects.
pub(crate) const DISPLAY: &[&str] = &[
    "SafeLoadTempTilemapToTilemap",
    "UpdateHPBarBattleHuds",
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
    "Pack_PrintTextNoScroll",
    "ItemActionText",
    "ClearWindowData",
    "Pack_InitGFX",
    "WaitBGMap_DrawPackGFX",
    "Pack_InitColors",
    "ApplyTilemap",
    "AnimateExpBar.LoopBarAnimation",
    "AnimateEndOfExpBar",
    "PrintTempMonStats",
    "WaitPressAorB_BlinkCursor",
    "LoadStandardMenuHeader",
    "ExitMenu",
    "ClearBGPalettes",
    "GetSGBLayout",
    "EnemySwitch_TrainerHud",
    "PlayVictoryMusic",
    "SetUpBattlePartyMenu",
    "_LoadBattleFontsHPBar",
    "PlayerMonFaintedAnimation",
    "EnemyMonFaintedAnimation",
    "SlideBattlePicOut",
    "ClearPalettes",
    "_LoadHPBar",
    "CloseWindow",
    "GetMemSGBLayout",
    "SetDefaultBGPAndOBP",
    "PlayStereoCry",
    "FinishBattleAnim",
    "AnimateFrontpic",
    "GetAnimatedFrontpic",
    "GetEnemyMonFrontpic_DoAnim",
    "NewPokedexEntry",
    "LoadStandardFont",
];
const EVENTS: &[&str] = &[
    "BattleTurn",
    "ParseEnemyAction.skip_load",
    // Let the menu redraw both HUDs before supplying the input. CSE
    // refreshes the enemy's species and temporary gender while drawing.
    "BattleMenu.loop",
    "BattlePack",
    "PokeBallEffect",
    "PokeBallEffect.not_kurt_ball",
    "PokeBallEffect.caught",
    "Random",
    "ChooseMonToUseItemOn",
    "LoadEnemyMon.Happiness",
    "PrintText",
    "MoveSelectionScreen",
    "AIChooseMove",
    "AI_SwitchOrTryItem",
    "AI_Switch",
    "PrintText_UsedItemOn",
    "StdBattleTextbox",
    "BattleTextbox",
    "BattleRandom",
    "GetMovePriority",
    "Battle_PlayerFirst",
    "Battle_EnemyFirst",
    "DoPlayerTurn",
    "DoEnemyTurn",
    "BattleCommand_ApplyDamage.damage",
    "BattleCommand_ApplyDamage.done_damage",
    "HandleBetweenTurnEffects",
    "ResidualDamage",
    "OfferSwitch",
    "PickSwitchMonInBattle",
    "TryToRunAwayFromBattle.fled",
    "WildFled_EnemyFled_LinkBattleCanceled",
    "BattleCommand_Teleport.run_away",
    "CheckWhetherSwitchmonIsPredetermined",
    "ForcePickPartyMonInBattle",
    "PlaceYesNoBox",
    "StaticMenuJoypad",
    "WinTrainerBattle",
    "LostBattle",
];

impl Emulator {
    pub(crate) fn trainer_item(&self, label: &str) -> Result<crate::Item> {
        let index = self.index("Item", self.byte(label)?)?;
        crate::Item::from_index(index, self.gen3).context("unknown trainer item")
    }
}

pub(crate) fn execute(
    emu: &mut Emulator,
    before: State,
    player: Action,
    opponent: Action,
    queued: &mut Choices,
) -> Result<Turn> {
    ensure!(
        before.outcome == Outcome::InProgress,
        "battle already ended"
    );
    let p = actions::selection(emu, &before, Side::Player, player)?;
    let e = actions::selection(emu, &before, Side::Opponent, opponent)?;
    let mut choices = std::mem::take(queued);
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
    let mut learned_moves = Vec::new();
    let mut ball = capture::Throw::default();
    let mut last_ball = false;
    let mut bag = crate::bag::Menu::default();
    let mut hits = hits::Hits::default();
    let mut first = None;
    let mut priorities = Vec::with_capacity(2);
    let mut actions = 0;
    let mut switch_offer = None;
    let mut offer_slot = None;
    let mut asking_switch = false;
    let mut attempted_run = false;
    let mut opponent_action = None;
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
            if ball.caught() {
                outcome = Outcome::Caught;
            } else if last_ball {
                ensure!(
                    emu.byte("wBattleResult")? & 0xf == 2,
                    "the contest did not end in a draw"
                );
                outcome = Outcome::OutOfBalls;
            }
            ensure!(
                outcome != Outcome::InProgress
                    || emu.byte("wBattleEnded")? != 0
                    || emu.byte("wForcedSwitch")? != 0,
                "unexpected return from BattleTurn"
            );
            if outcome == Outcome::InProgress && emu.byte("wForcedSwitch")? != 0 {
                outcome = if matches!(player, Action::Item(_)) || side(emu)? == Side::Opponent {
                    Outcome::Escaped
                } else {
                    Outcome::Fled
                };
            }
            if emu.word("wEnemyMonHP")? == 0 {
                outcome = Outcome::Won;
            }
            break;
        }
        let index = points
            .iter()
            .position(|&p| p == point)
            .context("unknown breakpoint")?;
        if index >= EVENTS.len() {
            last = DISPLAY[index - EVENTS.len()];
            // Load the front picture until it reaches the graphics copy.
            // Fast Ball needs the current species and base stats.
            if ball.record.is_some() && matches!(last, "GetEnemyMonFrontpic" | "DropEnemySub") {
                emu.gb.step();
                continue;
            }
            if last == "PlayBattleAnim" && ball.pending {
                ball.animate(emu, &mut choices)?;
            }
            if last == "WaitBGMap" && ball.caught() {
                // WaitBGMap ends in DelayFrames. The last DelayFrame returns
                // A = 0, which PokeBallEffect increments to get the toss count.
                emu.reg(Register::AF, 0xc0);
                emu.reg(Register::BC, u16::from(emu.gb.inspect().cpu().b) << 8);
            }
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
            "PokeBallEffect" => {
                ball.start(emu)?;
                emu.gb.step();
            }
            "PokeBallEffect.not_kurt_ball" => {
                ball.pending = true;
                emu.gb.step();
            }
            "PokeBallEffect.caught" => {
                ball.success()?;
                emu.gb.step();
            }
            "Random" if ball.before_throw(emu) => {
                ball.check(emu, &mut choices)?;
            }
            "BattleTurn" => {
                ensure!(cpu.sp == sp - 2, "unbalanced turn stack");
                if player == Action::ParkBall && emu.byte("wParkBallsRemaining")? == 0 {
                    // The ROM tests the remaining stock at the top of the
                    // next turn, after the opponent's action and residuals.
                    ensure!(!last_ball, "the game continued after the final Park Ball");
                    last_ball = true;
                    emu.gb.step();
                    continue;
                }
                break;
            }
            "AIChooseMove" if opponent != Action::Auto => {
                if let Some((slot, id)) = e {
                    emu.set("wCurEnemyMoveNum", slot)?;
                    emu.set("wCurEnemyMove", id)?;
                }
                emu.skip_display_call();
            }
            "ParseEnemyAction.skip_load" if opponent == Action::Auto => {
                let code = emu.index("Move", emu.byte("wCurEnemyMove")?)?;
                opponent_action = Some(Action::Move(
                    Move::from_id(code).context("unknown AI move")?,
                ));
                emu.gb.step();
            }
            "BattleMenu.loop" if choices.run_refusal && !attempted_run => {
                attempted_run = true;
                emu.jump("BattleMenu_Run")?;
            }
            "BattleMenu.loop" if player == Action::ParkBall => {
                emu.jump("BattleMenu_Pack")?;
            }
            "BattleMenu.loop" if player == Action::Run => {
                ensure!(
                    !attempted_run,
                    "Run returned to the action menu, choose a fallback"
                );
                attempted_run = true;
                emu.jump("BattleMenu_Run")?;
            }
            "TryToRunAwayFromBattle.fled" => {
                outcome = Outcome::Escaped;
                emu.gb.step();
            }
            "WildFled_EnemyFled_LinkBattleCanceled" => {
                opponent_action = Some(Action::Run);
                outcome = Outcome::Fled;
                emu.gb.step();
            }
            "BattleCommand_Teleport.run_away" => {
                outcome = if side(emu)? == Side::Player {
                    Outcome::Escaped
                } else {
                    Outcome::Fled
                };
                emu.gb.step();
            }
            "BattlePack" => {
                bag.item(emu)?;
            }
            "ChooseMonToUseItemOn" => {
                bag.target(emu)?;
            }
            "MoveSelectionScreen" if emu.byte("wMoveSelectionMenuType")? == 2 => {
                let m = choices
                    .move_choices
                    .pop_front()
                    .context("choose the move to restore")?;
                bag.movement(emu, m)?;
            }
            "BattleMenu.loop" => {
                bag.returned(emu)?;
                if let Some(selection) = choices.refusals.pop_front() {
                    bag.open(emu, selection, true)?;
                    continue;
                }
                if let Action::Item(selection) = player {
                    bag.open(emu, selection, false)?;
                    continue;
                }
                if attempted_run {
                    choices.run_refusal = false;
                }
                if let Action::Switch(slot) = player {
                    emu.set("wCurPartyMon", slot - 1)?;
                    emu.jump("TryPlayerSwitch")?;
                } else {
                    emu.set("wBattlePlayerAction", 0)?;
                    emu.jump("BattleMenu_Fight")?;
                }
            }
            "MoveSelectionScreen" if player == Action::Move(Move::STRUGGLE) && p.is_none() => {
                // MoveSelectionScreen starts with this check, returning Z on Struggle.
                emu.jump("CheckPlayerHasUsableMoves")?;
            }
            "AI_SwitchOrTryItem" => {
                if let Action::Switch(slot) = opponent {
                    emu.set("wEnemySwitchMonIndex", slot)?;
                    emu.jump("AI_TrySwitch")?;
                } else if opponent == Action::Auto {
                    emu.gb.step();
                } else {
                    emu.reg(Register::AF, 0x80);
                    emu.skip_display_call();
                }
            }
            "LoadEnemyMon.Happiness" if emu.byte("wBattleMode")? == 2 => {
                // Supply the class-dependent genetic inputs before CalcMonStats.
                // The trainer loader chooses the party slot and reads HP, moves and status.
                let slot = emu.byte("wCurPartyMon")? + 1;
                if emu.gen3 {
                    emu.write(
                        "wEnemyMonIVs",
                        &emu.read::<6>(&format!("wOTPartyMon{slot}IVs"))?,
                    )?;
                } else {
                    emu.write(
                        "wEnemyMonDVs",
                        &emu.read::<2>(&format!("wOTPartyMon{slot}DVs"))?,
                    )?;
                }
                emu.gb.step();
            }
            "MoveSelectionScreen" => {
                let (slot, id) = p.context("no selection supplied for the player")?;
                emu.set("wCurMoveNum", slot)?;
                emu.set("wCurPlayerMove", id)?;
                emu.reg(Register::AF, 0x80);
                emu.skip_display_call();
            }
            "StdBattleTextbox" | "BattleTextbox" | "PrintText" => {
                record_text(emu, name, &mut messages, &mut learned_moves)?;
            }
            "GetMovePriority" => {
                // CompareMovePriority asks for the player first, then the
                // opponent. Read each return value without changing A or flags.
                let ret = crate::Symbol {
                    bank: emu.byte("hROMBank")?.into(),
                    address: emu.return_address(),
                };
                if emu.rom.nearest(ret.bank, ret.address.saturating_sub(1)) == "CompareMovePriority"
                {
                    emu.until(&[ret.breakpoint()?])?;
                    let tier = emu.gb.inspect().cpu().a;
                    let base = if emu.gen3 { 6 } else { 1 };
                    priorities.push(tier as i8 - base);
                } else {
                    emu.gb.step();
                }
            }
            "AI_Switch" if opponent == Action::Auto => {
                opponent_action = Some(Action::Switch(emu.byte("wEnemySwitchMonIndex")?));
                if !matches!(player, Action::Switch(_)) {
                    first = Some(Side::Opponent);
                }
                emu.gb.step();
            }
            "PrintText_UsedItemOn" if opponent == Action::Auto => {
                let item = emu.trainer_item("wCurEnemyItem")?;
                opponent_action = Some(crate::use_item(item).into());
                if !matches!(player, Action::Switch(_)) {
                    first = Some(Side::Opponent);
                }
                emu.gb.step();
            }
            "BattleRandom" | "Random"
                if name == "BattleRandom"
                    || (opponent == Action::Auto && choices::ai_random(emu)?) =>
            {
                let roll = choices.random(emu)?;
                emu.reg(Register::AF, (u16::from(roll) << 8) | u16::from(cpu.f));
                emu.skip_display_call();
            }
            "Battle_PlayerFirst" | "Battle_EnemyFirst" => {
                if matches!(player, Action::Switch(_)) {
                    after_first = Some(State::read(emu, Outcome::InProgress, number)?);
                }
                first = Some(
                    if matches!(opponent, Action::Switch(_)) && !matches!(player, Action::Switch(_))
                    {
                        Side::Opponent
                    } else if name == "Battle_PlayerFirst" {
                        Side::Player
                    } else {
                        Side::Opponent
                    },
                );
                emu.gb.step();
            }
            "DoPlayerTurn" | "DoEnemyTurn" => {
                // Trainer items and switches replace the attack, so there
                // is no DoEnemyTurn before the player's turn in these cases.
                let acted = matches!(opponent, Action::Switch(_))
                    || matches!(opponent_action, Some(Action::Item(_) | Action::Switch(_)));
                if (actions == 1 || acted && first.is_some()) && after_first.is_none() {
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
                if actions == 1 && after_first.is_none() && first.is_some() {
                    after_first = Some(State::read(emu, Outcome::InProgress, number)?);
                }
                emu.gb.step();
            }
            "HandleBetweenTurnEffects" => {
                before_residual = Some(State::read(emu, Outcome::InProgress, number)?);
                emu.gb.step();
            }
            "CheckWhetherSwitchmonIsPredetermined" => {
                if emu.byte("wEnemySwitchMonIndex")? == 0
                    && (opponent != Action::Auto
                        || !choices.replacements[Side::Opponent as usize].is_empty())
                {
                    emu.set(
                        "wEnemySwitchMonIndex",
                        choices.replacement(emu, Side::Opponent)?,
                    )?;
                }
                emu.gb.step();
            }
            "ForcePickPartyMonInBattle" => {
                let slot = choices.replacement(emu, Side::Player)?;
                emu.set("wCurPartyMon", slot - 1)?;
                emu.reg(Register::AF, 0x80);
                emu.skip_display_call();
            }
            "OfferSwitch" => {
                let id = emu.index("Pokemon", emu.byte("wTempEnemyMonSpecies")?)?;
                switch_offer =
                    Some(crate::Species::from_id(id).context("unknown species in switch offer")?);
                asking_switch = true;
                emu.gb.step();
            }
            "StaticMenuJoypad" => {
                select_forget(emu, &mut choices)?;
            }
            "PlaceYesNoBox" => {
                let yes = if asking_switch {
                    asking_switch = false;
                    offer_slot = choices.offers.pop_front().flatten();
                    offer_slot.is_some()
                } else {
                    let caller = emu.rom.nearest(
                        emu.byte("hROMBank")?.into(),
                        emu.return_address().saturating_sub(1),
                    );
                    match caller {
                        _ if caller.starts_with("PokeBallEffect.") => false,
                        "BugContest_SetCaughtContestMon" => choices
                            .contest_choice
                            .pop_front()
                            .context("choose whether to replace the contest entry")?,
                        "ForgetMove" => choices.learning_prompt(emu, false)?,
                        "LearnMove.cancel" => choices.learning_prompt(emu, true)?,
                        _ if caller.starts_with("AskUseNextPokemon") => {
                            choices.use_next.pop_front().unwrap_or(true)
                        }
                        _ => bail!("unexpected yes/no prompt from {caller}"),
                    }
                };
                answer(emu, yes)?;
            }
            "PickSwitchMonInBattle" => {
                let slot = offer_slot.take().context("no choice for free switch")?;
                actions::reserve(emu, Side::Player, slot)?;
                emu.set("wCurPartyMon", slot - 1)?;
                emu.reg(Register::AF, 0x80);
                emu.skip_display_call();
            }
            "WinTrainerBattle" | "LostBattle" => {
                outcome = if name == "WinTrainerBattle" {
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
    ensure!(
        first.is_some() || outcome != Outcome::InProgress,
        "no move order or battle outcome"
    );
    bag.finish()?;
    choices.finish()?;
    let after = State::read(emu, outcome, number)?;
    let before_residual = before_residual.unwrap_or(after);
    Ok(Turn {
        before,
        number,
        switch_offer,
        opponent_action: opponent_action.or_else(|| {
            first.map(|_| {
                if opponent == Action::Auto && before.opponent.locked_in() {
                    Action::Continue
                } else {
                    opponent
                }
            })
        }),
        after,
        escape_checks: choices.escapes,
        capture: ball.record,
        accuracy_checks: choices.checks,
        random_checks: choices.random,
        metronome_draws: choices.metronome_draws,
        optional_rolls: choices.used_optional,
        next_seed: choices.seed,
        hits: hits.finish()?,
        messages,
        learned_moves,
        order: match priorities.as_slice() {
            [] => None,
            &[a, b] => Some(MoveOrder {
                priorities: [a, b],
                tie_roll: choices.tie,
            }),
            _ => bail!("incomplete move comparison: {priorities:?}"),
        },
        first: first.unwrap_or(Side::Player),
        after_first: after_first.unwrap_or(before_residual),
        before_residual,
    })
}

pub(crate) fn record_text(
    emu: &mut Emulator,
    name: &str,
    messages: &mut Messages,
    learned_moves: &mut Vec<(u8, Move)>,
) -> Result<()> {
    let cpu = emu.gb.inspect().cpu();
    let bank = if name == "StdBattleTextbox" {
        emu.rom.symbol("BattleText")?.bank
    } else {
        emu.byte("hROMBank")?.into()
    };
    let address = u16::from_be_bytes([cpu.h, cpu.l]);
    let text = emu.rom.nearest(bank, address);
    if text == "LearnedMoveText" {
        learned_moves.push((
            emu.byte("wCurPartyMon")? + 1,
            emu.move_from_id(emu.byte("wPutativeTMHMMove")?)?,
        ));
    }
    messages.record(text.to_string());
    let used = emu.rom.symbol("UsedMoveText")?;
    if name == "BattleTextbox" && used.bank == bank && used.address == address {
        messages.announce(current_move(emu)?);
        emu.used_move_text()?;
    } else {
        emu.skip_display_call();
    }

    Ok(())
}
fn select_forget(emu: &mut Emulator, choices: &mut Choices) -> Result<()> {
    let origin = emu.rom.nearest(
        emu.byte("hROMBank")?.into(),
        emu.return_address().saturating_sub(1),
    );
    ensure!(
        origin == "ForgetMove.loop",
        "unexpected selection from {origin}"
    );
    if let Some(slot) = choices.forget_slot(emu)? {
        emu.set("wMenuCursorY", slot)?;
        emu.reg(Register::AF, 0x0100); // A
    } else {
        emu.reg(Register::AF, 0x0200); // B
    }
    emu.skip_display_call();

    Ok(())
}
fn answer(emu: &mut Emulator, yes: bool) -> Result<()> {
    emu.set("wMenuCursorY", if yes { 1 } else { 2 })?;
    emu.reg(Register::AF, if yes { 0x80 } else { 0x10 });
    emu.skip_display_call();

    Ok(())
}
mod opening;
pub use opening::Entry;
