//! Full HP checks use Eevee (base 45, maximum 130). For Core
//! floor(390/4) = 97 and floor(260/4) = 65. Gen3 keeps both terms.
use super::*;
use crate::support::capture::rate;

fn eevee() -> Mon {
    mon(EEVEE, [SPLASH])
}
fn regular(foe: Mon, core: u8, gen3: u8) -> Result<()> {
    rate(
        Battle::builder(lead(), foe).wild(),
        POKE_BALL,
        if crate::GEN == 2 { core } else { gen3 },
    )
}

#[test]
fn healthy_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Healthy), 14, 15)
}

#[test]
fn asleep_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Sleep(2)), 24, 37)
}

#[test]
fn last_turn_of_sleep_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Sleep(1)), 24, 37)
}

#[test]
fn frozen_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Freeze), 24, 37)
}

#[test]
fn burned_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Burn), 19, 22)
}

#[test]
fn paralyzed_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Paralysis), 19, 22)
}

#[test]
fn poisoned_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Poison), 19, 22)
}

#[test]
fn badly_poisoned_at_full_hp() -> Result<()> {
    regular(eevee().hp(130).status(Status::Toxic), 19, 22)
}

#[test]
fn healthy_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Healthy), 30, 30)
}

#[test]
fn asleep_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Sleep(2)), 40, 75)
}

#[test]
fn last_turn_of_sleep_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Sleep(1)), 40, 75)
}

#[test]
fn frozen_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Freeze), 40, 75)
}

#[test]
fn burned_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Burn), 35, 45)
}

#[test]
fn paralyzed_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Paralysis), 35, 45)
}

#[test]
fn poisoned_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Poison), 35, 45)
}

#[test]
fn badly_poisoned_at_half_hp() -> Result<()> {
    regular(eevee().hp(65).status(Status::Toxic), 35, 45)
}

#[test]
fn eevee_at_1_hp() -> Result<()> {
    regular(eevee().hp(1), 44, 44)
}

#[test]
fn eevee_at_2_hp() -> Result<()> {
    regular(eevee().hp(2), 44, 44)
}

#[test]
fn eevee_at_3_hp() -> Result<()> {
    regular(eevee().hp(3), 44, 44)
}

#[test]
fn eevee_at_4_hp() -> Result<()> {
    regular(eevee().hp(4), 44, 44)
}

#[test]
fn eevee_at_5_hp() -> Result<()> {
    regular(eevee().hp(5), 44, 43)
}

#[test]
fn eevee_at_6_hp() -> Result<()> {
    regular(eevee().hp(6), 43, 43)
}

#[test]
fn eevee_at_7_hp() -> Result<()> {
    regular(eevee().hp(7), 43, 43)
}

#[test]
fn eevee_at_8_hp() -> Result<()> {
    regular(eevee().hp(8), 43, 43)
}

#[test]
fn eevee_at_62_hp() -> Result<()> {
    regular(eevee().hp(62), 30, 30)
}

#[test]
fn eevee_at_63_hp() -> Result<()> {
    regular(eevee().hp(63), 30, 30)
}

#[test]
fn eevee_at_64_hp() -> Result<()> {
    regular(eevee().hp(64), 30, 30)
}

#[test]
fn eevee_at_66_hp() -> Result<()> {
    regular(eevee().hp(66), 29, 29)
}

#[test]
fn eevee_at_67_hp() -> Result<()> {
    regular(eevee().hp(67), 29, 29)
}

#[test]
fn eevee_at_68_hp() -> Result<()> {
    regular(eevee().hp(68), 29, 29)
}

#[test]
fn eevee_at_128_hp() -> Result<()> {
    regular(eevee().hp(128), 15, 15)
}

#[test]
fn eevee_at_129_hp() -> Result<()> {
    regular(eevee().hp(129), 15, 15)
}

#[test]
fn magikarp_at_1_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(1).status(Status::Healthy),
        251,
        253,
    )
}

#[test]
fn magikarp_at_1_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(1).status(Status::Sleep(2)),
        255,
        255,
    )
}

#[test]
fn magikarp_at_1_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(1).status(Status::Paralysis),
        255,
        255,
    )
}

