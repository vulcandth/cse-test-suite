//! Adapted from pc-test-suite's emulator. Each fixture starts with fresh RAM.
//! No saves, patches, or host-side simulation of battle commands.
use crate::{Result, Rom};
use anyhow::{Context, bail, ensure};
use std::sync::Arc;
use vibe_emu_core::{
    Cartridge, GameBoy, Model,
    debug::{CpuSnapshot, Region, Register},
    gameboy::{BankMatch, Breakpoint, RunStop},
};

const RETURN: Breakpoint = Breakpoint {
    address: 0xfffe,
    bank: BankMatch::Any,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Player,
    Enemy,
}
pub const SIDES: [Side; 2] = [Side::Player, Side::Enemy];

impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::Player => Self::Enemy,
            Self::Enemy => Self::Player,
        }
    }
    pub fn mon(self, field: &str) -> String {
        format!(
            "{}{field}",
            match self {
                Self::Player => "wBattleMon",
                Self::Enemy => "wEnemyMon",
            }
        )
    }
    pub fn var(self, field: &str) -> String {
        format!(
            "{}{field}",
            match self {
                Self::Player => "wPlayer",
                Self::Enemy => "wEnemy",
            }
        )
    }
}

pub struct Battle {
    rom: Arc<Rom>,
    gb: GameBoy,
    user: Side,
}

impl Battle {
    pub fn new(profile: &'static str, user: Side) -> Result<Self> {
        let rom = Rom::configured(profile)?;
        let cart = Cartridge::try_from_bytes(rom.bytes.clone())?;
        let gb = GameBoy::with_cartridge(Model::Cgb(Default::default()), cart, None)?;
        let mut b = Self { rom, gb, user };
        // The emulator models nonzero power-on memory. We bypass the startup
        // routine, so initialize every WRAM bank (including the ID tables).
        for bank in 0..8 {
            b.gb.edit()
                .write_region(Region::WorkRam(bank), 0, &[0; 4096])?;
        }
        b.gb.edit().write_region(Region::HighRam, 0, &[0; 127])?;
        let sp = b.rom.symbol("wStackTop")?.address;
        b.reg(Register::SP, sp);
        b.set("hROMBank", 1)?;
        b.set("hBattleTurn", user as u8)?;
        for side in SIDES {
            b.set(&side.mon("Level"), 50)?;
            for stat in ["Attack", "Defense", "SpclAtk", "SpclDef"] {
                b.put_word(&side.mon(stat), 100)?;
            }
        }
        Ok(b)
    }

    pub fn write(&mut self, label: &str, data: &[u8]) -> Result<()> {
        let (region, offset) = self.rom.symbol(label)?.ram()?;
        self.gb
            .edit()
            .write_region(region, offset, data)
            .with_context(|| format!("writing {label}"))
    }
    pub fn set(&mut self, label: &str, value: u8) -> Result<()> {
        self.write(label, &[value])
    }
    pub fn put_word(&mut self, label: &str, value: u16) -> Result<()> {
        self.write(label, &value.to_be_bytes())
    }
    fn read<const N: usize>(&self, label: &str) -> Result<[u8; N]> {
        let (region, start) = self.rom.symbol(label)?.ram()?;
        self.gb
            .inspect()
            .region(region)
            .and_then(|mem| mem.get(start..start + N))
            .and_then(|s| s.try_into().ok())
            .with_context(|| format!("reading {label}"))
    }
    pub fn byte(&self, label: &str) -> Result<u8> {
        Ok(self.read::<1>(label)?[0])
    }
    pub fn word(&self, label: &str) -> Result<u16> {
        Ok(u16::from_be_bytes(self.read(label)?))
    }

    /// Resolve CSE's 16-bit index through its in-game ID table, then load the ROM move data.
    pub fn load_move(&mut self, index: u16) -> Result<()> {
        self.reg(Register::HL, index);
        let id = self.call("GetMoveIDFromIndex")?.a;
        ensure!(id != 0, "could not allocate move {index}");
        let dest = self.rom.symbol(&self.user.var("MoveStruct"))?.address;
        self.reg(Register::DE, dest);
        self.reg(Register::AF, u16::from(id) << 8);
        self.call("GetMoveData")?;
        Ok(())
    }
    pub fn species(&mut self, side: Side, index: u16) -> Result<()> {
        self.reg(Register::HL, index);
        let id = self.call("GetPokemonIDFromIndex")?.a;
        ensure!(id != 0, "could not allocate species {index}");
        self.set(&side.mon("Species"), id)
    }

