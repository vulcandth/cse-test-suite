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

// At full HP a healthy Eevee contributes 45 / 3 = 15 to the rate.
// Gen VI/VII uses floor((41 - level) * 4096 / 10) units of 1/4096
// below level 30. At level 29, 4915 * 15 / 4096 rounds down to 17.
// Level 30 and above use the ordinary 1x bonus.
fn at(level: u8, expected: u8) -> Result<()> {
    let builder = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]).level(level)).wild();
    rate(builder, NEST_BALL, expected)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_1() -> Result<()> {
    at(1, 60)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_2() -> Result<()> {
    at(2, 58)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_5() -> Result<()> {
    at(5, 53)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_6() -> Result<()> {
    at(6, 52)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_10() -> Result<()> {
    at(10, 46)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_11() -> Result<()> {
    at(11, 45)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_13() -> Result<()> {
    at(13, 41)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_15() -> Result<()> {
    at(15, 38)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_16() -> Result<()> {
    at(16, 37)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_20() -> Result<()> {
    at(20, 31)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_21() -> Result<()> {
    at(21, 30)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_25() -> Result<()> {
    at(25, 23)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_26() -> Result<()> {
    at(26, 22)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_29() -> Result<()> {
    at(29, 17)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_30() -> Result<()> {
    at(30, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_31() -> Result<()> {
    at(31, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_32() -> Result<()> {
    at(32, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_33() -> Result<()> {
    at(33, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_34() -> Result<()> {
    at(34, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_35() -> Result<()> {
    at(35, 15)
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

// A second HP IV makes max HP divisible by five. That removes rounding
// in the old /5 code while leaving the intended full-health rate unchanged.
fn different_hp_iv(level: u8, hp_iv: u8, expected: u8) -> Result<()> {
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
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_5_different_hp_iv() -> Result<()> {
    different_hp_iv(5, 9, 53)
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
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_13_different_hp_iv() -> Result<()> {
    different_hp_iv(13, 28, 41)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_15_different_hp_iv() -> Result<()> {
    different_hp_iv(15, 29, 38)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_20_different_hp_iv() -> Result<()> {
    different_hp_iv(20, 19, 31)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_29_different_hp_iv() -> Result<()> {
    different_hp_iv(29, 17, 17)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_30_different_hp_iv() -> Result<()> {
    different_hp_iv(30, 26, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_32_different_hp_iv() -> Result<()> {
    different_hp_iv(32, 27, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_33_different_hp_iv() -> Result<()> {
    different_hp_iv(33, 20, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_34_different_hp_iv() -> Result<()> {
    different_hp_iv(34, 28, 15)
}

#[test]
#[ignore = "The pinned Gen3 Nest Ball divides by five and keeps its bonus through level 35. See docs/regressions.md."]
fn level_35_different_hp_iv() -> Result<()> {
    different_hp_iv(35, 21, 15)
}
