use crate::support::prelude::*;

fn singer() -> Mon {
    mon(LAPRAS, [PERISH_SONG, SPLASH, BATON_PASS])
}

fn listener() -> Mon {
    mon(ELECTRODE, [SPLASH])
}

fn one_left() -> Result<Battle> {
    let mut b = Battle::builder(singer(), listener()).start()?;
    b.turn(PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    Ok(b)
}

#[test]
fn both_members_survive_the_count_of_one() -> Result<()> {
    let b = one_left()?;
    assert_eq!((b.player().perish_count, b.opponent().perish_count), (1, 1));
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn both_members_faint_at_zero() -> Result<()> {
    let mut b = one_left()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert!(t.after.player.fainted() && t.after.opponent.fainted());
    assert_eq!(
        (t.after.player.perish_count, t.after.opponent.perish_count),
        (0, 0)
    );
    Ok(())
}

#[test]
fn a_standard_double_knockout_is_a_loss() -> Result<()> {
    let mut b = one_left()?;
    assert_eq!(b.turn(SPLASH, SPLASH)?.after.outcome, Outcome::Lost);
    Ok(())
}

#[test]
fn repetition_cannot_reset_the_count() -> Result<()> {
    let mut b = Battle::new(singer(), listener())?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(PERISH_SONG, SPLASH)?;
    assert_eq!(t.after.player.perish_count, 2);
    assert_eq!(t.after.opponent.perish_count, 2);
    Ok(())
}

#[test]
fn a_later_song_affects_only_the_new_member() -> Result<()> {
    let mut b = Battle::new(singer(), [listener(), mon(MEW, [SPLASH])])?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(PERISH_SONG, switch(2))?;
    assert_eq!(t.after.player.perish_count, 2);
    assert_eq!(t.after.opponent.perish_count, 3);
    Ok(())
}

#[test]
fn a_switch_on_the_last_turn_saves_the_singer() -> Result<()> {
    let mut b = Battle::new([singer(), mon(MEW, [SPLASH])], listener())?;
    b.turn(PERISH_SONG, SPLASH)?;
    for _ in 0..2 {
        b.turn(SPLASH, SPLASH)?;
    }
    let t = b.turn(switch(2), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    assert!(!b.party(Player, 1)?.fainted());
    Ok(())
}

fn transfer(choice: Action, expected: u8) -> Result<()> {
    let mut b = Battle::new([singer(), listener()], mon(MEW, [SPLASH]))?;
    b.turn(PERISH_SONG, SPLASH)?;
    let t = b.turn(choice, SPLASH)?;
    assert_eq!(t.after.player.slot, 2);
    assert_eq!(t.after.player.perish_count, expected);
    Ok(())
}

#[test]
fn baton_pass_transfers_the_count() -> Result<()> {
    transfer(BATON_PASS.into(), 2)
}

#[test]
fn a_regular_switch_removes_the_count() -> Result<()> {
    transfer(switch(2), 0)
}
