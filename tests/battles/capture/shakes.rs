use super::*;

fn attempt(roll: u8, shakes: &[u8]) -> Result<(Battle, Turn)> {
    let mut b = wild(POKE_BALL)?;
    if crate::GEN == 2 {
        b.catch_roll(roll);
    }
    b.shake_rolls(shakes.iter().copied());
    let t = b.turn(use_item(POKE_BALL), TACKLE)?;
    Ok((b, t))
}

fn broke_free(good: usize, bad: u8, message: &str) -> Result<()> {
    let limit = if crate::GEN == 2 { 126 } else { 125 };
    let mut rolls = vec![limit - 1; good];
    if crate::GEN == 3 || good < 3 {
        rolls.push(bad);
    }
    let (b, t) = attempt(255, &rolls)?;
    let c = t.capture.expect("throw");
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(c.roll, (crate::GEN == 2).then_some(255));
    assert_eq!(c.shakes as usize, good);
    assert!(!c.caught);
    assert_eq!(
        c.checks,
        rolls
            .into_iter()
            .map(|roll| ShakeCheck { roll, limit })
            .collect::<Vec<_>>()
    );
    t.messages.assert_order(&["ItemUsed", message, "UsedMove"]);
    t.messages.assert_absent("GotchaMonWasCaught");
    assert!(b.player().hp < t.before.player.hp);
    assert_eq!(b.quantity(POKE_BALL)?, 1);
    assert_eq!(b.party_count()?, 1);
    Ok(())
}

fn caught(roll: u8, shakes: &[u8]) -> Result<()> {
    let (b, t) = attempt(roll, shakes)?;
    let c = t.capture.expect("throw");
    assert!(c.caught);
    assert_eq!(c.shakes, 3);
    assert_eq!(c.roll, (crate::GEN == 2).then_some(roll));
    assert_eq!(c.checks.iter().map(|v| v.roll).collect::<Vec<_>>(), shakes);
    assert_eq!(t.after.outcome, Outcome::Caught);
    t.messages
        .assert_order(&["ItemUsed", "GotchaMonWasCaught", "AskGiveNickname"]);
    t.messages.assert_absent("UsedMove");
    assert_eq!(b.player().hp, t.before.player.hp);
    assert_eq!(b.quantity(POKE_BALL)?, 1);
    assert_eq!(b.party_count()?, 2);
    assert_eq!(b.party(Player, 2)?.species, EEVEE);
    Ok(())
}

#[test]
fn escape_after_0_good_checks() -> Result<()> {
    broke_free(0, if crate::GEN == 2 { 126 } else { 125 }, "BallBrokeFree")
}

#[test]
fn roll_255_after_0_good_checks() -> Result<()> {
    broke_free(0, 255, "BallBrokeFree")
}

#[test]
fn escape_after_1_good_checks() -> Result<()> {
    broke_free(
        1,
        if crate::GEN == 2 { 126 } else { 125 },
        "BallAppearedCaught",
    )
}

#[test]
fn roll_255_after_1_good_checks() -> Result<()> {
    broke_free(1, 255, "BallAppearedCaught")
}

#[test]
fn escape_after_2_good_checks() -> Result<()> {
    broke_free(
        2,
        if crate::GEN == 2 { 126 } else { 125 },
        "BallAlmostHadIt",
    )
}

#[test]
fn roll_255_after_2_good_checks() -> Result<()> {
    broke_free(2, 255, "BallAlmostHadIt")
}

#[test]
fn escape_after_3_good_checks() -> Result<()> {
    broke_free(3, if crate::GEN == 2 { 126 } else { 125 }, "BallSoClose")
}

