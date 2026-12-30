use crate::support::prelude::*;
use item::{MASTER_BALL, POKE_BALL};

fn lead() -> Mon {
    mon(MEW, [SPLASH, TACKLE])
}
fn target() -> Mon {
    mon(EEVEE, [SPLASH, TACKLE])
}
fn wild(ball: Item) -> Result<Battle> {
    Battle::builder(lead(), target())
        .wild()
        .bag([(ball, 2)])
        .start()
}
#[test]
fn a_master_ball_catches_a_wild_target() -> Result<()> {
    let mut b = wild(MASTER_BALL)?;
    let t = b.turn(use_item(MASTER_BALL), TACKLE)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    let c = t.capture.expect("throw");
    assert_eq!(c.ball, MASTER_BALL);
    assert_eq!(c.rate, (crate::GEN == 3).then_some(255));
    assert!(c.roll.is_none() && c.checks.is_empty() && c.caught);
    assert_eq!(c.shakes, 3);
    assert_eq!(b.party_count()?, 2);
    assert_eq!(b.party(Player, 2)?.species, EEVEE);
    assert_eq!(b.quantity(MASTER_BALL)?, 1);
    Ok(())
}
#[test]
fn a_bad_first_shake_leaves_the_target_free() -> Result<()> {
    let mut b = wild(POKE_BALL)?;
    let t = b.turn(use_item(POKE_BALL), TACKLE)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.party_count()?, 1);
    assert_eq!(b.quantity(POKE_BALL)?, 1);
    Ok(())
}
#[test]
fn a_poke_ball_catches_a_wild_target() -> Result<()> {
    let mut b = wild(POKE_BALL)?;
    if crate::GEN == 2 {
        b.catch_roll(0);
    } else {
        b.shake_rolls([0; 4]);
    }
    let t = b.turn(use_item(POKE_BALL), TACKLE)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    assert_eq!(b.party_count()?, 2);
    assert_eq!(b.quantity(POKE_BALL)?, 1);
    Ok(())
}
#[test]
fn a_trainer_can_block_a_ball() -> Result<()> {
    let mut b = Battle::builder(lead(), target())
        .bag([(POKE_BALL, 2)])
        .start()?;
    let t = b.turn(use_item(POKE_BALL), TACKLE)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.party_count()?, 1);
    assert_eq!(b.quantity(POKE_BALL)?, 1);
    Ok(())
}
mod boxes;
mod copying;
mod indexes;
mod metadata;
mod pokedex;
mod rate;
mod shakes;
mod species;
mod storage;
mod tower;
mod unown;

gen3_only! {
    mod low_hp;
}
mod names;
