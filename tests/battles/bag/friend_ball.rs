use crate::support::{capture::*, prelude::*};
use item::FRIEND_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(FRIEND_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(FRIEND_BALL, 18)
    }
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), FRIEND_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn initial_friendship() -> Result<()> {
    let b = caught(FRIEND_BALL, mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.happiness(Player, 2)?, 200);
    Ok(())
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (FRIEND_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(FRIEND_BALL), SPLASH)?;
    assert_eq!(b.quantity(FRIEND_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}
