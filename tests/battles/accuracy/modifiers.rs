use super::*;

fn check(side: Side, accuracy: i8, evasion: i8, roll: u8, expected: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [WATER_GUN]), mon(SNORLAX, [SPLASH]))
        .stage(side, Accuracy, accuracy)
        .stage(side.other(), Evasion, evasion)
        .start()?;
    let t = play(test_roll(&mut b, roll), side, WATER_GUN, SPLASH)?;
    assert_eq!(t.before.active(side).stage(Accuracy), accuracy);
    assert_eq!(t.before.active(side.other()).stage(Evasion), evasion);
    assert_eq!(t.hits_by(side).count(), usize::from(expected));
    Ok(())
}

// Core applies the two multipliers separately. Gen3 uses the difference
// between the stages, capped at six ranks in either direction.

both_sides!(
    one_rank_each_way,
    check(-1, 1, 148, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(one_rank_of_accuracy_loss_alone, check(-1, 0, 148, true));
both_sides!(one_rank_of_evasion_alone, check(0, 1, 148, true));
both_sides!(one_rank_each_way_with_low_roll, check(-1, 1, 0, true));

both_sides!(
    two_ranks_each_way,
    check(-2, 2, 100, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(two_ranks_of_accuracy_loss_alone, check(-2, 0, 100, true));
both_sides!(two_ranks_of_evasion_alone, check(0, 2, 100, true));
both_sides!(two_ranks_each_way_with_low_roll, check(-2, 2, 0, true));

both_sides!(
    three_ranks_each_way,
    check(-3, 3, 74, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(three_ranks_of_accuracy_loss_alone, check(-3, 0, 74, true));
both_sides!(three_ranks_of_evasion_alone, check(0, 3, 74, true));
both_sides!(three_ranks_each_way_with_low_roll, check(-3, 3, 0, true));

both_sides!(
    four_ranks_each_way,
    check(-4, 4, 60, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(four_ranks_of_accuracy_loss_alone, check(-4, 0, 60, true));
both_sides!(four_ranks_of_evasion_alone, check(0, 4, 60, true));
both_sides!(four_ranks_each_way_with_low_roll, check(-4, 4, 0, true));

both_sides!(
    five_ranks_each_way,
    check(-5, 5, 46, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(five_ranks_of_accuracy_loss_alone, check(-5, 0, 46, true));
both_sides!(five_ranks_of_evasion_alone, check(0, 5, 46, true));
both_sides!(five_ranks_each_way_with_low_roll, check(-5, 5, 0, true));

both_sides!(
    six_ranks_each_way,
    check(-6, 6, 35, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);
both_sides!(six_ranks_of_accuracy_loss_alone, check(-6, 0, 35, true));
both_sides!(six_ranks_of_evasion_alone, check(0, 6, 35, true));
both_sides!(six_ranks_each_way_with_low_roll, check(-6, 6, 0, true));

both_sides!(
    both_raised_by_1,
    check(1, 1, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_lowered_by_1,
    check(-1, -1, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_raised_by_2,
    check(2, 2, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_lowered_by_2,
    check(-2, -2, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(both_raised_by_3, check(3, 3, 255, true));

both_sides!(
    both_lowered_by_3,
    check(-3, -3, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(both_raised_by_4, check(4, 4, 255, true));

both_sides!(
    both_lowered_by_4,
    check(-4, -4, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_raised_by_5,
    check(5, 5, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_lowered_by_5,
    check(-5, -5, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_raised_by_6,
    check(6, 6, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(
    both_lowered_by_6,
    check(-6, -6, 255, crate::GEN == 3),
    ignore_gen3 = "Gen3 applies the two stage multipliers separately. See docs/regressions.md."
);

both_sides!(both_raised_by_1_with_low_roll, check(1, 1, 0, true));

both_sides!(both_raised_by_2_with_low_roll, check(2, 2, 0, true));

both_sides!(both_raised_by_3_with_low_roll, check(3, 3, 0, true));

both_sides!(both_raised_by_4_with_low_roll, check(4, 4, 0, true));

both_sides!(both_raised_by_5_with_low_roll, check(5, 5, 0, true));

both_sides!(both_raised_by_6_with_low_roll, check(6, 6, 0, true));

both_sides!(both_lowered_by_1_with_low_roll, check(-1, -1, 0, true));

both_sides!(both_lowered_by_2_with_low_roll, check(-2, -2, 0, true));

both_sides!(both_lowered_by_3_with_low_roll, check(-3, -3, 0, true));

both_sides!(both_lowered_by_4_with_low_roll, check(-4, -4, 0, true));

both_sides!(both_lowered_by_5_with_low_roll, check(-5, -5, 0, true));

both_sides!(both_lowered_by_6_with_low_roll, check(-6, -6, 0, true));
