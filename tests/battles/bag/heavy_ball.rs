use crate::support::{capture::*, prelude::*};
use item::HEAVY_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(HEAVY_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(HEAVY_BALL, 16)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (HEAVY_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(HEAVY_BALL), SPLASH)?;
    assert_eq!(b.quantity(HEAVY_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_eevee() -> Result<()> {
        target(EEVEE, HEAVY_BALL, 8)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_squirtle() -> Result<()> {
        target(SQUIRTLE, HEAVY_BALL, 8)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_pikachu() -> Result<()> {
        target(PIKACHU, HEAVY_BALL, if crate::GEN == 2 { 55 } else { 56 })
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_mew() -> Result<()> {
        target(MEW, HEAVY_BALL, 8)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_tauros() -> Result<()> {
        target(TAUROS, HEAVY_BALL, 8)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_magnemite() -> Result<()> {
        target(MAGNEMITE, HEAVY_BALL, 56)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_voltorb() -> Result<()> {
        target(VOLTORB, HEAVY_BALL, if crate::GEN == 2 { 57 } else { 56 })
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_gastly() -> Result<()> {
        target(GASTLY, HEAVY_BALL, 56)
    }
}

#[test]
fn against_mewtwo() -> Result<()> {
    target(MEWTWO, HEAVY_BALL, 1)
}

#[test]
fn against_rhyhorn() -> Result<()> {
    target(RHYHORN, HEAVY_BALL, 40)
}

#[test]
fn against_machamp() -> Result<()> {
    target(MACHAMP, HEAVY_BALL, 15)
}

#[test]
fn against_donphan() -> Result<()> {
    target(DONPHAN, HEAVY_BALL, 20)
}

#[test]
fn against_ursaring() -> Result<()> {
    target(URSARING, HEAVY_BALL, 20)
}

#[test]
fn against_rhydon() -> Result<()> {
    target(RHYDON, HEAVY_BALL, 20)
}

#[test]
fn against_ho_oh() -> Result<()> {
    target(HO_OH, HEAVY_BALL, 1)
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_onix() -> Result<()> {
        target(ONIX, HEAVY_BALL, 21)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_lapras() -> Result<()> {
        target(LAPRAS, HEAVY_BALL, 21)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_golem() -> Result<()> {
        target(GOLEM, HEAVY_BALL, 21)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_lugia() -> Result<()> {
        target(LUGIA, HEAVY_BALL, 7)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_mantine() -> Result<()> {
        target(MANTINE, HEAVY_BALL, 15)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_gyarados() -> Result<()> {
        target(GYARADOS, HEAVY_BALL, 21)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_dragonite() -> Result<()> {
        target(DRAGONITE, HEAVY_BALL, 21)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_steelix() -> Result<()> {
        target(STEELIX, HEAVY_BALL, 18)
    }
}

gen3_regression! {
    "Gen3 discards the adjustment for weight. See docs/regressions.md.",
    #[test]
    fn against_snorlax() -> Result<()> {
        target(SNORLAX, HEAVY_BALL, 21)
    }
}

#[test]
fn a_failed_throw_leaves_the_species_rate_alone() -> Result<()> {
    let mut b = wild()
        .bag([(HEAVY_BALL, 1), (item::POKE_BALL, 1)])
        .start()?;
    b.turn(use_item(HEAVY_BALL), SPLASH)?;
    assert_eq!(b.emulator().byte("wEnemyMonCatchRate")?, 45);
    let t = b.turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(
        t.capture.unwrap().rate.unwrap(),
        if crate::GEN == 2 { 14 } else { 15 }
    );
    Ok(())
}

gen3_only! {
    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_combusken() -> Result<()> {
        target(COMBUSKEN, HEAVY_BALL, 8)
    }

    #[test]
    fn against_deoxys() -> Result<()> {
        target(DEOXYS, HEAVY_BALL, 1)
    }

    #[test]
    fn against_jirachi() -> Result<()> {
        target(JIRACHI, HEAVY_BALL, 1)
    }

    #[test]
    fn against_latias() -> Result<()> {
        target(LATIAS, HEAVY_BALL, 1)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_blaziken() -> Result<()> {
        target(BLAZIKEN, HEAVY_BALL, 8)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_aggron() -> Result<()> {
        target(AGGRON, HEAVY_BALL, 25)
    }

    #[test]
    fn against_salamence() -> Result<()> {
        target(SALAMENCE, HEAVY_BALL, 15)
    }

    #[test]
    fn against_slaking() -> Result<()> {
        target(SLAKING, HEAVY_BALL, 15)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_hariyama() -> Result<()> {
        target(HARIYAMA, HEAVY_BALL, 73)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_camerupt() -> Result<()> {
        target(CAMERUPT, HEAVY_BALL, 56)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_rayquaza() -> Result<()> {
        target(RAYQUAZA, HEAVY_BALL, 7)
    }

    #[test]
    fn against_regice() -> Result<()> {
        target(REGICE, HEAVY_BALL, 1)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_regirock() -> Result<()> {
        target(REGIROCK, HEAVY_BALL, 7)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_wailord() -> Result<()> {
        target(WAILORD, HEAVY_BALL, 30)
    }

    #[test]
    #[ignore = "Gen3 discards the adjustment for weight. See docs/regressions.md."]
    fn against_metagross() -> Result<()> {
        target(METAGROSS, HEAVY_BALL, 14)
    }
}
