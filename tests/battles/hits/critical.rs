use super::*;

fn crit(side: Side, movement: Move, expected: &[bool]) -> Result<()> {
    let mut b = battle(
        side,
        mon(EEVEE, [movement]).level(35),
        mon(SNORLAX, [SPLASH]),
    )?;
    if movement == FURY_SWIPES {
        select_count(&mut b, expected.len());
    }
    for &critical in expected {
        b.critical_roll(side, if critical { 0 } else { 255 });
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    verify(&t, side, movement, expected.len());
    assert_eq!(
        t.hits.iter().map(|h| h.critical).collect::<Vec<_>>(),
        expected
    );
    for pair in t.hits.windows(2) {
        let (a, z) = (pair[0], pair[1]);
        assert_eq!(a.damage().cmp(&z.damage()), a.critical.cmp(&z.critical));
    }
    let messages = t
        .messages
        .as_slice()
        .iter()
        .filter(|m| m.as_str() == "CriticalHitText")
        .count();
    assert_eq!(messages, expected.iter().filter(|&&v| v).count());
    Ok(())
}
both_sides!(
    double_kick_only_first_critical,
    crit(DOUBLE_KICK, &[true, false])
);
both_sides!(
    double_kick_only_second_critical,
    crit(DOUBLE_KICK, &[false, true])
);
both_sides!(double_kick_both_critical, crit(DOUBLE_KICK, &[true, true]));
both_sides!(
    double_kick_neither_critical,
    crit(DOUBLE_KICK, &[false, false])
);
both_sides!(
    bonemerang_only_first_critical,
    crit(BONEMERANG, &[true, false])
);
both_sides!(
    bonemerang_only_second_critical,
    crit(BONEMERANG, &[false, true])
);
both_sides!(bonemerang_both_critical, crit(BONEMERANG, &[true, true]));
both_sides!(
    bonemerang_neither_critical,
    crit(BONEMERANG, &[false, false])
);
both_sides!(
    twineedle_only_first_critical,
    crit(TWINEEDLE, &[true, false])
);
both_sides!(
    twineedle_only_second_critical,
    crit(TWINEEDLE, &[false, true])
);
both_sides!(twineedle_both_critical, crit(TWINEEDLE, &[true, true]));
both_sides!(twineedle_neither_critical, crit(TWINEEDLE, &[false, false]));
both_sides!(
    fury_swipes_critical_on_hit_1,
    crit(FURY_SWIPES, &[true, false, false, false, false])
);
both_sides!(
    fury_swipes_critical_on_hit_2,
    crit(FURY_SWIPES, &[false, true, false, false, false])
);
both_sides!(
    fury_swipes_critical_on_hit_3,
    crit(FURY_SWIPES, &[false, false, true, false, false])
);
both_sides!(
    fury_swipes_critical_on_hit_4,
    crit(FURY_SWIPES, &[false, false, false, true, false])
);
both_sides!(
    fury_swipes_critical_on_hit_5,
    crit(FURY_SWIPES, &[false, false, false, false, true])
);

fn vary(side: Side, first: u8, last: u8, order: std::cmp::Ordering) -> Result<()> {
    let mut b = battle(side, mon(MEW, [DOUBLE_KICK]), mon(SNORLAX, [SPLASH]))?;
    let t = play(
        b.damage_roll(side, first).damage_roll(side, last),
        side,
        DOUBLE_KICK,
        SPLASH,
    )?;
    verify(&t, side, DOUBLE_KICK, 2);
    assert_eq!(t.hits[0].damage().cmp(&t.hits[1].damage()), order);
    Ok(())
}
const LOW: u8 = 217u8.rotate_left(1);
use std::cmp::Ordering::{Equal, Greater, Less};
both_sides!(second_kick_rolls_higher, vary(LOW, 255, Less));
both_sides!(second_kick_rolls_lower, vary(255, LOW, Greater));
both_sides!(both_kicks_roll_high, vary(255, 255, Equal));
both_sides!(both_kicks_roll_low, vary(LOW, LOW, Equal));
