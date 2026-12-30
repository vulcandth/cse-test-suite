//! A capture is one of the ways the Generation II player can collect
//! Pay Day money. Generation III requires a win instead.
use super::*;
use item::{AMULET_COIN, MASTER_BALL, NO_ITEM};

fn capture(size: usize, held: Item, player: Move, wild: Move) -> Result<()> {
    let mut team = vec![user(30); size];
    team[0] = team[0].clone().item(held);
    let mut b = Battle::builder(team, user(25))
        .wild()
        .wallet(700)
        .bag([(MASTER_BALL, 1)])
        .start()?;
    let t = b.turn(player, wild)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    let t = b.turn(use_item(MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(b.money()?, 700);
    let end = b.finish()?;
    let player_coins = if player == PAY_DAY { 60 } else { 0 };
    let foe_coins = if wild == PAY_DAY { 50 } else { 0 };
    let cash = if crate::GEN == 2 {
        (player_coins + foe_coins) * if held == AMULET_COIN { 2 } else { 1 }
    } else {
        0
    };
    assert_eq!(end.money - 700, cash);
    assert_eq!(end.messages.contains("PickedUpPayDayMoney"), cash > 0);
    Ok(())
}
gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_splash_with_no_item() -> Result<()> {
        capture(5, NO_ITEM, PAY_DAY, SPLASH)
    }
}

#[test]
fn party_tackle_against_splash_with_no_item() -> Result<()> {
    capture(5, NO_ITEM, TACKLE, SPLASH)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_splash_against_pay_day_with_no_item() -> Result<()> {
        capture(5, NO_ITEM, SPLASH, PAY_DAY)
    }
}

#[test]
fn party_splash_against_tackle_with_no_item() -> Result<()> {
    capture(5, NO_ITEM, SPLASH, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_pay_day_with_no_item() -> Result<()> {
        capture(5, NO_ITEM, PAY_DAY, PAY_DAY)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_tackle_with_no_item() -> Result<()> {
        capture(5, NO_ITEM, PAY_DAY, TACKLE)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_tackle_against_pay_day_with_no_item() -> Result<()> {
        capture(5, NO_ITEM, TACKLE, PAY_DAY)
    }
}

#[test]
fn party_tackle_against_tackle_with_no_item() -> Result<()> {
    capture(5, NO_ITEM, TACKLE, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_splash_with_amulet_coin() -> Result<()> {
        capture(5, AMULET_COIN, PAY_DAY, SPLASH)
    }
}

#[test]
fn party_tackle_against_splash_with_amulet_coin() -> Result<()> {
    capture(5, AMULET_COIN, TACKLE, SPLASH)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_splash_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(5, AMULET_COIN, SPLASH, PAY_DAY)
    }
}

#[test]
fn party_splash_against_tackle_with_amulet_coin() -> Result<()> {
    capture(5, AMULET_COIN, SPLASH, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(5, AMULET_COIN, PAY_DAY, PAY_DAY)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_pay_day_against_tackle_with_amulet_coin() -> Result<()> {
        capture(5, AMULET_COIN, PAY_DAY, TACKLE)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn party_tackle_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(5, AMULET_COIN, TACKLE, PAY_DAY)
    }
}

#[test]
fn party_tackle_against_tackle_with_amulet_coin() -> Result<()> {
    capture(5, AMULET_COIN, TACKLE, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_splash_with_no_item() -> Result<()> {
        capture(6, NO_ITEM, PAY_DAY, SPLASH)
    }
}

#[test]
fn box_tackle_against_splash_with_no_item() -> Result<()> {
    capture(6, NO_ITEM, TACKLE, SPLASH)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_splash_against_pay_day_with_no_item() -> Result<()> {
        capture(6, NO_ITEM, SPLASH, PAY_DAY)
    }
}

#[test]
fn box_splash_against_tackle_with_no_item() -> Result<()> {
    capture(6, NO_ITEM, SPLASH, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_pay_day_with_no_item() -> Result<()> {
        capture(6, NO_ITEM, PAY_DAY, PAY_DAY)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_tackle_with_no_item() -> Result<()> {
        capture(6, NO_ITEM, PAY_DAY, TACKLE)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_tackle_against_pay_day_with_no_item() -> Result<()> {
        capture(6, NO_ITEM, TACKLE, PAY_DAY)
    }
}

#[test]
fn box_tackle_against_tackle_with_no_item() -> Result<()> {
    capture(6, NO_ITEM, TACKLE, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_splash_with_amulet_coin() -> Result<()> {
        capture(6, AMULET_COIN, PAY_DAY, SPLASH)
    }
}

#[test]
fn box_tackle_against_splash_with_amulet_coin() -> Result<()> {
    capture(6, AMULET_COIN, TACKLE, SPLASH)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_splash_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(6, AMULET_COIN, SPLASH, PAY_DAY)
    }
}

#[test]
fn box_splash_against_tackle_with_amulet_coin() -> Result<()> {
    capture(6, AMULET_COIN, SPLASH, TACKLE)
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(6, AMULET_COIN, PAY_DAY, PAY_DAY)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_pay_day_against_tackle_with_amulet_coin() -> Result<()> {
        capture(6, AMULET_COIN, PAY_DAY, TACKLE)
    }
}

gen3_regression! {
    "Gen3 awards Pay Day money after a capture. See docs/regressions.md.",
    #[test]
    fn box_tackle_against_pay_day_with_amulet_coin() -> Result<()> {
        capture(6, AMULET_COIN, TACKLE, PAY_DAY)
    }
}

#[test]
fn box_tackle_against_tackle_with_amulet_coin() -> Result<()> {
    capture(6, AMULET_COIN, TACKLE, TACKLE)
}
