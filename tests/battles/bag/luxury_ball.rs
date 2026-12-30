use crate::support::{capture::*, prelude::*};
use item::LUXURY_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(LUXURY_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(LUXURY_BALL, 11)
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), LUXURY_BALL, 15)
}

#[test]
fn initial_friendship() -> Result<()> {
    let b = caught(LUXURY_BALL, mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.happiness(Player, 2)?, 70);
    Ok(())
}
