use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(SPLASH, types::NORMAL, 40, None, None)
}

#[test]
fn shows_the_no_effect_message() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SPLASH]), mon(EEVEE, [SWORDS_DANCE]))?;
    let t = b.turn(SPLASH, SWORDS_DANCE)?;
    t.messages.assert_has("NothingHappenedText");
    Ok(())
}

#[test]
fn a_stat_move_has_no_splash_message() -> Result<()> {
    let mut b = Battle::new(mon(MAGIKARP, [SWORDS_DANCE]), mon(EEVEE, [SWORDS_DANCE]))?;
    let t = b.turn(SWORDS_DANCE, SWORDS_DANCE)?;
    t.messages.assert_absent("NothingHappenedText");
    Ok(())
}
