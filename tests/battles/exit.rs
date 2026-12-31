//! Keep the turn snapshot and the party after ExitBattle separate.
use crate::support::prelude::*;

mod items;
mod rewards;

fn lead() -> Mon {
    mon(MEW, [DRAGON_RAGE, SPLASH, TELEPORT])
}

fn foe() -> Mon {
    mon(MAGIKARP, [SPLASH, DRAGON_RAGE, TELEPORT])
        .level(5)
        .hp(1)
}

fn wild(user: Mon) -> Result<Battle> {
    Battle::builder(user, foe())
        .wild()
        .bag([(item::MASTER_BALL, 1)])
        .start()
}

fn closed(b: &Battle) -> Result<()> {
    for name in [
        "wBattleMode",
        "wBattleType",
        "wOtherTrainerClass",
        "wFailedToFlee",
        "wNumFleeAttempts",
        "wForcedSwitch",
        "wPartyMenuCursor",
        "wBattleMenuCursorPosition",
        "wPlayerToxicCount",
        "wEnemyToxicCount",
    ] {
        assert_eq!(b.emulator().byte(name)?, 0, "{name}");
    }
    Ok(())
}

#[test]
fn a_rejected_exit_still_allows_a_turn() -> Result<()> {
    let mut b = wild(lead())?;
    assert_eq!(
        b.finish().unwrap_err().to_string(),
        "battle still in progress"
    );
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(
        b.finish().unwrap_err().to_string(),
        "battle still in progress"
    );
    assert_eq!(t.after.outcome, Outcome::InProgress);
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Won);
    b.finish()?;
    closed(&b)
}

#[test]
fn cannot_repeat_a_victory() -> Result<()> {
    let mut b = Battle::builder(lead(), foe())
        .trainer_reward(8)
        .wallet(100)
        .start()?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.finish()?.money, 260);
    assert_eq!(
        b.finish().unwrap_err().to_string(),
        "battle already finished"
    );
    assert_eq!(
        b.turn(SPLASH, SPLASH).unwrap_err().to_string(),
        "battle already ended"
    );
    assert_eq!(b.money()?, 260);
    closed(&b)
}

fn lose(wild: bool) -> Result<()> {
    let setup = Battle::builder(lead().hp(1), foe()).wallet(100);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Lost);
    let end = b.finish()?;
    assert!(end.attempts.is_empty());
    assert!(b.party(Player, 1)?.fainted());
    assert_eq!(b.party_count()?, 1);
    closed(&b)
}

#[test]
fn a_wild_defeat_keeps_the_faint() -> Result<()> {
    lose(true)
}

#[test]
fn a_trainer_defeat_keeps_the_faint() -> Result<()> {
    lose(false)
}

#[test]
fn a_capture_keeps_the_new_member() -> Result<()> {
    let mut b = wild(lead())?;
    let t = b.turn(use_item(item::MASTER_BALL), SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Caught);
    let caught = b.party(Player, 2)?;
    assert_eq!(caught.species, MAGIKARP);
    b.finish()?;
    assert_eq!(b.party_count()?, 2);
    assert_eq!(b.party(Player, 2)?, caught);
    assert!(b.caught(MAGIKARP)?);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 0);
    closed(&b)
}

fn leave(p: Action, o: Move, outcome: Outcome) -> Result<()> {
    let mut b = wild(lead())?;
    let t = b.turn(p, o)?;
    assert_eq!(t.after.outcome, outcome);
    b.finish()?;
    assert_eq!(b.party_count()?, 1);
    assert!(!b.caught(MAGIKARP)?);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 1);
    closed(&b)
}

#[test]
fn escape_does_not_add_a_member() -> Result<()> {
    leave(Run, SPLASH, Outcome::Escaped)
}

#[test]
fn player_teleport_does_not_add_a_member() -> Result<()> {
    leave(TELEPORT.into(), SPLASH, Outcome::Escaped)
}

#[test]
fn enemy_teleport_does_not_add_a_member() -> Result<()> {
    leave(SPLASH.into(), TELEPORT, Outcome::Fled)
}

#[test]
fn an_escape_clears_the_attempt_counter() -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [SPLASH]))?;
    let t = b.escape_roll(255).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert_eq!(b.emulator().byte("wNumFleeAttempts")?, 1);
    let t = b.escape_roll(0).turn(Run, SPLASH)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    assert_eq!(b.emulator().byte("wNumFleeAttempts")?, 2);
    b.finish()?;
    closed(&b)
}

fn status(before: Status, after: Status, action: Action, result: Outcome) -> Result<()> {
    let mut b = wild(lead().status(before))?;
    b.turn(SPLASH, SPLASH)?;
    let t = b.turn(action, SPLASH)?;
    assert_eq!(t.after.outcome, result);
    let hp = t.after.player.hp;
    b.finish()?;
    assert_eq!(t.after.player.status, before);
    assert_eq!(b.state().player.status, before);
    assert_eq!(b.party(Player, 1)?.status, after);
    assert_eq!(b.party(Player, 1)?.hp, hp);
    closed(&b)
}

macro_rules! condition {
    ($name:ident, $before:ident, $after:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn after_a_win() -> Result<()> {
                status(
                    Status::$before,
                    Status::$after,
                    DRAGON_RAGE.into(),
                    Outcome::Won,
                )
            }

            #[test]
            fn after_escape() -> Result<()> {
                status(Status::$before, Status::$after, Run, Outcome::Escaped)
            }

            #[test]
            fn after_capture() -> Result<()> {
                status(
                    Status::$before,
                    Status::$after,
                    use_item(item::MASTER_BALL).into(),
                    Outcome::Caught,
                )
            }
        }
    };
}

condition!(toxic, Toxic, Poison);
condition!(poison, Poison, Poison);
condition!(burn, Burn, Burn);
condition!(healthy, Healthy, Healthy);
