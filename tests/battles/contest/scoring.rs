//! Score the retained entry, including the two games' different genetic bonuses.
use super::*;
use cse_test_suite::Emulator;

fn score(b: &mut Emulator) -> Result<u16> {
    b.call("ContestScore")?;
    b.word("hProduct")
}

fn total(entry: Mon) -> Result<u16> {
    score(&mut contest(20).previous_entry(entry).roster()?)
}

#[test]
fn no_catch_clears_a_previous_score() -> Result<()> {
    let mut b = contest(20).previous_entry(target()).roster()?;
    assert!(score(&mut b)? > 255);
    b.set("wContestMonSpecies", 0)?;
    assert_eq!(score(&mut b)?, 0);
    Ok(())
}

#[test]
fn full_health_scyther_scores_more_than_one_byte() -> Result<()> {
    // Level 14, neutral, maximum DVs or IVs, zero EVs. HP 47,
    // Attack 40, Defense 31, Speed 38, Special Attack 24, Special Defense 31.
    assert_eq!(total(target())?, 4 * 47 + 40 + 31 + 38 + 24 + 31 + 29 + 5);
    Ok(())
}

#[test]
fn a_fresh_calculation_does_not_add_the_last_score() -> Result<()> {
    let mut b = contest(20).previous_entry(target()).roster()?;
    let first = score(&mut b)?;
    assert_eq!(score(&mut b)?, first);
    Ok(())
}

macro_rules! remaining {
    ($($name:ident: $hp:literal => $points:literal),+ $(,)?) => {$(
        #[test]
        fn $name() -> Result<()> {
            assert_eq!(total(target().hp($hp))?, 381 + $points);
            Ok(())
        }
    )+};
}

remaining! {
    one_hp: 1 => 0,
    seven_hp: 7 => 0,
    eight_hp: 8 => 1,
    nine_hp: 9 => 1,
    fifteen_hp: 15 => 1,
    sixteen_hp: 16 => 2,
    thirty_nine_hp: 39 => 4,
    forty_hp: 40 => 5,
}

#[test]
fn an_item_is_worth_one_point() -> Result<()> {
    assert_eq!(total(target().item(item::BERRY))?, 387);
    Ok(())
}

#[test]
fn a_different_item_is_still_one_point() -> Result<()> {
    assert_eq!(total(target().item(item::METAL_COAT))?, 387);
    Ok(())
}

#[test]
fn sleep_costs_no_points() -> Result<()> {
    assert_eq!(total(target().status(Status::Sleep(3)))?, 386);
    Ok(())
}

#[test]
fn paralysis_costs_no_points() -> Result<()> {
    assert_eq!(total(target().status(Status::Paralysis))?, 386);
    Ok(())
}

// Subtract the stored stats so a change in stats from a DV or IV does
// not count a second time as a genetic bonus.
fn bonus(entry: Mon, shiny: bool) -> Result<i32> {
    let mut b = contest(20).previous_entry(entry.hp(1)).roster()?;
    if shiny {
        let value = b.byte("wContestMonShiny")?;
        b.set("wContestMonShiny", value | 0x80)?;
    }
    let mut base = b.word("wContestMonMaxHP")? * 4;
    for stat in ["Attack", "Defense", "Speed", "SpclAtk", "SpclDef"] {
        base += b.word(&format!("wContestMon{stat}"))?;
    }
    Ok(i32::from(score(&mut b)?) - i32::from(base))
}

core_only! {
    macro_rules! dvs {
        ($($name:ident: $values:expr => $points:literal),+ $(,)?) => {$(
            #[test]
            fn $name() -> Result<()> {
                assert_eq!(bonus(target().dvs($values), false)?, $points);
                Ok(())
            }
        )+};
    }

    dvs! {
        zero_dvs: [0; 6] => 0,
        parity_alone: [15, 1, 1, 1, 1, 1] => 0,
        higher_bits_alone: [0, 12, 12, 12, 12, 12] => 0,
        attack_dv: [0, 2, 0, 0, 0, 0] => 8,
        defense_dv: [0, 0, 2, 0, 0, 0] => 16,
        speed_dv: [0, 0, 0, 2, 0, 0] => 1,
        special_dv: [0, 0, 0, 0, 2, 2] => 4,
        all_four_bonus_bits: [0, 2, 2, 2, 2, 2] => 29,
        shiny_dvs: [0, 2, 10, 10, 10, 10] => 29,
        perfect_dvs: [15; 6] => 29,
    }
}

gen3_only! {
    macro_rules! ivs {
        ($($name:ident: $values:expr => $points:literal),+ $(,)?) => {$(
            #[test]
            fn $name() -> Result<()> {
                assert_eq!(bonus(target().ivs($values), false)?, $points);
                Ok(())
            }
        )+};
    }

    ivs! {
        zero_ivs: [0; 6] => 0,
        six_falls_short_of_one_point: [1; 6] => 0,
        seven_earns_one_point: [2, 1, 1, 1, 1, 1] => 1,
        hp_iv: [31, 0, 0, 0, 0, 0] => 4,
        attack_iv: [0, 31, 0, 0, 0, 0] => 4,
        defense_iv: [0, 0, 31, 0, 0, 0] => 4,
        speed_iv: [0, 0, 0, 31, 0, 0] => 4,
        special_attack_iv: [0, 0, 0, 0, 31, 0] => 4,
        special_defense_iv: [0, 0, 0, 0, 0, 31] => 4,
        half_rounds_down: [31, 31, 31, 0, 0, 0] => 14,
        one_short_of_perfect: [31, 31, 31, 31, 31, 30] => 28,
        perfect_ivs: [31; 6] => 29,
    }

    #[test]
    fn shiny_gets_full_points_even_with_zero_ivs() -> Result<()> {
        assert_eq!(bonus(target().ivs([0; 6]), true)?, 29);
        Ok(())
    }

    #[test]
    fn shiny_cannot_score_above_perfect() -> Result<()> {
        assert_eq!(bonus(target(), true)?, 29);
        Ok(())
    }
}
