//! Record the direct damage from each strike while the game runs.
use super::current_move;
use crate::{Emulator, Move, Side, Type};
use anyhow::{Context, Result, bail, ensure};

/// The effect that prevented the target from fainting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Survival {
    Endure,
    FocusBand,
}

/// One strike in the order of execution. Recoil and residual damage have no entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub user: Side,
    pub movement: Move,
    /// Type in the active move record when the game applies damage.
    pub move_type: Type,
    pub target: Side,
    pub target_slot: u8,
    pub critical: bool,
    pub survival: Option<Survival>,
    pub hit_substitute: bool,
    pub hp_before: u16,
    /// HP immediately after damage and before a healing item can activate.
    pub hp_after: u16,
    /// HP at the end of the damage routine. CSE checks berries separately.
    pub hp_after_items: u16,
    pub substitute_before: u16,
    pub substitute_after: u16,
}

impl Hit {
    /// HP that the target lost to this strike.
    pub fn damage(&self) -> u16 {
        self.hp_before.saturating_sub(self.hp_after)
    }

    /// HP that the substitute lost to this strike.
    pub fn substitute_damage(&self) -> u16 {
        self.substitute_before.saturating_sub(self.substitute_after)
    }
}

#[derive(Default)]
pub(crate) struct Hits {
    active: Option<Hit>,
    complete: Vec<Hit>,
}

impl Hits {
    pub(crate) fn begin(&mut self, emu: &Emulator) -> Result<()> {
        ensure!(self.active.is_none(), "overlapping strikes");
        let (user, movement) = current_move(emu)?;
        let field = format!("{}MoveStructType", user.names().1);
        let value = emu.byte(&field)?;
        let move_type = Type::from_id(value)
            .with_context(|| format!("invalid move type {value} for {movement:?} in {field}"))?;
        let target = user.other();
        let (mon, prefix, _) = target.names();
        let hp = emu.word(&format!("{mon}HP"))?;
        let sub = crate::state::substitute_hp(emu, prefix)?;
        let critical = emu.byte("wCriticalHit")? != 0;
        // BattleCommand_applydamage puts the survival code in B before the call.
        let survival = match emu.gb.inspect().cpu().b {
            0 => None,
            1 => Some(Survival::Endure),
            2 => Some(Survival::FocusBand),
            code => bail!("unknown survival code {code}"),
        };
        self.active = Some(Hit {
            user,
            movement,
            move_type,
            target,
            target_slot: target.slot(emu)?,
            critical,
            hit_substitute: sub > 0,
            survival,
            hp_before: hp,
            hp_after: hp,
            hp_after_items: hp,
            substitute_before: sub,
            substitute_after: sub,
        });
        Ok(())
    }

    pub(crate) fn end(&mut self, emu: &Emulator) -> Result<()> {
        let mut hit = self
            .active
            .take()
            .context("damage returned without a strike")?;
        let (mon, prefix, _) = hit.target.names();
        hit.hp_after = emu.word(&format!("{mon}HP"))?;
        hit.hp_after_items = hit.hp_after;
        hit.substitute_after = crate::state::substitute_hp(emu, prefix)?;
        // Endure or Focus Band at 1 HP can leave the target untouched.
        // Keep these strikes, while still excluding a miss or immunity.
        let spared = hit.hp_before == 1
            && hit.movement == crate::moves::FALSE_SWIPE
            && emu.byte("wAttackMissed")? == 0;
        if hit.damage() > 0 || hit.substitute_damage() > 0 || hit.survival.is_some() || spared {
            self.complete.push(hit);
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<Vec<Hit>> {
        ensure!(self.active.is_none(), "unfinished strike");
        Ok(self.complete)
    }
}
