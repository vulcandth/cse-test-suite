//! Auto leaves each decision to the game. An explicit action still overrides the trainer.
mod choices;
mod medicine;
mod reserves;
mod status;

use crate::support::prelude::*;

fn player() -> Mon {
    mon(MEW, [SPLASH])
}

fn decision(b: &mut Battle, expected: impl Into<Action>) -> Result<()> {
    let t = b.turn(SPLASH, Auto)?;
    let expected = expected.into();
    assert_eq!(t.opponent_action, Some(expected));
    if let Action::Switch(slot) = expected {
        assert_eq!(t.after.opponent.slot, slot);
        assert_eq!(t.first, Opponent);
    }
    Ok(())
}

#[test]
fn only_the_opponent_can_use_auto() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    assert!(b.check_action(Player, Auto).is_err());
    Ok(())
}

#[test]
fn a_trainer_can_use_auto() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    b.check_action(Opponent, Auto)?;
    Ok(())
}

#[test]
fn the_default_class_is_falkner() -> Result<()> {
    let b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    assert_eq!(b.emulator().byte("wTrainerClass")?, trainer::FALKNER.id());
    Ok(())
}

#[test]
fn the_selected_class_replaces_falkner() -> Result<()> {
    let b = Battle::builder(player(), mon(EEVEE, [TACKLE]))
        .trainer(trainer::PRYCE)
        .start()?;
    assert_eq!(b.emulator().byte("wTrainerClass")?, trainer::PRYCE.id());
    Ok(())
}

#[test]
fn a_selected_move_still_overrides_a_trainer_decision() -> Result<()> {
    let mut b = Battle::builder(player(), mon(EEVEE, [SPLASH, TACKLE]).hp(1))
        .trainer(trainer::PRYCE)
        .start()?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.opponent_action, Some(SPLASH.into()));
    Ok(())
}

#[test]
fn an_early_escape_has_no_combat_decision() -> Result<()> {
    let mut b = Battle::wild(player(), mon(EEVEE, [TACKLE]))?;
    let t = b.turn(Run, Auto)?;
    assert_eq!(t.opponent_action, None);
    Ok(())
}

#[test]
fn a_wild_battle_rejects_a_trainer_class() {
    assert!(
        Battle::builder(player(), mon(EEVEE, [TACKLE]))
            .trainer(trainer::PRYCE)
            .wild()
            .start()
            .is_err()
    );
}

#[test]
fn a_move_draw_cannot_be_used_for_a_scripted_action() -> Result<()> {
    let mut b = Battle::new(player(), mon(EEVEE, [TACKLE]))?;
    let err = b.ai_move_rolls([0]).turn(SPLASH, TACKLE).unwrap_err();
    assert!(err.to_string().contains("unused required choices"));
    Ok(())
}
