use super::*;

pub(super) fn snapshot(b: &Battle) -> Result<Vec<u8>> {
    let count = b.emulator().byte("wPartyCount")?;
    (1..=count).map(|slot| b.pokerus(Player, slot)).collect()
}
fn infected(team: &[u8]) -> Vec<Mon> {
    team.iter().map(|&p| lead().pokerus(p)).collect()
}

// Give the GBC engine a successful spread decision. Its next random
// byte defaults to 255, which is forward if it requests a direction.
// Generation III spreads to both neighbors and copies the days left.
fn spread(before: &[u8], core: &[u8], gen3: &[u8]) -> Result<()> {
    let mut b = win(infected(before), false, false)?;
    assert_eq!(snapshot(&b)?, before);
    if before.iter().any(|p| p & 0xf != 0) {
        b.after_roll(0, 0);
    }
    b.finish()?;
    assert_eq!(snapshot(&b)?, if crate::GEN == 2 { core } else { gen3 });
    Ok(())
}
fn first(egg_slot: bool, fainted: bool) -> Result<()> {
    let other = if egg_slot {
        egg(TOGEPI, [GROWL])
    } else if fainted {
        lead().hp(0)
    } else {
        lead()
    };
    let mut b = win([lead().pokerus(0x12), other], false, false)?;
    b.after_roll(0, 0).finish()?;
    assert_eq!(snapshot(&b)?, [0x12, 0x12]);
    Ok(())
}
fn source(egg_slot: bool, fainted: bool) -> Result<()> {
    let other = if egg_slot {
        egg(TOGEPI, [GROWL])
    } else if fainted {
        lead().hp(0)
    } else {
        lead()
    };
    let mut b = win([lead(), other.pokerus(0x12)], false, false)?;
    b.after_roll(0, 0).finish()?;
    assert_eq!(snapshot(&b)?, [0x12, 0x12]);
    Ok(())
}

#[test]
fn spread_to_ordinary_member() -> Result<()> {
    first(false, false)
}

#[test]
fn spread_from_ordinary_member() -> Result<()> {
    source(false, false)
}

#[test]
fn spread_to_fainted_member() -> Result<()> {
    first(false, true)
}

#[test]
fn spread_from_fainted_member() -> Result<()> {
    source(false, true)
}

#[test]
fn spread_to_an_egg() -> Result<()> {
    first(true, false)
}

#[test]
fn spread_from_an_egg() -> Result<()> {
    source(true, false)
}

#[test]
fn from_the_lead() -> Result<()> {
    spread(&[0x12, 0, 0], &[0x12, 0x12, 0], &[0x12, 0x12, 0])
}

#[test]
fn from_the_last_member() -> Result<()> {
    spread(&[0, 0, 0x12], &[0, 0x12, 0x12], &[0, 0x12, 0x12])
}

gen3_regression! {
    "Only one neighbor receives Pokérus. See docs/regressions.md.",
    #[test]
    fn between_two_susceptible_neighbors() -> Result<()> {
        spread(&[0, 0x12, 0], &[0, 0x12, 0x12], &[0x12, 0x12, 0x12])
    }
}

#[test]
fn between_two_cured_neighbors() -> Result<()> {
    spread(
        &[0x10, 0x12, 0x10],
        &[0x10, 0x12, 0x10],
        &[0x10, 0x12, 0x10],
    )
}

#[test]
fn cured_neighbor_to_the_left() -> Result<()> {
    spread(&[0x10, 0x12, 0], &[0x10, 0x12, 0x12], &[0x10, 0x12, 0x12])
}

gen3_regression! {
    "Only one neighbor receives Pokérus. See docs/regressions.md.",
    #[test]
    fn cured_neighbor_to_the_right() -> Result<()> {
        spread(&[0, 0x12, 0x10], &[0, 0x12, 0x10], &[0x12, 0x12, 0x10])
    }
}

gen3_regression! {
    "Only one neighbor receives Pokérus. See docs/regressions.md.",
    #[test]
    fn nonadjacent_sources() -> Result<()> {
        spread(
            &[0x12, 0, 0, 0, 0x12, 0],
            &[0x12, 0x12, 0, 0, 0x12, 0],
            &[0x12, 0x12, 0, 0x12, 0x12, 0x12],
        )
    }
}

#[test]
fn two_identical_sources() -> Result<()> {
    spread(&[0x12, 0x12, 0], &[0x12, 0x12, 0x12], &[0x12, 0x12, 0x12])
}

#[test]
fn two_different_sources() -> Result<()> {
    spread(&[0x12, 0x23, 0], &[0x12, 0x23, 0x23], &[0x12, 0x23, 0x23])
}

#[test]
fn no_chain_from_a_new_case() -> Result<()> {
    spread(
        &[0x12, 0, 0, 0, 0, 0],
        &[0x12, 0x12, 0, 0, 0, 0],
        &[0x12, 0x12, 0, 0, 0, 0],
    )
}

