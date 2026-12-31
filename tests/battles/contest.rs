//! Park Ball rules, selection of the retained catch, and registration.
use crate::support::prelude::*;

fn good(b: &mut Battle) -> &mut Battle {
    if crate::GEN == 2 {
        b.catch_roll(0)
    } else {
        b.shake_rolls([0; 4])
    }
}
fn bad(b: &mut Battle) -> &mut Battle {
    if crate::GEN == 2 {
        b.catch_roll(255)
    } else {
        b.shake_rolls([255])
    }
}

fn lead() -> Mon {
    mon(MEW, [PSYCHIC_M, SPLASH])
}
fn target() -> Mon {
    mon(SCYTHER, [SPLASH]).level(14)
}

fn contest(balls: u8) -> BattleBuilder {
    Battle::builder(lead(), target()).contest(balls)
}

fn previous() -> Result<Battle> {
    contest(20)
        .previous_entry(mon(CATERPIE, [TACKLE]).level(10).hp(2))
        .start()
}

#[test]
fn one_member_can_enter() -> Result<()> {
    let b = contest(20).start()?;
    assert_eq!(b.player().species, MEW);
    Ok(())
}

#[test]
fn a_second_member_cannot_enter() -> Result<()> {
    let e = Battle::builder([lead(), lead()], target())
        .contest(20)
        .start()
        .err()
        .unwrap();
    assert!(e.to_string().contains("one player member"));
    Ok(())
}

#[test]
fn a_contest_starts_with_twenty_park_balls() -> Result<()> {
    let b = contest(20).start()?;
    assert_eq!(b.park_balls()?, 20);
    Ok(())
}

#[test]
fn a_contest_cannot_resume_with_no_balls() -> Result<()> {
    let e = contest(0).start().err().unwrap();
    assert!(e.to_string().contains("1 to 20"));
    Ok(())
}

#[test]
fn a_contest_cannot_start_with_an_extra_ball() -> Result<()> {
    let e = contest(21).start().err().unwrap();
    assert!(e.to_string().contains("1 to 20"));
    Ok(())
}

#[test]
fn a_regular_battle_has_no_park_ball_action() -> Result<()> {
    let b = Battle::wild(lead(), target())?;
    assert!(b.check_action(Player, ParkBall).is_err());
    Ok(())
}

#[test]
fn only_the_player_can_throw_a_park_ball() -> Result<()> {
    let b = contest(20).start()?;
    assert!(b.check_action(Opponent, ParkBall).is_err());
    Ok(())
}

#[test]
fn a_contest_blocks_balls_from_the_bag() -> Result<()> {
    let b = contest(20).bag([(item::MASTER_BALL, 1)]).start()?;
    let e = b
        .check_action(Player, use_item(item::MASTER_BALL))
        .unwrap_err();
    assert!(e.to_string().contains("ParkBall"));
    Ok(())
}

#[test]
fn a_regular_battle_accepts_a_ball_from_the_bag() -> Result<()> {
    let b = Battle::builder(lead(), target())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    b.check_action(Player, use_item(item::MASTER_BALL))?;
    Ok(())
}

#[test]
fn a_park_ball_uses_the_contest_rate() -> Result<()> {
    let mut b = contest(20).start()?;
    let t = bad(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.capture.unwrap().rate, Some(22));
    Ok(())
}

#[test]
fn a_poke_ball_uses_the_standard_rate() -> Result<()> {
    let mut b = Battle::builder(lead(), target())
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    let t = bad(&mut b).turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.capture.unwrap().rate, Some(15));
    Ok(())
}

#[test]
fn a_throw_costs_one_park_ball() -> Result<()> {
    let mut b = contest(20).start()?;
    bad(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(b.park_balls()?, 19);
    Ok(())
}

#[test]
fn a_move_costs_no_park_balls() -> Result<()> {
    let mut b = contest(20).start()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.park_balls()?, 20);
    Ok(())
}

