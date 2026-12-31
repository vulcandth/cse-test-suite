//! A preflight error must leave the next real turn reproducible.
use super::*;

fn seeded(side: Side) -> Result<()> {
    let setup = builder(side, mon(MEW, [TACKLE, SPLASH]), mon(SNORLAX, [SPLASH])).seed(149);
    let mut a = setup.clone().start()?;
    let mut b = setup.start()?;
    assert_eq!(a.turn(SPLASH, SPLASH)?, b.turn(SPLASH, SPLASH)?);
    reject(&mut a, side, THUNDERBOLT, "cannot select")?;
    let t = play(&mut a, side, TACKLE, SPLASH)?;
    let control = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.random_checks, control.random_checks);
    assert_eq!(t, control);
    Ok(())
}

both_sides!(a_rejected_action_keeps_the_seed, seeded());

fn roll(side: Side) -> Result<()> {
    let mut b = builder(side, mon(MEW, [TACKLE, SPLASH]), mon(SNORLAX, [SPLASH])).start()?;
    b.accuracy_roll(side, 242);
    reject(&mut b, side.other(), switch(2), "slot 2 outside")?;
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(
        t.accuracy_checks,
        [AccuracyCheck {
            user: side,
            movement: TACKLE,
            limit: 242,
            roll: 242
        }]
    );
    assert!(t.hits.is_empty());
    Ok(())
}

both_sides!(the_other_side_keeps_its_accuracy_roll, roll());

#[test]
fn a_rejected_move_keeps_the_tie_breaker() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SPLASH]), mon(MEW, [SPLASH]))?;
    b.speed_tie_roll(128);
    reject(&mut b, Player, POUND, "cannot select")?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.order.expect("order").tie_roll, Some(128));
    assert_eq!(t.first, Opponent);
    Ok(())
}

#[test]
fn a_rejected_switch_keeps_an_optional_roll() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH]).status(Status::Paralysis),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.optional_rolls([0, 255]);
    reject(&mut b, Opponent, switch(1), "already active")?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.optional_rolls, [0]);
    assert_eq!(t.after.player.pp(SPLASH), 40);
    Ok(())
}

#[test]
fn a_rejected_move_keeps_the_reserve_choice() -> Result<()> {
    let mut b = Battle::new(
        [
            mon(MEW, [SPLASH]).hp(1),
            mon(EEVEE, [SPLASH]),
            mon(RAICHU, [SPLASH]),
        ],
        mon(SNORLAX, [SPLASH, DRAGON_RAGE]),
    )?;
    b.send_in(Player, 3);
    reject(&mut b, Player, TACKLE, "cannot select")?;
    let t = b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.player.slot, 3);
    assert_eq!(t.after.player.species, RAICHU);
    Ok(())
}

#[test]
fn a_turn_after_victory_cannot_discard_the_cancellation() -> Result<()> {
    let mut b = Battle::wild(
        mon(BULBASAUR, [DRAGON_RAGE]).level(15).xp_to_next(1),
        mon(MAGIKARP, [SPLASH]).level(5).hp(1),
    )?;
    assert_eq!(b.turn(DRAGON_RAGE, SPLASH)?.after.outcome, Outcome::Won);
    b.cancel_evolution(1);
    let error = b.turn(DRAGON_RAGE, SPLASH).unwrap_err();
    assert_eq!(error.to_string(), "battle already ended");
    let end = b.finish()?;
    assert_eq!(end.attempts.len(), 1);
    assert_eq!(b.party(Player, 1)?.species, BULBASAUR);
    Ok(())
}
