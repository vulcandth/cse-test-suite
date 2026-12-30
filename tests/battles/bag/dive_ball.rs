use crate::support::{capture::*, prelude::*};
use item::DIVE_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(DIVE_BALL)
}

#[test]
fn the_caught_member_keeps_the_ball() -> Result<()> {
    recorded(DIVE_BALL, 7)
}

#[test]
fn grass_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild();
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn grass_squirtle() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild();
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn grass_gyarados() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild();
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn grass_magikarp() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild();
    rate(setup, DIVE_BALL, 85)
}

#[test]
fn surf_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_squirtle() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH]))
        .wild()
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_gyarados() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH]))
        .wild()
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_magikarp() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 255)
}

#[test]
#[ignore = "Gen3 misses the alternate surfing state. See docs/regressions.md."]
fn pikachu_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild()
        .surfing_on(PIKACHU);
    rate(setup, DIVE_BALL, 52)
}

#[test]
#[ignore = "Gen3 misses the alternate surfing state. See docs/regressions.md."]
fn pikachu_squirtle() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH]))
        .wild()
        .surfing_on(PIKACHU);
    rate(setup, DIVE_BALL, 52)
}

#[test]
#[ignore = "Gen3 misses the alternate surfing state. See docs/regressions.md."]
fn pikachu_gyarados() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH]))
        .wild()
        .surfing_on(PIKACHU);
    rate(setup, DIVE_BALL, 52)
}

#[test]
#[ignore = "Gen3 misses the alternate surfing state. See docs/regressions.md."]
fn pikachu_magikarp() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .surfing_on(PIKACHU);
    rate(setup, DIVE_BALL, 255)
}

#[test]
fn fish_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn fish_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn fish_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn fish_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, DIVE_BALL, 255)
}

#[test]
fn surf_and_fish_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH]))
        .wild_kind(WildKind::Fish)
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_and_fish_squirtle() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH]))
        .wild_kind(WildKind::Fish)
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_and_fish_gyarados() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH]))
        .wild_kind(WildKind::Fish)
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 52)
}

#[test]
fn surf_and_fish_magikarp() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild_kind(WildKind::Fish)
        .surfing_on(LAPRAS);
    rate(setup, DIVE_BALL, 255)
}

#[test]
fn tree_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn tree_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn tree_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, DIVE_BALL, 15)
}

#[test]
fn tree_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, DIVE_BALL, 85)
}

// Use the same party in both cases. This tests the alternate surfing
// state without assuming the ordinary HM can teach Pikachu Surf.
fn tentacool(mount: Species) -> Result<()> {
    let mut b = Battle::builder(
        [mon(LAPRAS, [SURF]), mon(PIKACHU, [SURF])],
        mon(TENTACOOL, [POISON_STING, SUPERSONIC, CONSTRICT, ACID]).level(20),
    )
    .wild()
    .surfing_on(mount)
    .bag([(DIVE_BALL, 1)])
    .start()?;
    let t = b.turn(use_item(DIVE_BALL), CONSTRICT)?;
    assert_eq!(t.capture.unwrap().rate.unwrap(), 221);
    Ok(())
}
#[test]
fn lapras_surf_tentacool() -> Result<()> {
    tentacool(LAPRAS)
}

#[test]
#[ignore = "Gen3 misses the alternate surfing state. See docs/regressions.md."]
fn pikachu_surf_tentacool() -> Result<()> {
    tentacool(PIKACHU)
}
