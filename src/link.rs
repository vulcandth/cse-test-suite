//! Two independent CGBs connected in memory. The game on each end
//! runs its serial interrupt. No bytes are written into receive buffers.
mod battle;
mod trade;
use crate::{Emulator, Result, SIDES, Side, emulator::RETURN};
use anyhow::{Context, bail, ensure};
pub use battle::{LinkAction, LinkBattle, LinkExchange, LinkRandom, LinkScore, LinkTurn, LinkView};
use std::sync::{
    Arc,
    atomic::{AtomicU16, Ordering},
};
pub use trade::{
    Browse, LinkTrade, TradeChoice, TradeDecision, TradeExchange, TradeResult, TradeSummary,
    TradeView,
};
use vibe_emu_core::{
    gameboy::{Breakpoint, RunStop},
    serial::LinkPort,
};

const FRAME: u64 = 70_224;
const EMPTY: u16 = 256;

/// One completed transfer. The player provides the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkByte {
    pub player: u8,
    pub opponent: Option<u8>,
}

#[derive(Clone)]
struct Port(Arc<AtomicU16>);

impl Port {
    fn attach(emu: &mut Emulator) -> Self {
        let port = Self(Arc::new(AtomicU16::new(EMPTY)));
        emu.gb.replace_link(Box::new(port.clone()));
        port
    }

    fn offer(&self, byte: u8) {
        self.0.store(u16::from(byte), Ordering::Relaxed);
    }
}

