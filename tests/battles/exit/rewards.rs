//! A caught Pokémon joins the party. Experience still requires a knockout.
use super::*;

fn points(action: Action, response: Move, outcome: Outcome, gain: u32) -> Result<()> {
    let mut b = wild(
        mon(BULBASAUR, [DRAGON_RAGE, SPLASH, TELEPORT])
            .level(15)
            .xp_to_next(1),
    )?;
    let start = b.experience(Player, 1)?;
    let before = b.training(Player, 1)?;
    let t = b.turn(action, response)?;
    assert_eq!(t.after.outcome, outcome);
    let end = b.finish()?;
    assert_eq!(b.experience(Player, 1)? - start, gain);
    if gain == 0 {
        assert_eq!(b.training(Player, 1)?, before);
        assert!(end.attempts.is_empty());
        assert_eq!(b.party(Player, 1)?.species, BULBASAUR);
        assert_eq!(b.party(Player, 1)?.level, 15);
    } else {
        assert_ne!(b.training(Player, 1)?, before);
        assert_eq!(end.attempts.len(), 1);
        assert_eq!(b.party(Player, 1)?.species, IVYSAUR);
        assert_eq!(b.party(Player, 1)?.level, 16);
    }
    closed(&b)
}

#[test]
fn no_experience_or_evolution_on_capture() -> Result<()> {
    points(
        use_item(item::MASTER_BALL).into(),
        SPLASH,
        Outcome::Caught,
        0,
    )
}

#[test]
fn no_experience_or_evolution_on_escape() -> Result<()> {
    points(Run, SPLASH, Outcome::Escaped, 0)
}

#[test]
fn no_experience_or_evolution_after_player_teleport() -> Result<()> {
    points(TELEPORT.into(), SPLASH, Outcome::Escaped, 0)
}

#[test]
fn no_experience_or_evolution_after_enemy_teleport() -> Result<()> {
    points(SPLASH.into(), TELEPORT, Outcome::Fled, 0)
}

#[test]
fn a_knockout_awards_points_and_allows_evolution() -> Result<()> {
    points(DRAGON_RAGE.into(), SPLASH, Outcome::Won, 14)
}
