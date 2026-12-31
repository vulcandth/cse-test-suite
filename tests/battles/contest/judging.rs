//! Only the contestant draw and the two random inputs for each NPC
//! (entry, bonus) come from the fixture. The judge computes all places.
use super::*;

// Keep Nick (4), William (5), Barry (7), Cindy (8) and Josh (9).
const DRAW: [u8; 5] = [0, 25, 100, 200, 225];
const FIRST: [u8; 10] = [0; 10];
const CLOSE: [u8; 10] = [2, 0, 0, 0, 0, 2, 0, 0, 0, 0];

#[test]
fn select_five_of_ten() -> Result<()> {
    let mut b = contest(20).roster()?;
    assert_eq!(b.select_contestants(&DRAW)?, [4, 5, 7, 8, 9]);
    Ok(())
}

#[test]
fn last_byte_of_each_draw_bucket() -> Result<()> {
    let mut b = contest(20).roster()?;
    assert_eq!(
        b.select_contestants(&[24, 49, 124, 224, 249])?,
        [4, 5, 7, 8, 9]
    );
    Ok(())
}

#[test]
fn skip_an_already_excluded_contestant() -> Result<()> {
    let mut b = contest(20).roster()?;
    assert_eq!(
        b.select_contestants(&[0, 24, 25, 100, 200, 225])?,
        [4, 5, 7, 8, 9]
    );
    Ok(())
}

#[test]
fn reject_the_partial_bucket() -> Result<()> {
    let mut b = contest(20).roster()?;
    assert_eq!(
        b.select_contestants(&[250, 255, 0, 25, 100, 200, 225])?,
        [4, 5, 7, 8, 9]
    );
    Ok(())
}

#[test]
fn a_second_draw_replaces_the_first() -> Result<()> {
    let mut b = contest(20).roster()?;
    b.select_contestants(&DRAW)?;
    assert_eq!(
        b.select_contestants(&[50, 75, 125, 150, 175])?,
        [2, 3, 6, 10, 11]
    );
    Ok(())
}

fn judge(entry: Option<Mon>, rolls: &[u8]) -> Result<Judging> {
    let mut builder = contest(20);
    if let Some(m) = entry {
        builder = builder.previous_entry(m);
    }
    let mut b = builder.roster()?;
    b.select_contestants(&DRAW)?;
    b.judge_contest(rolls)
}

#[test]
fn first_choices_without_a_player_entry() -> Result<()> {
    let r = judge(None, &FIRST)?;
    assert_eq!(r.place, 0);
    assert_eq!(
        r.podium,
        [(7, PINSIR, 366), (4, SCYTHER, 357), (8, BUTTERFREE, 341)]
    );
    Ok(())
}

#[test]
fn second_choices_use_different_species_and_scores() -> Result<()> {
    let r = judge(None, &[1, 0, 1, 0, 1, 0, 1, 0, 1, 0])?;
    assert_eq!(
        r.podium,
        [
            (4, BUTTERFREE, 349),
            (7, VENONAT, 329),
            (5, BUTTERFREE, 324)
        ]
    );
    Ok(())
}

#[test]
fn third_choices_use_different_species_and_scores() -> Result<()> {
    let r = judge(None, &[2, 0, 2, 0, 2, 0, 2, 0, 2, 0])?;
    assert_eq!(
        r.podium,
        [(4, PINSIR, 368), (5, VENONAT, 321), (7, KAKUNA, 314)]
    );
    Ok(())
}

#[test]
fn reject_a_fourth_choice_without_using_the_bonus() -> Result<()> {
    let r = judge(None, &[3, 255, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0])?;
    assert_eq!(
        r.podium,
        [(7, PINSIR, 366), (4, SCYTHER, 364), (8, BUTTERFREE, 341)]
    );
    Ok(())
}

#[test]
fn only_low_three_bits_add_to_the_score() -> Result<()> {
    let r = judge(None, &[0, 255, 0, 0, 0, 8, 0, 9, 0, 0])?;
    assert_eq!(
        r.podium,
        [(7, PINSIR, 366), (4, SCYTHER, 364), (8, BUTTERFREE, 342)]
    );
    Ok(())
}

#[test]
fn later_npc_wins_a_tie() -> Result<()> {
    let r = judge(None, &CLOSE)?;
    assert_eq!(
        r.podium,
        [(7, PINSIR, 368), (4, PINSIR, 368), (8, BUTTERFREE, 341)]
    );
    Ok(())
}