#[test]
fn magikarp_at_14_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(14).status(Status::Healthy),
        229,
        229,
    )
}

#[test]
fn magikarp_at_14_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(14).status(Status::Sleep(2)),
        239,
        255,
    )
}

#[test]
fn magikarp_at_14_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(14).status(Status::Paralysis),
        234,
        255,
    )
}

#[test]
fn magikarp_at_23_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(23).status(Status::Healthy),
        215,
        213,
    )
}

#[test]
fn magikarp_at_23_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(23).status(Status::Sleep(2)),
        225,
        255,
    )
}

#[test]
fn magikarp_at_23_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(23).status(Status::Paralysis),
        220,
        255,
    )
}

#[test]
fn magikarp_at_47_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(47).status(Status::Healthy),
        172,
        170,
    )
}

#[test]
fn magikarp_at_47_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(47).status(Status::Sleep(2)),
        182,
        255,
    )
}

#[test]
fn magikarp_at_47_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(47).status(Status::Paralysis),
        177,
        255,
    )
}

#[test]
fn magikarp_at_48_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(48).status(Status::Healthy),
        168,
        169,
    )
}

#[test]
fn magikarp_at_48_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(48).status(Status::Sleep(2)),
        178,
        255,
    )
}

#[test]
fn magikarp_at_48_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(48).status(Status::Paralysis),
        173,
        253,
    )
}

#[test]
fn magikarp_at_49_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(49).status(Status::Healthy),
        168,
        167,
    )
}

#[test]
fn magikarp_at_49_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(49).status(Status::Sleep(2)),
        178,
        255,
    )
}

#[test]
fn magikarp_at_49_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(49).status(Status::Paralysis),
        173,
        250,
    )
}

#[test]
fn magikarp_at_95_hp_healthy() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(95).status(Status::Healthy),
        86,
        85,
    )
}

#[test]
fn magikarp_at_95_hp_sleep() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(95).status(Status::Sleep(2)),
        96,
        212,
    )
}

#[test]
fn magikarp_at_95_hp_paralysis() -> Result<()> {
    regular(
        mon(MAGIKARP, [SPLASH]).hp(95).status(Status::Paralysis),
        91,
        127,
    )
}

#[test]
fn mewtwo_has_a_minimum_rate_of_one() -> Result<()> {
    regular(mon(MEWTWO, [SPLASH]), 1, 1)
}

#[test]
fn raikou_has_a_minimum_rate_of_one() -> Result<()> {
    regular(mon(RAIKOU, [SPLASH]), 1, 1)
}

#[test]
fn zapdos_has_a_minimum_rate_of_one() -> Result<()> {
    regular(mon(ZAPDOS, [SPLASH]), 1, 1)
}

#[test]
fn moltres_has_a_minimum_rate_of_one() -> Result<()> {
    regular(mon(MOLTRES, [SPLASH]), 1, 1)
}

#[test]
fn snorlax_at_full_hp_level_50() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(50), 8, 8)
}

#[test]
fn snorlax_at_one_hp_level_50() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(50).hp(1), 24, 24)
}

#[test]
fn snorlax_at_full_hp_level_100() -> Result<()> {
    regular(mon(SNORLAX, [SPLASH]).level(100), 8, 8)
}

gen3_regression! {
    "Gen3 loses a bit when reducing the HP divisor. See docs/regressions.md.",
    #[test]
    fn snorlax_at_one_hp_level_100() -> Result<()> {
        regular(mon(SNORLAX, [SPLASH]).level(100).hp(1), 24, 24)
    }
}

#[test]
fn blissey_at_full_hp_level_50() -> Result<()> {
    // Core floors 990/4 to 247 and 660/4 to 165.
    regular(mon(BLISSEY, [SPLASH]).level(50), 9, 10)
}

#[test]
fn blissey_at_one_hp_level_50() -> Result<()> {
    regular(mon(BLISSEY, [SPLASH]).level(50).hp(1), 29, 29)
}

#[test]
fn blissey_at_full_hp_level_100() -> Result<()> {
    regular(mon(BLISSEY, [SPLASH]).level(100), 10, 10)
}

