use crate::support::{capture::*, prelude::*};
use item::LURE_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(LURE_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(LURE_BALL, 15)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (LURE_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(LURE_BALL), SPLASH)?;
    assert_eq!(b.quantity(LURE_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

#[test]
fn fish_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 44 } else { 45 })
}

#[test]
fn fish_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 86 } else { 255 })
}

#[test]
fn fish_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 44 } else { 45 })
}

#[test]
fn fish_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Fish);
    rate(setup, LURE_BALL, 45)
}

#[test]
fn normal_eevee() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Normal);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn normal_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Normal);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 86 } else { 85 })
}

#[test]
fn normal_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Normal);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn normal_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Normal);
    rate(setup, LURE_BALL, 15)
}

#[test]
fn tree_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn tree_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 86 } else { 85 })
}

#[test]
fn tree_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn tree_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Tree);
    rate(setup, LURE_BALL, 15)
}

#[test]
fn trap_eevee() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Trap);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn trap_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Trap);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 86 } else { 85 })
}

#[test]
fn trap_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Trap);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn trap_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Trap);
    rate(setup, LURE_BALL, 15)
}

#[test]
fn roaming_eevee() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(EEVEE, [SPLASH])).wild_kind(WildKind::Roaming);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn roaming_magikarp() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(MAGIKARP, [SPLASH])).wild_kind(WildKind::Roaming);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 86 } else { 85 })
}

#[test]
fn roaming_gyarados() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(GYARADOS, [SPLASH])).wild_kind(WildKind::Roaming);
    rate(setup, LURE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn roaming_squirtle() -> Result<()> {
    let setup =
        Battle::builder(mon(MEW, [SPLASH]), mon(SQUIRTLE, [SPLASH])).wild_kind(WildKind::Roaming);
    rate(setup, LURE_BALL, 15)
}

#[test]
fn surfing_without_a_rod() -> Result<()> {
    rate(
        wild().surfing_on(LAPRAS),
        LURE_BALL,
        if crate::GEN == 2 { 14 } else { 15 },
    )
}
