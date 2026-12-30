use crate::support::{capture::*, prelude::*};
use item::POKE_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(POKE_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(POKE_BALL, 4)
    }
}

#[test]
fn full_hp_eevee() -> Result<()> {
    rate(wild(), POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn full_hp_magikarp() -> Result<()> {
    target(MAGIKARP, POKE_BALL, if crate::GEN == 2 { 86 } else { 85 })
}

#[test]
fn initial_friendship() -> Result<()> {
    let b = caught(POKE_BALL, mon(EEVEE, [SPLASH]))?;
    assert_eq!(b.happiness(Player, 2)?, 70);
    Ok(())
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (POKE_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(POKE_BALL), SPLASH)?;
    assert_eq!(b.quantity(POKE_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

#[test]
fn against_alakazam() -> Result<()> {
    target(ALAKAZAM, POKE_BALL, 16)
}

#[test]
fn against_clefable() -> Result<()> {
    target(CLEFABLE, POKE_BALL, 8)
}

#[test]
fn against_clefairy() -> Result<()> {
    target(CLEFAIRY, POKE_BALL, 50)
}

#[test]
fn against_cleffa() -> Result<()> {
    target(CLEFFA, POKE_BALL, 50)
}

#[test]
fn against_donphan() -> Result<()> {
    target(DONPHAN, POKE_BALL, 20)
}

#[test]
fn against_dragonite() -> Result<()> {
    target(DRAGONITE, POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn against_eevee() -> Result<()> {
    target(EEVEE, POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn against_exeggcute() -> Result<()> {
    target(EXEGGCUTE, POKE_BALL, 30)
}

#[test]
fn against_gastly() -> Result<()> {
    target(GASTLY, POKE_BALL, 63)
}

#[test]
fn against_gloom() -> Result<()> {
    target(GLOOM, POKE_BALL, 40)
}

#[test]
fn against_golem() -> Result<()> {
    target(GOLEM, POKE_BALL, 15)
}

#[test]
fn against_growlithe() -> Result<()> {
    target(GROWLITHE, POKE_BALL, if crate::GEN == 2 { 62 } else { 63 })
}

#[test]
fn against_gyarados() -> Result<()> {
    target(GYARADOS, POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn against_haunter() -> Result<()> {
    target(HAUNTER, POKE_BALL, 30)
}

#[test]
fn against_ho_oh() -> Result<()> {
    target(HO_OH, POKE_BALL, 1)
}

#[test]
fn against_igglybuff() -> Result<()> {
    target(IGGLYBUFF, POKE_BALL, 56)
}

#[test]
fn against_jolteon() -> Result<()> {
    target(JOLTEON, POKE_BALL, 15)
}

#[test]
fn against_lapras() -> Result<()> {
    target(LAPRAS, POKE_BALL, 15)
}

#[test]
fn against_lugia() -> Result<()> {
    target(LUGIA, POKE_BALL, 1)
}

#[test]
fn against_machamp() -> Result<()> {
    target(MACHAMP, POKE_BALL, 15)
}

#[test]
fn against_magnemite() -> Result<()> {
    target(MAGNEMITE, POKE_BALL, 63)
}

#[test]
fn against_mantine() -> Result<()> {
    target(MANTINE, POKE_BALL, 8)
}

#[test]
fn against_mew() -> Result<()> {
    target(MEW, POKE_BALL, 15)
}

#[test]
fn against_mewtwo() -> Result<()> {
    target(MEWTWO, POKE_BALL, 1)
}

#[test]
fn against_nidoking() -> Result<()> {
    target(NIDOKING, POKE_BALL, 15)
}

#[test]
fn against_nidoqueen() -> Result<()> {
    target(NIDOQUEEN, POKE_BALL, 15)
}

#[test]
fn against_nidoran_f() -> Result<()> {
    target(NIDORAN_F, POKE_BALL, if crate::GEN == 2 { 77 } else { 78 })
}

#[test]
fn against_nidoran_m() -> Result<()> {
    target(NIDORAN_M, POKE_BALL, 78)
}

#[test]
fn against_nidorina() -> Result<()> {
    target(NIDORINA, POKE_BALL, 40)
}

#[test]
fn against_nidorino() -> Result<()> {
    target(NIDORINO, POKE_BALL, 40)
}

#[test]
fn against_onix() -> Result<()> {
    target(ONIX, POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn against_pichu() -> Result<()> {
    target(PICHU, POKE_BALL, if crate::GEN == 2 { 64 } else { 63 })
}

#[test]
fn against_pikachu() -> Result<()> {
    target(PIKACHU, POKE_BALL, if crate::GEN == 2 { 62 } else { 63 })
}

#[test]
fn against_poliwhirl() -> Result<()> {
    target(POLIWHIRL, POKE_BALL, 40)
}

#[test]
fn against_poliwrath() -> Result<()> {
    target(POLIWRATH, POKE_BALL, 15)
}

#[test]
fn against_rhydon() -> Result<()> {
    target(RHYDON, POKE_BALL, 20)
}

#[test]
fn against_rhyhorn() -> Result<()> {
    target(RHYHORN, POKE_BALL, 40)
}

#[test]
fn against_shellder() -> Result<()> {
    target(SHELLDER, POKE_BALL, 63)
}

#[test]
fn against_slowpoke() -> Result<()> {
    target(SLOWPOKE, POKE_BALL, 63)
}

#[test]
fn against_snorlax() -> Result<()> {
    target(SNORLAX, POKE_BALL, 8)
}

#[test]
fn against_squirtle() -> Result<()> {
    target(SQUIRTLE, POKE_BALL, 15)
}

#[test]
fn against_staryu() -> Result<()> {
    target(STARYU, POKE_BALL, 75)
}

#[test]
fn against_steelix() -> Result<()> {
    target(STEELIX, POKE_BALL, 8)
}

#[test]
fn against_sunkern() -> Result<()> {
    target(SUNKERN, POKE_BALL, 78)
}

#[test]
fn against_tauros() -> Result<()> {
    target(TAUROS, POKE_BALL, if crate::GEN == 2 { 14 } else { 15 })
}

#[test]
fn against_ursaring() -> Result<()> {
    target(URSARING, POKE_BALL, 20)
}

#[test]
fn against_voltorb() -> Result<()> {
    target(VOLTORB, POKE_BALL, if crate::GEN == 2 { 64 } else { 63 })
}

#[test]
fn against_vulpix() -> Result<()> {
    target(VULPIX, POKE_BALL, 63)
}

#[test]
fn against_weepinbell() -> Result<()> {
    target(WEEPINBELL, POKE_BALL, 40)
}

#[test]
fn against_wigglytuff() -> Result<()> {
    target(WIGGLYTUFF, POKE_BALL, 16)
}

gen3_only! {
    #[test]
    fn against_aggron() -> Result<()> {
        target(AGGRON, POKE_BALL, 15)
    }

    #[test]
    fn against_blaziken() -> Result<()> {
        target(BLAZIKEN, POKE_BALL, 15)
    }

    #[test]
    fn against_camerupt() -> Result<()> {
        target(CAMERUPT, POKE_BALL, 50)
    }

    #[test]
    fn against_combusken() -> Result<()> {
        target(COMBUSKEN, POKE_BALL, 15)
    }

    #[test]
    fn against_delcatty() -> Result<()> {
        target(DELCATTY, POKE_BALL, 20)
    }

    #[test]
    fn against_deoxys() -> Result<()> {
        target(DEOXYS, POKE_BALL, 1)
    }

    #[test]
    fn against_hariyama() -> Result<()> {
        target(HARIYAMA, POKE_BALL, 66)
    }

    #[test]
    fn against_jirachi() -> Result<()> {
        target(JIRACHI, POKE_BALL, 1)
    }

    #[test]
    fn against_latias() -> Result<()> {
        target(LATIAS, POKE_BALL, 1)
    }

    #[test]
    fn against_metagross() -> Result<()> {
        target(METAGROSS, POKE_BALL, 1)
    }

    #[test]
    fn against_rayquaza() -> Result<()> {
        target(RAYQUAZA, POKE_BALL, 1)
    }

    #[test]
    fn against_regice() -> Result<()> {
        target(REGICE, POKE_BALL, 1)
    }

    #[test]
    fn against_regirock() -> Result<()> {
        target(REGIROCK, POKE_BALL, 1)
    }

    #[test]
    fn against_salamence() -> Result<()> {
        target(SALAMENCE, POKE_BALL, 15)
    }

    #[test]
    fn against_skitty() -> Result<()> {
        target(SKITTY, POKE_BALL, 85)
    }

    #[test]
    fn against_slaking() -> Result<()> {
        target(SLAKING, POKE_BALL, 15)
    }

    #[test]
    fn against_wailord() -> Result<()> {
        target(WAILORD, POKE_BALL, 20)
    }
}
