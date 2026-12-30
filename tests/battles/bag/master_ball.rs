use crate::support::{capture::*, prelude::*};
use item::MASTER_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(MASTER_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(MASTER_BALL, 1)
    }
}

#[test]
fn catches_a_full_hp_legendary() -> Result<()> {
    let b = caught(MASTER_BALL, mon(MEWTWO, [SPLASH]).level(70))?;
    assert_eq!(b.party(Player, 2)?.species, MEWTWO);
    assert!(b.caught(MEWTWO)?);
    Ok(())
}
