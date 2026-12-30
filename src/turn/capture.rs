//! PlayBattleAnim normally only displays the move. A ball is special.
//! Run the real GetPokeBallWobble once per request until it reports a
//! catch or an escape. Gen3 uses those calls to decide the result.
use super::Choices;
use crate::{Emulator, Item, emulator::RETURN};
use anyhow::{Context, Result, bail, ensure};
use vibe_emu_core::debug::Register;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShakeCheck {
    pub limit: u8,
    pub roll: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub ball: Item,
    /// None for a blocked throw or when Core bypasses its rate calculation.
    pub rate: Option<u8>,
    /// Core compares this roll to the rate before the first wobble.
    pub roll: Option<u8>,
    /// Only checks that drew a byte, including the first failure.
    pub checks: Vec<ShakeCheck>,
    /// Visible shakes before the ball breaks open or latches.
    pub shakes: u8,
    pub caught: bool,
}

#[derive(Default)]
pub(super) struct Throw {
    pub record: Option<Capture>,
    pub pending: bool,
}

fn random(emu: &mut Emulator, roll: u8) -> Result<()> {
    let flags = emu.gb.inspect().cpu().f;
    emu.set("hRandomSub", roll)?;
    emu.reg(Register::AF, u16::from_be_bytes([roll, flags]));
    emu.skip_display_call();
    Ok(())
}

impl Throw {
    pub fn start(&mut self, emu: &Emulator) -> Result<()> {
        let index = emu.index("Item", emu.byte("wCurItem")?)?;
        self.record = Some(Capture {
            ball: Item::from_index(index, emu.gen3).context("unrecognized ball")?,
            rate: None,
            roll: None,
            checks: Vec::new(),
            shakes: 0,
            caught: false,
        });
        Ok(())
    }
    pub fn before_throw(&self, emu: &Emulator) -> bool {
        if emu.gen3 || self.record.is_none() {
            return false;
        }
        // max_2 and skip_hp_calc share a ROM address.
        emu.byte("hROMBank").is_ok_and(|bank| {
            matches!(
                emu.rom
                    .nearest(u16::from(bank), emu.return_address().saturating_sub(1)),
                "PokeBallEffect.max_2" | "PokeBallEffect.skip_hp_calc"
            )
        })
    }
    pub fn check(&mut self, emu: &mut Emulator, choices: &mut Choices) -> Result<()> {
        let capture = self.record.as_mut().context("missing ball")?;
        let byte = choices
            .catches
            .pop_front()
            .or_else(|| choices.seeded())
            .unwrap_or(255);
        capture.rate = Some(emu.byte("wFinalCatchRate")?);
        capture.roll = Some(byte);
        random(emu, byte)
    }
    pub fn caught(&self) -> bool {
        self.record.as_ref().is_some_and(|c| c.caught)
    }
    pub fn success(&mut self) -> Result<()> {
        self.record.as_mut().context("catch without a ball")?.caught = true;
        Ok(())
    }
    pub fn animate(&mut self, emu: &mut Emulator, choices: &mut Choices) -> Result<()> {
        self.pending = false;
        let capture = self.record.as_mut().context("missing ball")?;
        if emu.gen3 {
            capture.rate = Some(emu.byte("wFinalCatchRate")?);
        }
        let rand = emu.rom.symbol("Random")?.breakpoint()?;
        let bank = emu.byte("hROMBank")?;
        let cpu = emu.gb.inspect().cpu();
        for i in 0..4 {
            let sp = emu.begin("GetPokeBallWobble")?;
            if emu.until(&[RETURN, rand])? == rand {
                let limit = emu.gb.inspect().cpu().b;
                let roll = choices
                    .shakes
                    .pop_front()
                    .or_else(|| choices.seeded())
                    .unwrap_or(255);
                capture.checks.push(ShakeCheck { limit, roll });
                random(emu, roll)?;
                ensure!(
                    emu.until(&[RETURN, rand])? == RETURN,
                    "multiple rolls in one shake"
                );
            }
            let result = emu.gb.inspect().cpu();
            ensure!(result.sp == sp, "unbalanced shake call");
            match result.c {
                0 => {
                    ensure!(i < 3, "ball continued shaking after the fourth check");
                    capture.shakes += 1;
                }
                1 | 2 => break,
                n => bail!("unexpected ball result {n}"),
            }
        }
        // Resume the predef trampoline in the original animation bank.
        emu.call_with("Bankswitch", &[(Register::AF, u16::from(bank) << 8)])?;
        emu.reg(Register::AF, u16::from_be_bytes([cpu.a, cpu.f]));
        emu.reg(Register::BC, u16::from_be_bytes([cpu.b, cpu.c]));
        emu.reg(Register::DE, u16::from_be_bytes([cpu.d, cpu.e]));
        emu.reg(Register::HL, u16::from_be_bytes([cpu.h, cpu.l]));
        Ok(())
    }
}
