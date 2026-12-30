use super::*;

fn award(level: u8, opponent: u8, points: u32) -> Result<()> {
    let mut b = Battle::wild(
        mon(MEW, [DRAGON_RAGE]).level(level),
        mon(MAGIKARP, [SPLASH]).level(opponent).hp(1),
    )?;
    let before = b.experience(Player, 1)?;
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.experience(Player, 1)? - before, points);
    Ok(())
}
#[test]
fn fixed_award_for_the_same_level() -> Result<()> {
    award(20, 20, 57)
}

#[test]
fn fixed_award_for_a_higher_level() -> Result<()> {
    award(40, 20, 57)
}

#[test]
fn fixed_award_for_a_lower_level() -> Result<()> {
    award(10, 20, 57)
}

#[test]
fn fixed_award_for_a_higher_opponent() -> Result<()> {
    award(20, 40, 114)
}

#[test]
fn fixed_award_for_a_lower_opponent() -> Result<()> {
    award(20, 10, 28)
}
