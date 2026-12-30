use crate::support::{capture::*, prelude::*};
use item::REPEAT_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(REPEAT_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(REPEAT_BALL, 9)
}

#[test]
fn eevee_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn eevee_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 52)
}

#[test]
fn eevee_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .registered([DITTO]);
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn ditto_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DITTO, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 11)
}

#[test]
fn ditto_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DITTO, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 40)
}

#[test]
fn ditto_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DITTO, [SPLASH]))
        .wild()
        .registered([EEVEE]);
    rate(setup, REPEAT_BALL, 11)
}

#[test]
fn torchic_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(TORCHIC, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn torchic_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(TORCHIC, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 52)
}

#[test]
fn torchic_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(TORCHIC, [SPLASH]))
        .wild()
        .registered([COMBUSKEN]);
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn combusken_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(COMBUSKEN, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn combusken_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(COMBUSKEN, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 52)
}

#[test]
fn combusken_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(COMBUSKEN, [SPLASH]))
        .wild()
        .registered([BLAZIKEN]);
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn blaziken_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BLAZIKEN, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn blaziken_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BLAZIKEN, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 52)
}

#[test]
fn blaziken_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BLAZIKEN, [SPLASH]))
        .wild()
        .registered([BULBASAUR]);
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn bulbasaur_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BULBASAUR, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn bulbasaur_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BULBASAUR, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 52)
}

#[test]
fn bulbasaur_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(BULBASAUR, [SPLASH]))
        .wild()
        .registered([BLAZIKEN]);
    rate(setup, REPEAT_BALL, 15)
}

#[test]
fn deoxys_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DEOXYS, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 1)
}

#[test]
fn deoxys_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DEOXYS, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 3)
}

#[test]
fn deoxys_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(DEOXYS, [SPLASH]))
        .wild()
        .registered([GYARADOS]);
    rate(setup, REPEAT_BALL, 1)
}

#[test]
fn magikarp_seen_only() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild();
    rate(setup, REPEAT_BALL, 85)
}

#[test]
fn magikarp_caught_before() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .caught_before();
    rate(setup, REPEAT_BALL, 255)
}

#[test]
fn magikarp_other_registered() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .registered([GYARADOS]);
    rate(setup, REPEAT_BALL, 85)
}