core_only! {
    #[test]
    fn one_below_the_rate() -> Result<()> {
        caught(13, &[])
    }
    #[test]
    fn equality_is_a_catch() -> Result<()> {
        caught(14, &[])
    }
    #[test]
    fn just_above_the_rate_is_a_miss() -> Result<()> {
        let (b, t) = attempt(15, &[0, 0, 0])?;
        assert_eq!(b.party_count()?, 1);
        assert_eq!(t.after.outcome, Outcome::InProgress);
        assert_eq!(t.capture.unwrap().shakes, 3);
        t.messages.assert_contains("BallSoClose");
        Ok(())
    }
}
gen3_only! {
    #[test]
    fn the_last_good_roll_passes_every_time() -> Result<()> {
        caught(0, &[124; 4])
    }
    #[test]
    fn a_changed_final_roll_changes_the_result() -> Result<()> {
        let (_, a) = attempt(0, &[6, 100, 50, 124])?;
        let (_, b) = attempt(0, &[6, 100, 50, 125])?;
        assert_eq!(
            (a.after.outcome, b.after.outcome),
            (Outcome::Caught, Outcome::InProgress)
        );
        Ok(())
    }
    #[test]
    fn the_first_failure_ends_the_checks() -> Result<()> {
        let (_, t) = attempt(0, &[6, 100, 212])?;
        let checks = t.capture.unwrap().checks;
        assert_eq!(
            checks.iter().map(|c| c.roll).collect::<Vec<_>>(),
            [6, 100, 212]
        );
        Ok(())
    }
    #[test]
    fn no_extra_check_after_the_catch() -> Result<()> {
        caught(0, &[6, 100, 50, 18])
    }
    #[test]
    fn a_guaranteed_rate_skips_all_checks() -> Result<()> {
        let mut b = Battle::builder(
            lead(),
            mon(MAGIKARP, [SPLASH]).hp(1).status(Status::Sleep(2)),
        )
        .wild()
        .bag([(POKE_BALL, 1)])
        .start()?;
        let t = b.turn(use_item(POKE_BALL), SPLASH)?;
        let c = t.capture.unwrap();
        assert_eq!(c.rate, Some(255));
        assert!(c.caught && c.checks.is_empty());
        Ok(())
    }
}

fn second(first: usize, succeeds: bool) -> Result<()> {
    let mut rolls = vec![0; first];
    if first < 3 || crate::GEN == 3 {
        rolls.push(255);
    }
    let (mut b, t) = attempt(255, &rolls)?;
    assert_eq!(t.capture.unwrap().shakes as usize, first);
    if succeeds {
        if crate::GEN == 2 {
            b.catch_roll(0);
        } else {
            b.shake_rolls([0; 4]);
        }
    }
    let second = b.turn(use_item(POKE_BALL), SPLASH)?;
    let c = second.capture.unwrap();
    assert_eq!(c.caught, succeeds);
    assert_eq!(c.shakes, if succeeds { 3 } else { 0 });
    assert_eq!(b.quantity(POKE_BALL)?, 0);
    assert_eq!(b.party_count()?, if succeeds { 2 } else { 1 });
    Ok(())
}

#[test]
fn a_second_throw_can_catch_after_0_shakes() -> Result<()> {
    second(0, true)
}

#[test]
fn a_second_throw_can_miss_after_0_shakes() -> Result<()> {
    second(0, false)
}

#[test]
fn a_second_throw_can_catch_after_1_shakes() -> Result<()> {
    second(1, true)
}

#[test]
fn a_second_throw_can_miss_after_1_shakes() -> Result<()> {
    second(1, false)
}

#[test]
fn a_second_throw_can_catch_after_2_shakes() -> Result<()> {
    second(2, true)
}

#[test]
fn a_second_throw_can_miss_after_2_shakes() -> Result<()> {
    second(2, false)
}

#[test]
fn a_second_throw_can_catch_after_3_shakes() -> Result<()> {
    second(3, true)
}

#[test]
fn a_second_throw_can_miss_after_3_shakes() -> Result<()> {
    second(3, false)
}

fn replay(seed: u32) -> Result<()> {
    let mut b = Battle::builder(lead(), target())
        .wild()
        .bag([(POKE_BALL, 2)])
        .seed(seed)
        .start()?;
    let first = b.turn(use_item(POKE_BALL), TACKLE)?;
    let record = first.capture.expect("throw");
    let rolls = record.checks.iter().map(|c| c.roll).collect::<Vec<_>>();
    let (_, t) = attempt(record.roll.unwrap_or_default(), &rolls)?;
    assert_eq!(t.after.outcome, first.after.outcome);
    assert_eq!(t.capture, Some(record));
    Ok(())
}
#[test]
fn replay_a_seeded_throw() -> Result<()> {
    replay(1234)
}
#[test]
fn replay_another_seed() -> Result<()> {
    replay(1)
}