impl LinkPort for Port {
    fn requires_instruction_polling(&self) -> bool {
        false
    }
    fn transfer(&mut self, outgoing: u8) -> u8 {
        self.try_transfer(outgoing).unwrap_or(0xff)
    }
    fn try_transfer(&mut self, _: u8) -> Option<u8> {
        self.0.swap(EMPTY, Ordering::Relaxed).try_into().ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRoom {
    TradeCenter,
    Colosseum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Lobby,
    Refused,
    Admitted(LinkRoom),
    Received(LinkRoom),
    SentOut,
}

pub struct CableClub {
    stage: Stage,
    units: [Emulator; 2],
    ports: [Port; 2],
    pending: Option<LinkByte>,
    bytes: Vec<LinkByte>,
}

impl CableClub {
    /// Supply two independent rosters. The player approaches the
    /// receptionist first and supplies the internal clock. Both start
    /// with an empty Colosseum record.
    pub fn new(mut player: Emulator, mut opponent: Emulator) -> Result<Self> {
        for b in [&mut player, &mut opponent] {
            b.write("sLinkBattleStats", &[0; 96])?;
        }
        Self::with_records(player, opponent)
    }

    /// Start the same session with the Colosseum records already in SRAM.
    pub fn with_records(mut player: Emulator, mut opponent: Emulator) -> Result<Self> {
        for b in [&mut player, &mut opponent] {
            b.call("WriteOAMDMACodeToHRAM")?;
            b.call("InitSound")?;
            b.set("hSerialConnectionStatus", 0xff)?;
            b.put_word("wLinkByteTimeout", 0x0050)?;
            let mut hw = b.gb.edit();
            hw.write(0xffff, 9)?; // VBlank and serial
            hw.write(0xff0f, 0)?;
            hw.write(0xff02, 0)?;
            // The game's placeholder joypad ISR consists of RETI.
            b.call("Joypad")?;
        }
        let ports = [Port::attach(&mut player), Port::attach(&mut opponent)];
        Ok(Self {
            stage: Stage::Lobby,
            units: [player, opponent],
            ports,
            pending: None,
            bytes: vec![],
        })
    }

    pub fn emulator(&self, side: Side) -> &Emulator {
        &self.units[side as usize]
    }
    pub fn bytes(&self) -> &[LinkByte] {
        &self.bytes
    }

    fn exchange(&mut self) -> Result<()> {
        let [clock, peer] = &mut self.units;
        let serial = clock.gb.inspect().serial();
        if self.pending.is_none() && serial.active && serial.external_byte.is_none() {
            let tx = LinkByte {
                player: serial.data,
                opponent: peer.gb.pending_external_byte(),
            };
            self.ports[0].offer(tx.opponent.unwrap_or(0xff));
            self.pending = Some(tx);
        } else if !serial.active
            && let Some(tx) = self.pending.take()
        {
            if let Some(reply) = tx.opponent {
                ensure!(
                    peer.gb.pending_external_byte() == Some(reply),
                    "peer changed an active transfer"
                );
                self.ports[1].offer(tx.player);
                peer.gb.clock_link(8);
                ensure!(
                    peer.gb.pending_external_byte().is_none(),
                    "external byte still active"
                );
            }
            self.bytes.push(tx);
        }
        Ok(())
    }

    fn location(&self, side: Side) -> String {
        let b = self.emulator(side);
        let cpu = b.gb.inspect().cpu();
        let bank = if cpu.pc < 0x4000 {
            0
        } else {
            u16::from(b.byte("hROMBank").unwrap_or_default())
        };
        let name = b.rom.nearest(bank, cpu.pc);
        format!(
            "{side:?} {bank:02x}:{:04x} in {name} SP={:04x} serial={:?}",
            cpu.pc,
            cpu.sp,
            b.gb.inspect().serial()
        )
    }

    fn run(&mut self, phase: &str, stops: &[Breakpoint], frames: u32) -> Result<()> {
        self.play(phase, stops, frames, |_, _, hit| {
            ensure!(hit == stops[0], "unexpected link breakpoint {hit:?}");
            Ok(true)
        })
    }
    fn play(
        &mut self,
        phase: &str,
        stops: &[Breakpoint],
        frames: u32,
        handle: impl FnMut(usize, &mut Emulator, Breakpoint) -> Result<bool>,
    ) -> Result<()> {
        self.drive(stops, frames, handle).with_context(|| {
            format!(
                "{phase} after {} bytes, {} / {}",
                self.bytes.len(),
                self.location(Side::Player),
                self.location(Side::Opponent)
            )
        })
    }

    fn drive(
        &mut self,
        stops: &[Breakpoint],
        frames: u32,
        mut handle: impl FnMut(usize, &mut Emulator, Breakpoint) -> Result<bool>,
    ) -> Result<()> {
        let base = self.units.each_ref().map(Emulator::elapsed_dots);
        let mut elapsed = [0; 2];
        let mut done = [false; 2];
        let mut events = 0;
        let limit = FRAME * u64::from(frames);
        while !done[0] || !done[1] {
            let i = usize::from(done[0] || (!done[1] && elapsed[1] < elapsed[0]));
            ensure!(elapsed[i] < limit, "link timeout after {frames} frames");
            let slice = if self.pending.is_some() { 1 } else { 512 };
            let budget = slice.min(limit - elapsed[i]);
            let b = &mut self.units[i];
            let out = b.gb.run_until(budget, stops);
            elapsed[i] = b.elapsed_dots() - base[i];
            match out.stop {
                RunStop::Breakpoint(hit) => {
                    events += 1;
                    ensure!(events < 20000, "too many link events");
                    done[i] =
                        handle(i, b, hit).with_context(|| format!("{:?} console", SIDES[i]))?;
                    elapsed[i] = b.elapsed_dots() - base[i];
                }
                RunStop::Budget | RunStop::Frame | RunStop::Serial if out.dots > 0 => (),
                other => bail!("{:?} stopped at {other:?}", SIDES[i]),
            }
            self.exchange()?;
        }
        Ok(())
    }

    fn both(&mut self, label: &str) -> Result<()> {
        let [a, b] = &mut self.units;
        let sp = [a.begin(label)?, b.begin(label)?];
        let lost = a.rom.symbol("SerialDisconnected")?.breakpoint()?;
        self.run(label, &[RETURN, lost], 180)?;
        ensure!(
            self.units.each_ref().map(|b| b.gb.inspect().cpu().sp) == sp,
            "unbalanced stack after {label}"
        );
        Ok(())
    }

    pub fn enter(&mut self, player: LinkRoom, opponent: LinkRoom) -> Result<[bool; 2]> {
        ensure!(self.stage == Stage::Lobby, "room already requested");
        self.stage = Stage::Refused;
        for (b, room) in self.units.iter_mut().zip([player, opponent]) {
            b.call(match room {
                LinkRoom::TradeCenter => "SetBitsForLinkTradeRequest",
                LinkRoom::Colosseum => "SetBitsForBattleRequest",
            })?;
        }
        let [a, b] = &mut self.units;
        let stacks = [
            a.begin("WaitForLinkedFriend")?,
            b.begin("WaitForLinkedFriend")?,
        ];
        // The first console has waited three frames. The other has
        // armed its port and is still waiting for its first VBlank.
        a.until(&[a
            .rom
            .symbol("WaitForLinkedFriend.no_link_action")?
            .breakpoint()?])?;
        b.until(&[b.rom.symbol("DelayFrame")?.breakpoint()?])?;
        self.run("WaitForLinkedFriend", &[RETURN], 120)?;
        for (i, unit) in self.units.iter().enumerate() {
            ensure!(
                unit.gb.inspect().cpu().sp == stacks[i],
                "unbalanced connection stack"
            );
            ensure!(unit.byte("wScriptVar")? == 1, "no connection");
        }
        // The receptionist requires a save. Only the party block is
        // read back by the Colosseum at the end of the battle.
        for b in &mut self.units {
            b.call("SavePokemonData")?;
        }
        self.both("CheckLinkTimeout_Receptionist")?;
        for unit in &self.units {
            ensure!(unit.byte("wScriptVar")? == 1, "receptionist timed out");
        }
        self.both("CheckBothSelectedSameRoom")?;
        let [a, b] = &self.units;
        let accepted = [a.byte("wScriptVar")? == 1, b.byte("wScriptVar")? == 1];
        if accepted == [true, true] {
            ensure!(player == opponent, "accepted different room requests");
            // The two older comparison games have no gender packet.
            if a.rom.symbol("CheckOtherPlayerGender").is_ok() {
                self.both("CheckOtherPlayerGender")?;
            }
            self.stage = Stage::Admitted(player);
        }
        self.both("DelayFrame")?;
        Ok(accepted)
    }

    pub fn exchange_parties(&mut self) -> Result<()> {
        self.exchange_seeded(None)
    }
    fn exchange_seeded(&mut self, seed: Option<[u8; 10]>) -> Result<()> {
        let Stage::Admitted(room) = self.stage else {
            bail!("choose matching rooms first")
        };
        let mode = if room == LinkRoom::Colosseum { 3 } else { 2 };
        for b in &self.units {
            ensure!(b.byte("wLinkMode")? == mode, "wrong room after reception");
        }
        let end = if mode == 3 {
            "ClearScreen"
        } else {
            "Gen2ToGen2LinkComms.ready_to_trade"
        };
        let [a, b] = &mut self.units;
        let stacks = [
            a.begin("Gen2ToGen2LinkComms")?,
            b.begin("Gen2ToGen2LinkComms")?,
        ];
        let pts = [
            a.rom.symbol(end)?.breakpoint()?,
            a.rom.symbol("LinkTimeout")?.breakpoint()?,
            a.rom.symbol("SerialDisconnected")?.breakpoint()?,
            RETURN,
            a.rom.symbol("CheckLinkTimeout_Gen2")?.breakpoint()?,
        ];
        self.play("party exchange", &pts, 600, |i, b, hit| {
            if hit == pts[4] {
                if let (0, Some(values)) = (i, seed) {
                    b.write("wLinkBattleRNs", &values)?;
                }
                b.gb.step();
                return Ok(false);
            }
            ensure!(hit == pts[0], "party transfer stopped at {hit:?}");
            Ok(true)
        })?;
        ensure!(self.pending.is_none(), "unfinished party transfer");
        for (b, sp) in self.units.iter_mut().zip(stacks) {
            let depth = if mode == 3 { 4 } else { 2 };
            ensure!(
                b.gb.inspect().cpu().sp == sp - depth,
                "wrong link stack depth"
            );
            b.reg(vibe_emu_core::debug::Register::SP, sp);
        }
        self.stage = Stage::Received(room);
        Ok(())
    }
    pub fn party(&self, console: Side, team: Side, slot: u8) -> Result<crate::Member> {
        self.emulator(console).party_member(team, slot)
    }
}
