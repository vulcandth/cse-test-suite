use crate::support::{
    items::at_hp,
    prelude::*,
    sides::{battle, both_sides, held, play},
};

both_sides!(restores_a_sixteenth, at_hp(item::LEFTOVERS, 20, 8));
both_sides!(does_not_exceed_max_hp, at_hp(item::LEFTOVERS, 129, 1));
both_sides!(
    a_healthy_holder_keeps_the_item,
    at_hp(item::LEFTOVERS, 130, 0)
);
both_sides!(no_healing_without_the_item, at_hp(item::NO_ITEM, 20, 0));

fn repeat(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [SPLASH]).hp(20).item(item::LEFTOVERS),
        mon(MAGIKARP, [SPLASH]),
    )?;
    for hp in [28, 36, 44] {
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        assert_eq!(t.before_residual.active(side).hp, hp - 8);
        assert_eq!(t.after.active(side).hp, hp);
        held(&b, side, item::LEFTOVERS)?;
    }
    Ok(())
}
both_sides!(recovers_at_the_end_of_consecutive_turns, repeat());

fn one(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).level(1).hp(1).item(item::LEFTOVERS),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert!(t.before.active(side).max_hp < 16);
    assert_eq!(t.after.active(side).hp, 2);
    Ok(())
}
both_sides!(minimum_recovery_of_one, one());
