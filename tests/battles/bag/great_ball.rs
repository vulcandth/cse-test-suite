use crate::support::{capture::*, prelude::*};
use item::GREAT_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(GREAT_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(GREAT_BALL, 3)
    }
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), GREAT_BALL, 22)
}

#[test]
fn full_hp_magikarp() -> Result<()> {
    target(MAGIKARP, GREAT_BALL, if crate::GEN == 2 { 86 } else { 127 })
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (GREAT_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(GREAT_BALL), SPLASH)?;
    assert_eq!(b.quantity(GREAT_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}
