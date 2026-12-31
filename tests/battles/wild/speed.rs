use super::*;

// Both games add 30 for each previous failure.
// Only Crystal accepts equality. Return the first failing byte.
fn threshold(attempt: u8) -> u8 {
    let n = u16::from(attempt);
    let first_failure = if crate::GEN == 2 {
        50 * 32 / (150 / 4) + 30 * (n - 1) + 1
    } else {
        50 * 128 / 150 + 30 * (n - 1)
    };
    first_failure as u8
}

fn attempt(failures: u8, roll: u8, expected: Outcome) -> Result<()> {
    let mut b = slow()?;
    assert_eq!((b.player().speed, b.opponent().speed), (50, 150));
    for _ in 0..failures {
        let t = b.escape_roll(255).turn(Run, SPLASH)?;
        assert_eq!(t.after.outcome, Outcome::InProgress);
    }
    let t = b.escape_roll(roll).turn(Run, SPLASH)?;
    assert_eq!(t.escape_checks.len(), 1);
    assert_eq!(t.escape_checks[0].roll, roll);
    assert_eq!(t.escape_checks[0].attempt, failures + 1);
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn the_first_attempt_succeeds_below_the_threshold() -> Result<()> {
    attempt(0, threshold(1) - 1, Outcome::Escaped)
}
gen3_regression! {
    "Gen3 still uses the Crystal escape threshold. See docs/regressions.md.",
    #[test]
    fn the_first_attempt_fails_at_the_threshold() -> Result<()> {
        attempt(0, threshold(1), Outcome::InProgress)
    }
}
#[test]
fn one_failure_increases_the_threshold_by_thirty() -> Result<()> {
    attempt(1, threshold(2) - 1, Outcome::Escaped)
}
gen3_regression! {
    "Gen3 still uses the Crystal escape threshold. See docs/regressions.md.",
    #[test]
    fn one_failure_is_insufficient_at_the_second_threshold() -> Result<()> {
        attempt(1, threshold(2), Outcome::InProgress)
    }
}
#[test]
fn two_failures_increase_the_threshold_by_sixty() -> Result<()> {
    attempt(2, threshold(3) - 1, Outcome::Escaped)
}
gen3_regression! {
    "Gen3 still uses the Crystal escape threshold. See docs/regressions.md.",
    #[test]
    fn two_failures_are_insufficient_at_the_third_threshold() -> Result<()> {
        attempt(2, threshold(3), Outcome::InProgress)
    }
}

fn reset(interrupt: bool, expected: u8) -> Result<()> {
    let mut b = slow()?;
    b.escape_roll(255).turn(Run, SPLASH)?;
    if interrupt {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.escape_roll(255).turn(Run, SPLASH)?;
    assert_eq!(t.escape_checks[0].attempt, expected);
    Ok(())
}

gen3_regression! {
    "Fight resets the escape counter. See docs/regressions.md.",
    #[test]
    fn attack_between_attempts() -> Result<()> {
        reset(true, if crate::GEN == 2 { 1 } else { 2 })
    }
}
#[test]
fn two_consecutive_attempts() -> Result<()> {
    reset(false, 2)
}
gen3_regression! {
    "Gen3 still uses the Crystal escape threshold. See docs/regressions.md.",
    #[test]
    fn first_attempt_with_a_roll_of_43() -> Result<()> {
        let outcome = if crate::GEN == 2 { Outcome::Escaped } else { Outcome::InProgress };
        attempt(0, 43, outcome)
    }
}
#[test]
fn the_same_roll_works_after_one_failure() -> Result<()> {
    attempt(1, threshold(1) - 1, Outcome::Escaped)
}
#[test]
fn the_same_roll_works_after_two_failures() -> Result<()> {
    attempt(2, threshold(2) - 1, Outcome::Escaped)
}
#[test]
fn the_same_roll_works_after_three_failures() -> Result<()> {
    attempt(3, threshold(3) - 1, Outcome::Escaped)
}

#[test]
fn an_equal_speed_permits_escape_without_a_roll() -> Result<()> {
    let mut b = Battle::wild(mon(MEW, [SPLASH]), mon(MEW, [SPLASH]))?;
    let t = b.turn(Run, SPLASH)?;
    assert!(t.escape_checks.is_empty());
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn one_less_speed_can_prevent_escape() -> Result<()> {
    let mut b = Battle::wild(
        mon(MEW, [SPLASH]),
        mon(MEW, [SPLASH]).evs([0, 0, 0, if crate::GEN == 2 { 8 } else { 4 }, 0, 0]),
    )?;
    assert_eq!(b.player().speed + 1, b.opponent().speed);
    let t = b.escape_roll(255).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn an_attack_after_failed_escape_can_end_the_battle() -> Result<()> {
    let mut b = Battle::wild(
        mon(SLOWPOKE, [SPLASH]).level(20).hp(40),
        mon(GASTLY, [DRAGON_RAGE]).level(20),
    )?;
    let t = b.escape_roll(255).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn one_extra_hp_permits_another_escape_attempt() -> Result<()> {
    let mut b = Battle::wild(
        mon(SLOWPOKE, [SPLASH]).level(20).hp(41),
        mon(GASTLY, [DRAGON_RAGE]).level(20),
    )?;
    let t = b.escape_roll(255).turn(Run, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_recorded_roll_repeats_the_result() -> Result<()> {
    let mut b = slow()?;
    let t = b.turn(Run, SPLASH)?;
    let mut replay = Battle::builder(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [SPLASH]))
        .wild()
        .start()?;
    let next = replay
        .escape_roll(t.escape_checks[0].roll)
        .turn(Run, SPLASH)?;
    assert_eq!(next.escape_checks, t.escape_checks);
    assert_eq!(next.after.outcome, t.after.outcome);
    Ok(())
}

fn second_choice(roll: u8, expected: Outcome) -> Result<()> {
    let mut b = Battle::wild(
        [mon(SNORLAX, [SPLASH]).hp(40), mon(EEVEE, [SPLASH])],
        mon(JOLTEON, [DRAGON_RAGE]),
    )?;
    let t = b
        .escape_roll(255)
        .escape_roll(roll)
        .escape_on_faint()
        .turn(Run, DRAGON_RAGE)?;
    t.messages
        .assert_order(&["CantEscape", "UsedMoveText", "MonFainted", "UseNextMon"]);
    assert_eq!(t.escape_checks.len(), 2);
    assert_eq!(t.escape_checks[0].attempt, 1);
    assert_eq!(t.escape_checks[1].attempt, 2);
    assert_eq!(t.escape_checks[1].roll, roll);
    assert_eq!(t.after.outcome, expected);
    Ok(())
}

#[test]
fn a_knockout_permits_a_second_attempt_in_one_turn() -> Result<()> {
    second_choice(0, Outcome::Escaped)
}

#[test]
fn both_attempts_can_fail_in_one_turn() -> Result<()> {
    second_choice(255, Outcome::InProgress)
}

core_only! {
    // Reproduce the exact original discrepancy inputs, in addition to
    // bracketing the measured boundaries above.
    #[test]
    fn roll_72_fails_on_attempt_1() -> Result<()> {
        attempt(0, 72, Outcome::InProgress)
    }

    #[test]
    fn roll_102_fails_on_attempt_2() -> Result<()> {
        attempt(1, 102, Outcome::InProgress)
    }

    #[test]
    fn roll_132_fails_on_attempt_3() -> Result<()> {
        attempt(2, 132, Outcome::InProgress)
    }
}