    fn reg(&mut self, reg: Register, value: u16) {
        self.gb.edit().set_register(reg, value);
    }

    fn begin(&mut self, label: &str) -> Result<u16> {
        let target = self.rom.symbol(label)?.breakpoint()?;
        let sp = self.gb.inspect().cpu().sp;
        ensure!(
            sp >= self.rom.symbol("wStackBottom")?.address + 4,
            "stack exhausted"
        );
        self.gb.edit().write_u16(sp - 2, RETURN.address)?;
        self.reg(Register::SP, sp - 2);
        if self.gb.inspect().rom_mapping(target.address) == Some(target.bank) {
            self.reg(Register::PC, target.address);
        } else {
            let BankMatch::Rom(bank @ 1..=127) = target.bank else {
                bail!("invalid bank for {label}")
            };
            self.gb.edit().write_u16(sp - 4, target.address)?;
            self.reg(Register::SP, sp - 4);
            self.reg(Register::AF, bank << 8);
            self.reg(Register::PC, self.rom.symbol("Bankswitch")?.address);
        }
        Ok(sp)
    }

    fn until(&mut self, points: &[Breakpoint]) -> Result<Breakpoint> {
        let end = self.gb.elapsed_dots() + 10 * 70_224;
        while self.gb.elapsed_dots() < end {
            let result = self.gb.run_until(end - self.gb.elapsed_dots(), points);
            match result.stop {
                RunStop::Breakpoint(hit) => return Ok(hit),
                RunStop::Frame | RunStop::Budget | RunStop::Serial if result.dots > 0 => {}
                stop => bail!("execution stopped: {stop:?}"),
            }
        }
        bail!("timeout at PC={:04x}", self.gb.inspect().cpu().pc)
    }

    pub fn call(&mut self, label: &str) -> Result<CpuSnapshot> {
        let sp = self.begin(label)?;
        self.until(&[RETURN])
            .with_context(|| format!("calling {label}"))?;
        let cpu = self.gb.inspect().cpu();
        ensure!(cpu.sp == sp, "unbalanced stack in {label}");
        Ok(cpu)
    }

    /// Observe the loaded power just before damage arithmetic consumes it.
    pub fn reversal_power(&mut self) -> Result<u8> {
        self.begin("BattleCommand_ConstantDamage")?;
        let calc = self.rom.symbol("BattleCommand_DamageCalc")?.breakpoint()?;
        ensure!(
            self.until(&[calc, RETURN])? == calc,
            "did not reach damage calculation"
        );
        Ok(self.gb.inspect().cpu().d)
    }

    fn skip_display_call(&mut self) {
        let sp = self.gb.inspect().cpu().sp;
        let mut ret = [0; 2];
        self.gb.inspect().read(sp, &mut ret);
        self.reg(Register::SP, sp + 2);
        self.reg(Register::PC, u16::from_le_bytes(ret));
    }

    /// Run only the HP transaction. Skip the opening frame delay and stop before UI code.
    pub fn substitute(&mut self) -> Result<bool> {
        self.begin("BattleCommand_Substitute")?;
        let delay = self.rom.symbol("BattleCommand_MoveDelay")?.breakpoint()?;
        ensure!(
            self.until(&[delay, RETURN])? == delay,
            "missing Substitute delay"
        );
        self.skip_display_call();
        let success = self.rom.symbol("_CheckBattleScene")?.breakpoint()?;
        let weak = self
            .rom
            .symbol("BattleCommand_Substitute.too_weak_to_sub")?
            .breakpoint()?;
        let existing = self
            .rom
            .symbol("BattleCommand_Substitute.already_has_sub")?
            .breakpoint()?;
        // Gen3 refreshes the HUD after debiting HP, before setting the flag.
        let hud = self.rom.symbol("UpdateHPBarBattleHuds")?.breakpoint()?;
        let mut hit = self.until(&[success, weak, existing, hud, RETURN])?;
        if hit == hud {
            self.skip_display_call();
            hit = self.until(&[success, weak, existing, RETURN])?;
        }
        ensure!(hit != RETURN, "Substitute returned before a decision");
        Ok(hit == success)
    }
}
