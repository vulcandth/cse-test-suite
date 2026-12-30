//! The party and box routes write the same captured-at data. The
//! fixture starts in New Bark Town (landmark 1) with a male trainer.
use super::*;
use crate::support::capture::success;

fn record(size: usize, level: u8, time: TimeOfDay, ball: Item, id: u8) -> Result<()> {
    let mut b = Battle::builder(vec![lead(); size], mon(EEVEE, [SPLASH]).level(level))
        .wild()
        .time_of_day(time)
        .bag([(ball, 1)])
        .start()?;
    success(&mut b, ball)?;
    b.finish()?;
    let (raw, mon, virus) = if size == 6 {
        let boxed = b.boxed(1, 1)?.expect("caught member");
        (boxed.caught_data, boxed.member, boxed.pokerus)
    } else {
        let mut data = b.emulator().read::<3>("wPartyMon6CaughtData")?;
        if crate::GEN == 2 {
            data[2] = 0;
        }
        (data, b.party(Player, 6)?, b.pokerus(Player, 6)?)
    };
    assert_eq!(mon.species, EEVEE);
    assert_eq!(mon.level, level);
    assert_eq!(
        mon.happiness,
        if ball == item::FRIEND_BALL { 200 } else { 70 }
    );
    assert_eq!(virus, 0);
    let period = (time as u8 + 1) << 6;
    let expected = if crate::GEN == 2 {
        [period | level, 1, 0]
    } else {
        [period | id, level, 1]
    };
    assert_eq!(raw, expected);
    Ok(())
}
#[test]
fn party_morning_at_level_2() -> Result<()> {
    record(5, 2, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn party_morning_at_level_5() -> Result<()> {
    record(5, 5, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn party_morning_at_level_32() -> Result<()> {
    record(5, 32, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn party_morning_at_level_50() -> Result<()> {
    record(5, 50, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn party_morning_at_level_63() -> Result<()> {
    record(5, 63, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn party_morning_poke_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Morning, item::POKE_BALL, 4)
}

#[test]
fn party_morning_friend_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Morning, item::FRIEND_BALL, 18)
}

#[test]
fn party_day_at_level_2() -> Result<()> {
    record(5, 2, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn party_day_at_level_5() -> Result<()> {
    record(5, 5, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn party_day_at_level_32() -> Result<()> {
    record(5, 32, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn party_day_at_level_50() -> Result<()> {
    record(5, 50, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn party_day_at_level_63() -> Result<()> {
    record(5, 63, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn party_day_poke_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Day, item::POKE_BALL, 4)
}

#[test]
fn party_day_friend_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Day, item::FRIEND_BALL, 18)
}

#[test]
fn party_night_at_level_2() -> Result<()> {
    record(5, 2, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn party_night_at_level_5() -> Result<()> {
    record(5, 5, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn party_night_at_level_32() -> Result<()> {
    record(5, 32, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn party_night_at_level_50() -> Result<()> {
    record(5, 50, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn party_night_at_level_63() -> Result<()> {
    record(5, 63, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn party_night_poke_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Night, item::POKE_BALL, 4)
}

#[test]
fn party_night_friend_ball() -> Result<()> {
    record(5, 50, TimeOfDay::Night, item::FRIEND_BALL, 18)
}

#[test]
fn box_morning_at_level_2() -> Result<()> {
    record(6, 2, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn box_morning_at_level_5() -> Result<()> {
    record(6, 5, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn box_morning_at_level_32() -> Result<()> {
    record(6, 32, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn box_morning_at_level_50() -> Result<()> {
    record(6, 50, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn box_morning_at_level_63() -> Result<()> {
    record(6, 63, TimeOfDay::Morning, MASTER_BALL, 1)
}

#[test]
fn box_morning_poke_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Morning, item::POKE_BALL, 4)
}

#[test]
fn box_morning_friend_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Morning, item::FRIEND_BALL, 18)
}

#[test]
fn box_day_at_level_2() -> Result<()> {
    record(6, 2, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn box_day_at_level_5() -> Result<()> {
    record(6, 5, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn box_day_at_level_32() -> Result<()> {
    record(6, 32, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn box_day_at_level_50() -> Result<()> {
    record(6, 50, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn box_day_at_level_63() -> Result<()> {
    record(6, 63, TimeOfDay::Day, MASTER_BALL, 1)
}

#[test]
fn box_day_poke_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Day, item::POKE_BALL, 4)
}

#[test]
fn box_day_friend_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Day, item::FRIEND_BALL, 18)
}

#[test]
fn box_night_at_level_2() -> Result<()> {
    record(6, 2, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn box_night_at_level_5() -> Result<()> {
    record(6, 5, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn box_night_at_level_32() -> Result<()> {
    record(6, 32, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn box_night_at_level_50() -> Result<()> {
    record(6, 50, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn box_night_at_level_63() -> Result<()> {
    record(6, 63, TimeOfDay::Night, MASTER_BALL, 1)
}

#[test]
fn box_night_poke_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Night, item::POKE_BALL, 4)
}

#[test]
fn box_night_friend_ball() -> Result<()> {
    record(6, 50, TimeOfDay::Night, item::FRIEND_BALL, 18)
}

gen3_only! {
    #[test]
    fn party_morning_at_level_64() -> Result<()> {
        record(5, 64, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn party_morning_at_level_80() -> Result<()> {
        record(5, 80, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn party_morning_at_level_99() -> Result<()> {
        record(5, 99, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn party_morning_at_level_100() -> Result<()> {
        record(5, 100, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn party_day_at_level_64() -> Result<()> {
        record(5, 64, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn party_day_at_level_80() -> Result<()> {
        record(5, 80, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn party_day_at_level_99() -> Result<()> {
        record(5, 99, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn party_day_at_level_100() -> Result<()> {
        record(5, 100, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn party_night_at_level_64() -> Result<()> {
        record(5, 64, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn party_night_at_level_80() -> Result<()> {
        record(5, 80, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn party_night_at_level_99() -> Result<()> {
        record(5, 99, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn party_night_at_level_100() -> Result<()> {
        record(5, 100, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn box_morning_at_level_64() -> Result<()> {
        record(6, 64, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn box_morning_at_level_80() -> Result<()> {
        record(6, 80, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn box_morning_at_level_99() -> Result<()> {
        record(6, 99, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn box_morning_at_level_100() -> Result<()> {
        record(6, 100, TimeOfDay::Morning, MASTER_BALL, 1)
    }

    #[test]
    fn box_day_at_level_64() -> Result<()> {
        record(6, 64, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn box_day_at_level_80() -> Result<()> {
        record(6, 80, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn box_day_at_level_99() -> Result<()> {
        record(6, 99, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn box_day_at_level_100() -> Result<()> {
        record(6, 100, TimeOfDay::Day, MASTER_BALL, 1)
    }

    #[test]
    fn box_night_at_level_64() -> Result<()> {
        record(6, 64, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn box_night_at_level_80() -> Result<()> {
        record(6, 80, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn box_night_at_level_99() -> Result<()> {
        record(6, 99, TimeOfDay::Night, MASTER_BALL, 1)
    }

    #[test]
    fn box_night_at_level_100() -> Result<()> {
        record(6, 100, TimeOfDay::Night, MASTER_BALL, 1)
    }
}