gen3_regression! {
    "Gen3 loses a bit when reducing the HP divisor. See docs/regressions.md.",
    #[test]
    fn blissey_at_one_hp_level_100() -> Result<()> {
        regular(mon(BLISSEY, [SPLASH]).level(100).hp(1), 29, 29)
    }
}

gen3_only! {
    fn high_hp(foe: Species, max: u16, extra: u8, expected: u8) -> Result<()> {
        let mut b = Battle::builder(
            lead(),
            mon(foe, [SPLASH])
                .level(100)
                .evs([extra, 0, 0, 0, 0, 0])
                .hp(1),
        )
        .wild()
        .bag([(POKE_BALL, 1)])
        .start()?;
        assert_eq!(b.opponent().max_hp, max);
        let t = b.turn(use_item(POKE_BALL), SPLASH)?;
        assert_eq!(t.capture.expect("throw").rate.unwrap(), expected);
        Ok(())
    }
    fn last(foe: Species, extra: u8, final_roll: u8, outcome: Outcome) -> Result<()> {
        let mut b = Battle::builder(
            lead(),
            mon(foe, [SPLASH])
                .level(100)
                .evs([extra, 0, 0, 0, 0, 0])
                .hp(1),
        )
        .wild()
        .bag([(POKE_BALL, 1)])
        .start()?;
        let t = b
            .shake_rolls([0, 0, 0, final_roll])
            .turn(use_item(POKE_BALL), SPLASH)?;
        assert_eq!(t.after.outcome, outcome);
        Ok(())
    }
    #[test]
    fn snorlax_at_one_of_461_last_roll_140() -> Result<()> {
        last(SNORLAX, 0, 140, Outcome::Caught)
    }

    #[test]
    #[ignore = "Gen3 loses a bit when reducing the HP divisor. See docs/regressions.md."]
    fn snorlax_at_one_of_461_last_roll_141() -> Result<()> {
        last(SNORLAX, 0, 141, Outcome::InProgress)
    }

    #[test]
    fn snorlax_at_one_of_461_last_roll_142() -> Result<()> {
        last(SNORLAX, 0, 142, Outcome::InProgress)
    }

    #[test]
    fn snorlax_at_one_of_462() -> Result<()> {
        high_hp(SNORLAX, 462, 4, 24)
    }

    #[test]
    fn snorlax_at_one_of_462_last_roll_140() -> Result<()> {
        last(SNORLAX, 4, 140, Outcome::Caught)
    }

    #[test]
    fn snorlax_at_one_of_462_last_roll_141() -> Result<()> {
        last(SNORLAX, 4, 141, Outcome::InProgress)
    }

    #[test]
    fn snorlax_at_one_of_462_last_roll_142() -> Result<()> {
        last(SNORLAX, 4, 142, Outcome::InProgress)
    }

    #[test]
    fn blissey_at_one_of_651_last_roll_147() -> Result<()> {
        last(BLISSEY, 0, 147, Outcome::Caught)
    }

    #[test]
    #[ignore = "Gen3 loses a bit when reducing the HP divisor. See docs/regressions.md."]
    fn blissey_at_one_of_651_last_roll_148() -> Result<()> {
        last(BLISSEY, 0, 148, Outcome::InProgress)
    }

    #[test]
    fn blissey_at_one_of_651_last_roll_149() -> Result<()> {
        last(BLISSEY, 0, 149, Outcome::InProgress)
    }

    #[test]
    fn blissey_at_one_of_652() -> Result<()> {
        high_hp(BLISSEY, 652, 4, 29)
    }

    #[test]
    fn blissey_at_one_of_652_last_roll_147() -> Result<()> {
        last(BLISSEY, 4, 147, Outcome::Caught)
    }

    #[test]
    fn blissey_at_one_of_652_last_roll_148() -> Result<()> {
        last(BLISSEY, 4, 148, Outcome::InProgress)
    }

    #[test]
    fn blissey_at_one_of_652_last_roll_149() -> Result<()> {
        last(BLISSEY, 4, 149, Outcome::InProgress)
    }
}
