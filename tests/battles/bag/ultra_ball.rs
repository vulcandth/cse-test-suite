use crate::support::{capture::*, prelude::*};
use item::ULTRA_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(ULTRA_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(ULTRA_BALL, 2)
    }
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), ULTRA_BALL, if crate::GEN == 2 { 29 } else { 30 })
}

#[test]
fn full_hp_magikarp() -> Result<()> {
    target(MAGIKARP, ULTRA_BALL, if crate::GEN == 2 { 86 } else { 170 })
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (ULTRA_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(ULTRA_BALL), SPLASH)?;
    assert_eq!(b.quantity(ULTRA_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}
