use super::*;
use crate::support::sides::held;
use item::{FOCUS_BAND, NO_ITEM};

fn kicks(
    side: Side,
    item: Item,
    action: Move,
    hp: u16,
    rolls: [u8; 2],
    expected: &[Option<Survival>],
) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [DOUBLE_KICK]),
        mon(EEVEE, [ENDURE, SPLASH, PROTECT]).hp(hp).item(item),
    )?;
    let [first, second] = rolls;
    let t = play(
        b.optional_roll_for(BAND, first)
            .optional_roll_for(BAND, second),
        side,
        DOUBLE_KICK,
        action,
    )?;
    assert_eq!(t.hits.len(), expected.len());
    for (i, (&effect, hit)) in expected.iter().zip(&t.hits).enumerate() {
        assert_eq!(hit.hp_before, if i == 0 { hp } else { 1 });
        assert_eq!(hit.hp_after, u16::from(effect.is_some()));
        assert_eq!(hit.survival, effect);
    }
    if action != SPLASH {
        assert_eq!(t.first, side.other());
        assert!(!t.random_checks.iter().any(|x| x.caller == BAND));
    }
    assert_eq!(
        t.after.active(side.other()).hp,
        t.hits.last().map_or(hp, |h| h.hp_after)
    );
    held(&b, side.other(), item)
}
const ENDURES: Option<Survival> = Some(Survival::Endure);
const SAVED: Option<Survival> = Some(Survival::FocusBand);
both_sides!(
    knockout_stops_the_second_kick,
    kicks(NO_ITEM, SPLASH, 2, [0, 255], &[None])
);
both_sides!(
    protect_stops_both_kicks,
    kicks(NO_ITEM, PROTECT, 2, [0, 255], &[])
);
both_sides!(
    endure_saves_both_kicks,
    kicks(NO_ITEM, ENDURE, 2, [0, 255], &[ENDURES, ENDURES])
);
both_sides!(
    endure_at_one_hp,
    kicks(NO_ITEM, ENDURE, 1, [0, 255], &[ENDURES, ENDURES])
);
both_sides!(
    endure_precedes_the_band_on_both_kicks,
    kicks(FOCUS_BAND, ENDURE, 2, [0, 255], &[ENDURES, ENDURES])
);
both_sides!(
    focus_band_can_fail_on_the_first_kick,
    kicks(FOCUS_BAND, SPLASH, 2, [255, 255], &[None])
);
both_sides!(
    focus_band_saves_both_kicks,
    kicks(FOCUS_BAND, SPLASH, 2, [0, 0], &[SAVED, SAVED])
);
both_sides!(
    focus_band_second_roll_high,
    kicks(
        FOCUS_BAND,
        SPLASH,
        2,
        [0, 255],
        &[SAVED, if crate::GEN == 2 { None } else { SAVED }]
    ),
    ignore_gen3 = "Focus Band can fail on the next strike. See docs/regressions.md."
);

fn endure(side: Side, count: usize) -> Result<()> {
    let mut b = battle(side, mon(MEW, [FURY_SWIPES]), mon(EEVEE, [ENDURE]).hp(2))?;
    select_count(&mut b, count);
    let t = play(&mut b, side, FURY_SWIPES, ENDURE)?;
    assert_eq!(t.hits.len(), count);
    assert_eq!(t.after.active(side.other()).hp, 1);
    for (i, h) in t.hits.iter().enumerate() {
        assert_eq!(h.survival, ENDURES);
        assert_eq!(h.damage(), u16::from(i == 0));
    }
    assert_eq!(
        t.messages
            .as_slice()
            .iter()
            .filter(|m| m.as_str() == "EnduredText")
            .count(),
        count
    );
    Ok(())
}
both_sides!(endure_saves_2_swipes, endure(2));
both_sides!(endure_saves_3_swipes, endure(3));
both_sides!(endure_saves_4_swipes, endure(4));
both_sides!(endure_saves_5_swipes, endure(5));
