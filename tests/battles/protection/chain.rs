use super::*;

fn ready(side: Side) -> Result<Battle> {
    battle(
        side,
        mon(MEW, [PROTECT, DETECT, ENDURE, SPLASH]),
        mon(SNORLAX, [SPLASH]),
    )
}

fn pair(side: Side, first: Move, next: Move, roll: u8, success: bool) -> Result<()> {
    let mut b = ready(side)?;
    attempt(&mut b, side, first, 1, 1)?;
    attempt(&mut b, side, next, roll, if success { 2 } else { 0 })?;
    Ok(())
}
both_sides!(protect_after_protect_low, pair(PROTECT, PROTECT, 1, true));
both_sides!(
    protect_after_protect_last_success,
    pair(PROTECT, PROTECT, 127, true)
);
both_sides!(
    protect_after_protect_first_failure,
    pair(PROTECT, PROTECT, 128, false)
);
both_sides!(
    protect_after_protect_high,
    pair(PROTECT, PROTECT, 255, false)
);
both_sides!(protect_after_detect_low, pair(DETECT, PROTECT, 1, true));
both_sides!(
    protect_after_detect_last_success,
    pair(DETECT, PROTECT, 127, true)
);
both_sides!(
    protect_after_detect_first_failure,
    pair(DETECT, PROTECT, 128, false)
);
both_sides!(protect_after_detect_high, pair(DETECT, PROTECT, 255, false));
both_sides!(protect_after_endure_low, pair(ENDURE, PROTECT, 1, true));
both_sides!(
    protect_after_endure_last_success,
    pair(ENDURE, PROTECT, 127, true)
);
both_sides!(
    protect_after_endure_first_failure,
    pair(ENDURE, PROTECT, 128, false)
);
both_sides!(protect_after_endure_high, pair(ENDURE, PROTECT, 255, false));
both_sides!(detect_after_protect_low, pair(PROTECT, DETECT, 1, true));
both_sides!(
    detect_after_protect_last_success,
    pair(PROTECT, DETECT, 127, true)
);
both_sides!(
    detect_after_protect_first_failure,
    pair(PROTECT, DETECT, 128, false)
);
both_sides!(detect_after_protect_high, pair(PROTECT, DETECT, 255, false));
both_sides!(detect_after_detect_low, pair(DETECT, DETECT, 1, true));
both_sides!(
    detect_after_detect_last_success,
    pair(DETECT, DETECT, 127, true)
);
both_sides!(
    detect_after_detect_first_failure,
    pair(DETECT, DETECT, 128, false)
);
both_sides!(detect_after_detect_high, pair(DETECT, DETECT, 255, false));
both_sides!(detect_after_endure_low, pair(ENDURE, DETECT, 1, true));
both_sides!(
    detect_after_endure_last_success,
    pair(ENDURE, DETECT, 127, true)
);
both_sides!(
    detect_after_endure_first_failure,
    pair(ENDURE, DETECT, 128, false)
);
both_sides!(detect_after_endure_high, pair(ENDURE, DETECT, 255, false));
both_sides!(endure_after_protect_low, pair(PROTECT, ENDURE, 1, true));
both_sides!(
    endure_after_protect_last_success,
    pair(PROTECT, ENDURE, 127, true)
);
both_sides!(
    endure_after_protect_first_failure,
    pair(PROTECT, ENDURE, 128, false)
);
both_sides!(endure_after_protect_high, pair(PROTECT, ENDURE, 255, false));
both_sides!(endure_after_detect_low, pair(DETECT, ENDURE, 1, true));
both_sides!(
    endure_after_detect_last_success,
    pair(DETECT, ENDURE, 127, true)
);
both_sides!(
    endure_after_detect_first_failure,
    pair(DETECT, ENDURE, 128, false)
);
both_sides!(endure_after_detect_high, pair(DETECT, ENDURE, 255, false));
both_sides!(endure_after_endure_low, pair(ENDURE, ENDURE, 1, true));
both_sides!(
    endure_after_endure_last_success,
    pair(ENDURE, ENDURE, 127, true)
);
both_sides!(
    endure_after_endure_first_failure,
    pair(ENDURE, ENDURE, 128, false)
);
both_sides!(endure_after_endure_high, pair(ENDURE, ENDURE, 255, false));

