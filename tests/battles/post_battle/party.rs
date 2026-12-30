//! CSE keeps the original held Berry in Johto, including on wild
//! Shuckle. A different pocket can have an identical low byte.
use super::*;
use item::{BERRY, BERRY_JUICE, NO_ITEM};

fn member(species: Species, held: Item) -> Mon {
    mon(species, [DRAGON_RAGE, SPLASH]).item(held)
}

fn convert(team: Vec<Mon>, visited: bool, wild: bool, roll: u8, want: &[Item]) -> Result<()> {
    let mut b = win(team, visited, wild)?;
    let before = b.emulator().byte("wPartyCount")?;
    if visited {
        b.after_roll(roll, 255);
    }
    b.finish()?;
    assert_eq!(b.emulator().byte("wPartyCount")?, before);
    let held = (1..=before)
        .map(|slot| b.party(Player, slot).map(|p| p.item))
        .collect::<Result<Vec<_>>>()?;
    assert_eq!(held, want);
    Ok(())
}
fn slot(index: usize) -> Result<()> {
    let mut team = vec![lead().item(BERRY); 6];
    team[index - 1] = member(SHUCKLE, BERRY);
    let mut want = [BERRY; 6];
    want[index - 1] = BERRY_JUICE;
    convert(team, true, false, 0, &want)
}
fn single(species: Species, held: Item, roll: u8, want: Item) -> Result<()> {
    convert(vec![member(species, held)], true, false, roll, &[want])
}
fn pair(first: Item, second: Item, want: [Item; 2]) -> Result<()> {
    convert(
        vec![member(SHUCKLE, first), member(SHUCKLE, second)],
        true,
        false,
        0,
        &want,
    )
}

#[test]
fn shuckle_in_slot_1() -> Result<()> {
    slot(1)
}

#[test]
fn shuckle_in_slot_2() -> Result<()> {
    slot(2)
}

#[test]
fn shuckle_in_slot_3() -> Result<()> {
    slot(3)
}

#[test]
fn shuckle_in_slot_4() -> Result<()> {
    slot(4)
}

#[test]
fn shuckle_in_slot_5() -> Result<()> {
    slot(5)
}

#[test]
fn shuckle_in_slot_6() -> Result<()> {
    slot(6)
}

#[test]
fn roll_0() -> Result<()> {
    single(SHUCKLE, BERRY, 0, BERRY_JUICE)
}

#[test]
fn roll_1() -> Result<()> {
    single(SHUCKLE, BERRY, 1, BERRY_JUICE)
}

#[test]
fn roll_14() -> Result<()> {
    single(SHUCKLE, BERRY, 14, BERRY_JUICE)
}

#[test]
fn roll_15() -> Result<()> {
    single(SHUCKLE, BERRY, 15, BERRY_JUICE)
}

#[test]
fn roll_16() -> Result<()> {
    single(SHUCKLE, BERRY, 16, BERRY)
}

#[test]
fn roll_17() -> Result<()> {
    single(SHUCKLE, BERRY, 17, BERRY)
}

#[test]
fn roll_254() -> Result<()> {
    single(SHUCKLE, BERRY, 254, BERRY)
}

#[test]
fn roll_255() -> Result<()> {
    single(SHUCKLE, BERRY, 255, BERRY)
}

#[test]
fn berry_juice_stays_put() -> Result<()> {
    single(SHUCKLE, item::BERRY_JUICE, 0, item::BERRY_JUICE)
}

#[test]
fn no_item_stays_put() -> Result<()> {
    single(SHUCKLE, item::NO_ITEM, 0, item::NO_ITEM)
}

#[test]
fn gold_berry_stays_put() -> Result<()> {
    single(SHUCKLE, item::GOLD_BERRY, 0, item::GOLD_BERRY)
}

#[test]
fn bitter_berry_stays_put() -> Result<()> {
    single(SHUCKLE, item::BITTER_BERRY, 0, item::BITTER_BERRY)
}

#[test]
fn mint_berry_stays_put() -> Result<()> {
    single(SHUCKLE, item::MINT_BERRY, 0, item::MINT_BERRY)
}

#[test]
fn ice_berry_stays_put() -> Result<()> {
    single(SHUCKLE, item::ICE_BERRY, 0, item::ICE_BERRY)
}

#[test]
fn burnt_berry_stays_put() -> Result<()> {
    single(SHUCKLE, item::BURNT_BERRY, 0, item::BURNT_BERRY)
}

#[test]
fn psncureberry_stays_put() -> Result<()> {
    single(SHUCKLE, item::PSNCUREBERRY, 0, item::PSNCUREBERRY)
}

#[test]
fn przcureberry_stays_put() -> Result<()> {
    single(SHUCKLE, item::PRZCUREBERRY, 0, item::PRZCUREBERRY)
}

#[test]
fn miracleberry_stays_put() -> Result<()> {
    single(SHUCKLE, item::MIRACLEBERRY, 0, item::MIRACLEBERRY)
}

#[test]
fn mysteryberry_stays_put() -> Result<()> {
    single(SHUCKLE, item::MYSTERYBERRY, 0, item::MYSTERYBERRY)
}

#[test]
fn repel_stays_put() -> Result<()> {
    single(SHUCKLE, item::REPEL, 0, item::REPEL)
}

#[test]
fn heavy_ball_stays_put() -> Result<()> {
    single(SHUCKLE, item::HEAVY_BALL, 0, item::HEAVY_BALL)
}

#[test]
fn mew_keeps_the_berry() -> Result<()> {
    single(MEW, BERRY, 0, BERRY)
}

#[test]
fn ditto_keeps_the_berry() -> Result<()> {
    single(DITTO, BERRY, 0, BERRY)
}

#[test]
fn sentret_keeps_the_berry() -> Result<()> {
    single(SENTRET, BERRY, 0, BERRY)
}

#[test]
fn furret_keeps_the_berry() -> Result<()> {
    single(FURRET, BERRY, 0, BERRY)
}

#[test]
fn two_berries_change_only_the_first() -> Result<()> {
    pair(BERRY, BERRY, [BERRY_JUICE, BERRY])
}

#[test]
fn first_empty_slot_does_not_stop_the_search() -> Result<()> {
    pair(NO_ITEM, BERRY, [NO_ITEM, BERRY_JUICE])
}

#[test]
fn skip_a_different_berry() -> Result<()> {
    pair(item::GOLD_BERRY, BERRY, [item::GOLD_BERRY, BERRY_JUICE])
}

#[test]
fn skip_existing_juice() -> Result<()> {
    pair(BERRY_JUICE, BERRY, [BERRY_JUICE, BERRY_JUICE])
}

#[test]
fn a_fainted_reserve_can_make_juice() -> Result<()> {
    convert(
        vec![lead(), member(SHUCKLE, BERRY).hp(0)],
        true,
        false,
        0,
        &[NO_ITEM, BERRY_JUICE],
    )
}

#[test]
fn before_goldenrod() -> Result<()> {
    convert(vec![member(SHUCKLE, BERRY)], false, false, 0, &[BERRY])
}

#[test]
fn after_a_wild_battle() -> Result<()> {
    convert(vec![member(SHUCKLE, BERRY)], true, true, 0, &[BERRY_JUICE])
}
