use crate::support::{capture::*, prelude::*};
use item::SAFARI_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(SAFARI_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(SAFARI_BALL, 5)
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), SAFARI_BALL, 22)
}

#[test]
fn full_hp_magikarp() -> Result<()> {
    target(MAGIKARP, SAFARI_BALL, 127)
}