fn series(side: Side, movement: Move, n: u8, roll: u8, success: bool) -> Result<()> {
    let mut b = ready(side)?;
    for i in 1..n {
        attempt(&mut b, side, movement, 1, i)?;
    }
    let t = attempt(&mut b, side, movement, roll, if success { n } else { 0 })?;
    if (2..=8).contains(&n) {
        assert!(
            t.random_checks
                .iter()
                .any(|x| x.caller.starts_with("ProtectChance") && x.roll == roll)
        );
    }
    Ok(())
}
both_sides!(protect_use_3_passes_at_63, series(PROTECT, 3, 63, true));
both_sides!(protect_use_3_fails_at_64, series(PROTECT, 3, 64, false));
both_sides!(protect_use_4_passes_at_31, series(PROTECT, 4, 31, true));
both_sides!(protect_use_4_fails_at_32, series(PROTECT, 4, 32, false));
both_sides!(protect_fifth_use_can_fail, series(PROTECT, 5, 255, false));
both_sides!(detect_use_3_passes_at_63, series(DETECT, 3, 63, true));
both_sides!(detect_use_3_fails_at_64, series(DETECT, 3, 64, false));
both_sides!(detect_use_4_passes_at_31, series(DETECT, 4, 31, true));
both_sides!(detect_use_4_fails_at_32, series(DETECT, 4, 32, false));
both_sides!(detect_fifth_use_can_fail, series(DETECT, 5, 255, false));
both_sides!(endure_use_3_passes_at_63, series(ENDURE, 3, 63, true));
both_sides!(endure_use_3_fails_at_64, series(ENDURE, 3, 64, false));
both_sides!(endure_use_4_passes_at_31, series(ENDURE, 4, 31, true));
both_sides!(endure_use_4_fails_at_32, series(ENDURE, 4, 32, false));
both_sides!(endure_fifth_use_can_fail, series(ENDURE, 5, 255, false));
core_only! {
    both_sides!(protect_use_5_passes_at_15, series(PROTECT, 5, 15, true));
    both_sides!(protect_use_5_fails_at_16, series(PROTECT, 5, 16, false));
    both_sides!(protect_use_6_passes_at_7, series(PROTECT, 6, 7, true));
    both_sides!(protect_use_6_fails_at_8, series(PROTECT, 6, 8, false));
    both_sides!(protect_use_7_passes_at_3, series(PROTECT, 7, 3, true));
    both_sides!(protect_use_7_fails_at_4, series(PROTECT, 7, 4, false));
    both_sides!(protect_use_8_passes_at_1, series(PROTECT, 8, 1, true));
    both_sides!(protect_use_8_fails_at_2, series(PROTECT, 8, 2, false));
    both_sides!(protect_use_9_fails_at_1, series(PROTECT, 9, 1, false));
    both_sides!(endure_use_5_passes_at_15, series(ENDURE, 5, 15, true));
    both_sides!(endure_use_5_fails_at_16, series(ENDURE, 5, 16, false));
    both_sides!(endure_use_6_passes_at_7, series(ENDURE, 6, 7, true));
    both_sides!(endure_use_6_fails_at_8, series(ENDURE, 6, 8, false));
    both_sides!(endure_use_7_passes_at_3, series(ENDURE, 7, 3, true));
    both_sides!(endure_use_7_fails_at_4, series(ENDURE, 7, 4, false));
    both_sides!(endure_use_8_passes_at_1, series(ENDURE, 8, 1, true));
    both_sides!(endure_use_8_fails_at_2, series(ENDURE, 8, 2, false));
    both_sides!(endure_use_9_fails_at_1, series(ENDURE, 9, 1, false));

    fn rejection(side: Side, roll: u8, count: u8) -> Result<()> {
        let mut b = ready(side)?;
        attempt(&mut b, side, PROTECT, 255, 1)?;
        let t = play(b.rolls([0, roll]), side, PROTECT, SPLASH)?;
        assert_eq!(t.after.active(side).protection_count, count);
        assert_eq!(
            t.random_checks
                .iter()
                .filter(|x| x.caller.starts_with("ProtectChance"))
                .count(),
            2
        );
        Ok(())
    }
    both_sides!(zero_then_a_success, rejection(127, 2));
    both_sides!(zero_then_a_failure, rejection(128, 0));
}

