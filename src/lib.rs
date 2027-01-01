//! Emulator-backed battle scenarios for Core and Gen3 of CrystalShireEngine.
#![forbid(unsafe_code)]

pub use anyhow::Result;
mod bag;
mod battle;
mod contest;
pub use contest::{ContestResult, Judging};
mod crystal;
mod daycare;
pub use bag::{ItemUse, use_item};
pub mod dex;
mod emulator;
mod encounter;
mod link;
pub use link::{
    Browse, CableClub, LinkAction, LinkBattle, LinkByte, LinkExchange, LinkRandom, LinkRoom,
    LinkScore, LinkTrade, LinkTurn, LinkView, TradeChoice, TradeDecision, TradeExchange,
    TradeResult, TradeSummary, TradeView,
};
mod messages;
mod rom;
mod script;
mod setup;
mod state;
mod storage;
mod team;
mod turn;

pub use battle::{Battle, BattleBuilder, BattleStyle, TimeOfDay, WildKind};
pub use dex::{
    Item, Move, Nature, Species, Trainer, Type, item, moves, nature, species, trainer, types,
};
pub use emulator::Emulator;
pub use encounter::Encounter;
pub use messages::Messages;
pub use rom::{Rom, Symbol};
pub use state::{Active, Member, Outcome, SIDES, Side, Stat, State, Weather};
pub use storage::BoxedMon;
pub use team::{Mon, Status, Team, egg, mon};
pub use turn::{
    AccuracyCheck, Action, AfterBattle, Capture, Entry, EscapeCheck, Evolution, FightMenu, Hit,
    MoveOrder, MoveRestriction, RandomCheck, ShakeCheck, Survival, Turn, switch,
};

pub mod prelude {
    pub use crate::{
        AccuracyCheck, Action,
        Action::{Auto, Continue, ParkBall, Run},
        Active, AfterBattle, BattleStyle, Capture, ContestResult, Entry, EscapeCheck, Evolution,
        FightMenu, Hit, Item, ItemUse, Judging, Member, Messages, Mon, Move, MoveOrder,
        MoveRestriction, Nature, Outcome, RandomCheck, Result, ShakeCheck, Side,
        Side::{Opponent, Player},
        Species, Stat,
        Stat::*,
        State, Status, Survival, Team, TimeOfDay, Trainer, Turn, Type, Weather, WildKind, egg,
        item, mon,
        moves::*,
        nature,
        species::*,
        switch, trainer, types, use_item,
    };
}
