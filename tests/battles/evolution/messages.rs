use super::*;

#[test]
fn no_evolution_between_opponents() -> Result<()> {
    let mut b = Battle::new(candidate(BULBASAUR, 16), [target(), target()])?;
    let t = knockout(&mut b)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    t.messages.assert_absent("EvolvingText");
    t.messages.assert_order(&["GrewToLevel", "EnemySentOut"]);
    assert_eq!(b.player().species, BULBASAUR);
    check(&b, 1, BULBASAUR)?;
    let t = knockout(&mut b)?;
    t.messages.assert_absent("GrewToLevel");
    t.messages.assert_absent("EvolvingText");
    b.finish()?;
    check(&b, 1, IVYSAUR)
}
#[test]
fn the_level_is_announced_on_the_final_turn() -> Result<()> {
    let mut b = Battle::new(candidate(BULBASAUR, 16), target())?;
    let t = knockout(&mut b)?;
    t.messages.assert_contains("GrewToLevel");
    t.messages.assert_absent("EvolvingText");
    assert_eq!(t.after.player.level, 16);
    check(&b, 1, BULBASAUR)
}
#[test]
fn one_congratulation_after_the_victory() -> Result<()> {
    let mut b = gain(candidate(BULBASAUR, 16), TimeOfDay::Day)?;
    let end = b.finish()?;
    end.messages.assert_order(&[
        "EnemyWasDefeated",
        "GotMoneyForWinning",
        "EvolvingText",
        "CongratulationsYourPokemon",
        "EvolvedInto",
    ]);
    assert_eq!(
        end.messages
            .as_slice()
            .iter()
            .filter(|l| l.contains("CongratulationsYourPokemon"))
            .count(),
        1
    );
    end.messages.assert_absent("Stopped");
    Ok(())
}
#[test]
fn no_message_with_everstone() -> Result<()> {
    let mut b = gain(
        candidate(BULBASAUR, 16).item(item::EVERSTONE),
        TimeOfDay::Day,
    )?;
    let end = b.finish()?;
    end.messages.assert_absent("EvolvingText");
    end.messages.assert_absent("Congratulations");
    Ok(())
}
#[test]
fn stopping_has_its_own_message() -> Result<()> {
    let mut b = gain(candidate(BULBASAUR, 16), TimeOfDay::Day)?;
    b.cancel_evolution(1);
    let end = b.finish()?;
    end.messages
        .assert_order(&["EvolvingText", "StoppedEvolvingText"]);
    end.messages.assert_absent("Congratulations");
    end.messages.assert_absent("EvolvedIntoText");
    Ok(())
}
#[test]
fn wild_win_has_no_trainer_payout_text() -> Result<()> {
    let mut b = Battle::wild(candidate(BULBASAUR, 16), target())?;
    knockout(&mut b)?;
    let end = b.finish()?;
    end.messages.assert_absent("GotMoneyForWinning");
    end.messages
        .assert_order(&["EvolvingText", "EvolvedIntoText"]);
    check(&b, 1, IVYSAUR)
}
#[test]
fn already_eligible_but_no_level_gain() -> Result<()> {
    let mut b = Battle::new(
        mon(BULBASAUR, [DRAGON_RAGE]).level(16).xp_to_next(22),
        target(),
    )?;
    let t = knockout(&mut b)?;
    t.messages.assert_absent("GrewToLevel");
    b.finish()?.messages.assert_absent("EvolvingText");
    check(&b, 1, BULBASAUR)
}
#[test]
fn totodile_is_still_totodile_at_ten() -> Result<()> {
    // Former CSE issue 23.
    level_up(candidate(TOTODILE, 10), TimeOfDay::Day, TOTODILE)
}
