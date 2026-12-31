//! Targeted RNG inputs keep extra critical, tie and accuracy rolls from
//! silently shifting a sequence meant for a different decision.
use crate::{Emulator, Move, Side};
use anyhow::{Result, ensure};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccuracyCheck {
    pub user: Side,
    pub movement: Move,
    pub limit: u8,
    pub roll: u8,
}

/// The byte compared by TryToRunAwayFromBattle. Core accepts equality. Gen3 uses a strict comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscapeCheck {
    pub attempt: u8,
    pub limit: u8,
    pub roll: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomCheck {
    pub caller: String,
    pub roll: u8,
}

#[derive(Default, Debug)]
pub(crate) struct Choices {
    pub metronome_draws: Vec<u16>,
    pub metronome_high: Option<u8>,
    pub seed: Option<u32>,
    pub used_optional: Vec<u8>,
    pub refusals: VecDeque<crate::ItemUse>,
    pub move_choices: VecDeque<Move>,
    pub cancel_evolutions: VecDeque<u8>,
    pub after_rolls: VecDeque<(u8, u8)>,
    pub learning: VecDeque<(Move, Option<Move>)>,
    pub run_refusal: bool,
    pub named: VecDeque<(&'static str, u8)>,
    pub optional_named: VecDeque<(&'static str, u8)>,
    pub escapes: Vec<EscapeCheck>,
    pub offers: VecDeque<Option<u8>>,
    pub use_next: VecDeque<bool>,
    pub escape: VecDeque<u8>,
    pub contest_choice: VecDeque<bool>,
    pub catches: VecDeque<u8>,
    pub shakes: VecDeque<u8>,
    pub replacements: [VecDeque<u8>; 2],
    pub accuracy: [VecDeque<u8>; 2],
    pub critical: [VecDeque<u8>; 2],
    pub variation: [VecDeque<u8>; 2],
    pub effects: [VecDeque<u8>; 2],
    pub ties: VecDeque<u8>,
    pub rolls: VecDeque<u8>,
    pub optional: VecDeque<u8>,
    pub ai_moves: VecDeque<u8>,
    pub ai_switches: VecDeque<u8>,
    pub wild: Option<u8>,
    pub checks: Vec<AccuracyCheck>,
    pub random: Vec<RandomCheck>,
    pub tie: Option<u8>,
}

fn ai_switch(caller: &str) -> bool {
    matches!(
        caller.split('.').next(),
        Some("SwitchRarely" | "SwitchSometimes" | "SwitchOften")
    )
}

// Trainer decisions call Random directly. Limit the hook to these callers
// so capture and other hardware RNG users keep their own behavior.
pub(super) fn ai_random(emu: &Emulator) -> Result<bool> {
    let caller = emu.rom.nearest(
        emu.byte("hROMBank")?.into(),
        emu.return_address().saturating_sub(1),
    );
    Ok(caller.starts_with("AI_") || caller == "AIChooseMove.ChooseMove" || ai_switch(caller))
}

impl Choices {
    pub fn metronome(&mut self, emu: &Emulator, movement: Move) {
        let index = movement.id();
        if emu.rom.crystal.is_some() {
            let byte = u8::try_from(index).expect("Crystal uses one-byte move indexes");
            self.optional_named
                .push_back(("BattleCommand_Metronome.GetMove", byte));
        } else if emu.gen3 {
            for byte in index.to_be_bytes() {
                self.optional_named.push_back(("ChooseRandomMove", byte));
            }
        } else {
            // Core draws a zero-based offset and increments it after validation.
            assert!(
                (1..=256).contains(&index),
                "invalid Core Metronome index {index}"
            );
            self.optional_named
                .push_back(("ChooseRandomMove", (index - 1) as u8));
        }
    }

    pub fn replacement(&mut self, emu: &Emulator, side: Side) -> Result<u8> {
        if let Some(slot) = self.replacements[side as usize].pop_front() {
            super::actions::reserve(emu, side, slot)?;
            return Ok(slot);
        }
        let count = emu.byte(&format!("{}Count", side.names().2))?;
        for slot in 1..=count {
            if slot != side.slot(emu)? && crate::state::party(emu, side, slot)?.can_battle() {
                return Ok(slot);
            }
        }
        anyhow::bail!("no replacement for {side:?}")
    }
    /// A deterministic input stream independent of host time.
    pub(super) fn seeded(&mut self) -> Option<u8> {
        let seed = self.seed.as_mut()?;
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        Some((*seed >> 24) as u8)
    }
    pub fn random(&mut self, emu: &Emulator) -> Result<u8> {
        let bank = u16::from(emu.byte("hROMBank")?);
        let caller = emu
            .rom
            .nearest(bank, emu.return_address().saturating_sub(1));
        let side = super::side(emu)?;
        let i = side as usize;
        let accuracy = caller == "BattleCommand_CheckHit.skip_brightpowder";
        let tie = matches!(
            caller,
            "DetermineMoveOrder.speed_tie" | "DetermineMoveOrder.player_2c"
        );
        let (specific, default) = if self.named.front().is_some_and(|&(name, _)| name == caller) {
            (self.named.pop_front().map(|p| p.1), 0)
        } else if accuracy {
            (self.accuracy[i].pop_front(), 0)
        } else if tie {
            (self.ties.pop_front(), 0)
        } else if caller.starts_with("BattleCommand_Critical.") {
            (self.critical[i].pop_front(), 255)
        } else if caller == "BattleCommand_DamageVariation.loop" {
            (self.variation[i].pop_front(), 255)
        } else if caller == "BattleCommand_EffectChance.got_move_chance" {
            (self.effects[i].pop_front(), 255)
        } else if caller == "TryToRunAwayFromBattle.cant_escape_2" {
            (self.escape.pop_front(), 128)
        } else if matches!(caller, "ParseEnemyAction.loop2" | "AIChooseMove.ChooseMove") {
            (
                self.wild.or_else(|| self.ai_moves.pop_front()),
                self.random.len() as u8,
            )
        } else if ai_switch(caller) {
            (self.ai_switches.pop_front(), 128)
        } else {
            // Vary subsequent unrequested bytes to allow rejection sampling.
            (
                None,
                128u8.wrapping_add((self.random.len() as u8).wrapping_mul(73)),
            )
        };
        let roll = specific
            .or_else(|| self.rolls.pop_front())
            .or_else(|| {
                let i = self
                    .optional_named
                    .iter()
                    .position(|&(name, _)| name == caller)?;
                self.optional_named.remove(i).map(|(_, value)| value)
            })
            .or_else(|| {
                let byte = self.optional.pop_front()?;
                self.used_optional.push(byte);
                Some(byte)
            })
            .or_else(|| self.seeded())
            .unwrap_or(default);
        if caller == "TryToRunAwayFromBattle.cant_escape_2" {
            // Gen3 compares the roll against B. Core loads the last
            // quotient byte after BattleRandom returns.
            let limit = if emu.gen3 {
                emu.gb.inspect().cpu().b
            } else {
                emu.read::<4>("hQuotient")?[3]
            };
            self.escapes.push(EscapeCheck {
                attempt: emu.byte("wNumFleeAttempts")?,
                limit,
                roll,
            });
        }
        if accuracy {
            self.checks.push(AccuracyCheck {
                user: side,
                movement: super::current_move(emu)?.1,
                limit: emu.gb.inspect().cpu().b,
                roll,
            });
        }
        if tie {
            self.tie = Some(roll);
        }
        match caller {
            "BattleCommand_Metronome.GetMove" => self.metronome_draws.push(u16::from(roll)),
            "ChooseRandomMove" if !emu.gen3 => self.metronome_draws.push(u16::from(roll) + 1),
            "ChooseRandomMove" => {
                if let Some(high) = self.metronome_high.take() {
                    self.metronome_draws.push(u16::from_be_bytes([high, roll]));
                } else {
                    self.metronome_high = Some(roll & 1);
                }
            }
            _ => {}
        }
        self.random.push(RandomCheck {
            caller: caller.into(),
            roll,
        });
        Ok(roll)
    }
    fn lesson(&self, emu: &Emulator) -> Result<Option<Move>> {
        let offered = emu.move_from_id(emu.byte("wPutativeTMHMMove")?)?;
        let Some(&(requested, forget)) = self.learning.front() else {
            anyhow::bail!("no choice for learning {offered:?}")
        };
        ensure!(
            requested == offered,
            "expected a choice for {requested:?}, offered {offered:?}"
        );
        Ok(forget)
    }
    pub fn learning_prompt(&mut self, emu: &Emulator, stop: bool) -> Result<bool> {
        let replace = self.lesson(emu)?.is_some();
        if stop {
            ensure!(!replace, "the game cancelled a requested replacement");
            self.learning.pop_front();
        }
        Ok(stop || replace)
    }
    pub fn forget_slot(&mut self, emu: &Emulator) -> Result<Option<u8>> {
        let Some(movement) = self.lesson(emu)? else {
            // Back out of a repeated prompt, e.g. after choosing an HM.
            return Ok(None);
        };
        for (i, id) in emu
            .read::<4>("wListMoves_MoveIndicesBuffer")?
            .into_iter()
            .enumerate()
        {
            if emu.move_from_id(id)? == movement {
                self.learning.pop_front();
                return Ok(Some(i as u8 + 1));
            }
        }
        anyhow::bail!("{movement:?} is not in the move list")
    }

    pub fn finish(&self) -> Result<()> {
        // List only inputs still required, keeping each side's queues distinct.
        let mut unused = Vec::new();
        macro_rules! check {
            ($($field:ident),+ $(,)?) => {$(
                if !self.$field.is_empty() {
                    unused.push(format!("{} {:?}", stringify!($field), self.$field));
                }
            )+};
        }
        check!(
            move_choices,
            learning,
            cancel_evolutions,
            after_rolls,
            refusals,
            named,
            offers,
            use_next,
            escape,
            contest_choice,
            catches,
            shakes,
            rolls,
            ai_moves,
            ai_switches,
            ties,
        );
        if self.run_refusal {
            unused.push("run_refusal".to_owned());
        }
        for side in crate::SIDES {
            for (name, queues) in [
                ("replacements", &self.replacements),
                ("accuracy", &self.accuracy),
                ("critical", &self.critical),
                ("variation", &self.variation),
                ("effects", &self.effects),
            ] {
                let values = &queues[side as usize];
                if !values.is_empty() {
                    unused.push(format!("{side:?} {name} {values:?}"));
                }
            }
        }
        ensure!(
            unused.is_empty(),
            "unused required choices or rolls: {}",
            unused.join(", ")
        );
        Ok(())
    }
}
