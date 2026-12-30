use super::*;

fn stop(from: Species, level: u8) -> Result<()> {
    let mut b = gain(
        candidate(from, level).item(item::BIG_PEARL).happiness(218),
        TimeOfDay::Day,
    )?;
    b.cancel_evolution(1);
    let before = b.party(Player, 1)?;
    let exp = b.experience(Player, 1)?;
    let end = b.finish()?;
    assert_eq!(end.attempts.len(), 1);
    assert!(end.learned_moves.is_empty());
    assert_eq!(b.experience(Player, 1)?, exp);
    assert_eq!(b.party(Player, 1)?, before);
    assert_eq!(b.party(Player, 1)?.level, level);
    check(&b, 1, from)
}
#[test]
fn cancellation_keeps_the_level_and_item() -> Result<()> {
    stop(BULBASAUR, 16)
}
#[test]
fn cancelling_a_friendship_evolution() -> Result<()> {
    stop(PICHU, 31)
}
#[test]
fn cancelling_a_timed_evolution() -> Result<()> {
    stop(EEVEE, 31)
}
#[test]
fn cancelling_an_evolution_based_on_stats() -> Result<()> {
    stop(TYROGUE, 20)
}
#[test]
fn cannot_finish_early() -> Result<()> {
    let mut b = Battle::new(candidate(BULBASAUR, 16), target())?;
    assert!(b.finish().is_err());
    knockout(&mut b)?;
    b.finish()?;
    check(&b, 1, IVYSAUR)
}
#[test]
fn cannot_repeat_the_offer_or_reward() -> Result<()> {
    let mut b = gain(candidate(BULBASAUR, 16), TimeOfDay::Day)?;
    b.cancel_evolution(1);
    b.finish()?;
    assert!(b.finish().is_err());
    check(&b, 1, BULBASAUR)
}
#[test]
fn a_choice_must_match_a_real_offer() -> Result<()> {
    let mut b = gain(candidate(BULBASAUR, 15), TimeOfDay::Day)?;
    b.cancel_evolution(1);
    assert!(
        b.finish()
            .unwrap_err()
            .to_string()
            .contains("unused required")
    );
    Ok(())
}
gen3_only! {
    #[test]
    fn cancellation_prevents_double_kick() -> Result<()> {
        stop(TORCHIC, 16)
    }
    #[test]
    fn combusken_learns_double_kick() -> Result<()> {
        let mut b = gain(candidate(TORCHIC, 16), TimeOfDay::Day)?;
        let end = b.finish()?;
        assert_eq!(end.learned_moves, [(1, DOUBLE_KICK)]);
        assert_eq!(b.party(Player, 1)?.pp(DOUBLE_KICK), 30);
        check(&b, 1, COMBUSKEN)
    }
}