fn reset(side: Side, movement: Move, middle: Move) -> Result<()> {
    let mut b = ready(side)?;
    attempt(&mut b, side, movement, 1, 1)?;
    if middle == SPLASH {
        let t = play(&mut b, side, SPLASH, SPLASH)?;
        assert_eq!(t.after.active(side).protection_count, 0);
    } else {
        attempt(&mut b, side, middle, 255, 0)?;
    }
    attempt(&mut b, side, movement, 240, 1)?;
    Ok(())
}

fn together(side: Side, slow: Move, fast: Move) -> Result<()> {
    let mut b = battle(side, mon(SNORLAX, [slow]), mon(MEW, [fast]))?;
    let t = play(b.optional_rolls([1, 1]), side, slow, fast)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after.active(side.other()).protection_count, 1);
    assert_eq!(t.after.active(side).protection_count, 0);
    Ok(())
}
both_sides!(splash_starts_new_protect_sequence, reset(PROTECT, SPLASH));
both_sides!(failure_starts_new_protect_sequence, reset(PROTECT, PROTECT));
both_sides!(
    slower_protect_fails_after_protect,
    together(PROTECT, PROTECT)
);
both_sides!(slower_protect_fails_after_detect, together(PROTECT, DETECT));
both_sides!(slower_protect_fails_after_endure, together(PROTECT, ENDURE));
both_sides!(splash_starts_new_detect_sequence, reset(DETECT, SPLASH));
both_sides!(failure_starts_new_detect_sequence, reset(DETECT, DETECT));
both_sides!(slower_detect_fails_after_protect, together(DETECT, PROTECT));
both_sides!(slower_detect_fails_after_detect, together(DETECT, DETECT));
both_sides!(slower_detect_fails_after_endure, together(DETECT, ENDURE));
both_sides!(splash_starts_new_endure_sequence, reset(ENDURE, SPLASH));
both_sides!(failure_starts_new_endure_sequence, reset(ENDURE, ENDURE));
both_sides!(slower_endure_fails_after_protect, together(ENDURE, PROTECT));
both_sides!(slower_endure_fails_after_detect, together(ENDURE, DETECT));
both_sides!(slower_endure_fails_after_endure, together(ENDURE, ENDURE));

fn switch_out(side: Side, movement: Move) -> Result<()> {
    let mut b = battle(
        side,
        [mon(MEW, [movement]), mon(EEVEE, [movement])],
        mon(SNORLAX, [SPLASH]),
    )?;
    attempt(&mut b, side, movement, 1, 1)?;
    play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(b.state().active(side).protection_count, 0);
    attempt(&mut b, side, movement, 240, 1)?;
    play(&mut b, side, switch(1), SPLASH)?;
    attempt(&mut b, side, movement, 240, 1)?;
    Ok(())
}
fn potion(movement: Move) -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [movement]).hp(100), mon(SNORLAX, [SPLASH]))
        .bag([(item::POTION, 1)])
        .start()?;
    attempt(&mut b, Player, movement, 1, 1)?;
    let t = b.turn(use_item(item::POTION), SPLASH)?;
    assert_eq!(t.after.player.hp, 120);
    attempt(&mut b, Player, movement, 240, 1)?;
    Ok(())
}
both_sides!(switch_resets_protect, switch_out(PROTECT));
#[test]
fn potion_resets_protect() -> Result<()> {
    potion(PROTECT)
}

both_sides!(switch_resets_detect, switch_out(DETECT));
#[test]
fn potion_resets_detect() -> Result<()> {
    potion(DETECT)
}

both_sides!(switch_resets_endure, switch_out(ENDURE));
#[test]
fn potion_resets_endure() -> Result<()> {
    potion(ENDURE)
}
