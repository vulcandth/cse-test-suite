//! Run a pair of Trade Center menus and the post-trade save in each game.
mod mail;
mod summary;
use super::{CableClub, LinkByte, LinkRoom, Stage};
use crate::{Emulator, Member, Result, Side, emulator::RETURN, turn};
use anyhow::{Context, bail, ensure};
pub use summary::{Browse, TradeSummary};
use vibe_emu_core::debug::Register;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TradeDecision {
    Accept,
    Cancel,
    Back,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TradeChoice {
    Offer(u8, TradeDecision),
    Withdraw(u8),
    Exit,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct TradeExchange {
    pub sent: u8,
    pub received: u8,
}

#[derive(Debug, Clone, Default)]
pub struct TradeView {
    pub exchanges: Vec<TradeExchange>,
    pub messages: Vec<&'static str>,
    pub saves: usize,
    /// Raw, terminated game names in the local and offered order.
    pub prompt: Option<[[u8; 11]; 2]>,
}

#[derive(Debug)]
pub struct TradeResult {
    views: [TradeView; 2],
    pub bytes: Vec<LinkByte>,
    pub completed: bool,
    pub closed: bool,
}

impl TradeResult {
    pub fn view(&self, console: Side) -> &TradeView {
        &self.views[console as usize]
    }
}

pub struct LinkTrade {
    club: CableClub,
    closed: bool,
}

impl CableClub {
    pub fn trade_center(mut self) -> Result<LinkTrade> {
        let room = LinkRoom::TradeCenter;
        ensure!(
            self.enter(room, room)? == [true; 2],
            "Trade Center request refused"
        );
        self.exchange_parties()?;
        Ok(LinkTrade {
            club: self,
            closed: false,
        })
    }
}

const EVENTS: &[&str] = &[
    "InitTradeMenuDisplay",
    "LinkTradePartymonMenuLoop",
    "LinkTradeMenu",
    "ScrollingMenuJoypad",
    "WaitLinkTransfer.acknowledge",
    "SaveAfterLinkTrade",
    "PrintTextboxTextAt",
    "PlaceString",
    "LinkTradePartymonMenuCheckCancel.loop1",
    "ExitLinkCommunications",
    "Gen2ToGen2LinkComms",
    "SerialDisconnected",
    "LinkTimeout",
    "DelayFrames",
    "JoyTextDelay",
];
const DISPLAY: &[&str] = &[
    "InitTradeSpeciesList",
    "InitMG_Mobile_LinkTradePalMap",
    "LoadTradeScreenBorderGFX",
    "SetTradeRoomBGPals",
    "PlaceHollowCursor",
    "Link_WaitBGMap",
    "LinkTextboxAtHL",
    "LinkTradePlaceArrow",
    "PlaceWaitingText",
    "TradeAnimation",
    "TradeAnimationPlayer2",
    "LoadFontsBattleExtra",
    "ClearTilemap",
    "ClearScreen",
    "PrintText",
    "PrintTextboxText",
    "PlayMusic",
    "PlayMonCry",
    "ClearSpriteAnims",
    "ClearBox",
    "EvolutionAnimation.GetSGBLayout",
    "EvolutionAnimation.PlaceFrontpic",
    "EvolutionAnimation.LoadFrontpic",
    "EvolutionAnimation.ReplaceFrontpic",
    "EvolutionAnimation.PlayEvolvedSFX",
];
const TEXTS: &[&str] = &[
    "LinkAskTradeForText",
    "String_TradeCompleted",
    "String_TooBadTheTradeWasCanceled",
    "LinkTrade_TradeStatsMenu.LinkTradeCantBattleText",
    "LinkTrade_TradeStatsMenu.LinkAbnormalMonText",
];

#[derive(Default)]
struct Menu {
    started: bool,
    selected: bool,
    choices: u8,
    completed: bool,
    closed: bool,
    view: TradeView,
}

impl LinkTrade {
    pub fn emulator(&self, side: Side) -> &Emulator {
        self.club.emulator(side)
    }
    pub fn party(&self, console: Side, team: Side, slot: u8) -> Result<Member> {
        self.club.party(console, team, slot)
    }
    pub fn count(&self, console: Side, team: Side) -> Result<u8> {
        self.emulator(console)
            .byte(&format!("{}Count", team.names().2))
    }
    /// Return both machines so a test can exercise the game's save loaders.
    pub fn into_consoles(self) -> [Emulator; 2] {
        self.club.units
    }
    pub fn trade(&mut self, player: u8, opponent: u8) -> Result<TradeResult> {
        self.offer(
            TradeChoice::Offer(player, TradeDecision::Accept),
            TradeChoice::Offer(opponent, TradeDecision::Accept),
        )
    }
    pub fn finish(&mut self) -> Result<TradeResult> {
        self.offer(TradeChoice::Exit, TradeChoice::Exit)
    }
    pub fn offer(&mut self, player: TradeChoice, opponent: TradeChoice) -> Result<TradeResult> {
        ensure!(!self.closed, "the Trade Center session has ended");
        let plan = [player, opponent];
        ensure!(
            matches!(player, TradeChoice::Withdraw(_))
                == matches!(opponent, TradeChoice::Withdraw(_)),
            "both players must return to selection"
        );
        for (side, choice) in crate::SIDES.into_iter().zip(plan) {
            if let TradeChoice::Offer(slot, _) | TradeChoice::Withdraw(slot) = choice {
                ensure!(
                    (1..=self.count(side, Side::Player)?).contains(&slot),
                    "invalid {side:?} offer"
                );
            }
        }
        let start = self.club.bytes.len();
        let [a, b] = &mut self.club.units;
        let labels: Vec<_> = EVENTS
            .iter()
            .chain(DISPLAY)
            .chain(turn::DISPLAY)
            .copied()
            .filter(|s| *s != "DelayFrame")
            .collect();
        let mut hooks = labels
            .iter()
            .map(|&s| a.rom.symbol(s)?.breakpoint())
            .collect::<Result<Vec<_>>>()?;
        hooks.push(RETURN);
        let texts = TEXTS
            .iter()
            .map(|&s| Ok((a.rom.symbol(s)?.address, s)))
            .collect::<Result<Vec<_>>>()?;
        let sp = [
            a.begin("InitTradeMenuDisplay")?,
            b.begin("InitTradeMenuDisplay")?,
        ];
        let mut menus = [Menu::default(), Menu::default()];
        self.club.play("Trade Center", &hooks, 600, |i, b, hit| {
            let m = &mut menus[i];
            let cpu = b.gb.inspect().cpu();
            let pos = hooks
                .iter()
                .position(|&point| point == hit)
                .context("unrecognized trade event")?;
            let name = *labels.get(pos).context("unexpected end of Trade Center")?;
            match name {
                "SerialDisconnected" | "LinkTimeout" => bail!("trade ended in {name}"),
                "InitTradeMenuDisplay" if !m.started => {
                    m.started = true;
                    b.gb.step();
                }
                "InitTradeMenuDisplay"
                | "LinkTradePartymonMenuCheckCancel.loop1"
                | "ExitLinkCommunications"
                | "Gen2ToGen2LinkComms" => {
                    m.closed = name == "ExitLinkCommunications";
                    m.completed = name == "Gen2ToGen2LinkComms";
                    ensure!(cpu.sp == sp[i] - 2, "unbalanced stack at {name}");
                    b.reg(Register::SP, sp[i]);
                    return Ok(true);
                }
                "LinkTradePartymonMenuLoop" => {
                    if m.selected && matches!(plan[i], TradeChoice::Withdraw(_)) {
                        ensure!(cpu.sp == sp[i] - 2, "unbalanced withdrawal");
                        b.reg(Register::SP, sp[i]);
                        return Ok(true);
                    }
                    ensure!(!m.selected, "unexpected second party menu");
                    m.selected = true;
                    if plan[i] == TradeChoice::Exit {
                        b.jump("LinkTradePartymonMenuCheckCancel.a_button")?;
                    } else {
                        b.gb.step();
                    }
                }
                "LinkTradeMenu" => {
                    let (TradeChoice::Offer(slot, _) | TradeChoice::Withdraw(slot)) = plan[i]
                    else {
                        bail!("no trade slot")
                    };
                    b.set("wMenuCursorY", slot)?;
                    b.reg(Register::DE, 0x100); // A
                    b.skip_display_call();
                }
                "ScrollingMenuJoypad" => {
                    if matches!(plan[i], TradeChoice::Withdraw(_)) {
                        b.reg(Register::AF, 0x200);
                        b.skip_display_call();
                        return Ok(false);
                    }
                    let TradeChoice::Offer(_, answer) = plan[i] else {
                        bail!("no trade offer")
                    };
                    let key = match m.choices {
                        0 => 0x10, // Right from STATS to TRADE
                        1 => 1,    // A
                        2 => match answer {
                            TradeDecision::Accept => 1,
                            TradeDecision::Cancel => {
                                b.set("wMenuCursorY", 2)?;
                                1
                            }
                            TradeDecision::Back => 2, // B
                        },
                        _ => bail!("too many trade decisions"),
                    };
                    m.choices += 1;
                    b.reg(Register::AF, key << 8);
                    b.skip_display_call();
                }
                "WaitLinkTransfer.acknowledge" => {
                    if cpu.b == 1 {
                        m.view.exchanges.push(TradeExchange {
                            sent: b.byte("wPlayerLinkAction")?,
                            received: b.byte("wOtherPlayerLinkAction")?,
                        });
                    }
                    b.gb.step();
                }
                "SaveAfterLinkTrade" => {
                    m.view.saves += 1;
                    b.gb.step();
                }
                "PrintTextboxTextAt" | "PlaceString" => {
                    let addr = if name == "PlaceString" {
                        u16::from_be_bytes([cpu.d, cpu.e])
                    } else {
                        u16::from_be_bytes([cpu.h, cpu.l])
                    };
                    if let Some(&(_, s)) = texts.iter().find(|&&(a, _)| a == addr) {
                        m.view.messages.push(s);
                        if s == "LinkAskTradeForText" {
                            m.view.prompt = Some([
                                b.read("wBufferTrademonNickname")?,
                                b.read("wStringBuffer1")?,
                            ]);
                        }
                    }
                    b.skip_display_call();
                }
                "JoyTextDelay" => {
                    b.set("hJoyDown", 0)?;
                    b.skip_display_call();
                }
                "DelayFrames" => {
                    b.reg(Register::BC, u16::from_be_bytes([cpu.b, 1]));
                    b.gb.step();
                }
                _ => b.skip_display_call(),
            }
            Ok(false)
        })?;
        let [left, right] = menus;
        ensure!(
            left.completed == right.completed && left.closed == right.closed,
            "different trade outcomes"
        );
        self.closed = left.closed;
        if left.completed {
            self.club.stage = Stage::Admitted(LinkRoom::TradeCenter);
            self.club.exchange_parties()?;
        }
        Ok(TradeResult {
            views: [left.view, right.view],
            closed: left.closed,
            completed: left.completed,
            bytes: self.club.bytes[start..].to_vec(),
        })
    }
}
