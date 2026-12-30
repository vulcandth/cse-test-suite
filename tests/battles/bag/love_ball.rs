use crate::support::{capture::*, prelude::*};
use item::LOVE_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(LOVE_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(LOVE_BALL, 17)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (LOVE_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(LOVE_BALL), SPLASH)?;
    assert_eq!(b.quantity(LOVE_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

fn member(species: Species, female: bool) -> Mon {
    // Eevee and Squirtle use an Attack DV of 1 for a female on Core.
    // Preserve the DV parity and therefore the HP DV.
    let dvs = if female {
        [15, 1, 15, 15, 15, 15]
    } else {
        [15; 6]
    };
    if crate::GEN == 2 {
        mon(species, [SPLASH]).dvs(dvs)
    } else {
        mon(species, [SPLASH]).female(female)
    }
}
fn pair(
    player: Species,
    is_female: bool,
    target: Species,
    other_female: bool,
    expected: u8,
) -> Result<()> {
    let builder = Battle::builder(member(player, is_female), member(target, other_female)).wild();
    rate(builder, LOVE_BALL, expected)
}

#[test]
fn male_eevee_against_male_eevee() -> Result<()> {
    pair(
        EEVEE,
        false,
        EEVEE,
        false,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn male_eevee_against_female_eevee() -> Result<()> {
    pair(
        EEVEE,
        false,
        EEVEE,
        true,
        if crate::GEN == 2 { 84 } else { 120 },
    )
}

#[test]
fn female_eevee_against_male_eevee() -> Result<()> {
    pair(
        EEVEE,
        true,
        EEVEE,
        false,
        if crate::GEN == 2 { 84 } else { 120 },
    )
}

#[test]
fn female_eevee_against_female_eevee() -> Result<()> {
    pair(
        EEVEE,
        true,
        EEVEE,
        true,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn male_squirtle_against_male_eevee() -> Result<()> {
    pair(
        SQUIRTLE,
        false,
        EEVEE,
        false,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn male_squirtle_against_female_eevee() -> Result<()> {
    pair(
        SQUIRTLE,
        false,
        EEVEE,
        true,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn female_squirtle_against_male_eevee() -> Result<()> {
    pair(
        SQUIRTLE,
        true,
        EEVEE,
        false,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn female_squirtle_against_female_eevee() -> Result<()> {
    pair(
        SQUIRTLE,
        true,
        EEVEE,
        true,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}

#[test]
fn male_eevee_against_male_squirtle() -> Result<()> {
    pair(EEVEE, false, SQUIRTLE, false, 15)
}

#[test]
fn male_eevee_against_female_squirtle() -> Result<()> {
    pair(EEVEE, false, SQUIRTLE, true, 15)
}

#[test]
fn female_eevee_against_male_squirtle() -> Result<()> {
    pair(EEVEE, true, SQUIRTLE, false, 15)
}

#[test]
fn female_eevee_against_female_squirtle() -> Result<()> {
    pair(EEVEE, true, SQUIRTLE, true, 15)
}

#[test]
fn male_squirtle_against_male_squirtle() -> Result<()> {
    pair(SQUIRTLE, false, SQUIRTLE, false, 15)
}

#[test]
fn male_squirtle_against_female_squirtle() -> Result<()> {
    pair(
        SQUIRTLE,
        false,
        SQUIRTLE,
        true,
        if crate::GEN == 2 { 85 } else { 120 },
    )
}

#[test]
fn female_squirtle_against_male_squirtle() -> Result<()> {
    pair(
        SQUIRTLE,
        true,
        SQUIRTLE,
        false,
        if crate::GEN == 2 { 85 } else { 120 },
    )
}

#[test]
fn female_squirtle_against_female_squirtle() -> Result<()> {
    pair(SQUIRTLE, true, SQUIRTLE, true, 15)
}

#[test]
fn genderless_pair() -> Result<()> {
    pair(MEW, false, MEW, false, 15)
}
