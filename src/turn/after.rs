//! Optional continuation of a completed turn through the game's ExitBattle.
//! BattleTurn stops at the trainer result so that turn snapshots can still
//! inspect the combatants. This driver resumes there, then runs the same
//! exit routine as StartBattle, including the party evolution loop.
use super::{Choices, DISPLAY, answer, record_text, select_forget};
use crate::{Emulator, Messages, Move, Outcome, Species, emulator::RETURN};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::{debug::Register, gameboy::Breakpoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evolution {
    pub slot: u8,
    pub from: Species,
    pub to: Species,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AfterBattle {
    pub messages: Messages,
    /// All attempts in order, including canceled ones.
    pub attempts: Vec<Evolution>,
    pub learned_moves: Vec<(u8, Move)>,
    pub money: u32,
    pub savings: u32,
    pub coins: u32,
    pub rolls: Vec<(u8, u8)>,
}

const EVENTS: &[&str] = &[
    "StdBattleTextbox",
    "BattleTextbox",
    "PrintText",
    "PrintTextboxText",
    "EvolutionAnimation.AnimationSequence",
    "ChooseMonToUseItemOn",
    "JoyTextDelay",
    "StaticMenuJoypad",
    "PlaceYesNoBox",
    "Random",
    "BattleRandom",
];
const VISUALS: &[&str] = &[
    "RestartMapMusic",
    "PlayMusic",
    "PlayMonCry",
    "GetSGBLayout",
    "ClearSpriteAnims",
    "ClearTilemap",
    "ClearBox",
    "PrintWinLossText",
    "BattleTowerText",
    "BattleWinSlideInEnemyTrainerFrontpic",
    "EvolutionAnimation.GetSGBLayout",
    "EvolutionAnimation.PlaceFrontpic",
    "EvolutionAnimation.LoadFrontpic",
    "EvolutionAnimation.ReplaceFrontpic",
    "EvolutionAnimation.PlayEvolvedSFX",
];

pub(crate) fn money(emu: &Emulator, label: &str) -> Result<u32> {
    let [a, b, c] = emu.read(label)?;
    Ok(u32::from_be_bytes([0, a, b, c]))
}

pub(crate) fn finish(
    emu: &mut Emulator,
    outcome: Outcome,
    choices: Choices,
) -> Result<AfterBattle> {
    let before = match outcome {
        Outcome::Won if emu.byte("wBattleMode")? == 2 => Some("WinTrainerBattle"),
        Outcome::Lost => Some("LostBattle"),
        _ => None,
    };
    run(emu, before.into_iter().chain(["ExitBattle"]), choices, None)
}

pub(crate) fn stone_effect(emu: &mut Emulator, menu: &mut crate::bag::Menu) -> Result<()> {
    run(emu, ["DoItemEffect"], Choices::default(), Some(menu))?;
    Ok(())
}

fn run(
    emu: &mut Emulator,
    routines: impl IntoIterator<Item = &'static str>,
    mut choices: Choices,
    mut menu: Option<&mut crate::bag::Menu>,
) -> Result<AfterBattle> {
    let mut result = AfterBattle::default();
    let labels = EVENTS
        .iter()
        .chain(VISUALS)
        .chain(DISPLAY)
        .copied()
        .collect::<Vec<_>>();
    let mut stops = labels
        .iter()
        .map(|k| emu.rom.symbol(k)?.breakpoint())
        .collect::<Result<Vec<Breakpoint>>>()?;
    stops.push(RETURN);
    for routine in routines {
        let sp = emu.begin(routine)?;
        let mut last = routine;
        for n in 0..10000 {
            ensure!(n < 9999, "{routine} did not return after {last}");
            let point = emu
                .until(&stops)
                .with_context(|| format!("in {routine} after {last}"))?;
            if point == RETURN {
                break;
            }
            let index = stops
                .iter()
                .position(|&s| s == point)
                .context("missing exit hook")?;
            last = labels[index];
            if index >= EVENTS.len() {
                emu.skip_display_call();
                continue;
            }
            let cpu = emu.gb.inspect().cpu();
            match last {
                "StdBattleTextbox" | "BattleTextbox" | "PrintText" | "PrintTextboxText" => {
                    record_text(emu, last, &mut result.messages, &mut result.learned_moves)?;
                }
                "EvolutionAnimation.AnimationSequence" => {
                    result.attempts.push(Evolution {
                        slot: emu.byte("wCurPartyMon")? + 1,
                        from: emu.species_at("wEvolutionOldSpecies")?,
                        to: emu.species_at("wEvolutionNewSpecies")?,
                    });
                    emu.gb.step();
                }
                "ChooseMonToUseItemOn" => menu
                    .as_mut()
                    .context("unexpected party item prompt")?
                    .target(emu)?,
                "JoyTextDelay" => {
                    let slot = emu.byte("wCurPartyMon")? + 1;
                    let cancel = choices.cancel_evolutions.front() == Some(&slot);
                    if cancel {
                        choices.cancel_evolutions.pop_front();
                    }
                    emu.set("hJoyDown", if cancel { 2 } else { 0 })?;
                    emu.skip_display_call();
                }
                "StaticMenuJoypad" => select_forget(emu, &mut choices)?,
                "PlaceYesNoBox" => {
                    let caller = emu.rom.nearest(
                        emu.byte("hROMBank")?.into(),
                        emu.return_address().saturating_sub(1),
                    );
                    let stop = match caller {
                        "ForgetMove" => false,
                        "LearnMove.cancel" => true,
                        _ => bail!("unexpected prompt from {caller}"),
                    };
                    answer(emu, choices.learning_prompt(emu, stop)?)?;
                }
                "Random" => {
                    let (add, sub) = choices.after_rolls.pop_front().unwrap_or((255, 255));
                    result.rolls.push((add, sub));
                    emu.set("hRandomAdd", add)?;
                    emu.set("hRandomSub", sub)?;
                    emu.reg(Register::AF, (u16::from(add) << 8) | u16::from(cpu.f));
                    emu.skip_display_call();
                }
                "BattleRandom" => {
                    // Keep the post-battle roaming update out of ordinary tests.
                    emu.reg(Register::AF, 0xff00 | u16::from(cpu.f));
                    emu.skip_display_call();
                }
                _ => unreachable!(),
            }
        }
        ensure!(
            emu.gb.inspect().cpu().sp == sp,
            "unbalanced return from {routine}"
        );
    }
    choices.finish()?;
    result.money = money(emu, "wMoney")?;
    result.savings = money(emu, "wMomsMoney")?;
    result.coins = money(emu, "wPayDayMoney")?;
    Ok(result)
}
