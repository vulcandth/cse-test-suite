use crate::support::{bag, prelude::*};

#[test]
fn confusion_without_major_status_is_enough() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH, CONFUSE_RAY]))
        .bag([(item::BITTER_BERRY, 1)])
        .start()?;
    b.turn(SPLASH, CONFUSE_RAY)?;
    assert!(b.player().confused());
    b.turn(use_item(item::BITTER_BERRY), SPLASH)?;
    assert!(!b.player().confused());
    assert_eq!(b.quantity(item::BITTER_BERRY)?, 0);
    Ok(())
}

#[test]
fn healthy_user_does_not_consume_the_berry() -> Result<()> {
    bag::wrong_status(item::BITTER_BERRY, Status::Healthy)
}
