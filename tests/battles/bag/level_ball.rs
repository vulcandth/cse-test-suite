use crate::support::{capture::*, prelude::*};
use item::LEVEL_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(LEVEL_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(LEVEL_BALL, 14)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (LEVEL_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(LEVEL_BALL), SPLASH)?;
    assert_eq!(b.quantity(LEVEL_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

// The Generation II and HGSS tiers compare the enemy level
// to the player's level, then its integer half and quarter. Only
// Gen3 also accounts for remaining HP and status in this pairing.
fn compare(player: u8, enemy: u8, ball: Item, expected: u8) -> Result<()> {
    let builder = Battle::builder(
        mon(MEW, [SPLASH]).level(player),
        mon(EEVEE, [SPLASH]).level(enemy),
    )
    .wild();
    rate(builder, ball, expected)
}

#[test]
fn level_9_against_10() -> Result<()> {
    compare(9, 10, LEVEL_BALL, if crate::GEN == 2 { 45 } else { 15 })
}

#[test]
fn level_10_against_10() -> Result<()> {
    compare(10, 10, LEVEL_BALL, if crate::GEN == 2 { 45 } else { 15 })
}

#[test]
fn poke_ball_at_10_against_10() -> Result<()> {
    compare(10, 10, item::POKE_BALL, 15)
}

#[test]
fn level_11_against_10() -> Result<()> {
    compare(11, 10, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_19_against_10() -> Result<()> {
    compare(19, 10, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_20_against_10() -> Result<()> {
    compare(20, 10, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn poke_ball_at_20_against_10() -> Result<()> {
    compare(20, 10, item::POKE_BALL, 15)
}

#[test]
fn level_21_against_10() -> Result<()> {
    compare(21, 10, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_22_against_10() -> Result<()> {
    compare(22, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn poke_ball_at_22_against_10() -> Result<()> {
    compare(22, 10, item::POKE_BALL, 15)
}

#[test]
fn level_23_against_10() -> Result<()> {
    compare(23, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_39_against_10() -> Result<()> {
    compare(39, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_40_against_10() -> Result<()> {
    compare(40, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn poke_ball_at_40_against_10() -> Result<()> {
    compare(40, 10, item::POKE_BALL, 15)
}

#[test]
fn level_41_against_10() -> Result<()> {
    compare(41, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_42_against_10() -> Result<()> {
    compare(42, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_43_against_10() -> Result<()> {
    compare(43, 10, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_44_against_10() -> Result<()> {
    compare(44, 10, LEVEL_BALL, if crate::GEN == 2 { 255 } else { 120 })
}

#[test]
fn poke_ball_at_44_against_10() -> Result<()> {
    compare(44, 10, item::POKE_BALL, 15)
}

#[test]
fn level_45_against_10() -> Result<()> {
    compare(45, 10, LEVEL_BALL, if crate::GEN == 2 { 255 } else { 120 })
}

#[test]
fn level_100_against_10() -> Result<()> {
    compare(100, 10, LEVEL_BALL, if crate::GEN == 2 { 255 } else { 120 })
}

#[test]
fn level_47_against_24() -> Result<()> {
    compare(47, 24, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_48_against_24() -> Result<()> {
    compare(48, 24, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_49_against_24() -> Result<()> {
    compare(49, 24, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_50_against_24() -> Result<()> {
    compare(50, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_94_against_24() -> Result<()> {
    compare(94, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_95_against_24() -> Result<()> {
    compare(95, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_96_against_24() -> Result<()> {
    compare(96, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_97_against_24() -> Result<()> {
    compare(97, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_98_against_24() -> Result<()> {
    compare(98, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_99_against_24() -> Result<()> {
    compare(99, 24, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_100_against_24() -> Result<()> {
    compare(100, 24, LEVEL_BALL, if crate::GEN == 2 { 255 } else { 120 })
}

#[test]
fn level_49_against_25() -> Result<()> {
    compare(49, 25, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_50_against_25() -> Result<()> {
    compare(50, 25, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_51_against_25() -> Result<()> {
    compare(51, 25, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_52_against_25() -> Result<()> {
    compare(52, 25, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_99_against_25() -> Result<()> {
    compare(99, 25, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_100_against_25() -> Result<()> {
    compare(100, 25, LEVEL_BALL, if crate::GEN == 2 { 180 } else { 60 })
}

#[test]
fn level_50_against_50() -> Result<()> {
    compare(50, 50, LEVEL_BALL, if crate::GEN == 2 { 45 } else { 15 })
}

#[test]
fn level_51_against_50() -> Result<()> {
    compare(51, 50, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_99_against_50() -> Result<()> {
    compare(99, 50, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_100_against_50() -> Result<()> {
    compare(100, 50, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn level_99_against_100() -> Result<()> {
    compare(99, 100, LEVEL_BALL, if crate::GEN == 2 { 45 } else { 15 })
}

#[test]
fn level_100_against_100() -> Result<()> {
    compare(100, 100, LEVEL_BALL, if crate::GEN == 2 { 45 } else { 15 })
}

#[test]
fn target_at_34_hp_healthy() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH])
            .level(10)
            .hp(34)
            .status(Status::Healthy),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 30 })
}

#[test]
fn target_at_34_hp_sleep() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH])
            .level(10)
            .hp(34)
            .status(Status::Sleep(2)),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 75 })
}

#[test]
fn target_at_34_hp_poison() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH]).level(10).hp(34).status(Status::Poison),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 45 })
}

#[test]
fn target_at_17_hp_healthy() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH])
            .level(10)
            .hp(17)
            .status(Status::Healthy),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 60 })
}

#[test]
fn target_at_17_hp_sleep() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH])
            .level(10)
            .hp(17)
            .status(Status::Sleep(2)),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 150 })
}

#[test]
fn target_at_17_hp_poison() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH]).level(10).hp(17).status(Status::Poison),
    )
    .wild();
    rate(setup, LEVEL_BALL, 90)
}

#[test]
fn target_at_1_hp_healthy() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH]).level(10).hp(1).status(Status::Healthy),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 88 })
}

#[test]
fn target_at_1_hp_sleep() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH])
            .level(10)
            .hp(1)
            .status(Status::Sleep(2)),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 220 })
}

#[test]
fn target_at_1_hp_poison() -> Result<()> {
    let setup = Battle::builder(
        mon(MEW, [SPLASH]).level(15),
        mon(EEVEE, [SPLASH]).level(10).hp(1).status(Status::Poison),
    )
    .wild();
    rate(setup, LEVEL_BALL, if crate::GEN == 2 { 90 } else { 132 })
}
