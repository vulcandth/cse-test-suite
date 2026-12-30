use crate::support::{
    prelude::*,
    sides::{battle, both_sides, held, play},
};

fn survive(side: Side, roll: u8, expected: u16) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).hp(2).item(item::FOCUS_BAND),
        mon(CHARMANDER, [DRAGON_RAGE]),
    )?;
    let t = play(
        b.roll_for("BattleCommand_ApplyDamage.focus_band", roll),
        side,
        SPLASH,
        DRAGON_RAGE,
    )?;
    let hit = t.hits[0];
    assert_eq!(hit.hp_before, 2);
    held(&b, side, item::FOCUS_BAND)?;
    assert_eq!(hit.hp_after, expected);
    assert_eq!(hit.survival, (expected == 1).then_some(Survival::FocusBand));
    assert_eq!(t.after.active(side).hp, expected);
    Ok(())
}
both_sides!(survival_does_not_consume_the_band, survive(0, 1));
both_sides!(survives_on_roll_24, survive(24, 1));
both_sides!(
    roll_26_saves_only_on_core,
    survive(26, u16::from(crate::GEN == 2)),
    ignore_gen3 = "Focus Band still activates on 30 of 256 rolls. See docs/regressions.md."
);
both_sides!(
    roll_29_saves_only_on_core,
    survive(29, u16::from(crate::GEN == 2)),
    ignore_gen3 = "Focus Band still activates on 30 of 256 rolls. See docs/regressions.md."
);
both_sides!(faints_on_roll_30, survive(30, 0));

fn nonlethal(side: Side) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [SPLASH]).hp(42).item(item::FOCUS_BAND),
        mon(CHARMANDER, [DRAGON_RAGE]),
    )?;
    let t = play(b.optional_rolls([0]), side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.hits[0].survival, None);
    assert_eq!(t.after.active(side).hp, 2);
    held(&b, side, item::FOCUS_BAND)
}
both_sides!(a_nonlethal_hit_keeps_its_full_damage, nonlethal());
