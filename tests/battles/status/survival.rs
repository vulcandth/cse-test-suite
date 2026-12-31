use super::*;
use item::{FOCUS_BAND, NO_ITEM};

fn band(side: Side, item: Item, self_hit: bool, roll: u8, expected: u16) -> Result<()> {
    let user = mon(MEW, [SPLASH]).item(item).hp(2);
    let mut b = battle(side, user, mon(SNORLAX, [CONFUSE_RAY, SPLASH, DRAGON_RAGE]))?;
    let setup = if self_hit { CONFUSE_RAY } else { SPLASH };
    play(b.optional_roll_for(CONFUSE, 2), side, SPLASH, setup)?;
    let action = if self_hit { SPLASH } else { DRAGON_RAGE };
    if self_hit {
        b.rolls([0])
            .optional_roll_for("BattleCommand_DamageVariation.loop", 255);
    }
    let t = play(b.optional_rolls([roll]), side, SPLASH, action)?;
    assert_eq!(t.messages.has("HurtItselfText"), self_hit);
    assert_eq!(t.after.active(side).hp, expected);
    assert_eq!(t.after.active(side).item, item);
    Ok(())
}
both_sides!(
    band_stops_confusion_only_on_gen3,
    band(FOCUS_BAND, true, 0, u16::from(crate::GEN == 3)),
    ignore_gen3 = "Gen3 bypasses Focus Band on self-damage. See docs/regressions.md."
);
both_sides!(
    band_cannot_stop_confusion_on_a_high_roll,
    band(FOCUS_BAND, true, 255, 0)
);
both_sides!(
    band_stops_dragon_rage_on_zero,
    band(FOCUS_BAND, false, 0, 1)
);
both_sides!(
    band_fails_against_dragon_rage_on_255,
    band(FOCUS_BAND, false, 255, 0)
);
both_sides!(confusion_without_a_band, band(NO_ITEM, true, 0, 0));
both_sides!(dragon_rage_without_a_band, band(NO_ITEM, false, 0, 0));
