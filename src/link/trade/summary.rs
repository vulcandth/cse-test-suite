//! Select STATS on either side and read the record selected by the
//! game's summary screen. The other Game Boy stays at the party menu.
use super::LinkTrade;
use crate::{Member, Result, Side, emulator::RETURN, turn};
use anyhow::{Context, bail, ensure};
use vibe_emu_core::debug::Register;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browse {
    Open,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeSummary {
    pub slot: u8,
    pub member: Member,
}

const EVENTS: &[&str] = &[
    "LinkTradePartymonMenuLoop",
    "LinkTradeOTPartymonMenuLoop",
    "LinkTradeMenu",
    "ScrollingMenuJoypad",
    "StatsScreen_GetJoypad",
    "WaitLinkTransfer",
    "StatsScreen_WaitAnim",
    "StatsScreen_LoadFont",
    "HDMATransferTilemapToWRAMBank3",
    "StatsScreen_InitUpperHalf",
    "StatsScreen_LoadGFX",
    "EggStatsScreen",
    "LowVolume",
    "MaxVolume",
    "InitTradeSpeciesList",
    "InitMG_Mobile_LinkTradePalMap",
    "LoadTradeScreenBorderGFX",
    "SetTradeRoomBGPals",
    "ClearTilemap",
    "ClearScreen",
    "Link_WaitBGMap",
    "LinkTextboxAtHL",
    "PlaceString",
];

impl LinkTrade {
    /// Optionally press Up or Down once, then close the summary with B.
    pub fn summary(
        &mut self,
        console: Side,
        team: Side,
        slot: u8,
        input: Browse,
    ) -> Result<TradeSummary> {
        ensure!(!self.closed, "the Trade Center session has ended");
        ensure!(
            (1..=self.count(console, team)?).contains(&slot),
            "invalid summary slot"
        );
        let b = &mut self.club.units[console as usize];
        let menu = if team == Side::Player {
            "LinkTrade_PlayerPartyMenu"
        } else {
            "LinkTrade_OTPartyMenu"
        };
        let mut hooks = EVENTS
            .iter()
            .chain(turn::DISPLAY)
            .map(|&s| b.rom.symbol(s)?.breakpoint())
            .collect::<Result<Vec<_>>>()?;
        hooks.push(RETURN);
        let sp = b.begin(menu)?;
        let mut selected = false;
        let mut next = match input {
            Browse::Open => None,
            Browse::Up => Some(0x40),
            Browse::Down => Some(0x80),
        };
        let mut current = None;
        for _ in 0..300 {
            let hit = b.until(&hooks).context("viewing a trade summary")?;
            ensure!(hit != RETURN, "left Trade Center during summary");
            let pos = hooks
                .iter()
                .position(|&p| p == hit)
                .context("unknown summary event")?;
            match EVENTS.get(pos).copied().unwrap_or("") {
                "LinkTradePartymonMenuLoop" | "LinkTradeOTPartymonMenuLoop" => {
                    if !selected {
                        b.gb.step();
                        continue;
                    }
                    ensure!(
                        b.gb.inspect().cpu().sp == sp - 2,
                        "unbalanced summary stack"
                    );
                    b.reg(Register::SP, sp);
                    return current.context("summary did not open");
                }
                "LinkTradeMenu" => {
                    selected = true;
                    b.set("wMenuCursorY", slot)?;
                    b.reg(Register::DE, 0x100);
                }
                "ScrollingMenuJoypad" => b.reg(Register::AF, 0x100),
                "StatsScreen_GetJoypad" => {
                    if let Some(key) = next.take() {
                        b.reg(Register::AF, key << 8);
                    } else {
                        ensure!(current.is_none(), "summary did not close");
                        let mut member = Member::read(b, "wTempMon")?;
                        if !b.gen3 {
                            member.is_egg = b.byte("wCurPartySpecies")? == 0xfd;
                        }
                        current = Some(TradeSummary {
                            slot: b.byte("wCurPartyMon")? + 1,
                            member,
                        });
                        b.reg(Register::AF, 0x200);
                    }
                }
                "WaitLinkTransfer" => bail!("unexpected offer during summary"),
                _ => {}
            }
            b.skip_display_call();
        }
        bail!("trade summary did not return to selection")
    }
}
