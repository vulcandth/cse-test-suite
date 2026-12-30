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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomCheck {
    pub caller: String,
    pub roll: u8,
}

#[derive(Default, Debug)]
pub(crate) struct Choices {
    pub accuracy: [VecDeque<u8>; 2],
    pub critical: [VecDeque<u8>; 2],
    pub variation: [VecDeque<u8>; 2],
    pub effects: [VecDeque<u8>; 2],
    pub ties: VecDeque<u8>,
    pub rolls: VecDeque<u8>,
    pub optional: VecDeque<u8>,
    pub wild: Option<u8>,
    pub checks: Vec<AccuracyCheck>,
    pub random: Vec<RandomCheck>,
    pub tie: Option<u8>,
}

impl Choices {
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
        let (specific, default) = if accuracy {
            (self.accuracy[i].pop_front(), 0)
        } else if tie {
            (self.ties.pop_front(), 0)
        } else if caller.starts_with("BattleCommand_Critical.") {
            (self.critical[i].pop_front(), 255)
        } else if caller == "BattleCommand_DamageVariation.loop" {
            (self.variation[i].pop_front(), 255)
        } else if caller == "BattleCommand_EffectChance.got_move_chance" {
            (self.effects[i].pop_front(), 255)
        } else if caller == "ParseEnemyAction.loop2" {
            (self.wild, 0)
        } else {
            // Vary subsequent unrequested bytes to allow rejection sampling.
            (
                None,
                128u8.wrapping_add((self.random.len() as u8).wrapping_mul(73)),
            )
        };
        let roll = specific
            .or_else(|| self.rolls.pop_front())
            .or_else(|| self.optional.pop_front())
            .unwrap_or(default);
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
        self.random.push(RandomCheck {
            caller: caller.into(),
            roll,
        });
        Ok(roll)
    }
    pub fn finish(&self) -> Result<()> {
        ensure!(
            self.rolls.is_empty()
                && self.ties.is_empty()
                && self
                    .accuracy
                    .iter()
                    .chain(&self.critical)
                    .chain(&self.variation)
                    .chain(&self.effects)
                    .all(VecDeque::is_empty),
            "unused required rolls: {self:?}"
        );
        Ok(())
    }
}
