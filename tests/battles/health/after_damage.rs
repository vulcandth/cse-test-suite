use super::*;
use item::{FOCUS_BAND, NO_ITEM};

fn cost(side: Side, item: Item, hp: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TACKLE]).item(item).hp(60),
        mon(EEVEE, [SPLASH]).level(15).hp(hp),
    )?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), hp);
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(t.after.active(side).hp, 60);
    assert_eq!(t.after.active(side).item, item);
    Ok(())
}
both_sides!(no_item_keeps_hp_after_a_knockout, cost(NO_ITEM, 24));
both_sides!(no_item_keeps_hp_after_the_last_hit_point, cost(NO_ITEM, 1));
both_sides!(focus_band_keeps_hp_after_a_knockout, cost(FOCUS_BAND, 24));
both_sides!(
    focus_band_keeps_hp_after_the_last_hit_point,
    cost(FOCUS_BAND, 1)
);