#[test]
fn player_wins_a_three_way_tie() -> Result<()> {
    let r = judge(Some(target().level(13)), &CLOSE)?;
    assert_eq!(r.place, 1);
    assert_eq!(
        r.podium,
        [(1, SCYTHER, 368), (7, PINSIR, 368), (4, PINSIR, 368)]
    );
    Ok(())
}

#[test]
fn losing_one_point_drops_two_places() -> Result<()> {
    let r = judge(Some(target().level(13).hp(39)), &CLOSE)?;
    assert_eq!(r.place, 3);
    assert_eq!(
        r.podium,
        [(7, PINSIR, 368), (4, PINSIR, 368), (1, SCYTHER, 367)]
    );
    Ok(())
}

#[test]
fn an_item_restores_the_tie() -> Result<()> {
    let r = judge(Some(target().level(13).hp(39).item(item::BERRY)), &CLOSE)?;
    assert_eq!(r.place, 1);
    assert_eq!(r.podium[0], (1, SCYTHER, 368));
    Ok(())
}

#[test]
fn later_results_replace_the_previous_winners() -> Result<()> {
    let mut b = contest(20).previous_entry(target()).roster()?;
    b.select_contestants(&DRAW)?;
    assert_eq!(b.judge_contest(&FIRST)?.place, 1);
    b.set("wContestMonSpecies", 0)?;
    let r = b.judge_contest(&FIRST)?;
    assert_eq!(r.place, 0);
    assert_eq!(
        r.podium,
        [(7, PINSIR, 366), (4, SCYTHER, 357), (8, BUTTERFREE, 341)]
    );
    Ok(())
}

#[test]
fn compare_scores_across_255() -> Result<()> {
    let mut b = contest(20).roster()?;
    // Don, Ed, Benny, Samuel and Kipp. Kipp (254 + 2) narrowly
    // overtakes Samuel (251 + 4), despite the low byte wrapping.
    b.select_contestants(&[50, 75, 125, 150, 175])?;
    let r = b.judge_contest(&[2, 0, 2, 0, 2, 0, 2, 4, 1, 2])?;
    assert_eq!(
        r.podium,
        [(6, CATERPIE, 285), (11, PARAS, 256), (10, CATERPIE, 255)]
    );
    Ok(())
}

#[test]
fn compare_scores_below_256() -> Result<()> {
    let mut b = contest(20).roster()?;
    b.select_contestants(&[50, 75, 125, 150, 175])?;
    let r = b.judge_contest(&[2, 0, 2, 0, 2, 0, 2, 4, 1, 0])?;
    assert_eq!(
        r.podium,
        [(6, CATERPIE, 285), (10, CATERPIE, 255), (11, PARAS, 254)]
    );
    Ok(())
}

// Use the same level 13, 1 HP Scyther against two fields to distinguish
// the NPC results from the score of the retained catch.
fn reward(entry: Mon, rolls: &[u8], place: u8, prize: Item) -> Result<()> {
    let mut b = Battle::builder(lead(), entry)
        .contest(1)
        .bag([(prize, 1)])
        .start()?;
    good(&mut b).turn(ParkBall, SPLASH)?;
    b.finish()?;
    let caught = b.contest_entry()?.expect("caught on the last ball");
    let r = b.contest_results(&DRAW, rolls)?;
    assert_eq!(r.place, place);
    assert_eq!(b.quantity(prize)?, 2);
    assert_eq!(b.claim_entry()?, ContestResult::Party);
    assert_eq!(b.party(Player, 2)?, caught);
    Ok(())
}

#[test]
fn first_place_sun_stone() -> Result<()> {
    reward(target(), &FIRST, 1, item::SUN_STONE)
}

#[test]
fn second_place_everstone() -> Result<()> {
    reward(target().level(13).hp(1), &FIRST, 2, item::EVERSTONE)
}

#[test]
fn third_place_gold_berry() -> Result<()> {
    reward(target().level(13).hp(1), &CLOSE, 3, item::GOLD_BERRY)
}

#[test]
fn consolation_berry() -> Result<()> {
    reward(mon(BUTTERFREE, [SPLASH]).level(13), &FIRST, 0, item::BERRY)
}

#[test]
fn no_catch_still_receives_the_consolation_prize() -> Result<()> {
    let mut b = contest(20).bag([(item::BERRY, 1)]).start()?;
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.contest_results(&DRAW, &FIRST)?.place, 0);
    assert_eq!(b.quantity(item::BERRY)?, 2);
    assert_eq!(b.claim_entry()?, ContestResult::NoCatch);
    Ok(())
}
