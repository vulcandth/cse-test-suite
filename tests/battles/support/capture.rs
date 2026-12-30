//! Drive a normal throw from the Bag, including removing the last ball.
use super::prelude::*;

pub(crate) fn wild() -> BattleBuilder {
    Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild()
}

/// Eevee at level 50 has 130 HP. Core scales both terms down by four.
/// With a Poké Ball the two expected rates are 14 and 15.
pub(crate) fn rate(setup: BattleBuilder, ball: Item, expected: u8) -> Result<()> {
    let mut b = setup.bag([(ball, 1)]).start()?;
    let t = b.turn(use_item(ball), SPLASH)?;
    let c = t.capture.expect("ball effect");
    assert_eq!(c.ball, ball);
    assert_eq!(b.quantity(ball)?, 0);
    assert_eq!(c.rate.expect("modified rate"), expected, "{ball:?}");
    Ok(())
}

pub(crate) fn target(species: Species, ball: Item, expected: u8) -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(species, [SPLASH])).wild();
    rate(setup, ball, expected)
}

pub(crate) fn trainer(ball: Item) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .bag([(ball, 1)])
        .start()?;
    let t = b.turn(use_item(ball), SPLASH)?;
    let record = t.capture.expect("blocked throw");
    assert_eq!(record.ball, ball);
    assert_eq!(record.rate, None);
    assert!(record.roll.is_none() && record.checks.is_empty() && !record.caught);
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.quantity(ball)?, 0);
    assert_eq!(b.party_count()?, 1);
    t.messages
        .assert_order(&["BallBlocked", "BallDontBeAThief"]);
    Ok(())
}

/// Win a non-guaranteed throw or use the Master Ball. For a guaranteed
/// modified rate, call turn directly to check that Gen3 skips its rolls.
pub(crate) fn success(b: &mut Battle, ball: Item) -> Result<Turn> {
    if ball != item::MASTER_BALL {
        if crate::GEN == 2 {
            b.catch_roll(0);
        } else {
            b.shake_rolls([0; 4]);
        }
    }
    let t = b.turn(use_item(ball), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert!(t.capture.as_ref().expect("throw").caught);
    Ok(t)
}
pub(crate) fn caught(ball: Item, target: Mon) -> Result<Battle> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), target)
        .wild()
        .bag([(ball, 1)])
        .start()?;
    success(&mut b, ball)?;
    assert_eq!(b.quantity(ball)?, 0);
    assert_eq!(b.party_count()?, 2);
    Ok(b)
}

gen3_only! {
    /// CSE stores the one-based ball number in the low six bits.
    pub(crate) fn recorded(ball: Item, expected:u8) -> Result<()> {
        let b = caught(ball, mon(EEVEE,[SPLASH]))?;
        assert_eq!(b.emulator().byte("wPartyMon2CaughtBall")? & 0x3f,expected);
        Ok(())
    }
}
