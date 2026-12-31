//! Exercise the link menus, confirmation, removal, addition and save in both games.
use super::*;
use cse_test_suite::{
    Browse, LinkTrade, TradeChoice, TradeChoice::*, TradeDecision, TradeDecision::*, TradeExchange,
    TradeResult,
};

const CANCELED: &str = "String_TooBadTheTradeWasCanceled";
const COMPLETED: &str = "String_TradeCompleted";
const PROMPT: &str = "LinkAskTradeForText";
const REFUSED: &str = "LinkTrade_TradeStatsMenu.LinkTradeCantBattleText";
const INVALID: &str = "LinkTrade_TradeStatsMenu.LinkAbnormalMonText";

fn trade_pair() -> Result<LinkTrade> {
    pair(mon(EEVEE, [TACKLE]), mon(PIKACHU, [THUNDERBOLT]))?.trade_center()
}

fn begin(side: Side, user: impl Into<Team>, target: impl Into<Team>) -> Result<LinkTrade> {
    match side {
        Player => pair(user, target)?,
        Opponent => pair(target, user)?,
    }
    .trade_center()
}

fn choose(
    t: &mut LinkTrade,
    side: Side,
    user: TradeChoice,
    other: TradeChoice,
) -> Result<TradeResult> {
    match side {
        Player => t.offer(user, other),
        Opponent => t.offer(other, user),
    }
}

fn wire(r: &TradeResult, side: Side, values: &[(u8, u8)]) {
    for s in [Player, Opponent] {
        let v = r.view(s);
        assert_eq!(v.exchanges.len(), values.len());
        for (packet, &(a, b)) in v.exchanges.iter().zip(values) {
            let (sent, received) = if s == side { (a, b) } else { (b, a) };
            assert_eq!(*packet, TradeExchange { sent, received });
        }
        assert_eq!(v.saves, usize::from(r.completed));
    }
}

fn confirmed(r: &TradeResult, side: Side, user: u8, partner: u8, code: u8) {
    assert!(r.completed && !r.closed);
    wire(r, side, &[(user - 1, partner - 1), (2, 2), (code, code)]);
    for s in [Player, Opponent] {
        assert_eq!(r.view(s).messages, [PROMPT, COMPLETED]);
    }
}

fn mirrored(t: &LinkTrade) -> Result<()> {
    for s in [Player, Opponent] {
        let n = t.count(s, Player)?;
        assert_eq!(n, t.count(s.other(), Opponent)?);
        for i in 1..=n {
            assert_eq!(t.party(s, Player, i)?, t.party(s.other(), Opponent, i)?);
        }
    }
    Ok(())
}

// Upper-case letters in Crystal's English character set.
fn name(text: &str) -> [u8; 11] {
    assert!(text.len() <= 10 && text.bytes().all(|b| b.is_ascii_uppercase()));
    let mut bytes = [0x50; 11];
    for (dest, b) in bytes.iter_mut().zip(text.bytes()) {
        *dest = 0x80 + b - b'A';
    }
    bytes
}

fn prompt(r: &TradeResult, side: Side, first: &str, second: &str) {
    let names = r.view(side).prompt.unwrap();
    for (actual, expected) in names.iter().zip([first, second]) {
        assert_eq!(
            &actual[..=expected.len()],
            &name(expected)[..=expected.len()]
        );
    }
}

mod confirmation;
mod eligibility;
mod evolution;
mod mail;
mod parties;
mod records;
mod sessions;
mod summary;
