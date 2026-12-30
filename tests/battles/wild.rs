use crate::support::prelude::*;

fn encounter() -> Result<Battle> {
    Battle::wild(
        mon(MEW, [TACKLE, SPLASH]),
        mon(MAGIKARP, [SPLASH]).level(9).hp(1),
    )
}

#[test]
fn the_game_uses_wild_battle_mode() -> Result<()> {
    let b = encounter()?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 1);
    Ok(())
}

#[test]
fn a_trainer_uses_the_other_mode() -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.emulator().byte("wBattleMode")?, 2);
    Ok(())
}

#[test]
fn the_opponent_has_the_specified_level() -> Result<()> {
    let b = encounter()?;
    assert_eq!(b.opponent().level, 9);
    Ok(())
}

#[test]
fn a_knockout_ends_the_battle() -> Result<()> {
    let mut b = encounter()?;
    b.turn(TACKLE, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

#[test]
fn no_knockout_allows_another_turn() -> Result<()> {
    let mut b = encounter()?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_faster_player_can_escape() -> Result<()> {
    let mut b = encounter()?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    Ok(())
}

#[test]
fn run_is_unavailable_for_a_trainer_battle() -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let e = b.check_action(Player, Run).unwrap_err();
    assert!(e.to_string().contains("wild battle"));
    Ok(())
}

#[test]
fn the_wild_target_cannot_switch() -> Result<()> {
    let b = encounter()?;
    let e = b.check_action(Opponent, switch(2)).unwrap_err();
    assert!(e.to_string().contains("wild opponent"));
    Ok(())
}

#[test]
fn two_wild_opponents_are_invalid() -> Result<()> {
    let foe = mon(MAGIKARP, [SPLASH]);
    let result = Battle::builder(mon(MEW, [TACKLE]), [foe.clone(), foe])
        .wild()
        .start();
    let e = result.err().expect("two wild opponents must fail");
    assert!(e.to_string().contains("one target"));
    Ok(())
}

#[test]
fn wild_pp_and_the_capture_backup_decrease_together() -> Result<()> {
    let mut b = Battle::wild(
        mon(MEW, [SPLASH]),
        mon(SNORLAX, [SPLASH, DRAGON_RAGE]).pp(DRAGON_RAGE, 3),
    )?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_absent("NoPPLeft");
    assert_eq!(t.hits[0].damage(), 40);
    assert_eq!(t.after.opponent.pp(DRAGON_RAGE), 2);
    assert_eq!(b.emulator().read::<4>("wWildMonPP")?, [40, 2, 0, 0]);
    Ok(())
}
