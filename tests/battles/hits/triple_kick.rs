use super::*;

fn first_miss(side: Side) -> Result<()> {
    let mut b = battle(side, mon(MEW, [TRIPLE_KICK]), mon(SNORLAX, [SPLASH]))?;
    let t = play(b.accuracy_roll(side, 255), side, TRIPLE_KICK, SPLASH)?;
    assert_eq!(t.accuracy_checks.len(), 1);
    verify(&t, side, TRIPLE_KICK, 0);
    Ok(())
}
both_sides!(first_kick_misses, first_miss());

fn sequence(side: Side, roll: u8, hits: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRIPLE_KICK]).level(35),
        mon(LANTURN, [SPLASH]),
    )?;
    b.accuracy_roll(side, 0).optional_roll_for(KICKS, roll);
    if crate::GEN == 3 {
        b.optional_roll_for(ACCURACY, if hits == 1 { 255 } else { 0 });
        b.optional_roll_for(ACCURACY, if hits == 2 { 255 } else { 0 });
    }
    let t = play(&mut b, side, TRIPLE_KICK, SPLASH)?;
    verify(&t, side, TRIPLE_KICK, hits);
    assert_eq!(
        t.accuracy_checks.len(),
        if crate::GEN == 2 {
            1
        } else {
            (hits + 1).min(3)
        }
    );
    Ok(())
}
both_sides!(
    one_kick,
    sequence(1, 1),
    ignore_gen3 = "Triple Kick checks accuracy only once. See docs/regressions.md."
);
both_sides!(
    two_kicks,
    sequence(2, 2),
    ignore_gen3 = "Triple Kick checks accuracy only once. See docs/regressions.md."
);
both_sides!(
    three_kicks,
    sequence(3, 3),
    ignore_gen3 = "Triple Kick checks accuracy only once. See docs/regressions.md."
);

fn strength(side: Side, index: usize) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [TRIPLE_KICK]).level(35),
        mon(LANTURN, [SPLASH]),
    )?;
    let t = play(b.optional_roll_for(KICKS, 3), side, TRIPLE_KICK, SPLASH)?;
    let a = u32::from(t.before.active(side).attack);
    let d = u32::from(t.before.active(side.other()).defense);
    let calc = |p: u32| 16 * p * a / d / 50 + 2;
    let n = (index + 1) as u32;
    assert_eq!(t.hits.len(), 3);
    let expected = if crate::GEN == 2 {
        calc(10) * n
    } else {
        calc(10 * n)
    };
    assert_eq!(u32::from(t.hits[index].damage()), expected);
    Ok(())
}
both_sides!(first_kick_damage, strength(0));
both_sides!(
    second_kick_damage,
    strength(1),
    ignore_gen3 = "Triple Kick multiplies damage after adding two. See docs/regressions.md."
);
both_sides!(
    third_kick_damage,
    strength(2),
    ignore_gen3 = "Triple Kick multiplies damage after adding two. See docs/regressions.md."
);

gen3_only! {
    fn early(side: Side, second: u8, third: u8, n: usize) -> Result<()> {
        let mut b = battle(
            side,
            mon(MEW, [TRIPLE_KICK]).level(35),
            mon(LANTURN, [SPLASH]),
        )?;
        let t = play(
            b.accuracy_roll(side, 0)
                .optional_roll_for(KICKS, 3)
                .optional_roll_for(ACCURACY, second)
                .optional_roll_for(ACCURACY, third),
            side,
            TRIPLE_KICK,
            SPLASH,
        )?;
        verify(&t, side, TRIPLE_KICK, n);
        Ok(())
    }
    both_sides!(
        second_miss_stops_sequence,
        early(255, 0, 1),
        ignore_both = "A later miss cannot stop Triple Kick. See docs/regressions.md."
    );
    both_sides!(
        third_miss_stops_sequence,
        early(0, 255, 2),
        ignore_both = "A later miss cannot stop Triple Kick. See docs/regressions.md."
    );
    both_sides!(three_successes_reach_the_end, early(0, 0, 3));
}
