use super::*;

fn entry(learner: Species, level: u8, expected: Option<(Move, u8)>) -> Result<()> {
    let mut b = trainer(mon(learner, [DRAGON_RAGE]).level(level - 1).xp_to_next(1))?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(t.after.player.level, level);
    let next = expected.map_or(NO_MOVE, |pair| pair.0);
    assert_eq!(t.after.player.moves[1], next);
    assert_eq!(b.party(Player, 1)?.moves[1], next);
    if let Some((movement, pp)) = expected {
        assert_eq!(t.learned_moves, [(1, movement)]);
        assert_eq!(t.after.player.pp(movement), pp);
        b.check_action(Player, movement)?;
    } else {
        assert!(t.learned_moves.is_empty());
    }
    Ok(())
}
fn pidgey(level: u8) -> Result<()> {
    let expected = match (crate::GEN, level) {
        (2, 15) | (3, 13) => Some((QUICK_ATTACK, 30)),
        (2, 21) | (3, 19) => Some((WHIRLWIND, 20)),
        (2, 29) | (3, 25) => Some((WING_ATTACK, 35)),
        (3, 31) => Some((FEATHERDANCE, 15)),
        _ => None,
    };
    entry(PIDGEY, level, expected)
}
#[test]
fn pidgey_level_12() -> Result<()> {
    pidgey(12)
}

#[test]
fn pidgey_level_13() -> Result<()> {
    pidgey(13)
}

#[test]
fn pidgey_level_14() -> Result<()> {
    pidgey(14)
}

#[test]
fn pidgey_level_15() -> Result<()> {
    pidgey(15)
}

#[test]
fn pidgey_level_19() -> Result<()> {
    pidgey(19)
}

#[test]
fn pidgey_level_21() -> Result<()> {
    pidgey(21)
}

#[test]
fn pidgey_level_25() -> Result<()> {
    pidgey(25)
}

#[test]
fn pidgey_level_29() -> Result<()> {
    pidgey(29)
}

#[test]
fn pidgey_level_30() -> Result<()> {
    pidgey(30)
}

#[test]
fn pidgey_level_31() -> Result<()> {
    pidgey(31)
}

gen3_only! {
    #[test]
    fn combusken_level_16() -> Result<()> {
        entry(COMBUSKEN, 16, Some((DOUBLE_KICK, 30)))
    }

    #[test]
    fn combusken_level_17() -> Result<()> {
        entry(COMBUSKEN, 17, Some((PECK, 35)))
    }

    #[test]
    fn blaziken_level_16() -> Result<()> {
        entry(BLAZIKEN, 16, Some((DOUBLE_KICK, 30)))
    }

    #[test]
    fn blaziken_level_17() -> Result<()> {
        entry(BLAZIKEN, 17, Some((PECK, 35)))
    }

    #[test]
    fn whismur_level_10() -> Result<()> {
        entry(WHISMUR, 10, None)
    }

    #[test]
    fn whismur_level_11() -> Result<()> {
        entry(WHISMUR, 11, Some((ASTONISH, 15)))
    }

    #[test]
    fn ralts_level_20() -> Result<()> {
        entry(RALTS, 20, None)
    }

    #[test]
    fn ralts_level_21() -> Result<()> {
        entry(RALTS, 21, Some((CALM_MIND, 20)))
    }

    #[test]
    fn makuhita_level_18() -> Result<()> {
        entry(MAKUHITA, 18, None)
    }

    #[test]
    fn makuhita_level_19() -> Result<()> {
        entry(MAKUHITA, 19, Some((FAKE_OUT, 10)))
    }

    #[test]
    fn makuhita_level_27() -> Result<()> {
        entry(MAKUHITA, 27, None)
    }

    #[test]
    fn makuhita_level_28() -> Result<()> {
        entry(MAKUHITA, 28, Some((KNOCK_OFF, 20)))
    }

    #[test]
    fn zigzagoon_level_28() -> Result<()> {
        entry(ZIGZAGOON, 28, None)
    }

    #[test]
    fn zigzagoon_level_29() -> Result<()> {
        entry(ZIGZAGOON, 29, Some((COVET, 40)))
    }

    fn three(known: Move) -> Result<()> {
        let mut b = trainer(
            mon(GULPIN, [DRAGON_RAGE, known, TACKLE, LEER])
                .level(33)
                .xp_to_next(1),
        )?;
        b.replace_move(TACKLE, SPIT_UP);
        if known != STOCKPILE {
            b.decline_move(STOCKPILE);
        }
        b.replace_move(LEER, SWALLOW);
        let t = b.turn(DRAGON_RAGE, SPLASH)?;
        assert_eq!(t.learned_moves, [(1, SPIT_UP), (1, SWALLOW)]);
        let p = b.party(Player, 1)?;
        assert_eq!(p.moves, [DRAGON_RAGE, known, SPIT_UP, SWALLOW]);
        assert_eq!(t.after.player.moves, p.moves);
        assert_eq!(p.pp(SWALLOW), 10);
        b.check_action(Player, SWALLOW)?;
        Ok(())
    }
    #[test]
    fn decline_stockpile_and_learn_swallow() -> Result<()> {
        three(SPLASH)
    }
    #[test]
    fn already_knows_stockpile_and_learns_swallow() -> Result<()> {
        three(STOCKPILE)
    }
}
