use super::*;

fn lead() -> Mon {
    mon(MEW, [SPLASH, MEAN_LOOK, DRAGON_RAGE]).level(60)
}
fn target() -> Mon {
    mon(RAIKOU, [SPLASH]).level(40)
}
fn start(opponent: Mon) -> Result<Battle> {
    Battle::builder(lead(), opponent)
        .wild_kind(WildKind::Roaming)
        .start()
}

#[test]
fn a_roamer_can_choose_run_instead_of_its_move() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(Run));
    Ok(())
}

#[test]
fn an_ordinary_wild_mon_chooses_its_move() -> Result<()> {
    let mut b = Battle::wild(lead(), mon(MAGIKARP, [SPLASH]))?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

fn flee(status: Status, result: Outcome) -> Result<()> {
    let mut b = start(target().status(status))?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.after.outcome, result);
    if result == Outcome::Fled {
        t.messages.assert_contains("WildFled");
    }
    Ok(())
}

#[test]
fn an_unrestrained_roamer_flees() -> Result<()> {
    flee(Status::Healthy, Outcome::Fled)
}
gen3_regression! {
    "Sleep and freeze still prevent flight. See docs/regressions.md.",
    #[test]
    fn sleep_blocks_escape_only_on_core() -> Result<()> {
        flee(
            Status::Sleep(3),
            if crate::GEN == 2 {
                Outcome::InProgress
            } else {
                Outcome::Fled
            },
        )
    }
}
gen3_regression! {
    "Sleep and freeze still prevent flight. See docs/regressions.md.",
    #[test]
    fn freeze_blocks_escape_only_on_core() -> Result<()> {
        flee(
            Status::Freeze,
            if crate::GEN == 2 {
                Outcome::InProgress
            } else {
                Outcome::Fled
            },
        )
    }
}
#[test]
fn poison_does_not_block_escape() -> Result<()> {
    flee(Status::Poison, Outcome::Fled)
}
#[test]
fn mean_look_blocks_the_pending_escape() -> Result<()> {
    let mut b = start(target())?;
    let t = b.turn(MEAN_LOOK, SPLASH)?;
    assert_eq!(t.first, Player);
    assert!(t.after.player.mean_look());
    assert_eq!(t.after.outcome, Outcome::InProgress);
    Ok(())
}

#[test]
fn a_trapped_roamer_selects_a_move_on_the_next_turn() -> Result<()> {
    let mut b = start(target())?;
    b.turn(MEAN_LOOK, SPLASH)?;
    let t = b.turn(SPLASH, Auto)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    assert_eq!(
        t.after.opponent.pp(SPLASH),
        t.before.opponent.pp(SPLASH) - 1
    );
    Ok(())
}
