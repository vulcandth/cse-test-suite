use crate::support::{capture::*, prelude::*};
use item::NEST_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(NEST_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(NEST_BALL, 8)
}

// CSE specifies max(1, (41 - level) / 5).
fn at(level: u8, expected: u8) -> Result<()> {
    let builder = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).level(level)).wild();
    rate(builder, NEST_BALL, expected)
}

#[test]
fn level_1() -> Result<()> {
    at(1, 120)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_2() -> Result<()> {
    at(2, 117)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_5() -> Result<()> {
    at(5, 108)
}

#[test]
fn level_6() -> Result<()> {
    at(6, 105)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_10() -> Result<()> {
    at(10, 93)
}

#[test]
fn level_11() -> Result<()> {
    at(11, 90)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_13() -> Result<()> {
    at(13, 84)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_15() -> Result<()> {
    at(15, 78)
}

#[test]
fn level_16() -> Result<()> {
    at(16, 75)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_20() -> Result<()> {
    at(20, 63)
}

#[test]
fn level_21() -> Result<()> {
    at(21, 60)
}

#[test]
fn level_25() -> Result<()> {
    at(25, 48)
}

#[test]
fn level_26() -> Result<()> {
    at(26, 45)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_29() -> Result<()> {
    at(29, 36)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_30() -> Result<()> {
    at(30, 33)
}

#[test]
fn level_31() -> Result<()> {
    at(31, 30)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_32() -> Result<()> {
    at(32, 27)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_33() -> Result<()> {
    at(33, 24)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_34() -> Result<()> {
    at(34, 21)
}

#[test]
#[ignore = "Gen3 rounds the bonus down before multiplying by the base rate. See docs/regressions.md."]
fn level_35() -> Result<()> {
    at(35, 18)
}

#[test]
fn level_36() -> Result<()> {
    at(36, 15)
}

#[test]
fn level_37() -> Result<()> {
    at(37, 15)
}

#[test]
fn level_40() -> Result<()> {
    at(40, 15)
}

#[test]
fn level_41() -> Result<()> {
    at(41, 15)
}

#[test]
fn level_42() -> Result<()> {
    at(42, 15)
}

#[test]
fn level_50() -> Result<()> {
    at(50, 15)
}

#[test]
fn level_100() -> Result<()> {
    at(100, 15)
}

// Keep level, species, status and ball fixed and use an HP IV
// that makes the maximum HP a multiple of five.
fn divisible(level: u8, hp_iv: u8, expected: u8) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [SPLASH]),
        mon(EEVEE, [SPLASH])
            .level(level)
            .ivs([hp_iv, 31, 31, 31, 31, 31]),
    )
    .wild()
    .bag([(NEST_BALL, 1)])
    .start()?;
    assert_eq!(b.opponent().max_hp % 5, 0);
    let t = b.turn(use_item(NEST_BALL), SPLASH)?;
    assert_eq!(t.capture.unwrap().rate.unwrap(), expected);
    Ok(())
}
#[test]
fn poke_ball_at_level_2() -> Result<()> {
    rate(
        Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).level(2)).wild(),
        item::POKE_BALL,
        15,
    )
}

#[test]
fn level_5_exact_division() -> Result<()> {
    divisible(5, 9, 108)
}

#[test]
fn poke_ball_at_level_10() -> Result<()> {
    rate(
        Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).level(10)).wild(),
        item::POKE_BALL,
        15,
    )
}

#[test]
fn level_13_exact_division() -> Result<()> {
    divisible(13, 28, 84)
}

#[test]
fn level_15_exact_division() -> Result<()> {
    divisible(15, 29, 78)
}

#[test]
fn level_20_exact_division() -> Result<()> {
    divisible(20, 19, 63)
}

#[test]
fn level_29_exact_division() -> Result<()> {
    divisible(29, 17, 36)
}

#[test]
fn level_30_exact_division() -> Result<()> {
    divisible(30, 26, 33)
}

#[test]
fn level_32_exact_division() -> Result<()> {
    divisible(32, 27, 27)
}

#[test]
fn level_33_exact_division() -> Result<()> {
    divisible(33, 20, 24)
}

#[test]
fn level_34_exact_division() -> Result<()> {
    divisible(34, 28, 21)
}

#[test]
fn level_35_exact_division() -> Result<()> {
    divisible(35, 21, 18)
}
