use crate::support::moves::attributes;
use crate::support::prelude::*;

#[test]
fn move_data() -> Result<()> {
    attributes(DRAGON_RAGE, types::DRAGON, 10, None, Some(100))
}

#[test]
fn deals_forty_hp() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SQUIRTLE, [SPLASH]))?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, 40);
    Ok(())
}