#[test]
fn a_success_on_the_last_ball_keeps_the_catch() -> Result<()> {
    let mut b = contest(1).start()?;
    let t = good(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_failure_on_the_last_ball_ends_the_encounter() -> Result<()> {
    let mut b = contest(1).start()?;
    let t = bad(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::OutOfBalls);
    b.finish()?;
    Ok(())
}

#[test]
fn a_failure_with_one_spare_ball_allows_another_throw() -> Result<()> {
    let mut b = contest(2).start()?;
    bad(&mut b).turn(ParkBall, SPLASH)?;
    let t = good(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    Ok(())
}

#[test]
fn a_failed_final_throw_still_allows_the_wild_move() -> Result<()> {
    let mut b = contest(1).start()?;
    let t = bad(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.after.active(Opponent).pp(SPLASH), 39);
    Ok(())
}

#[test]
fn a_successful_final_throw_prevents_the_wild_move() -> Result<()> {
    let mut b = contest(1).start()?;
    let t = good(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(t.after.active(Opponent).pp(SPLASH), 40);
    Ok(())
}

#[test]
fn a_slow_player_can_leave_the_contest_encounter() -> Result<()> {
    let mut b = Battle::builder(mon(SLOWPOKE, [SPLASH]).level(5), target())
        .contest(20)
        .start()?;
    let t = b.turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn a_knockout_gives_no_contest_entry() -> Result<()> {
    let mut b = contest(20).start()?;
    b.turn(PSYCHIC_M, SPLASH)?;
    b.finish()?;
    assert_eq!(b.contest_entry()?, None);
    Ok(())
}

#[test]
fn the_first_catch_becomes_the_entry() -> Result<()> {
    let mut b = contest(20).start()?;
    good(&mut b).turn(ParkBall, SPLASH)?;
    b.finish()?;
    assert_eq!(b.contest_entry()?.unwrap().species, SCYTHER);
    Ok(())
}

#[test]
fn the_first_catch_skips_the_switch_prompt() -> Result<()> {
    let mut b = contest(20).start()?;
    let t = good(&mut b).turn(ParkBall, SPLASH)?;
    t.messages.assert_absent("ContestAskSwitchText");
    Ok(())
}

#[test]
fn the_second_catch_opens_the_switch_prompt() -> Result<()> {
    let mut b = previous()?;
    let t = good(b.keep_entry()).turn(ParkBall, SPLASH)?;
    t.messages.assert_contains("ContestAskSwitchText");
    Ok(())
}

#[test]
fn a_failed_throw_preserves_the_entry() -> Result<()> {
    let mut b = previous()?;
    let before = b.contest_entry()?.unwrap();
    bad(&mut b).turn(ParkBall, SPLASH)?;
    assert_eq!(b.contest_entry()?, Some(before));
    Ok(())
}

#[test]
fn no_keeps_the_original_entry_after_exit() -> Result<()> {
    let mut b = previous()?;
    let before = b.contest_entry()?.unwrap();
    good(b.keep_entry()).turn(ParkBall, SPLASH)?;
    b.finish()?;
    assert_eq!(b.contest_entry()?, Some(before));
    Ok(())
}

#[test]
fn yes_keeps_the_new_entry_after_exit() -> Result<()> {
    let mut b = previous()?;
    let target = b.opponent().member;
    good(b.replace_entry()).turn(ParkBall, SPLASH)?;
    b.finish()?;
    assert_eq!(b.contest_entry()?, Some(target));
    Ok(())
}

#[test]
fn the_pokedex_keeps_the_replaced_entry() -> Result<()> {
    let mut b = previous()?;
    good(b.replace_entry()).turn(ParkBall, SPLASH)?;
    assert!(b.caught(CATERPIE)?);
    Ok(())
}

#[test]
fn the_pokedex_records_a_declined_catch() -> Result<()> {
    let mut b = previous()?;
    good(b.keep_entry()).turn(ParkBall, SPLASH)?;
    assert!(b.caught(SCYTHER)?);
    Ok(())
}

#[test]
fn the_pokedex_excludes_an_escaped_target_from_the_caught_list() -> Result<()> {
    let mut b = previous()?;
    b.turn(Run, SPLASH)?;
    assert!(!b.caught(SCYTHER)?);
    Ok(())
}

#[test]
fn a_contest_catch_does_not_join_the_party() -> Result<()> {
    let mut b = contest(20).start()?;
    good(&mut b).turn(ParkBall, SPLASH)?;
    b.finish()?;
    assert_eq!(b.emulator().byte("wPartyCount")?, 1);
    Ok(())
}

#[test]
fn a_regular_catch_joins_the_party() -> Result<()> {
    let mut b = Battle::builder(lead(), target())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()?;
    b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 2)?.species, SCYTHER);
    Ok(())
}

mod gates;
mod judging;
mod results;
mod scoring;
mod timer;
