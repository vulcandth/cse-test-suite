use crate::support::{
    prelude::*,
    sides::{both_sides, builder, play},
};

// Zap Cannon has accuracy byte 127. A terminal value of 255 bypasses the
// draw. Gen II multiplies twice. Gen III uses one clamped stage difference.
fn check(side: Side, accuracy: i8, evasion: i8, roll: u8, hit: bool) -> Result<()> {
    let mut b = builder(side, mon(MEW, [ZAP_CANNON]), mon(SNORLAX, [SPLASH]))
        .stage(side, Accuracy, accuracy)
        .stage(side.other(), Evasion, evasion)
        .start()?;
    let t = play(
        b.optional_roll_for("BattleCommand_CheckHit.skip_brightpowder", roll),
        side,
        ZAP_CANNON,
        SPLASH,
    )?;
    assert_eq!(t.before.active(side).stage(Accuracy), accuracy);
    assert_eq!(t.before.active(side.other()).stage(Evasion), evasion);
    assert_eq!(t.hits.len(), usize::from(hit));
    Ok(())
}
macro_rules! boundary {
    ($name:ident,$stage:expr,$limit:expr) => {
        mod $name {
            use super::*;
            both_sides!(accuracy_last_hit, check($stage, 0, $limit - 1, true));
            both_sides!(accuracy_first_miss, check($stage, 0, $limit, false));
            both_sides!(evasion_last_hit, check(0, -$stage, $limit - 1, true));
            both_sides!(evasion_first_miss, check(0, -$stage, $limit, false));
        }
    };
}
macro_rules! certain {
    ($name:ident,$stage:expr) => {
        mod $name {
            use super::*;
            both_sides!(accuracy_highest_roll, check($stage, 0, 255, true));
            both_sides!(evasion_highest_roll, check(0, -$stage, 255, true));
        }
    };
}
boundary!(minus_six, -6, 41);
boundary!(minus_five, -5, 45);
boundary!(minus_four, -4, 54);
boundary!(minus_three, -3, 63);
boundary!(minus_two, -2, 76);
boundary!(minus_one, -1, 95);
boundary!(neutral, 0, 127);
boundary!(plus_one, 1, 168);
boundary!(plus_two, 2, 210);
boundary!(plus_three, 3, 254);
certain!(plus_four, 4);
certain!(plus_five, 5);
certain!(plus_six, 6);
both_sides!(
    both_maximum_last_hit,
    check(6, 6, if crate::GEN == 2 { 124 } else { 126 }, true),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    both_maximum_first_miss,
    check(6, 6, if crate::GEN == 2 { 125 } else { 127 }, false)
);
both_sides!(both_maximum_at_roll_zero, check(6, 6, 0, true));
both_sides!(
    both_minimum_last_hit,
    check(-6, -6, if crate::GEN == 2 { 122 } else { 126 }, true),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    both_minimum_first_miss,
    check(-6, -6, if crate::GEN == 2 { 123 } else { 127 }, false)
);
both_sides!(both_minimum_at_roll_zero, check(-6, -6, 0, true));
both_sides!(
    combined_lower_limit_last_hit,
    check(-6, 6, if crate::GEN == 2 { 12 } else { 40 }, true),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    combined_lower_limit_first_miss,
    check(-6, 6, if crate::GEN == 2 { 13 } else { 41 }, false)
);
both_sides!(combined_lower_limit_at_roll_zero, check(-6, 6, 0, true));
both_sides!(
    two_three_stage_changes_last_hit,
    check(-3, 3, if crate::GEN == 2 { 30 } else { 40 }, true),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    two_three_stage_changes_first_miss,
    check(-3, 3, if crate::GEN == 2 { 31 } else { 41 }, false)
);
both_sides!(two_three_stage_changes_at_roll_zero, check(-3, 3, 0, true));
both_sides!(
    small_positive_difference_last_hit,
    check(5, 4, if crate::GEN == 2 { 143 } else { 167 }, true),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    small_positive_difference_first_miss,
    check(5, 4, if crate::GEN == 2 { 144 } else { 168 }, false)
);
both_sides!(small_positive_difference_at_roll_zero, check(5, 4, 0, true));
both_sides!(
    small_negative_difference_last_hit,
    check(-5, -4, if crate::GEN == 2 { 103 } else { 94 }, true)
);
both_sides!(
    small_negative_difference_first_miss,
    check(-5, -4, if crate::GEN == 2 { 104 } else { 95 }, false),
    ignore_gen3 = "Gen3 applies two accuracy factors instead of a single stage difference. See docs/regressions.md."
);
both_sides!(
    small_negative_difference_at_roll_zero,
    check(-5, -4, 0, true)
);
both_sides!(
    combined_upper_limit_at_the_highest_roll,
    check(6, -6, 255, true)
);