#[test]
fn one_member() -> Result<()> {
    spread(&[0x12], &[0x12], &[0x12])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_1_with_1_day() -> Result<()> {
        spread(&[0x11, 0], &[0x11, 0x12], &[0x11, 0x11])
    }
}

#[test]
fn strain_1_with_2_days() -> Result<()> {
    spread(&[0x12, 0], &[0x12, 0x12], &[0x12, 0x12])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_2_with_1_day() -> Result<()> {
        spread(&[0x21, 0], &[0x21, 0x23], &[0x21, 0x21])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_2_with_2_days() -> Result<()> {
        spread(&[0x22, 0], &[0x22, 0x23], &[0x22, 0x22])
    }
}

#[test]
fn strain_2_with_3_days() -> Result<()> {
    spread(&[0x23, 0], &[0x23, 0x23], &[0x23, 0x23])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_3_with_1_day() -> Result<()> {
        spread(&[0x31, 0], &[0x31, 0x34], &[0x31, 0x31])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_3_with_2_days() -> Result<()> {
        spread(&[0x32, 0], &[0x32, 0x34], &[0x32, 0x32])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_3_with_3_days() -> Result<()> {
        spread(&[0x33, 0], &[0x33, 0x34], &[0x33, 0x33])
    }
}

#[test]
fn strain_3_with_4_days() -> Result<()> {
    spread(&[0x34, 0], &[0x34, 0x34], &[0x34, 0x34])
}

#[test]
fn strain_4_with_1_day() -> Result<()> {
    spread(&[0x41, 0], &[0x41, 0x41], &[0x41, 0x41])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_5_with_1_day() -> Result<()> {
        spread(&[0x51, 0], &[0x51, 0x52], &[0x51, 0x51])
    }
}

#[test]
fn strain_5_with_2_days() -> Result<()> {
    spread(&[0x52, 0], &[0x52, 0x52], &[0x52, 0x52])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_6_with_1_day() -> Result<()> {
        spread(&[0x61, 0], &[0x61, 0x63], &[0x61, 0x61])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_6_with_2_days() -> Result<()> {
        spread(&[0x62, 0], &[0x62, 0x63], &[0x62, 0x62])
    }
}

#[test]
fn strain_6_with_3_days() -> Result<()> {
    spread(&[0x63, 0], &[0x63, 0x63], &[0x63, 0x63])
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_7_with_1_day() -> Result<()> {
        spread(&[0x71, 0], &[0x71, 0x74], &[0x71, 0x71])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_7_with_2_days() -> Result<()> {
        spread(&[0x72, 0], &[0x72, 0x74], &[0x72, 0x72])
    }
}

gen3_regression! {
    "Pokérus resets the duration on spread. See docs/regressions.md.",
    #[test]
    fn strain_7_with_3_days() -> Result<()> {
        spread(&[0x73, 0], &[0x73, 0x74], &[0x73, 0x73])
    }
}

#[test]
fn strain_7_with_4_days() -> Result<()> {
    spread(&[0x74, 0], &[0x74, 0x74], &[0x74, 0x74])
}

#[test]
fn a_cured_member_is_not_a_source() -> Result<()> {
    let mut b = win(infected(&[0, 0x10, 0]), false, false)?;
    b.finish()?;
    assert_eq!(snapshot(&b)?, [0, 0x10, 0]);
    Ok(())
}
#[test]
fn a_rejected_roll_prevents_spread() -> Result<()> {
    let mut b = win(infected(&[0, 0x12, 0]), false, false)?;
    b.after_roll(255, 1).finish()?;
    assert_eq!(snapshot(&b)?, [0, 0x12, 0]);
    Ok(())
}

core_only! {
    fn direction(index: usize, first: u8, second: u8, also: Option<usize>) -> Result<()> {
        let mut party = vec![lead(); 3];
        party[index] = lead().pokerus(0x12);
        let mut want = [0; 3];
        want[index] = 0x12;
        if let Some(i) = also {
            want[i] = 0x12;
        }
        let mut b = win(party, false, false)?;
        b.after_roll(first, 0);
        if first < 85 && index != 2 {
            b.after_roll(second, 0);
        }
        b.finish()?;
        assert_eq!(snapshot(&b)?, want);
        Ok(())
    }
    #[test]
    fn from_slot_1_roll_0_direction_0() -> Result<()> {
        direction(0, 0, 0, None)
    }

    #[test]
    fn from_slot_1_roll_0_direction_127() -> Result<()> {
        direction(0, 0, 127, None)
    }

    #[test]
    fn from_slot_1_roll_0_direction_128() -> Result<()> {
        direction(0, 0, 128, Some(1))
    }

    #[test]
    fn from_slot_1_roll_0_direction_255() -> Result<()> {
        direction(0, 0, 255, Some(1))
    }

    #[test]
    fn from_slot_2_roll_0_direction_0() -> Result<()> {
        direction(1, 0, 0, Some(0))
    }

    #[test]
    fn from_slot_2_roll_0_direction_127() -> Result<()> {
        direction(1, 0, 127, Some(0))
    }

    #[test]
    fn from_slot_2_roll_0_direction_128() -> Result<()> {
        direction(1, 0, 128, Some(2))
    }

    #[test]
    fn from_slot_2_roll_0_direction_255() -> Result<()> {
        direction(1, 0, 255, Some(2))
    }

    #[test]
    fn from_slot_3_roll_0_direction_0() -> Result<()> {
        direction(2, 0, 0, Some(1))
    }

    #[test]
    fn from_slot_1_roll_84_direction_0() -> Result<()> {
        direction(0, 84, 0, None)
    }

    #[test]
    fn from_slot_1_roll_84_direction_127() -> Result<()> {
        direction(0, 84, 127, None)
    }

    #[test]
    fn from_slot_1_roll_84_direction_128() -> Result<()> {
        direction(0, 84, 128, Some(1))
    }

    #[test]
    fn from_slot_1_roll_84_direction_255() -> Result<()> {
        direction(0, 84, 255, Some(1))
    }

    #[test]
    fn from_slot_2_roll_84_direction_0() -> Result<()> {
        direction(1, 84, 0, Some(0))
    }

    #[test]
    fn from_slot_2_roll_84_direction_127() -> Result<()> {
        direction(1, 84, 127, Some(0))
    }

    #[test]
    fn from_slot_2_roll_84_direction_128() -> Result<()> {
        direction(1, 84, 128, Some(2))
    }

    #[test]
    fn from_slot_2_roll_84_direction_255() -> Result<()> {
        direction(1, 84, 255, Some(2))
    }

    #[test]
    fn from_slot_3_roll_84_direction_0() -> Result<()> {
        direction(2, 84, 0, Some(1))
    }

    #[test]
    fn from_slot_1_roll_85_direction_0() -> Result<()> {
        direction(0, 85, 0, None)
    }

    #[test]
    fn from_slot_2_roll_85_direction_0() -> Result<()> {
        direction(1, 85, 0, None)
    }

    #[test]
    fn from_slot_3_roll_85_direction_0() -> Result<()> {
        direction(2, 85, 0, None)
    }

    #[test]
    fn from_slot_1_roll_255_direction_0() -> Result<()> {
        direction(0, 255, 0, None)
    }

    #[test]
    fn from_slot_2_roll_255_direction_0() -> Result<()> {
        direction(1, 255, 0, None)
    }

    #[test]
    fn from_slot_3_roll_255_direction_0() -> Result<()> {
        direction(2, 255, 0, None)
    }
}

#[test]
fn active_lead_followed_by_strain_3_with_0_days() -> Result<()> {
    spread(&[0x12, 0x30, 0], &[0x12, 0x30, 0], &[0x12, 0x30, 0])
}

#[test]
#[ignore = "Four days left looks cured to the spread loop. See docs/regressions.md."]
fn active_lead_followed_by_strain_3_with_4_days() -> Result<()> {
    spread(&[0x12, 0x34, 0], &[0x12, 0x34, 0x34], &[0x12, 0x34, 0x34])
}

#[test]
fn cured_lead_followed_by_strain_3_with_0_days() -> Result<()> {
    spread(&[0x10, 0x30, 0], &[0x10, 0x30, 0], &[0x10, 0x30, 0])
}

#[test]
fn cured_lead_followed_by_strain_3_with_4_days() -> Result<()> {
    spread(&[0x10, 0x34, 0], &[0x10, 0x34, 0x34], &[0x10, 0x34, 0x34])
}

#[test]
fn active_lead_followed_by_strain_7_with_0_days() -> Result<()> {
    spread(&[0x12, 0x70, 0], &[0x12, 0x70, 0], &[0x12, 0x70, 0])
}

#[test]
#[ignore = "Four days left looks cured to the spread loop. See docs/regressions.md."]
fn active_lead_followed_by_strain_7_with_4_days() -> Result<()> {
    spread(&[0x12, 0x74, 0], &[0x12, 0x74, 0x74], &[0x12, 0x74, 0x74])
}

#[test]
fn cured_lead_followed_by_strain_7_with_0_days() -> Result<()> {
    spread(&[0x10, 0x70, 0], &[0x10, 0x70, 0], &[0x10, 0x70, 0])
}

#[test]
fn cured_lead_followed_by_strain_7_with_4_days() -> Result<()> {
    spread(&[0x10, 0x74, 0], &[0x10, 0x74, 0x74], &[0x10, 0x74, 0x74])
}
