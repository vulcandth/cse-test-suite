use crate::support::{capture::*, prelude::*};
use item::FAST_BALL;
#[test]
fn a_trainer_blocks_the_throw() -> Result<()> {
    trainer(FAST_BALL)
}

gen3_only! {
    #[test]
    fn the_caught_member_keeps_the_ball() -> Result<()> {
        recorded(FAST_BALL, 13)
    }
}

#[test]
fn throwing_the_last_ball_leaves_other_stacks_alone() -> Result<()> {
    let mut b = wild()
        .bag([
            (item::POTION, 2),
            (item::MASTER_BALL, 3),
            (FAST_BALL, 1),
            (item::ETHER, 4),
        ])
        .start()?;
    b.turn(use_item(FAST_BALL), SPLASH)?;
    assert_eq!(b.quantity(FAST_BALL)?, 0);
    assert_eq!(b.quantity(item::MASTER_BALL)?, 3);
    assert_eq!(b.quantity(item::ETHER)?, 4);
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

// Core searches all three flee tables. Gen3 uses the Generation IV
// condition of base Speed at least 100, independent of the current stat.

// Sometimes flees.

#[test]
fn against_magnemite() -> Result<()> {
    target(MAGNEMITE, FAST_BALL, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn against_grimer() -> Result<()> {
    target(GRIMER, FAST_BALL, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn against_tangela() -> Result<()> {
    target(TANGELA, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_mr_mime() -> Result<()> {
    target(MR__MIME, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_eevee() -> Result<()> {
    target(EEVEE, FAST_BALL, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn against_porygon() -> Result<()> {
    target(PORYGON, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_dratini() -> Result<()> {
    target(DRATINI, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_dragonair() -> Result<()> {
    target(DRAGONAIR, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_togetic() -> Result<()> {
    target(TOGETIC, FAST_BALL, if crate::GEN == 2 { 84 } else { 25 })
}

#[test]
fn against_umbreon() -> Result<()> {
    target(UMBREON, FAST_BALL, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn against_unown() -> Result<()> {
    target(UNOWN, FAST_BALL, if crate::GEN == 2 { 85 } else { 75 })
}

#[test]
fn against_snubbull() -> Result<()> {
    target(SNUBBULL, FAST_BALL, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn against_heracross() -> Result<()> {
    target(HERACROSS, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

// Often flees.

#[test]
fn against_cubone() -> Result<()> {
    target(CUBONE, FAST_BALL, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn against_articuno() -> Result<()> {
    target(ARTICUNO, FAST_BALL, if crate::GEN == 2 { 4 } else { 1 })
}

#[test]
fn against_zapdos() -> Result<()> {
    target(ZAPDOS, FAST_BALL, 4)
}

#[test]
fn against_moltres() -> Result<()> {
    target(MOLTRES, FAST_BALL, if crate::GEN == 2 { 4 } else { 1 })
}

#[test]
fn against_quagsire() -> Result<()> {
    target(QUAGSIRE, FAST_BALL, if crate::GEN == 2 { 84 } else { 30 })
}

#[test]
fn against_delibird() -> Result<()> {
    target(DELIBIRD, FAST_BALL, if crate::GEN == 2 { 60 } else { 15 })
}

#[test]
fn against_phanpy() -> Result<()> {
    target(PHANPY, FAST_BALL, if crate::GEN == 2 { 85 } else { 40 })
}

#[test]
fn against_teddiursa() -> Result<()> {
    target(TEDDIURSA, FAST_BALL, if crate::GEN == 2 { 85 } else { 40 })
}

// Always flees.

#[test]
fn against_raikou() -> Result<()> {
    target(RAIKOU, FAST_BALL, 4)
}

#[test]
fn against_entei() -> Result<()> {
    target(ENTEI, FAST_BALL, if crate::GEN == 2 { 3 } else { 4 })
}

// Outside the flee tables.

#[test]
fn against_mew() -> Result<()> {
    target(MEW, FAST_BALL, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn against_scyther() -> Result<()> {
    target(SCYTHER, FAST_BALL, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn against_jolteon() -> Result<()> {
    target(JOLTEON, FAST_BALL, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn against_mewtwo() -> Result<()> {
    target(MEWTWO, FAST_BALL, if crate::GEN == 2 { 1 } else { 4 })
}

#[test]
fn against_lugia() -> Result<()> {
    target(LUGIA, FAST_BALL, if crate::GEN == 2 { 1 } else { 4 })
}

#[test]
fn against_ho_oh() -> Result<()> {
    target(HO_OH, FAST_BALL, 1)
}

#[test]
fn against_rattata() -> Result<()> {
    target(RATTATA, FAST_BALL, 85)
}

#[test]
fn against_pikachu() -> Result<()> {
    target(PIKACHU, FAST_BALL, if crate::GEN == 2 { 62 } else { 63 })
}

#[test]
fn against_persian() -> Result<()> {
    target(PERSIAN, FAST_BALL, if crate::GEN == 2 { 30 } else { 120 })
}

#[test]
fn against_gengar() -> Result<()> {
    target(GENGAR, FAST_BALL, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn against_fearow() -> Result<()> {
    target(FEAROW, FAST_BALL, if crate::GEN == 2 { 30 } else { 120 })
}

#[test]
fn against_sneasel() -> Result<()> {
    target(SNEASEL, FAST_BALL, if crate::GEN == 2 { 19 } else { 80 })
}

#[test]
fn against_tauros() -> Result<()> {
    target(TAUROS, FAST_BALL, if crate::GEN == 2 { 14 } else { 60 })
}

#[test]
fn against_squirtle() -> Result<()> {
    target(SQUIRTLE, FAST_BALL, 15)
}

gen3_only! {
    #[test]
    fn against_deoxys() -> Result<()> {
        target(DEOXYS, FAST_BALL, 4)
    }

    #[test]
    fn against_jirachi() -> Result<()> {
        target(JIRACHI, FAST_BALL, 4)
    }

    #[test]
    fn against_latias() -> Result<()> {
        target(LATIAS, FAST_BALL, 4)
    }

    #[test]
    fn against_latios() -> Result<()> {
        target(LATIOS, FAST_BALL, 4)
    }

    #[test]
    fn against_combusken() -> Result<()> {
        target(COMBUSKEN, FAST_BALL, 15)
    }

    #[test]
    fn against_blaziken() -> Result<()> {
        target(BLAZIKEN, FAST_BALL, 15)
    }

    #[test]
    fn against_sceptile() -> Result<()> {
        target(SCEPTILE, FAST_BALL, 60)
    }

    #[test]
    fn against_pelipper() -> Result<()> {
        target(PELIPPER, FAST_BALL, 15)
    }

    #[test]
    fn against_slaking() -> Result<()> {
        target(SLAKING, FAST_BALL, 60)
    }

    #[test]
    fn against_gulpin() -> Result<()> {
        target(GULPIN, FAST_BALL, 75)
    }
}

// Changing the lead should not affect a fixed target's base Speed.
fn lead(player: Species, enemy: Species, expected: u8) -> Result<()> {
    let setup = Battle::builder(mon(player, [SPLASH]), mon(enemy, [SPLASH])).wild();
    rate(setup, FAST_BALL, expected)
}

#[test]
fn slowpoke_leads_against_eevee() -> Result<()> {
    lead(SLOWPOKE, EEVEE, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn slowpoke_leads_against_mew() -> Result<()> {
    lead(SLOWPOKE, MEW, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn slowpoke_leads_against_scyther() -> Result<()> {
    lead(SLOWPOKE, SCYTHER, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn slowpoke_leads_against_squirtle() -> Result<()> {
    lead(SLOWPOKE, SQUIRTLE, 15)
}

#[test]
fn eevee_leads_against_eevee() -> Result<()> {
    lead(EEVEE, EEVEE, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn eevee_leads_against_mew() -> Result<()> {
    lead(EEVEE, MEW, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn eevee_leads_against_scyther() -> Result<()> {
    lead(EEVEE, SCYTHER, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn eevee_leads_against_squirtle() -> Result<()> {
    lead(EEVEE, SQUIRTLE, 15)
}

#[test]
fn pikachu_leads_against_eevee() -> Result<()> {
    lead(PIKACHU, EEVEE, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn pikachu_leads_against_mew() -> Result<()> {
    lead(PIKACHU, MEW, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn pikachu_leads_against_scyther() -> Result<()> {
    lead(PIKACHU, SCYTHER, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn pikachu_leads_against_squirtle() -> Result<()> {
    lead(PIKACHU, SQUIRTLE, 15)
}

#[test]
fn mew_leads_against_eevee() -> Result<()> {
    lead(MEW, EEVEE, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn mew_leads_against_mew() -> Result<()> {
    lead(MEW, MEW, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn mew_leads_against_scyther() -> Result<()> {
    lead(MEW, SCYTHER, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn mew_leads_against_squirtle() -> Result<()> {
    lead(MEW, SQUIRTLE, 15)
}

#[test]
fn jolteon_leads_against_eevee() -> Result<()> {
    lead(JOLTEON, EEVEE, if crate::GEN == 2 { 59 } else { 15 })
}

#[test]
fn jolteon_leads_against_mew() -> Result<()> {
    lead(JOLTEON, MEW, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn jolteon_leads_against_scyther() -> Result<()> {
    lead(JOLTEON, SCYTHER, if crate::GEN == 2 { 15 } else { 60 })
}

#[test]
fn jolteon_leads_against_squirtle() -> Result<()> {
    lead(JOLTEON, SQUIRTLE, 15)
}

// The species used for speed must not depend on which picture was
// loaded before the throw. Harden and Minimize leave the HP identical.
fn evasion(lead: Species, foe: Species, move_used: Move, expected: u8) -> Result<()> {
    let mut b = Battle::builder(mon(lead, [SPLASH]), mon(foe, [SPLASH, HARDEN, MINIMIZE]))
        .wild()
        .bag([(FAST_BALL, 1)])
        .start()?;
    b.turn(SPLASH, move_used)?;
    assert_eq!(
        b.emulator().byte("wEnemyMinimized")? != 0,
        move_used == MINIMIZE
    );
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    let t = b.turn(use_item(FAST_BALL), SPLASH)?;
    assert_eq!(t.capture.unwrap().rate.unwrap(), expected);
    Ok(())
}

#[test]
fn slowpoke_against_grimer_after_harden() -> Result<()> {
    evasion(
        SLOWPOKE,
        GRIMER,
        HARDEN,
        if crate::GEN == 2 { 85 } else { 63 },
    )
}

#[test]
fn slowpoke_against_grimer_after_minimize() -> Result<()> {
    evasion(
        SLOWPOKE,
        GRIMER,
        MINIMIZE,
        if crate::GEN == 2 { 85 } else { 63 },
    )
}

#[test]
fn mew_against_grimer_after_harden() -> Result<()> {
    evasion(MEW, GRIMER, HARDEN, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn mew_against_grimer_after_minimize() -> Result<()> {
    evasion(MEW, GRIMER, MINIMIZE, if crate::GEN == 2 { 85 } else { 63 })
}

#[test]
fn slowpoke_against_muk_after_harden() -> Result<()> {
    evasion(SLOWPOKE, MUK, HARDEN, 25)
}

#[test]
fn slowpoke_against_muk_after_minimize() -> Result<()> {
    evasion(SLOWPOKE, MUK, MINIMIZE, 25)
}

#[test]
fn mew_against_muk_after_harden() -> Result<()> {
    evasion(MEW, MUK, HARDEN, 25)
}

#[test]
fn mew_against_muk_after_minimize() -> Result<()> {
    evasion(MEW, MUK, MINIMIZE, 25)
}

#[test]
fn slowpoke_against_chansey_after_harden() -> Result<()> {
    evasion(SLOWPOKE, CHANSEY, HARDEN, 10)
}

#[test]
fn slowpoke_against_chansey_after_minimize() -> Result<()> {
    evasion(SLOWPOKE, CHANSEY, MINIMIZE, 10)
}

#[test]
fn mew_against_chansey_after_harden() -> Result<()> {
    evasion(MEW, CHANSEY, HARDEN, 10)
}

#[test]
fn mew_against_chansey_after_minimize() -> Result<()> {
    evasion(MEW, CHANSEY, MINIMIZE, 10)
}

#[test]
fn slowpoke_against_clefairy_after_harden() -> Result<()> {
    evasion(SLOWPOKE, CLEFAIRY, HARDEN, 50)
}

#[test]
fn slowpoke_against_clefairy_after_minimize() -> Result<()> {
    evasion(SLOWPOKE, CLEFAIRY, MINIMIZE, 50)
}

#[test]
fn mew_against_clefairy_after_harden() -> Result<()> {
    evasion(MEW, CLEFAIRY, HARDEN, 50)
}

#[test]
fn mew_against_clefairy_after_minimize() -> Result<()> {
    evasion(MEW, CLEFAIRY, MINIMIZE, 50)
}

#[test]
fn slowpoke_against_staryu_after_harden() -> Result<()> {
    evasion(SLOWPOKE, STARYU, HARDEN, 75)
}

#[test]
fn slowpoke_against_staryu_after_minimize() -> Result<()> {
    evasion(SLOWPOKE, STARYU, MINIMIZE, 75)
}

#[test]
fn mew_against_staryu_after_harden() -> Result<()> {
    evasion(MEW, STARYU, HARDEN, 75)
}

#[test]
fn mew_against_staryu_after_minimize() -> Result<()> {
    evasion(MEW, STARYU, MINIMIZE, 75)
}

#[test]
fn slowpoke_against_starmie_after_harden() -> Result<()> {
    evasion(
        SLOWPOKE,
        STARMIE,
        HARDEN,
        if crate::GEN == 2 { 20 } else { 80 },
    )
}

#[test]
fn slowpoke_against_starmie_after_minimize() -> Result<()> {
    evasion(
        SLOWPOKE,
        STARMIE,
        MINIMIZE,
        if crate::GEN == 2 { 20 } else { 80 },
    )
}

#[test]
fn mew_against_starmie_after_harden() -> Result<()> {
    evasion(MEW, STARMIE, HARDEN, if crate::GEN == 2 { 20 } else { 80 })
}

#[test]
fn mew_against_starmie_after_minimize() -> Result<()> {
    evasion(
        MEW,
        STARMIE,
        MINIMIZE,
        if crate::GEN == 2 { 20 } else { 80 },
    )
}

gen3_only! {
    fn transformed(species: Species, choice: Move, expected: u8) -> Result<()> {
        let mut b = Battle::builder(mon(species, [SPLASH]), mon(DITTO, [TRANSFORM, SPLASH]))
            .wild()
            .bag([(FAST_BALL, 1)])
            .start()?;
        b.turn(SPLASH, choice)?;
        assert_eq!(
            b.opponent().species,
            if choice == TRANSFORM { species } else { DITTO }
        );
        let t = b.turn(use_item(FAST_BALL), SPLASH)?;
        assert_eq!(t.capture.unwrap().rate.unwrap(), expected);
        Ok(())
    }
    #[test]
    fn ditto_before_copying_mew() -> Result<()> {
        transformed(MEW, SPLASH, 11)
    }
    #[test]
    fn ditto_after_copying_mew() -> Result<()> {
        transformed(MEW, TRANSFORM, 46)
    }
    #[test]
    fn ditto_before_copying_slowpoke() -> Result<()> {
        transformed(SLOWPOKE, SPLASH, 11)
    }
    #[test]
    fn ditto_after_copying_slowpoke() -> Result<()> {
        transformed(SLOWPOKE, TRANSFORM, 11)
    }
    // The morning Route 16 encounter. Jolteon has higher base Speed,
    // but at level 5 it moves second. Minimize changes neither base stat.
    fn grimer(level: u8, action: Move) -> Result<()> {
        let mut b = Battle::builder(
            mon(JOLTEON, [TACKLE, TAIL_WHIP]).level(level),
            mon(GRIMER, [DISABLE, SLUDGE, MINIMIZE, SCREECH]).level(26),
        )
        .wild()
        .bag([(FAST_BALL, 1)])
        .start()?;
        let t = b.turn(TAIL_WHIP, action)?;
        assert_eq!(
            t.first,
            if level == 5 {
                Side::Opponent
            } else {
                Side::Player
            }
        );
        assert_eq!(
            b.emulator().byte("wEnemyMinimized")? != 0,
            action == MINIMIZE
        );
        let t = b.turn(use_item(FAST_BALL), SCREECH)?;
        assert_eq!(t.capture.unwrap().rate.unwrap(), 63);
        Ok(())
    }
    #[test]
    fn route_16_grimer_after_screech_against_level_5() -> Result<()> {
        grimer(5, SCREECH)
    }

    #[test]
    fn route_16_grimer_after_screech_against_level_20() -> Result<()> {
        grimer(20, SCREECH)
    }

    #[test]
    fn route_16_grimer_after_minimize_against_level_5() -> Result<()> {
        grimer(5, MINIMIZE)
    }

    #[test]
    fn route_16_grimer_after_minimize_against_level_20() -> Result<()> {
        grimer(20, MINIMIZE)
    }
}
