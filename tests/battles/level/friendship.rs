use super::*;

fn level(start: u8, place: u8, ball: Item, needed: u32) -> Result<()> {
    let member = mon(MEW, [QUICK_ATTACK])
        .happiness(start)
        .caught_location(place)
        .caught_ball(ball)
        .xp_to_next(needed);
    let mut b = trainer(member)?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    let gained = needed <= 21;
    assert_eq!(t.after.player.level, 50 + u8::from(gained));
    let base: u8 = match start {
        0..=99 => 5,
        100..=199 => 3,
        _ => 2,
    };
    let home = place == 1;
    let increase = if !gained {
        0
    } else if crate::GEN == 2 {
        if home { 2 * base } else { base }
    } else {
        base + u8::from(home) + u8::from(ball == item::LUXURY_BALL)
    };
    let expected = start.saturating_add(increase);
    assert_eq!(b.happiness(Player, 1)?, expected);
    assert_eq!(b.emulator().byte("wBattleMonHappiness")?, expected);
    Ok(())
}
#[test]
fn away_starting_at_0() -> Result<()> {
    level(0, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_0() -> Result<()> {
        level(0, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_70() -> Result<()> {
    level(70, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_70() -> Result<()> {
        level(70, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_99() -> Result<()> {
    level(99, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_99() -> Result<()> {
        level(99, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_100() -> Result<()> {
    level(100, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_100() -> Result<()> {
        level(100, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_199() -> Result<()> {
    level(199, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_199() -> Result<()> {
        level(199, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_200() -> Result<()> {
    level(200, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_200() -> Result<()> {
        level(200, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_218() -> Result<()> {
    level(218, 2, item::NO_ITEM, 21)
}

gen3_regression! {
    "Leveling up at the capture location doubles the increase. See docs/regressions.md.",
    #[test]
    fn at_home_starting_at_218() -> Result<()> {
        level(218, 1, item::NO_ITEM, 21)
    }
}

#[test]
fn away_starting_at_253() -> Result<()> {
    level(253, 2, item::NO_ITEM, 21)
}

#[test]
fn at_home_starting_at_253() -> Result<()> {
    level(253, 1, item::NO_ITEM, 21)
}

#[test]
fn away_starting_at_254() -> Result<()> {
    level(254, 2, item::NO_ITEM, 21)
}

#[test]
fn at_home_starting_at_254() -> Result<()> {
    level(254, 1, item::NO_ITEM, 21)
}

#[test]
fn away_starting_at_255() -> Result<()> {
    level(255, 2, item::NO_ITEM, 21)
}

#[test]
fn at_home_starting_at_255() -> Result<()> {
    level(255, 1, item::NO_ITEM, 21)
}

#[test]
fn away_one_point_short_at_70() -> Result<()> {
    level(70, 2, item::NO_ITEM, 22)
}

#[test]
fn at_home_one_point_short_at_70() -> Result<()> {
    level(70, 1, item::NO_ITEM, 22)
}

#[test]
fn away_one_point_short_at_100() -> Result<()> {
    level(100, 2, item::NO_ITEM, 22)
}

#[test]
fn at_home_one_point_short_at_100() -> Result<()> {
    level(100, 1, item::NO_ITEM, 22)
}

#[test]
fn away_one_point_short_at_200() -> Result<()> {
    level(200, 2, item::NO_ITEM, 22)
}

#[test]
fn at_home_one_point_short_at_200() -> Result<()> {
    level(200, 1, item::NO_ITEM, 22)
}

gen3_only! {
    #[test]
    fn poke_ball_away_starting_at_70() -> Result<()> {
        level(70, 2, item::POKE_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn luxury_ball_away_starting_at_70() -> Result<()> {
        level(70, 2, item::LUXURY_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn poke_ball_at_home_starting_at_70() -> Result<()> {
        level(70, 1, item::POKE_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn luxury_ball_at_home_starting_at_70() -> Result<()> {
        level(70, 1, item::LUXURY_BALL, 21)
    }

    #[test]
    fn poke_ball_away_starting_at_100() -> Result<()> {
        level(100, 2, item::POKE_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn luxury_ball_away_starting_at_100() -> Result<()> {
        level(100, 2, item::LUXURY_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn poke_ball_at_home_starting_at_100() -> Result<()> {
        level(100, 1, item::POKE_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn luxury_ball_at_home_starting_at_100() -> Result<()> {
        level(100, 1, item::LUXURY_BALL, 21)
    }

    #[test]
    fn poke_ball_away_starting_at_200() -> Result<()> {
        level(200, 2, item::POKE_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn luxury_ball_away_starting_at_200() -> Result<()> {
        level(200, 2, item::LUXURY_BALL, 21)
    }

    #[test]
    #[ignore = "The location and ball bonuses do not follow the Gen3 rules. See docs/regressions.md."]
    fn poke_ball_at_home_starting_at_200() -> Result<()> {
        level(200, 1, item::POKE_BALL, 21)
    }

    #[test]
    fn luxury_ball_at_home_starting_at_200() -> Result<()> {
        level(200, 1, item::LUXURY_BALL, 21)
    }
}
