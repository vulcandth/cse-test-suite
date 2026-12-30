use crate::support::{capture::*, prelude::*};
use item::MOON_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(MOON_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(MOON_BALL, 19)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (MOON_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(MOON_BALL), SPLASH)?;
    assert_eq!(b.quantity(MOON_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

#[test]
fn against_clefairy() -> Result<()> {
    target(CLEFAIRY, MOON_BALL, if crate::GEN == 2 { 85 } else { 200 })
}

#[test]
fn against_jigglypuff() -> Result<()> {
    target(
        JIGGLYPUFF,
        MOON_BALL,
        if crate::GEN == 2 { 84 } else { 226 },
    )
}

#[test]
fn against_nidorina() -> Result<()> {
    target(NIDORINA, MOON_BALL, if crate::GEN == 2 { 85 } else { 160 })
}

#[test]
fn against_nidorino() -> Result<()> {
    target(NIDORINO, MOON_BALL, if crate::GEN == 2 { 85 } else { 160 })
}

#[test]
fn against_cleffa() -> Result<()> {
    target(CLEFFA, MOON_BALL, 50)
}

#[test]
fn against_clefable() -> Result<()> {
    target(CLEFABLE, MOON_BALL, 8)
}

#[test]
fn against_igglybuff() -> Result<()> {
    target(IGGLYBUFF, MOON_BALL, 56)
}

#[test]
fn against_wigglytuff() -> Result<()> {
    target(WIGGLYTUFF, MOON_BALL, 16)
}

#[test]
fn against_nidoran_f() -> Result<()> {
    target(NIDORAN_F, MOON_BALL, if crate::GEN == 2 { 77 } else { 78 })
}

#[test]
fn against_nidoran_m() -> Result<()> {
    target(NIDORAN_M, MOON_BALL, 78)
}

#[test]
fn against_nidoqueen() -> Result<()> {
    target(NIDOQUEEN, MOON_BALL, 15)
}

#[test]
fn against_nidoking() -> Result<()> {
    target(NIDOKING, MOON_BALL, 15)
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_eevee() -> Result<()> {
        target(EEVEE, MOON_BALL, if crate::GEN == 2 { 14 } else { 15 })
    }
}

#[test]
fn against_squirtle() -> Result<()> {
    target(SQUIRTLE, MOON_BALL, 15)
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_pikachu() -> Result<()> {
        target(PIKACHU, MOON_BALL, if crate::GEN == 2 { 62 } else { 63 })
    }
}

gen3_only! {
    #[test]
    fn against_skitty() -> Result<()> {
        target(SKITTY, MOON_BALL, 255)
    }

    #[test]
    fn against_delcatty() -> Result<()> {
        target(DELCATTY, MOON_BALL, 20)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_vulpix() -> Result<()> {
        target(VULPIX, MOON_BALL, 63)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_gloom() -> Result<()> {
        target(GLOOM, MOON_BALL, 40)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_growlithe() -> Result<()> {
        target(GROWLITHE, MOON_BALL, if crate::GEN == 2 { 62 } else { 63 })
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_poliwhirl() -> Result<()> {
        target(POLIWHIRL, MOON_BALL, 40)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_weepinbell() -> Result<()> {
        target(WEEPINBELL, MOON_BALL, 40)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_shellder() -> Result<()> {
        target(SHELLDER, MOON_BALL, 63)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_exeggcute() -> Result<()> {
        target(EXEGGCUTE, MOON_BALL, 30)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_staryu() -> Result<()> {
        target(STARYU, MOON_BALL, 75)
    }
}

gen3_regression! {
    "Gen3 gives the bonus for a different evolution item. See docs/regressions.md.",
    #[test]
    fn against_sunkern() -> Result<()> {
        target(SUNKERN, MOON_BALL, 78)
    }
}

#[test]
fn against_poliwrath() -> Result<()> {
    target(POLIWRATH, MOON_BALL, 15)
}

#[test]
fn against_jolteon() -> Result<()> {
    target(JOLTEON, MOON_BALL, 15)
}

#[test]
fn against_alakazam() -> Result<()> {
    target(ALAKAZAM, MOON_BALL, 16)
}

#[test]
fn against_haunter() -> Result<()> {
    target(HAUNTER, MOON_BALL, 30)
}

#[test]
fn against_slowpoke() -> Result<()> {
    target(SLOWPOKE, MOON_BALL, 63)
}

#[test]
fn against_pichu() -> Result<()> {
    target(PICHU, MOON_BALL, if crate::GEN == 2 { 64 } else { 63 })
}
