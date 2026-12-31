//! Adapted from pc-test-suite's emulator. Each fixture starts with fresh RAM.
//! No saves, patches, or host-side simulation of battle commands.
use crate::{Result, Rom, SIDES, Side};
use anyhow::{Context, bail, ensure};
use std::sync::Arc;
use vibe_emu_core::{
    Cartridge, GameBoy, Model,
    debug::{CpuSnapshot, Region, Register},
    gameboy::{BankMatch, Breakpoint, RunStop},
};

pub(crate) const RETURN: Breakpoint = Breakpoint {
    address: 0xfffe,
    bank: BankMatch::Any,
};
pub struct Emulator {
    pub(crate) rom: Arc<Rom>,
    pub(crate) gb: GameBoy,
    pub(crate) gen3: bool,
    pub(crate) stock: Vec<crate::bag::Entry>,
    user: Side,
}

impl Emulator {
    /// Elapsed emulator dots, useful for checking that queries do not advance a battle.
    pub fn elapsed_dots(&self) -> u64 {
        self.gb.elapsed_dots()
    }

    pub fn new(profile: &'static str, user: Side) -> Result<Self> {
        let rom = Rom::configured(profile)?;
        let cart = Cartridge::try_from_bytes(rom.bytes.clone())?;
        let gb = GameBoy::with_cartridge(Model::Cgb(Default::default()), cart, None)?;
        let mut b = Self {
            rom,
            gb,
            user,
            gen3: profile == "gen3",
            stock: Vec::new(),
        };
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

    /// Decode an occupied party slot using this game's conversion tables.
    pub fn party_member(&self, side: Side, slot: u8) -> Result<crate::Member> {
        ensure!((1..=6).contains(&slot), "invalid party slot");
        crate::state::party(self, side, slot)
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
    pub fn read<const N: usize>(&self, label: &str) -> Result<[u8; N]> {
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
        let id = self.allocate("Move", index)?;
        ensure!(id != 0, "could not allocate move {index}");
        let dest = self.rom.symbol(&self.user.var("MoveStruct"))?.address;
        self.reg(Register::DE, dest);
        // Original Crystal takes a zero-based offset in A. Switch banks
        // first because Bankswitch itself takes the destination bank in A.
        let input = if self.rom.crystal.is_some() {
            let bank = self.rom.symbol("GetMoveData")?.bank;
            self.reg(Register::AF, bank << 8);
            self.call("Bankswitch")?;
            id - 1
        } else {
            id
        };
        self.reg(Register::AF, u16::from(input) << 8);
        self.call("GetMoveData")?;
        ensure!(
            self.byte(&self.user.var("MoveStructAnimation"))? == id,
            "loaded the wrong move for index {index}"
        );
        Ok(())
    }
    /// Read a one-byte species field through the active game's ID mapping.
    pub fn species_at(&self, label: &str) -> Result<crate::Species> {
        let index = self.index("Pokemon", self.byte(label)?)?;
        crate::Species::from_id(index)
            .with_context(|| format!("{label} has unknown species {index}"))
    }

    pub fn species(&mut self, side: Side, index: u16) -> Result<()> {
        let id = self.allocate("Pokemon", index)?;
        ensure!(id != 0, "could not allocate species {index}");
        self.set(&side.mon("Species"), id)
    }

    /// Read an existing battle move ID without allocating a conversion entry.
    /// An unassigned nonzero ID is an error, distinct from an empty slot.
    pub fn move_from_id(&self, id: u8) -> Result<crate::Move> {
        let index = self.index("Move", id)?;
        crate::Move::from_id(index).with_context(|| format!("unknown move index {index}"))
    }

    /// Decode an ordinary item, a Ball, a Berry or a key item.
    /// TMs and HMs use numbered slots outside the item enum.
    pub fn item_from_id(&self, id: u8) -> Result<crate::Item> {
        let index = self.index("Item", id)?;
        crate::Item::from_index(index, self.gen3)
            .with_context(|| format!("unknown item index {index}"))
    }

    pub(crate) fn index(&self, kind: &str, id: u8) -> Result<u16> {
        if id == 0 {
            return Ok(0);
        }
        if let Some(items) = &self.rom.crystal {
            return items.index(kind, id);
        }
        let name = format!("w{kind}IndexTableEntries");
        let (region, start) = self.rom.symbol(&name)?.ram()?;
        let (_, end) = self.rom.symbol(&format!("{name}End"))?.ram()?;
        let offset = start + 2 * usize::from(id - 1);
        ensure!(offset + 2 <= end, "out-of-range {kind} ID {id}");
        let data = self
            .gb
            .inspect()
            .region(region)
            .context("missing ID table")?;
        let n = u16::from_le_bytes([data[offset], data[offset + 1]]);
        ensure!(n != 0, "unallocated {kind} ID {id}");
        Ok(n)
    }

    pub(crate) fn allocate(&mut self, kind: &str, index: u16) -> Result<u8> {
        if index == 0 {
            return Ok(0);
        }
        if let Some(items) = &self.rom.crystal {
            return items.id(kind, index);
        }
        self.reg(Register::HL, index);
        let id = self.call(&format!("Get{kind}IDFromIndex"))?.a;
        ensure!(
            self.index(kind, id)? == index,
            "failed to resolve {kind} index {index}"
        );
        Ok(id)
    }

    pub(crate) fn reg(&mut self, reg: Register, value: u16) {
        self.gb.edit().set_register(reg, value);
    }

    // Continue from the selected menu branch in the current ROM bank.
    pub(crate) fn jump(&mut self, label: &str) -> Result<()> {
        let target = self.rom.symbol(label)?.breakpoint()?;
        ensure!(
            self.gb.inspect().rom_mapping(target.address) == Some(target.bank),
            "wrong bank for {label}"
        );
        self.reg(Register::PC, target.address);
        Ok(())
    }

    // This text script runs game logic before showing the move name.
    // Verify text_far (command, pointer, bank) and text_asm, then let its
    // CPU callback return to the caller in place of the text renderer.
    pub(crate) fn used_move_text(&mut self) -> Result<()> {
        let label = self.rom.symbol("UsedMoveText")?.breakpoint()?;
        ensure!(
            self.gb.inspect().rom_mapping(label.address) == Some(label.bank),
            "wrong bank for UsedMoveText"
        );
        let mut header = [0; 5];
        self.gb.inspect().read(label.address, &mut header);
        ensure!(
            matches!(header, [0x16, _, _, _, 0x08]),
            "unrecognized UsedMoveText header {header:?}"
        );
        self.reg(Register::PC, label.address + 5);
        Ok(())
    }

    pub(crate) fn begin(&mut self, label: &str) -> Result<u16> {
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

    pub(crate) fn until(&mut self, points: &[Breakpoint]) -> Result<Breakpoint> {
        // Repeated growth-curve divisions in CalcLevel can take several frames.
        let end = self.gb.elapsed_dots() + 120 * 70_224;
        while self.gb.elapsed_dots() < end {
            let result = self.gb.run_until(end - self.gb.elapsed_dots(), points);
            match result.stop {
                RunStop::Breakpoint(hit) => return Ok(hit),
                RunStop::Frame | RunStop::Budget | RunStop::Serial if result.dots > 0 => {}
                stop => {
                    let cpu = self.gb.inspect().cpu();
                    let bank = u16::from(self.byte("hROMBank")?);
                    bail!(
                        "execution stopped: {stop:?} at {bank:02x}:{:04x} in {} with SP={:04x}, return={:04x}",
                        cpu.pc,
                        self.rom.nearest(bank, cpu.pc),
                        cpu.sp,
                        self.return_address()
                    )
                }
            }
        }
        let pc = self.gb.inspect().cpu().pc;
        let bank = u16::from(self.byte("hROMBank")?);
        bail!(
            "timeout at {bank:02x}:{pc:04x} in {}",
            self.rom.nearest(bank, pc)
        )
    }

    /// Call a game routine with CPU inputs. Select the bank before loading A
    /// because Bankswitch itself uses A. Leave stack and return setup to call.
    pub fn call_with(&mut self, label: &str, inputs: &[(Register, u16)]) -> Result<CpuSnapshot> {
        let target = self.rom.symbol(label)?.breakpoint()?;
        if self.gb.inspect().rom_mapping(target.address) != Some(target.bank) {
            let BankMatch::Rom(bank @ 1..=127) = target.bank else {
                bail!("invalid bank for {label}")
            };
            self.reg(Register::AF, bank << 8);
            self.call("Bankswitch")?;
        }
        for &(reg, value) in inputs {
            ensure!(
                !matches!(reg, Register::SP | Register::PC),
                "call controls SP and PC"
            );
            self.reg(reg, value);
        }
        self.call(label)
    }

    pub fn call(&mut self, label: &str) -> Result<CpuSnapshot> {
        let sp = self.begin(label)?;
        self.until(&[RETURN])
            .with_context(|| format!("calling {label}"))?;
        let cpu = self.gb.inspect().cpu();
        ensure!(cpu.sp == sp, "unbalanced stack in {label}");
        Ok(cpu)
    }

    // Run the current subroutine normally, stopping before its caller
    // consumes the result. The caller can be in a banked ROM window.
    fn resume_caller(&mut self) -> Result<u16> {
        let address = self.return_address();
        let bank = self
            .gb
            .inspect()
            .rom_mapping(address)
            .context("caller outside ROM")?;
        let resume = Breakpoint { address, bank };
        ensure!(
            self.until(&[resume, RETURN])? == resume,
            "did not return to the caller"
        );
        Ok(address)
    }

    /// Advance one Day Care step that is due to check for an Egg. Replace
    /// only the final eligibility draw. Core also rolls a new wait time.
    pub fn day_care_roll(&mut self, roll: u8) -> Result<()> {
        let (decision, draw) = if self.gen3 {
            ensure!(roll < 100, "Gen3 Egg roll must be below 100");
            ("DayCareStep.got_odds", "RandomRange")
        } else {
            ("DayCareStep.okay", "Random")
        };
        let decision = self.rom.symbol(decision)?.breakpoint()?;
        let draw = self.rom.symbol(draw)?.breakpoint()?;
        let sp = self.begin("DayCareStep")?;
        ensure!(
            self.until(&[decision, RETURN])? == decision,
            "no Day Care check on this step"
        );
        ensure!(self.until(&[draw, RETURN])? == draw, "missing Egg roll");
        if self.gen3 {
            ensure!(
                self.gb.inspect().cpu().a == 100,
                "unexpected Egg roll range"
            );
        }
        let address = self.resume_caller()?;
        let mut next = [0];
        self.gb.inspect().read(address, &mut next);
        ensure!(next == [0xb8], "expected cp b after the Egg roll");
        self.reg(Register::AF, u16::from(roll) << 8);
        self.until(&[RETURN])?;
        ensure!(
            self.gb.inspect().cpu().sp == sp,
            "unbalanced Day Care stack"
        );
        Ok(())
    }

    /// Offer trainer and party candidates to the Battle Tower. The sampler
    /// adds B to hRandomAdd after each Random call. Control that sum and leave
    /// rejection, conversion, retries and party generation to the game.
    pub fn tower_draws(&mut self, candidates: &[u8]) -> Result<usize> {
        let random = self.rom.symbol("Random")?.breakpoint()?;
        let sp = self.begin("LoadOpponentTrainerAndPokemon")?;
        let mut draws = 0;
        while self.until(&[random, RETURN])? != RETURN {
            let candidate = *candidates
                .get(draws)
                .context("ran out of Tower candidates")?;
            let address = self.resume_caller()?;
            let mut next = [0; 3];
            self.gb.inspect().read(address, &mut next);
            let add = self.rom.symbol("hRandomAdd")?;
            ensure!(
                next == [0xf0, add.address as u8, 0x80],
                "expected hRandomAdd + B"
            );
            self.set(
                "hRandomAdd",
                candidate.wrapping_sub(self.gb.inspect().cpu().b),
            )?;
            draws += 1;
        }
        ensure!(self.gb.inspect().cpu().sp == sp, "unbalanced Tower stack");
        Ok(draws)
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

    pub(crate) fn return_address(&self) -> u16 {
        let sp = self.gb.inspect().cpu().sp;
        let mut ret = [0; 2];
        self.gb.inspect().read(sp, &mut ret);
        u16::from_le_bytes(ret)
    }

    pub(crate) fn skip_display_call(&mut self) {
        let sp = self.gb.inspect().cpu().sp;
        let ret = self.return_address();
        self.reg(Register::SP, sp + 2);
        self.reg(Register::PC, ret);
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
