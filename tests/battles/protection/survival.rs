use super::*;
use crate::support::sides::held;
use item::{FOCUS_BAND, NO_ITEM};

fn survive(
    side: Side,
    action: Move,
    item: Item,
    hp: u16,
    roll: u8,
    expected: Option<Survival>,
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MAGIKARP, [action]).level(5).hp(hp).item(item),
        mon(MEW, [DRAGON_RAGE]),
    )?;
    let t = play(
        b.optional_roll_for("BattleCommand_ApplyDamage.focus_band", roll),
        side,
        action,
        DRAGON_RAGE,
    )?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].survival, expected);
    assert_eq!(t.after.active(side).hp, u16::from(expected.is_some()));
    assert_eq!(
        t.messages.contains("EnduredText"),
        expected == Some(Survival::Endure)
    );
    assert_eq!(
        t.messages.contains("HungOnText"),
        expected == Some(Survival::FocusBand)
    );
    held(&b, side, item)
}
both_sides!(no_help_at_full_hp, survive(SPLASH, NO_ITEM, 18, 0, None));
both_sides!(
    band_succeeds_at_full_hp,
    survive(SPLASH, FOCUS_BAND, 18, 0, Some(Survival::FocusBand))
);
both_sides!(
    band_fails_at_full_hp,
    survive(SPLASH, FOCUS_BAND, 18, 255, None)
);
both_sides!(
    endure_before_band_at_full_hp,
    survive(ENDURE, FOCUS_BAND, 18, 0, Some(Survival::Endure))
);
both_sides!(
    endure_with_high_band_roll_at_full_hp,
    survive(ENDURE, FOCUS_BAND, 18, 255, Some(Survival::Endure))
);
both_sides!(
    endure_alone_at_full_hp,
    survive(ENDURE, NO_ITEM, 18, 0, Some(Survival::Endure))
);
both_sides!(no_help_at_injured_hp, survive(SPLASH, NO_ITEM, 17, 0, None));
both_sides!(
    band_succeeds_at_injured_hp,
    survive(SPLASH, FOCUS_BAND, 17, 0, Some(Survival::FocusBand))
);
both_sides!(
    band_fails_at_injured_hp,
    survive(SPLASH, FOCUS_BAND, 17, 255, None)
);
both_sides!(
    endure_before_band_at_injured_hp,
    survive(ENDURE, FOCUS_BAND, 17, 0, Some(Survival::Endure))
);
both_sides!(
    endure_with_high_band_roll_at_injured_hp,
    survive(ENDURE, FOCUS_BAND, 17, 255, Some(Survival::Endure))
);
both_sides!(
    endure_alone_at_injured_hp,
    survive(ENDURE, NO_ITEM, 17, 0, Some(Survival::Endure))
);
both_sides!(no_help_at_last_hp, survive(SPLASH, NO_ITEM, 1, 0, None));
both_sides!(
    band_succeeds_at_last_hp,
    survive(SPLASH, FOCUS_BAND, 1, 0, Some(Survival::FocusBand))
);
both_sides!(
    band_fails_at_last_hp,
    survive(SPLASH, FOCUS_BAND, 1, 255, None)
);
both_sides!(
    endure_before_band_at_last_hp,
    survive(ENDURE, FOCUS_BAND, 1, 0, Some(Survival::Endure))
);
both_sides!(
    endure_with_high_band_roll_at_last_hp,
    survive(ENDURE, FOCUS_BAND, 1, 255, Some(Survival::Endure))
);
both_sides!(
    endure_alone_at_last_hp,
    survive(ENDURE, NO_ITEM, 1, 0, Some(Survival::Endure))
);

fn substitute(side: Side, movement: Move, setup: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [movement, SUBSTITUTE, SPLASH]),
        mon(SNORLAX, [DRAGON_RAGE, SPLASH]),
    )?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, movement, DRAGON_RAGE)?;
    let success = setup == SPLASH || crate::GEN == 3;
    assert_eq!(t.after.active(side).protection_count, u8::from(success));
    assert_eq!(t.hits.len(), usize::from(movement == ENDURE || !success));
    if setup == SUBSTITUTE {
        assert_eq!(
            t.after.active(side).substitute_hp,
            if success && movement != ENDURE { 43 } else { 3 }
        );
    }
    Ok(())
}
both_sides!(
    protect_behind_a_substitute,
    substitute(PROTECT, SUBSTITUTE),
    ignore_gen3 = "Protection still fails behind a substitute. See docs/regressions.md."
);
both_sides!(protect_without_a_substitute, substitute(PROTECT, SPLASH));
both_sides!(
    detect_behind_a_substitute,
    substitute(DETECT, SUBSTITUTE),
    ignore_gen3 = "Protection still fails behind a substitute. See docs/regressions.md."
);
both_sides!(detect_without_a_substitute, substitute(DETECT, SPLASH));
both_sides!(
    endure_behind_a_substitute,
    substitute(ENDURE, SUBSTITUTE),
    ignore_gen3 = "Protection still fails behind a substitute. See docs/regressions.md."
);
both_sides!(endure_without_a_substitute, substitute(ENDURE, SPLASH));
