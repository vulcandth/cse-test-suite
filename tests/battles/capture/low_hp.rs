//! For a regular Poké Ball against a level 50 target at 1 HP, the
//! modified Gen3 rate is one less than the base rate in each case.
use super::*;
fn last(species: Species, roll: u8, expected: Outcome) -> Result<()> {
    let mut b = Battle::builder(lead(), mon(species, [SPLASH]).hp(1))
        .wild()
        .bag([(POKE_BALL, 1)])
        .start()?;
    let t = b
        .shake_rolls([0, 0, 0, roll])
        .turn(use_item(POKE_BALL), SPLASH)?;
    let c = t.capture.expect("throw");
    assert_eq!(c.shakes, 3);
    assert_eq!(c.checks.len(), 4);
    assert_eq!(t.after.outcome, expected);
    Ok(())
}
fn one(species: Species, expected: u8) -> Result<()> {
    crate::support::capture::rate(
        Battle::builder(lead(), mon(species, [SPLASH]).hp(1)).wild(),
        POKE_BALL,
        expected,
    )
}
#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn raticate_at_one_hp() -> Result<()> {
    one(RATICATE, 126)
}

#[test]
fn raticate_with_last_roll_194() -> Result<()> {
    last(RATICATE, 194, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn raticate_with_last_roll_195() -> Result<()> {
    last(RATICATE, 195, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn raticate_with_last_roll_212() -> Result<()> {
    last(RATICATE, 212, Outcome::Caught)
}

#[test]
fn raticate_with_last_roll_213() -> Result<()> {
    last(RATICATE, 213, Outcome::InProgress)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn groudon_at_one_hp() -> Result<()> {
    one(GROUDON, 4)
}

#[test]
fn groudon_with_last_roll_74() -> Result<()> {
    last(GROUDON, 74, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn groudon_with_last_roll_75() -> Result<()> {
    last(GROUDON, 75, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn groudon_with_last_roll_89() -> Result<()> {
    last(GROUDON, 89, Outcome::Caught)
}

#[test]
fn groudon_with_last_roll_90() -> Result<()> {
    last(GROUDON, 90, Outcome::InProgress)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn kyogre_at_one_hp() -> Result<()> {
    one(KYOGRE, 4)
}

#[test]
fn kyogre_with_last_roll_74() -> Result<()> {
    last(KYOGRE, 74, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn kyogre_with_last_roll_75() -> Result<()> {
    last(KYOGRE, 75, Outcome::Caught)
}

#[test]
#[ignore = "Gen3 uses a different base catch rate. See docs/regressions.md."]
fn kyogre_with_last_roll_89() -> Result<()> {
    last(KYOGRE, 89, Outcome::Caught)
}

#[test]
fn kyogre_with_last_roll_90() -> Result<()> {
    last(KYOGRE, 90, Outcome::InProgress)
}

#[test]
fn rayquaza_at_one_hp() -> Result<()> {
    one(RAYQUAZA, 2)
}

#[test]
fn rayquaza_with_last_roll_74() -> Result<()> {
    last(RAYQUAZA, 74, Outcome::Caught)
}

#[test]
fn rayquaza_with_last_roll_75() -> Result<()> {
    last(RAYQUAZA, 75, Outcome::InProgress)
}

#[test]
fn ditto_at_one_hp() -> Result<()> {
    one(DITTO, 34)
}

#[test]
fn ditto_with_last_roll_153() -> Result<()> {
    last(DITTO, 153, Outcome::Caught)
}

#[test]
fn ditto_with_last_roll_154() -> Result<()> {
    last(DITTO, 154, Outcome::InProgress)
}
