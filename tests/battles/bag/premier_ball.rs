use crate::support::{capture::*, prelude::*};
use item::PREMIER_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(PREMIER_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(PREMIER_BALL, 12)
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), PREMIER_BALL, 15)
}
